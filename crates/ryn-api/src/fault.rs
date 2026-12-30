use std::io;
use std::path::Path;

use ryn_text::text;

use crate::{ApiError, ErrorKind, ErrorMark};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Fault {
    DiskFull,
    DiskError,
    NoAccess,
    ReadOnly,
    FolderGone,
    FileGone,
    FileInUse,
    LowMemory,
    /// The cause is not known, so the message names no step but a new try.
    FileFailed,
    NetworkLost,
    NetworkSlow,
    NetworkOffline,
    NetworkPortal,
    DeviceGone,
    DeviceReadOnly,
    DeviceUnreadable,
}

/// The system gives the same error for a read and for a write that it refuses.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Access {
    Read,
    Write,
}

impl Fault {
    pub const ALL: [Fault; 16] = [
        Fault::DiskFull,
        Fault::DiskError,
        Fault::NoAccess,
        Fault::ReadOnly,
        Fault::FolderGone,
        Fault::FileGone,
        Fault::FileInUse,
        Fault::LowMemory,
        Fault::FileFailed,
        Fault::NetworkLost,
        Fault::NetworkSlow,
        Fault::NetworkOffline,
        Fault::NetworkPortal,
        Fault::DeviceGone,
        Fault::DeviceReadOnly,
        Fault::DeviceUnreadable,
    ];

    pub fn message(self) -> String {
        match self {
            Fault::DiskFull => text!("fault-disk-full").to_owned(),
            Fault::DiskError => text!("fault-disk-error").to_owned(),
            Fault::NoAccess => text!("fault-no-access").to_owned(),
            Fault::ReadOnly => text!("fault-read-only").to_owned(),
            Fault::FolderGone => text!("fault-folder-gone").to_owned(),
            Fault::FileGone => text!("fault-file-gone").to_owned(),
            Fault::FileInUse => text!("fault-file-in-use").to_owned(),
            Fault::LowMemory => text!("fault-low-memory").to_owned(),
            Fault::FileFailed => text!("fault-file-failed").to_owned(),
            Fault::NetworkLost => text!("fault-network-lost").to_owned(),
            Fault::NetworkSlow => text!("fault-network-slow").to_owned(),
            Fault::NetworkOffline => text!("fault-network-offline").to_owned(),
            Fault::NetworkPortal => text!("fault-network-portal").to_owned(),
            Fault::DeviceGone => text!("fault-device-gone").to_owned(),
            Fault::DeviceReadOnly => text!("fault-device-read-only").to_owned(),
            Fault::DeviceUnreadable => text!("fault-device-unreadable").to_owned(),
        }
    }

    pub fn kind(self) -> ErrorKind {
        match self {
            Fault::NetworkLost
            | Fault::NetworkSlow
            | Fault::NetworkOffline
            | Fault::NetworkPortal => ErrorKind::Network,
            Fault::DeviceGone => ErrorKind::NotConnected,
            _ => ErrorKind::Io,
        }
    }

    pub fn error(self) -> ApiError {
        let error = ApiError::new(self.kind(), self.message());
        match self {
            Fault::FileFailed => error,
            Fault::DiskFull => error.marked(ErrorMark::DiskFull),
            Fault::DeviceGone => error.marked(ErrorMark::DeviceGone),
            _ => error.marked(ErrorMark::KnownFault),
        }
    }

    pub fn of_io(path: &Path, error: &io::Error) -> Option<Fault> {
        match Fault::of_errno(error) {
            Some(Fault::DeviceGone) => return Some(Fault::FolderGone),
            Some(fault) => return Some(fault),
            None => {}
        }
        match error.kind() {
            io::ErrorKind::StorageFull | io::ErrorKind::QuotaExceeded => Some(Fault::DiskFull),
            io::ErrorKind::ReadOnlyFilesystem => Some(Fault::ReadOnly),
            io::ErrorKind::PermissionDenied => Some(Fault::NoAccess),
            io::ErrorKind::OutOfMemory => Some(Fault::LowMemory),
            io::ErrorKind::NotFound => Some(match path.parent() {
                Some(parent) if !parent.as_os_str().is_empty() && !parent.exists() => {
                    Fault::FolderGone
                }
                _ => Fault::FileGone,
            }),
            _ => None,
        }
    }

