use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use std::time::{Duration, Instant};

use parking_lot::{Condvar, Mutex};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Space {
    pub free: u64,
    pub total: u64,
}

/// The free and total space of the volume of `path`.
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

/// The free space for this user and the total space of the volume of `path`
/// (`GetDiskFreeSpaceExW`).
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

/// The space of `available` free blocks and `blocks` blocks of `block_size` bytes. A size
/// over `u64::MAX` (a network or FUSE mount can report one) is `u64::MAX`.
#[cfg(any(unix, test))]
fn space_of(available: u64, blocks: u64, block_size: u64) -> Space {
    Space {
        free: available.saturating_mul(block_size),
        total: blocks.saturating_mul(block_size),
    }
}

/// The mounts that the app is writing to, with the number of writes on each.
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

/// A write to a device. The device counts as written to until the guard drops, and the
/// UI shows it ([`is_writing`]). Every write of the process to a device holds one: the
/// guarded database write, a book file, the device ID file, a removal, and the write-back
/// of the changes of another server (`docs/engine/server.md`). Eject waits until no write
/// goes on, for a limited time ([`wait_until_idle`]).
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

/// Waits until the process no longer writes to the device at `mount`, at most
/// `timeout`. True if no write goes on.
pub fn wait_until_idle(mount: &Path, timeout: Duration) -> bool {
    let state = writes();
    let deadline = Instant::now() + timeout;
    let mut open = state.open.lock();
    while open.contains_key(mount) {
        let now = Instant::now();
        if now >= deadline {
            return false;
        }
        state.ended.wait_for(&mut open, deadline - now);
    }
    true
}

#[cfg(test)]
#[path = "facts_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "facts_space_panic_tests.rs"]
mod space_panic_tests;
