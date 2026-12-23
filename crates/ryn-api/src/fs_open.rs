//! On Unix, the open of a pipe waits for a writer without `O_NONBLOCK`. On Windows,
//! `FILE_FLAG_OPEN_REPARSE_POINT` opens a symbolic link itself. The caller checks the type of the
//! file on the open handle.

use std::fs::{File, OpenOptions};
use std::io;
use std::path::Path;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum FolderUse {
    Read,
    ReadWrite,
}

#[cfg(windows)]
const FILE_FLAG_OPEN_REPARSE_POINT: u32 = 0x0020_0000;

pub fn no_wait() -> OpenOptions {
    #[allow(unused_mut)]
    let mut options = OpenOptions::new();
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::custom_flags(&mut options, libc::O_NONBLOCK);
    options
}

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

pub fn open(options: &OpenOptions, path: &Path) -> io::Result<File> {
    if is_device_namespace(&path.to_string_lossy()) {
        return Err(io::Error::from(io::ErrorKind::PermissionDenied));
    }
    options.open(path)
}

pub fn read_no_wait(path: &Path) -> io::Result<File> {
    let mut options = no_wait();
    options.read(true);
    open(&options, path)
}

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
