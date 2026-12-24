use crate::Memory;
use std::{fs, os::unix::fs::OpenOptionsExt, ptr::NonNull};
pub fn memory() -> Result<Memory, String> {
    let info = fs::read_to_string("/proc/meminfo").map_err(|e| e.to_string())?;
    let field = |key: &str| {
        info.lines()
            .find_map(|s| s.strip_prefix(key))?
            .split_whitespace()
            .next()?
            .parse::<u64>()
            .ok()?
            .checked_mul(1024)
    };
    let mut total = field("MemTotal:").ok_or("missing MemTotal")?;
    let mut available = field("MemAvailable:").ok_or("missing MemAvailable")?;
    let read = |name: &str| {
        fs::read_to_string(format!("/sys/fs/cgroup/memory.{name}"))
            .ok()?
            .trim()
            .parse::<u64>()
            .ok()
    };
    if let Some(max) = read("max") {
        total = total.min(max);
        available =
            available.min(max.saturating_sub(read("current").ok_or("missing memory.current")?));
    }
    Ok(Memory {
        total,
        available,
        commit_free: available,
        cache: 0,
    })
}
pub fn modules() -> Result<serde_json::Value, String> {
    Err("CIM requires Windows".into())
}
pub fn acquire() -> Result<fs::File, String> {
    let uid = unsafe { libc::getuid() };
    let f = fs::OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .mode(0o600)
        .custom_flags(libc::O_NOFOLLOW)
        .open(format!("/tmp/kos-memtest-{uid}.lock"))
        .map_err(|e| e.to_string())?;
    f.try_lock().map_err(|_| "another RAMzes run is active")?;
    Ok(f)
}
pub(super) fn allocate(size: usize) -> Result<NonNull<u64>, String> {
    let ptr = unsafe {
        libc::mmap(
            std::ptr::null_mut(),
            size,
            libc::PROT_READ | libc::PROT_WRITE,
            libc::MAP_ANONYMOUS | libc::MAP_PRIVATE,
            -1,
            0,
        )
    };
    if ptr == libc::MAP_FAILED {
        return Err(std::io::Error::last_os_error().to_string());
    }
    NonNull::new(ptr.cast()).ok_or("null mapping".into())
}
pub(super) unsafe fn release(ptr: *mut u64, size: usize) {
    unsafe {
        libc::munmap(ptr.cast(), size);
    }
}
