use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use parking_lot::{Condvar, Mutex};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Space {
    pub free: u64,
    pub total: u64,
}

#[cfg(unix)]
pub fn space(path: &Path) -> Option<Space> {
    use std::os::unix::ffi::OsStrExt;
    let c_path = std::ffi::CString::new(path.as_os_str().as_bytes()).ok()?;
    let mut stat: libc::statvfs = unsafe { std::mem::zeroed() };
    // SAFETY: `c_path` is a valid C string and `stat` a valid out parameter.
    let result = unsafe { libc::statvfs(c_path.as_ptr(), &mut stat) };
    if result != 0 {
        return None;
    }
    Some(space_of(
        stat.f_bavail as u64,
        stat.f_blocks as u64,
        stat.f_frsize as u64,
    ))
}

#[cfg(windows)]
pub fn space(path: &Path) -> Option<Space> {
    use std::os::windows::ffi::OsStrExt;
    use windows::Win32::Storage::FileSystem::GetDiskFreeSpaceExW;
    use windows::core::PCWSTR;
    let wide: Vec<u16> = path.as_os_str().encode_wide().chain(Some(0)).collect();
    let (mut free, mut total) = (0u64, 0u64);
    // SAFETY: `wide` ends with a NUL and outlives the call; the outputs are valid.
    unsafe {
        GetDiskFreeSpaceExW(
            PCWSTR(wide.as_ptr()),
            Some(&mut free),
            Some(&mut total),
            None,
        )
    }
    .ok()?;
    Some(Space { free, total })
}

#[cfg(any(unix, test))]
fn space_of(available: u64, blocks: u64, block_size: u64) -> Space {
    Space {
        free: available.saturating_mul(block_size),
        total: blocks.saturating_mul(block_size),
    }
}

struct Writes {
    open: Mutex<HashMap<PathBuf, usize>>,
    ended: Condvar,
}

fn writes() -> &'static Writes {
    static WRITES: OnceLock<Writes> = OnceLock::new();
    WRITES.get_or_init(|| Writes {
        open: Mutex::new(HashMap::new()),
        ended: Condvar::new(),
    })
}

/// Every write of the process to a device holds one: an eject waits for it.
#[must_use = "the write ends when the guard drops"]
pub struct WriteGuard {
    mount: PathBuf,
}

pub fn begin_write(mount: &Path) -> WriteGuard {
    let mut open = writes().open.lock();
    *open.entry(mount.to_owned()).or_default() += 1;
    WriteGuard {
        mount: mount.to_owned(),
    }
}

impl Drop for WriteGuard {
    fn drop(&mut self) {
        let state = writes();
        let mut open = state.open.lock();
        if let Some(count) = open.get_mut(&self.mount) {
            *count -= 1;
            if *count == 0 {
                open.remove(&self.mount);
            }
        }
        state.ended.notify_all();
    }
}

pub fn is_writing(mount: &Path) -> bool {
    writes().open.lock().contains_key(mount)
}

pub fn wait_until_idle(mount: &Path) {
    let state = writes();
    let mut open = state.open.lock();
    while open.contains_key(mount) {
        #[cfg(any(test, feature = "test-support"))]
        test_waits::start();
        state.ended.wait(&mut open);
    }
}

#[cfg(any(test, feature = "test-support"))]
pub mod test_waits {
    use std::sync::atomic::{AtomicUsize, Ordering};

    static STARTED: AtomicUsize = AtomicUsize::new(0);

    pub(super) fn start() {
        STARTED.fetch_add(1, Ordering::SeqCst);
    }

    pub fn until_a_thread_waits() {
        let start = std::time::Instant::now();
        while STARTED.load(Ordering::SeqCst) == 0 {
            assert!(start.elapsed().as_secs() < 60, "no thread waits");
            std::thread::yield_now();
        }
        // The thread holds the lock from the start of its wait until the condition variable has it.
        drop(super::writes().open.lock());
    }
}

#[cfg(test)]
#[path = "facts_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "facts_space_panic_tests.rs"]
mod space_panic_tests;