    pub fn of_device_io(error: &io::Error, access: Access) -> Option<Fault> {
        let refused = match access {
            Access::Read => Fault::DeviceUnreadable,
            Access::Write => Fault::DeviceReadOnly,
        };
        match Fault::of_errno(error) {
            Some(Fault::DiskError) => return Some(Fault::DeviceGone),
            Some(Fault::ReadOnly) => return Some(Fault::DeviceReadOnly),
            Some(Fault::NoAccess) => return Some(refused),
            Some(fault) => return Some(fault),
            None => {}
        }
        match error.kind() {
            io::ErrorKind::StorageFull | io::ErrorKind::QuotaExceeded => Some(Fault::DiskFull),
            io::ErrorKind::ReadOnlyFilesystem => Some(Fault::DeviceReadOnly),
            io::ErrorKind::PermissionDenied => Some(refused),
            io::ErrorKind::NotFound => Some(Fault::DeviceGone),
            io::ErrorKind::OutOfMemory => Some(Fault::LowMemory),
            _ => None,
        }
    }

    /// SQLite names no cause for a file that it cannot open, and it says "read-only" also after one
    /// failed write of its journal: a probe of the folder can find the cause
    /// (`ryn_host::fault_probe`).
    pub fn of_sqlite(code: i32) -> Option<Fault> {
        const SQLITE_PERM: i32 = 3;
        const SQLITE_BUSY: i32 = 5;
        const SQLITE_LOCKED: i32 = 6;
        const SQLITE_NOMEM: i32 = 7;
        const SQLITE_READONLY: i32 = 8;
        const SQLITE_IOERR: i32 = 10;
        const SQLITE_FULL: i32 = 13;
        const SQLITE_CANTOPEN: i32 = 14;
        match code & 0xff {
            SQLITE_FULL => Some(Fault::DiskFull),
            SQLITE_IOERR | SQLITE_CANTOPEN | SQLITE_READONLY => Some(Fault::DiskError),
            SQLITE_PERM => Some(Fault::NoAccess),
            SQLITE_BUSY | SQLITE_LOCKED => Some(Fault::FileInUse),
            SQLITE_NOMEM => Some(Fault::LowMemory),
            _ => None,
        }
    }

    #[cfg(unix)]
    fn of_errno(error: &io::Error) -> Option<Fault> {
        match error.raw_os_error()? {
            libc::EIO => Some(Fault::DiskError),
            libc::ENXIO | libc::ENODEV => Some(Fault::DeviceGone),
            libc::ENOSPC | libc::EDQUOT => Some(Fault::DiskFull),
            libc::EROFS => Some(Fault::ReadOnly),
            libc::EACCES | libc::EPERM => Some(Fault::NoAccess),
            libc::ENOMEM => Some(Fault::LowMemory),
            _ => None,
        }
    }

    #[cfg(windows)]
    fn of_errno(error: &io::Error) -> Option<Fault> {
        match error.raw_os_error()? {
            // ERROR_HANDLE_DISK_FULL, ERROR_DISK_FULL.
            39 | 112 => Some(Fault::DiskFull),
            // ERROR_CRC, ERROR_IO_DEVICE.
            23 | 1117 => Some(Fault::DiskError),
            // ERROR_NOT_READY, ERROR_DEVICE_NOT_CONNECTED.
            21 | 1167 => Some(Fault::DeviceGone),
            // ERROR_WRITE_PROTECT.
            19 => Some(Fault::ReadOnly),
            // ERROR_SHARING_VIOLATION, ERROR_LOCK_VIOLATION.
            32 | 33 => Some(Fault::FileInUse),
            // ERROR_NOT_ENOUGH_MEMORY, ERROR_OUTOFMEMORY.
            8 | 14 => Some(Fault::LowMemory),
            _ => None,
        }
    }

    #[cfg(not(any(unix, windows)))]
    fn of_errno(_: &io::Error) -> Option<Fault> {
        None
    }
}

pub const FILE_FAULTS: [Fault; 8] = [
    Fault::DiskFull,
    Fault::DiskError,
    Fault::NoAccess,
    Fault::ReadOnly,
    Fault::FolderGone,
    Fault::FileGone,
    Fault::FileInUse,
    Fault::LowMemory,
];

pub fn is_file_fault(message: &str) -> bool {
    FILE_FAULTS.iter().any(|fault| fault.message() == message)
}

pub fn io_error(path: &Path, error: &io::Error) -> ApiError {
    match Fault::of_io(path, error) {
        Some(fault) => fault.error(),
        None => unknown_io(path, error),
    }
}

pub fn device_io_error(path: &Path, error: &io::Error, access: Access) -> ApiError {
    match Fault::of_device_io(error, access) {
        Some(fault) => fault.error(),
        None => unknown_io(path, error),
    }
}

fn unknown_io(path: &Path, error: &io::Error) -> ApiError {
    log::warn!("a file does not read or write: {}: {error}", path.display());
    Fault::FileFailed.error()
}

#[cfg(test)]
#[path = "fault_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "fault_sqlite_lock_tests.rs"]
mod sqlite_lock_tests;
