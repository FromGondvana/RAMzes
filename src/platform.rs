#[cfg(windows)]
mod windows;
#[cfg(windows)]
pub use windows::*;
#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "linux")]
pub use linux::*;

// An anonymous zero-initialized mapping belongs exclusively to this guard.
// The scoped workers and memory monitor join before Drop runs.
pub(crate) struct Buffer {
    ptr: std::ptr::NonNull<u64>,
    size: usize,
}
impl Buffer {
    pub fn new(size: usize) -> Result<Self, String> {
        let ptr = allocate(size)?;
        Ok(Self { ptr, size })
    }
    pub fn words(&mut self) -> &mut [u64] {
        // SAFETY: allocation is page aligned, initialized and live for this borrow.
        unsafe { std::slice::from_raw_parts_mut(self.ptr.as_ptr(), self.size / 8) }
    }
}
impl Drop for Buffer {
    fn drop(&mut self) {
        // SAFETY: single owner releases the original address exactly once.
        unsafe { release(self.ptr.as_ptr(), self.size) }
    }
}
