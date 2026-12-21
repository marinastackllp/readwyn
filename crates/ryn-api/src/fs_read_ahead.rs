//! A request to the system to read a file ahead, in large reads, before a program reads it
//! a page at a time.
//!
//! SQLite reads the cache of a library through a memory map (`docs/storage.md`, "The first
//! read of a library"). If the file is not in the memory of the system (after a start of
//! the computer, or after a large build), each page that a statement reads waits for its own
//! read of the disk. The first list of a library of 10,000 books then took 100 ms in the
//! macOS VM, against 21 ms from the memory of the system.
//!
//! The request does not wait for the reads. A failure changes nothing: the program reads
//! the file as before.
//!
//! The request runs on a thread of its own. Reason: on macOS, the request itself
//! (`F_RDADVISE`) does not return at once. On 2026-12-15 in the macOS VM, it took 12.8 ms
//! for the cache of 10,000 books (47 MB), also with the file in memory, and the first
//! switch to the library waited for it.

use std::fs::File;
use std::path::Path;
use std::thread::JoinHandle;

/// Asks the system to read the first `max` bytes of the file at `path` ahead, on a thread
/// of its own. The caller can drop the handle: the thread ends by itself. On a system
/// without such a request, or if the file does not open, nothing happens and there is no
/// handle.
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

/// True on a system with a request to read ahead.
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
