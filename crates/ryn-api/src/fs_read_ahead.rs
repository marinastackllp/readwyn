//! SQLite reads the cache of a library through a memory map: each page that is not in memory waits
//! for its own read of the disk. The request has its own thread because `F_RDADVISE` of macOS does
//! not return at once (12.8 ms for 47 MB).

use std::fs::File;
use std::path::Path;
use std::thread::JoinHandle;

pub fn read_ahead(path: &Path, max: u64) -> Option<JoinHandle<()>> {
    if !ADVISES {
        return None;
    }
    let file = File::open(path).ok()?;
    std::thread::Builder::new()
        .name("readwyn-read-ahead".to_owned())
        .spawn(move || {
            if let Ok(len) = file.metadata().map(|m| m.len()) {
                advise(&file, len.min(max));
            }
        })
        .ok()
}

const ADVISES: bool = cfg!(any(
    target_os = "macos",
    target_os = "linux",
    target_os = "android"
));

#[cfg(target_os = "macos")]
fn advise(file: &File, len: u64) {
    use std::os::fd::AsRawFd;
    let advice = libc::radvisory {
        ra_offset: 0,
        ra_count: i32::try_from(len).unwrap_or(i32::MAX),
    };
    // SAFETY: the descriptor is open for the call, and `advice` lives through it.
    unsafe {
        libc::fcntl(file.as_raw_fd(), libc::F_RDADVISE, &advice);
    }
}

#[cfg(any(target_os = "linux", target_os = "android"))]
fn advise(file: &File, len: u64) {
    use std::os::fd::AsRawFd;
    let len = libc::off_t::try_from(len).unwrap_or(libc::off_t::MAX);
    // SAFETY: the descriptor is open for the call.
    unsafe {
        libc::posix_fadvise(file.as_raw_fd(), 0, len, libc::POSIX_FADV_WILLNEED);
    }
}

#[cfg(not(any(target_os = "macos", target_os = "linux", target_os = "android")))]
fn advise(_file: &File, _len: u64) {}

#[cfg(test)]
#[path = "fs_read_ahead_tests.rs"]
mod tests;
