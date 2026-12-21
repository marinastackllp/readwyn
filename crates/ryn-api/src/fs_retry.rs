//! Renames and deletes that wait out a short lock. On Windows, Defender, the Search
//! indexer, and Explorer can hold a file open for a short time, and a rename or a delete
//! of the file then fails with a sharing violation. These functions try again for up to
//! 1 s (`docs/platforms/windows.md`, "Files"). On the other systems they make no second try:
//! [`rename_new`] uses its own call of the system (below), and the other functions are the
//! calls of `std::fs`.
//! On Windows, and on Linux with glibc and on macOS on a file system that has that call,
//! [`rename_new`] also never replaces an entry: the check and the rename are one call of
//! the system.

use std::io;
use std::path::Path;
use std::time::{Duration, Instant};

/// How long a call tries again.
const LIMIT: Duration = Duration::from_secs(1);
/// The pause between two tries.
const PAUSE: Duration = Duration::from_millis(50);

/// Whether an error is a short lock of another program: a sharing or lock violation, or
/// an access denied of a file that another program deletes.
#[cfg(windows)]
fn is_busy(error: &io::Error) -> bool {
    // ERROR_ACCESS_DENIED, ERROR_SHARING_VIOLATION, ERROR_LOCK_VIOLATION.
    matches!(error.raw_os_error(), Some(5 | 32 | 33))
}

#[cfg(not(windows))]
fn is_busy(_: &io::Error) -> bool {
    false
}

/// Runs `call` until it works, fails with an error that is not `busy`, or `limit` has
/// passed. The last error is the result.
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

/// `std::fs::rename`, with the tries of a busy file.
pub fn rename(from: &Path, to: &Path) -> io::Result<()> {
    with_retries(LIMIT, PAUSE, is_busy, || std::fs::rename(from, to))
}

/// Renames `from` to `to` only if nothing is at `to`, with the tries of a busy file. A name
/// that is taken at the time of the check gives `AlreadyExists` on each system.
/// Windows uses `MoveFileExW` without `MOVEFILE_REPLACE_EXISTING`, Linux (glibc) uses
/// `renameat2` with `RENAME_NOREPLACE`, and macOS uses `renamex_np` with `RENAME_EXCL`, so
/// the check and the rename are one step. On another system (Linux with musl), or on a
/// file system without that call, the rename comes after a check of `to`, and an entry
/// that another process makes between the two can be replaced.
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
        // A name that another process took during a try: the error of that try can be
        // another error than "already exists" (a busy file, after its last try).
        if taken() {
            io::Error::from(io::ErrorKind::AlreadyExists)
        } else {
            e
        }
    })
}

/// One rename that never replaces `to` ([`rename_new`]), on Unix.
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
        // A file system without the call: the rename after the check of `to`.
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

/// One rename that never replaces `to` ([`rename_new`]), on Windows. Without
/// `MOVEFILE_REPLACE_EXISTING`, the move fails if `to` exists, also for a folder
/// (`ERROR_ALREADY_EXISTS`, `ERROR_FILE_EXISTS`).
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
        // An error of Win32 comes as an HRESULT `0x8007xxxx`: its low word is the code of
        // the error, which `io::Error` maps to its kind.
        let code = e.code().0 as u32;
        let win32 = if code & 0xFFFF_0000 == 0x8007_0000 {
            code & 0xFFFF
        } else {
            code
        };
        io::Error::from_raw_os_error(win32 as i32)
    })
}

/// The absolute form of `path` for a call of Win32, with a prefix of a long path if it
/// does not fit in a folder name of Win32 (248 characters with the closing zero), as
/// `std::fs` does: a call without the prefix fails on a long path where long paths are
/// off. A path with a prefix (`\\?\`, `\??\`) stays as it is, a device path (`\\.\`) gets
/// `\\?\` in place of `\\.\`, a UNC path (`\\server\share`) gets `\\?\UNC\`, and another
/// path gets `\\?\`.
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

/// `std::fs::remove_file`, with the tries of a busy file.
pub fn remove_file(path: &Path) -> io::Result<()> {
    with_retries(LIMIT, PAUSE, is_busy, || std::fs::remove_file(path))
}

/// `std::fs::remove_dir_all`, with the tries of a busy file.
pub fn remove_dir_all(path: &Path) -> io::Result<()> {
    with_retries(LIMIT, PAUSE, is_busy, || std::fs::remove_dir_all(path))
}

#[cfg(test)]
#[path = "fs_retry_tests.rs"]
mod tests;
