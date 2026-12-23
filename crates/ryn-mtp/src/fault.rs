//! The faults of an MTP device, and the files that a write-back left out with the reason.

use ryn_text::text;

/// A fault of a call to an MTP device.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum MtpError {
    /// The device did not answer within the time limit of the call ([`crate::Limits`]), it
    /// asked for a new session (`mtp_rs::Error::DeviceReset`), or it shows no storage or no
    /// longer knows an object that it listed ([`MtpError::unread`]). The user can try again.
    /// The call ends on the thread of the device when the device answers, and the device
    /// stays busy until then; the next call after a new session request opens a new
    /// session ([`MtpError::ends_session`]).
    #[error("the device does not answer")]
    Busy,
    /// Another program holds the device: on macOS `ptpcamerad` (the service of Image
    /// Capture and Photos) or Android File Transfer, on Linux the MTP backend of the
    /// desktop (`gvfs` of GNOME, which takes the device as soon as it connects, or KIO of
    /// KDE), on Windows another program that shows the device. Readwyn never stops it. The
    /// message names the program as the user knows it (`held`).
    #[error("another program holds the device")]
    HeldByAnotherProgram,
    /// The system does not let this user open the device: on Linux, no udev rule. The Linux
    /// packages install a rule that gives the user at the seat access to the two
    /// [`crate::IDENTITIES`] (`linux/app/60-readwyn-mtp.rules`, `docs/platforms/linux.md`).
    #[error("no permission to open the device")]
    NoPermission,
    /// The device left the bus (`fault-device-gone`). The files that went before the fault
    /// stay on the device.
    #[error("the device left")]
    Gone,
    /// The device has no object at the path. A list gives it only if the listing of the
    /// parent does not name the folder ([`MtpError::unread`]).
    #[error("no file at {0}")]
    NotFound(String),
    /// The device refused the change of the path: a hidden folder, a path outside the
    /// storage, or a blocked extension.
    #[error("the device refused {0}")]
    Refused(String),
    #[error("the storage of the device is full")]
    Full,
    /// A fault of the mirror on this computer: the message of the fault.
    #[error("{0}")]
    Local(String),
    #[error("{0}")]
    Other(String),
}

impl MtpError {
    /// The fault of an error of `mtp-rs` at the path `path` of the device.
    pub fn of(error: mtp_rs::Error, path: &str) -> MtpError {
        use mtp_rs::Error as E;
        match error {
            E::NotFound | E::StaleHandle => MtpError::NotFound(path.to_owned()),
            E::AccessDenied | E::Unsupported | E::NameTooLong { .. } => {
                MtpError::Refused(path.to_owned())
            }
            E::ExclusiveAccess => MtpError::HeldByAnotherProgram,
            E::PermissionDenied => MtpError::NoPermission,
            E::Busy | E::Timeout | E::DeviceReset | E::Cancelled => MtpError::Busy,
            E::StorageFull => MtpError::Full,
            E::Disconnected | E::NoDevice => MtpError::Gone,
            other => MtpError::Other(other.to_string()),
        }
    }

    /// The fault of an error of `mtp-rs` at the storage, or at an object that a listing just
    /// named: never [`MtpError::NotFound`]. A handle or a storage that the device no longer
    /// knows did not read, which is not an object that left: a mirror that takes it as an
    /// empty folder drops its files, and a sync removes their highlights from the library
    /// (`docs/process.md`, "The data of the user"). It is [`MtpError::Busy`]: the next call
    /// opens a new session.
    pub(crate) fn unread(error: mtp_rs::Error, path: &str) -> MtpError {
        match MtpError::of(error, path) {
            MtpError::NotFound(_) => MtpError::Busy,
            fault => fault,
        }
    }

    /// True if the session of the device is no longer usable after this fault: the next
    /// call opens a new session.
    pub fn ends_session(&self) -> bool {
        matches!(self, MtpError::Busy | MtpError::Gone)
    }

    /// The message that the user reads. `device` is the name of the device ("Kindle").
    pub fn message(&self, device: &str) -> String {
        match self {
            MtpError::Busy => text!("mtp-busy", device = device),
            MtpError::HeldByAnotherProgram => held(device),
            MtpError::NoPermission => text!("mtp-no-permission", device = device),
            MtpError::Gone => text!("fault-device-gone").to_owned(),
            MtpError::NotFound(file) | MtpError::Refused(file) => {
                text!("mtp-refused", device = device, file = file.as_str())
            }
            MtpError::Full => text!("mtp-full", device = device),
            MtpError::Local(message) => message.clone(),
            MtpError::Other(detail) => {
                log::warn!("the {device}: {detail}");
                text!("mtp-other", device = device)
            }
        }
    }
}

/// The steps that free a device that another program holds, for the system of this
/// computer. Readwyn never stops the other program.
fn held(device: &str) -> String {
    if cfg!(target_os = "macos") {
        text!("mtp-held-mac", device = device)
    } else if cfg!(target_os = "windows") {
        text!("mtp-held-windows", device = device)
    } else {
        text!("mtp-held-linux", device = device)
    }
}

/// Why a write-back left a file of the mirror out.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SkipReason {
    /// The file on the device is no longer as Readwyn copied it: its size or its
    /// modification time (or its bytes) changed, or a file came at the path of a new file.
    ChangedOnDevice,
    /// The file that Readwyn copied is no longer on the device.
    GoneFromDevice,
    /// The device refused the write or the delete.
    Refused,
}

/// A file of the mirror that a write-back did not write to the device.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Skipped {
    /// The path relative to the storage root: `documents/Dune.mobi`.
    pub path: String,
    pub reason: SkipReason,
}

impl Skipped {
    /// The message that the user reads. `device` is the name of the device ("Kindle").
    pub fn message(&self, device: &str) -> String {
        let file = self.path.as_str();
        match self.reason {
            SkipReason::ChangedOnDevice => text!("mtp-changed", device = device, file = file),
            SkipReason::GoneFromDevice => text!("mtp-gone-file", device = device, file = file),
            SkipReason::Refused => text!("mtp-refused", device = device, file = file),
        }
    }
}
