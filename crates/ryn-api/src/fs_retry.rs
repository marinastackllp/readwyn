//! On Windows, Defender, the Search indexer, and Explorer can hold a file open for a short time,
//! and a rename or a delete then fails with a sharing violation.

use std::io;
use std::path::Path;
use std::time::{Duration, Instant};

const LIMIT: Duration = Duration::from_secs(1);
const PAUSE: Duration = Duration::from_millis(50);

/// An access denied also comes from a file that another program deletes.
#[cfg(windows)]
pub fn is_busy(error: &io::Error) -> bool {
    // ERROR_ACCESS_DENIED, ERROR_SHARING_VIOLATION, ERROR_LOCK_VIOLATION.
    matches!(error.raw_os_error(), Some(5 | 32 | 33))
}

#[cfg(not(windows))]
pub fn is_busy(error: &io::Error) -> bool {
    cfg!(any(test, feature = "test-support")) && error.kind() == io::ErrorKind::ResourceBusy
}

pub fn with_retries<T>(
    limit: Duration,
    pause: Duration,
    busy: impl Fn(&io::Error) -> bool,
    mut call: impl FnMut() -> io::Result<T>,
) -> io::Result<T> {
    let start = Instant::now();
    loop {
        match call() {
            Err(e) if busy(&e) && start.elapsed() < limit => std::thread::sleep(pause),
            other => return other,
        }
    }
}

#[cfg(not(any(test, feature = "test-support")))]
fn while_busy<T>(_paths: &[&Path], call: impl Fn() -> io::Result<T>) -> io::Result<T> {
    with_retries(LIMIT, PAUSE, is_busy, call)
}

#[cfg(any(test, feature = "test-support"))]
fn while_busy<T>(paths: &[&Path], call: impl Fn() -> io::Result<T>) -> io::Result<T> {
    test_holds::look();
    let (limit, pause) = test_holds::times(paths).unwrap_or((LIMIT, PAUSE));
    with_retries(limit, pause, is_busy, || {
        test_holds::refuse(paths)?;
        call()
    })
}

pub fn open(options: &std::fs::OpenOptions, path: &Path) -> io::Result<std::fs::File> {
    while_busy(&[path], || crate::fs_open::open(options, path))
}

pub fn rename(from: &Path, to: &Path) -> io::Result<()> {
    while_busy(&[from, to], || std::fs::rename(from, to))
}

/// The check and the rename are one call of the system. On Linux with musl, and on a file system
/// without that call, the rename comes after a check of `to`, and an entry that another process
/// makes between the two can be replaced.
pub fn rename_new(from: &Path, to: &Path) -> io::Result<()> {
    let taken = || std::fs::symlink_metadata(to).is_ok();
    if taken() {
        return Err(io::Error::from(io::ErrorKind::AlreadyExists));
    }
    with_retries(
        LIMIT,
        PAUSE,
        |e| is_busy(e) && !taken(),
        || rename_no_replace(from, to),
    )
    .map_err(|e| {
        // Another process can take the name during a try, and the error of that try can be another
        // one than "already exists".
        if taken() {
            io::Error::from(io::ErrorKind::AlreadyExists)
        } else {
            e
        }
    })
}

#[cfg(not(windows))]
fn rename_no_replace(from: &Path, to: &Path) -> io::Result<()> {
    #[cfg(any(all(target_os = "linux", target_env = "gnu"), target_os = "macos"))]
    {
        use std::os::unix::ffi::OsStrExt as _;
        let c = |path: &Path| {
            std::ffi::CString::new(path.as_os_str().as_bytes())
                .map_err(|_| io::Error::from(io::ErrorKind::InvalidInput))
        };
        let (from_c, to_c) = (c(from)?, c(to)?);
        #[cfg(target_os = "linux")]
        // SAFETY: both paths end with a zero byte, and `AT_FDCWD` names the current folder.
        let result = unsafe {
            libc::renameat2(
                libc::AT_FDCWD,
                from_c.as_ptr(),
                libc::AT_FDCWD,
                to_c.as_ptr(),
                libc::RENAME_NOREPLACE,
            )
        };
        #[cfg(target_os = "macos")]
        // SAFETY: both paths end with a zero byte.
        let result = unsafe { libc::renamex_np(from_c.as_ptr(), to_c.as_ptr(), libc::RENAME_EXCL) };
        if result == 0 {
            return Ok(());
        }
        let error = io::Error::last_os_error();
        // A file system without the call.
        if !matches!(
            error.raw_os_error(),
            Some(libc::EINVAL | libc::ENOSYS | libc::ENOTSUP)
        ) {
            return Err(error);
        }
    }
    if std::fs::symlink_metadata(to).is_ok() {
        return Err(io::Error::from(io::ErrorKind::AlreadyExists));
    }
    std::fs::rename(from, to)
}

