//! The faults of the computer and their messages (`docs/storage.md`, "Faults of the
//! computer"): a full disk, a disk error, a missing permission, a folder that is gone, low
//! memory, a network that drops, and an e-reader that is unplugged. Each crate of the
//! backend gives the user the message of the fault, from `locales/en/fault.ftl`, instead
//! of the words of the system ("No space left on device (os error 28)"). A toast, a sheet,
//! a report, or the state of a sync or a download shows the message ([`Fault::message`]).

use std::io;
use std::path::Path;

use ryn_text::text;

use crate::{ApiError, ErrorKind};

/// A fault of the computer that the user can act on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Fault {
    DiskFull,
    DiskError,
    NoAccess,
    ReadOnly,
    FolderGone,
    FileGone,
    /// Another program holds a file open without sharing (Windows): a backup, an antivirus.
    /// `ERROR_SHARING_VIOLATION` and `ERROR_LOCK_VIOLATION` give it. A rename and a removal
    /// try again first (`docs/platforms/windows.md`, "The platform services").
    FileInUse,
    LowMemory,
    NetworkLost,
    NetworkSlow,
    NetworkOffline,
    NetworkPortal,
    DeviceGone,
    DeviceReadOnly,
}

impl Fault {
    /// Every fault.
    pub const ALL: [Fault; 14] = [
        Fault::DiskFull,
        Fault::DiskError,
        Fault::NoAccess,
        Fault::ReadOnly,
        Fault::FolderGone,
        Fault::FileGone,
        Fault::FileInUse,
        Fault::LowMemory,
        Fault::NetworkLost,
        Fault::NetworkSlow,
        Fault::NetworkOffline,
        Fault::NetworkPortal,
        Fault::DeviceGone,
        Fault::DeviceReadOnly,
    ];

    /// The message that the user reads.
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
            Fault::NetworkLost => text!("fault-network-lost").to_owned(),
            Fault::NetworkSlow => text!("fault-network-slow").to_owned(),
            Fault::NetworkOffline => text!("fault-network-offline").to_owned(),
            Fault::NetworkPortal => text!("fault-network-portal").to_owned(),
            Fault::DeviceGone => text!("fault-device-gone").to_owned(),
            Fault::DeviceReadOnly => text!("fault-device-read-only").to_owned(),
        }
    }

    /// The kind of the error of a call that the fault stops.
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

    /// The error of a call that the fault stops.
    pub fn error(self) -> ApiError {
        ApiError::new(self.kind(), self.message())
    }

    /// The fault of an error of a file or a folder of this computer at `path`, if the
    /// error is a fault of the computer. A missing file is the fault [`Fault::FolderGone`]
    /// if its folder is gone too, else [`Fault::FileGone`].
    pub fn of_io(path: &Path, error: &io::Error) -> Option<Fault> {
        if let Some(fault) = Fault::of_errno(error) {
            return Some(fault);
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

    /// The fault of an error of a file of an e-reader. A missing file or folder and a
    /// disk error mean that the e-reader is gone: its volume left while the app wrote. A
    /// read-only disk and a missing permission give [`Fault::DeviceReadOnly`].
    pub fn of_device_io(error: &io::Error) -> Option<Fault> {
        match Fault::of_errno(error) {
            Some(Fault::DiskError) => return Some(Fault::DeviceGone),
            Some(Fault::ReadOnly | Fault::NoAccess) => return Some(Fault::DeviceReadOnly),
            Some(fault) => return Some(fault),
            None => {}
        }
        match error.kind() {
            io::ErrorKind::StorageFull | io::ErrorKind::QuotaExceeded => Some(Fault::DiskFull),
            io::ErrorKind::ReadOnlyFilesystem | io::ErrorKind::PermissionDenied => {
                Some(Fault::DeviceReadOnly)
            }
            io::ErrorKind::NotFound => Some(Fault::DeviceGone),
            io::ErrorKind::OutOfMemory => Some(Fault::LowMemory),
            _ => None,
        }
    }

    /// The fault of an error of SQLite with the result code `code` (primary or extended).
    /// SQLite names no cause for a file that it cannot open, and it says "read-only" also
    /// after one failed write of its journal: these give [`Fault::DiskError`], whose cause a
    /// probe of the folder can find (`ryn_host::fault_probe`).
    pub fn of_sqlite(code: i32) -> Option<Fault> {
        // The primary result codes of SQLite: the low byte of an extended code.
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
            // Another connection, of another program or process, holds the lock of the
            // database: "database is locked".
            SQLITE_BUSY | SQLITE_LOCKED => Some(Fault::FileInUse),
            SQLITE_NOMEM => Some(Fault::LowMemory),
            _ => None,
        }
    }

    /// The faults that only the code of the system tells.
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
            // ERROR_SHARING_VIOLATION, ERROR_LOCK_VIOLATION: another program holds the file.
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

/// The faults of a file of this computer: a file that does not read or change. Such a fault
/// says nothing of the bytes of the file.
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

/// True if `message` is the message of a fault of [`FILE_FAULTS`].
pub fn is_file_fault(message: &str) -> bool {
    FILE_FAULTS.iter().any(|fault| fault.message() == message)
}

/// The error of a call that a file or a folder at `path` stopped: the message of its fault
/// if the error is a fault of the computer, else the path and the error.
pub fn io_error(path: &Path, error: &io::Error) -> ApiError {
    match Fault::of_io(path, error) {
        Some(fault) => ApiError::new(ErrorKind::Io, fault.message()),
        // Not UI text: an error for developers: a fault that is not of the computer.
        None => ApiError::new(ErrorKind::Io, format!("{}: {error}", path.display())),
    }
}

/// The error of a call that a file of an e-reader stopped, as [`io_error`] gives it.
pub fn device_io_error(path: &Path, error: &io::Error) -> ApiError {
    match Fault::of_device_io(error) {
        Some(fault) => fault.error(),
        // Not UI text: an error for developers: a fault that is not of the computer.
        None => ApiError::new(ErrorKind::Io, format!("{}: {error}", path.display())),
    }
}

#[cfg(test)]
#[path = "fault_tests.rs"]
mod tests;

/// The lock of an SQLite database that another connection holds (`Fault::of_sqlite`).
#[cfg(test)]
#[path = "fault_sqlite_lock_tests.rs"]
mod sqlite_lock_tests;
