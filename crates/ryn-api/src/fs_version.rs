//! Tells without a read of the content if a file is still the one that a caller read.

use std::io;
use std::path::Path;

/// Two equal versions are of one file that nobody wrote in between.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileVersion {
    disk: u64,
    file: u64,
    length: u64,
    written: (i64, i64),
    changed: (i64, i64),
}

/// The version of a link, not of its target.
#[cfg(unix)]
pub fn version(path: &Path) -> io::Result<FileVersion> {
    use std::os::unix::fs::MetadataExt;
    let metadata = std::fs::symlink_metadata(path)?;
    Ok(FileVersion {
        disk: metadata.dev(),
        file: metadata.ino(),
        length: metadata.len(),
        written: (metadata.mtime(), metadata.mtime_nsec()),
        changed: (metadata.ctime(), metadata.ctime_nsec()),
    })
}

/// The version of a link, not of its target.
#[cfg(windows)]
pub fn version(path: &Path) -> io::Result<FileVersion> {
    use std::os::windows::fs::OpenOptionsExt;
    use std::os::windows::io::AsRawHandle;
    use windows::Win32::Foundation::{FILETIME, HANDLE};
    use windows::Win32::Storage::FileSystem::{
        BY_HANDLE_FILE_INFORMATION, FILE_FLAG_BACKUP_SEMANTICS, FILE_FLAG_OPEN_REPARSE_POINT,
        GetFileInformationByHandle,
    };
    let mut options = std::fs::OpenOptions::new();
    // Without an access right, the open works also if another program holds the file.
    options
        .access_mode(0)
        .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT.0 | FILE_FLAG_BACKUP_SEMANTICS.0);
    let file = crate::fs_open::open(&options, path)?;
    let mut info = BY_HANDLE_FILE_INFORMATION::default();
    unsafe { GetFileInformationByHandle(HANDLE(file.as_raw_handle()), &mut info) }?;
    let pair = |high: u32, low: u32| (u64::from(high) << 32) | u64::from(low);
    let time = |time: FILETIME| (time.dwHighDateTime.into(), time.dwLowDateTime.into());
    Ok(FileVersion {
        disk: info.dwVolumeSerialNumber.into(),
        file: pair(info.nFileIndexHigh, info.nFileIndexLow),
        length: pair(info.nFileSizeHigh, info.nFileSizeLow),
        written: time(info.ftLastWriteTime),
        changed: time(info.ftCreationTime),
    })
}

#[cfg(test)]
#[path = "fs_version_tests.rs"]
mod tests;
