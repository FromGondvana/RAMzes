use crate::Memory;
use std::{
    os::windows::{
        ffi::OsStringExt,
        io::{FromRawHandle, OwnedHandle},
        process::CommandExt,
    },
    process::{Command, Stdio},
    ptr::{NonNull, null, null_mut},
    sync::OnceLock,
    time::Duration,
};
use wait_timeout::ChildExt;
use windows_sys::Win32::{
    Foundation::{ERROR_ALREADY_EXISTS, GetLastError},
    System::{
        Memory::*,
        SystemInformation::*,
        Threading::{CreateMutexW, GetActiveProcessorGroupCount},
    },
};
fn error() -> String {
    std::io::Error::last_os_error().to_string()
}
pub fn acquire() -> Result<OwnedHandle, String> {
    // Hold a handle without owning the mutex, exactly like the Go engine.
    unsafe {
        let h = CreateMutexW(null(), 0, windows_sys::w!(r"Local\KOS.MemTest.Buffer.v1"));
        if h.is_null() {
            return Err(error());
        }
        let exists = GetLastError() == ERROR_ALREADY_EXISTS;
        let handle = OwnedHandle::from_raw_handle(h);
        if exists {
            return Err("another RAMzes run is active".into());
        }
        Ok(handle)
    }
}
fn cache() -> u64 {
    unsafe {
        if GetActiveProcessorGroupCount() != 1 {
            return 0;
        }
        let mut size = 0;
        GetLogicalProcessorInformation(null_mut(), &mut size);
        let width = size_of::<SYSTEM_LOGICAL_PROCESSOR_INFORMATION>() as u32;
        if size == 0 || size > 1 << 20 || size % width != 0 {
            return 0;
        }
        let mut entries =
            vec![SYSTEM_LOGICAL_PROCESSOR_INFORMATION::default(); (size / width) as usize];
        if GetLogicalProcessorInformation(entries.as_mut_ptr(), &mut size) == 0 {
            return 0;
        }
        entries
            .iter()
            .filter(|e| {
                e.Relationship == RelationCache && e.Anonymous.Cache.Type != CacheInstruction
            })
            .map(|e| u64::from(e.Anonymous.Cache.Size))
            .sum()
    }
}
pub fn memory() -> Result<Memory, String> {
    static CACHE: OnceLock<u64> = OnceLock::new();
    let mut m = MEMORYSTATUSEX {
        dwLength: size_of::<MEMORYSTATUSEX>() as u32,
        ..Default::default()
    };
    if unsafe { GlobalMemoryStatusEx(&mut m) } == 0 {
        return Err(error());
    }
    Ok(Memory {
        total: m.ullTotalPhys,
        available: m.ullAvailPhys,
        commit_free: m.ullAvailPageFile,
        cache: *CACHE.get_or_init(cache),
    })
}
pub(super) fn allocate(size: usize) -> Result<NonNull<u64>, String> {
    let ptr = unsafe { VirtualAlloc(null(), size, MEM_RESERVE | MEM_COMMIT, PAGE_READWRITE) };
    NonNull::new(ptr.cast()).ok_or_else(|| format!("VirtualAlloc: {}", error()))
}
pub(super) unsafe fn release(ptr: *mut u64, _size: usize) {
    unsafe {
        VirtualFree(ptr.cast(), 0, MEM_RELEASE);
    }
}
pub fn modules() -> Result<serde_json::Value, String> {
    let mut dir = [0u16; 32768];
    let len = unsafe { GetSystemDirectoryW(dir.as_mut_ptr(), dir.len() as u32) } as usize;
    if len == 0 || len >= dir.len() {
        return Err(error());
    }
    let path = std::path::PathBuf::from(std::ffi::OsString::from_wide(&dir[..len]))
        .join(r"WindowsPowerShell\v1.0\powershell.exe");
    let mut child = Command::new(path)
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-Command",
            include_str!("modules.ps1"),
        ])
        .creation_flags(0x08000000)
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| e.to_string())?;
    let mut pipe = child.stdout.take().unwrap();
    let reader = std::thread::spawn(move || std::io::read_to_string(&mut pipe));
    let status = child.wait_timeout(Duration::from_secs(15));
    if !matches!(status, Ok(Some(_))) {
        let _ = child.kill();
        let _ = child.wait();
        return Err("CIM timeout".into());
    }
    let data = reader
        .join()
        .map_err(|_| "CIM read failed")?
        .map_err(|e| e.to_string())?;
    serde_json::from_str(&data).map_err(|e| e.to_string())
}