#[cfg(windows)]
fn rename_no_replace(from: &Path, to: &Path) -> io::Result<()> {
    use windows::Win32::Storage::FileSystem::{MOVEFILE_WRITE_THROUGH, MoveFileExW};
    use windows::core::HSTRING;
    let (from, to) = (long_path(from)?, long_path(to)?);
    // SAFETY: both arguments are strings that end with a zero, and they live for the call.
    let moved = unsafe {
        MoveFileExW(
            &HSTRING::from(from.as_path()),
            &HSTRING::from(to.as_path()),
            MOVEFILE_WRITE_THROUGH,
        )
    };
    moved.map_err(|e| {
        // An error of Win32 comes as an HRESULT `0x8007xxxx`: its low word is the code that
        // `io::Error` knows.
        let code = e.code().0 as u32;
        let win32 = if code & 0xFFFF_0000 == 0x8007_0000 {
            code & 0xFFFF
        } else {
            code
        };
        io::Error::from_raw_os_error(win32 as i32)
    })
}

/// A call of Win32 fails on a long path without a prefix where long paths are off. The limit is the
/// one of a folder name of Win32: 248 characters with the closing zero.
#[cfg(windows)]
fn long_path(path: &Path) -> io::Result<std::path::PathBuf> {
    use std::os::windows::ffi::{OsStrExt as _, OsStringExt as _};
    let absolute = std::path::absolute(path)?;
    let wide: Vec<u16> = absolute.as_os_str().encode_wide().collect();
    let starts = |prefix: &str| {
        let prefix: Vec<u16> = prefix.encode_utf16().collect();
        wide.starts_with(&prefix)
    };
    if wide.len() + 1 < 248 || starts(r"\\?\") || starts(r"\??\") {
        return Ok(absolute);
    }
    let (prefix, rest) = if starts(r"\\.\") {
        (r"\\?\", &wide[4..])
    } else if starts(r"\\") {
        (r"\\?\UNC\", &wide[2..])
    } else {
        (r"\\?\", &wide[..])
    };
    let long: Vec<u16> = prefix.encode_utf16().chain(rest.iter().copied()).collect();
    Ok(std::ffi::OsString::from_wide(&long).into())
}

pub fn remove_file(path: &Path) -> io::Result<()> {
    while_busy(&[path], || std::fs::remove_file(path))
}

pub fn remove_dir(path: &Path) -> io::Result<()> {
    while_busy(&[path], || std::fs::remove_dir(path))
}

pub fn remove_dir_all(path: &Path) -> io::Result<()> {
    while_busy(&[path], || std::fs::remove_dir_all(path))
}

#[cfg(any(test, feature = "test-support"))]
pub mod test_holds {
    use std::io;
    use std::path::{Path, PathBuf};
    use std::time::Duration;

    const FOR_EVER: u32 = u32::MAX;

    static HELD: parking_lot::Mutex<Vec<(PathBuf, u32)>> = parking_lot::const_mutex(Vec::new());

    type Look = Box<dyn Fn()>;

    thread_local! {
        static LOOK: std::cell::RefCell<Option<Look>> = const { std::cell::RefCell::new(None) };
    }

    /// `look` sees the disk as an end of the process at each call of this module would leave it.
    pub fn before_each_call(look: impl Fn() + 'static, work: impl FnOnce()) {
        LOOK.set(Some(Box::new(look)));
        work();
        LOOK.set(None);
    }

    pub(super) fn look() {
        LOOK.with_borrow(|look| look.iter().for_each(|look| look()));
    }

    #[must_use]
    pub struct Hold(PathBuf);

    impl Hold {
        pub fn has_ended(&self) -> bool {
            HELD.lock().iter().all(|(path, _)| *path != self.0)
        }
    }

    impl Drop for Hold {
        fn drop(&mut self) {
            HELD.lock().retain(|(path, _)| *path != self.0);
        }
    }

    pub fn hold(path: &Path, tries: u32) -> Hold {
        HELD.lock().push((path.to_owned(), tries));
        Hold(path.to_owned())
    }

    /// The limit and the pause for a file that a test holds: a test does not wait for the clock.
    pub(super) fn times(paths: &[&Path]) -> Option<(Duration, Duration)> {
        let held = HELD.lock();
        let (_, tries) = held.iter().find(|(path, _)| paths.contains(&&**path))?;
        let limit = if *tries == FOR_EVER {
            Duration::ZERO
        } else {
            super::LIMIT
        };
        Some((limit, Duration::ZERO))
    }

    pub(super) fn refuse(paths: &[&Path]) -> io::Result<()> {
        let mut held = HELD.lock();
        let Some(at) = held.iter().position(|(path, _)| paths.contains(&&**path)) else {
            return Ok(());
        };
        if held[at].1 != FOR_EVER {
            held[at].1 -= 1;
        }
        if held[at].1 == 0 {
            held.remove(at);
        }
        // ERROR_SHARING_VIOLATION.
        #[cfg(windows)]
        return Err(io::Error::from_raw_os_error(32));
        #[cfg(not(windows))]
        return Err(io::ErrorKind::ResourceBusy.into());
    }
}

#[cfg(test)]
#[path = "fs_retry_tests.rs"]
mod tests;
