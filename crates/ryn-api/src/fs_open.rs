//! The opens of a file from outside: a book file that the user chose, or a file of a
//! device (`docs/security.md`, "Files from outside"). The caller checks the type of the
//! file on the open handle.
//!
//! - On Unix, `O_NONBLOCK` keeps the open of a pipe from waiting for a writer, and
//!   `O_NOFOLLOW` refuses a symbolic link at the end of the path.
//! - On Windows, an open never waits for a writer. `FILE_FLAG_OPEN_REPARSE_POINT` opens a
//!   symbolic link (a reparse point) itself, so its type on the handle is not a regular
//!   file. A path of the device namespace (`\\.\`, `\\?\GLOBALROOT`) names no file: the
//!   open refuses it.

use std::fs::{File, OpenOptions};
use std::io;
use std::path::Path;

use serde::{Deserialize, Serialize};

/// What the app does in a folder or a file that the user selected, in the App Sandbox: the
/// access of its security-scoped bookmark (`Backend::remember_folder`). The app asks for the
/// least access that a feature needs (`docs/security.md`, "Secrets and the sandbox").
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum FolderUse {
    /// The app only reads: a calibre library of the import, a book file that the system
    /// gave.
    #[default]
    Read,
    /// The app also writes: an e-reader volume, a folder of the command-line program.
    ReadWrite,
}

/// `FILE_FLAG_OPEN_REPARSE_POINT` of the Windows SDK.
#[cfg(windows)]
const FILE_FLAG_OPEN_REPARSE_POINT: u32 = 0x0020_0000;

/// Options that do not wait for the writer of a pipe.
pub fn no_wait() -> OpenOptions {
    #[allow(unused_mut)]
    let mut options = OpenOptions::new();
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::custom_flags(&mut options, libc::O_NONBLOCK);
    options
}

/// Options that do not wait for the writer of a pipe and do not follow a symbolic link
/// at the end of the path.
pub fn no_follow() -> OpenOptions {
    let mut options = OpenOptions::new();
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::custom_flags(
        &mut options,
        libc::O_NOFOLLOW | libc::O_NONBLOCK,
    );
    #[cfg(windows)]
    std::os::windows::fs::OpenOptionsExt::custom_flags(&mut options, FILE_FLAG_OPEN_REPARSE_POINT);
    options
}

/// Opens `path` with `options`. A path of the device namespace of Windows gives
/// `PermissionDenied`.
pub fn open(options: &OpenOptions, path: &Path) -> io::Result<File> {
    if is_device_namespace(&path.to_string_lossy()) {
        return Err(io::Error::from(io::ErrorKind::PermissionDenied));
    }
    options.open(path)
}

/// `open` with `no_wait` for a read.
pub fn read_no_wait(path: &Path) -> io::Result<File> {
    let mut options = no_wait();
    options.read(true);
    open(&options, path)
}

/// True if `path` is a path of the device namespace of Windows: `\\.\` or `\\?\GLOBALROOT`
/// (either slash). Such a path names a device or a pipe, not a file. Always false on the
/// other systems.
pub fn is_device_namespace(path: &str) -> bool {
    cfg!(windows) && windows_device_namespace(path)
}

fn windows_device_namespace(path: &str) -> bool {
    let p: String = path
        .chars()
        .take(16)
        .map(|c| if c == '/' { '\\' } else { c })
        .collect();
    let p = p.to_ascii_uppercase();
    p.starts_with(r"\\.\") || p.starts_with(r"\??\") || p.starts_with(r"\\?\GLOBALROOT")
}

#[cfg(test)]
#[path = "fs_open_tests.rs"]
mod tests;
