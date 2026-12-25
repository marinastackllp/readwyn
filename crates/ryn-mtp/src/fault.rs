use ryn_text::text;

use crate::responder::split;

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum MtpError {
    #[error("the device does not answer")]
    Busy,
    #[error("another program holds the device")]
    HeldByAnotherProgram,
    #[error("no permission to open the device")]
    NoPermission,
    #[error("the device shows no storage")]
    NoStorage,
    #[error("the device left")]
    Gone,
    #[error("no file at {0}")]
    NotFound(String),
    #[error("the device refused {0}")]
    Refused(String),
    #[error("the device refused the read of {0}")]
    ReadRefused(String),
    #[error("the storage of the device is full")]
    Full,
    #[error("{0}")]
    Local(String),
    #[error("{0}")]
    Other(String),
}

impl MtpError {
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

    /// For the storage, or an object that a listing just named: never [`MtpError::NotFound`]. The
    /// mirror would take a stale handle as an empty folder, and a sync would remove the highlights
    /// of its books from the library.
    pub(crate) fn unread(error: mtp_rs::Error, path: &str) -> MtpError {
        match MtpError::of(error, path) {
            MtpError::NotFound(_) => MtpError::Busy,
            fault => fault,
        }
    }

    /// The path is empty for the root folder and for the storage: a message cannot name them.
    pub(crate) fn of_read(self) -> MtpError {
        match self {
            MtpError::Refused(path) if path.is_empty() => {
                MtpError::Other(MtpError::ReadRefused(path).to_string())
            }
            MtpError::Refused(path) => MtpError::ReadRefused(path),
            fault => fault,
        }
    }

    pub fn ends_session(&self) -> bool {
        matches!(self, MtpError::Busy | MtpError::NoStorage | MtpError::Gone)
    }

    pub fn message(&self, device: &str) -> String {
        match self {
            MtpError::Busy => text!("mtp-busy", device = device),
            MtpError::HeldByAnotherProgram => held(device),
            MtpError::NoPermission => text!("mtp-no-permission", device = device),
            MtpError::NoStorage => text!("mtp-no-storage").to_owned(),
            MtpError::Gone => text!("fault-device-gone").to_owned(),
            MtpError::NotFound(file) => {
                text!("mtp-gone-file", device = device, file = file.as_str())
            }
            MtpError::Refused(file) => {
                text!("mtp-refused", device = device, file = file.as_str())
            }
            MtpError::ReadRefused(path) => text!("mtp-read-refused", file = split(path).1),
            MtpError::Full => text!("mtp-full", device = device),
            MtpError::Local(message) => message.clone(),
            MtpError::Other(detail) => {
                log::warn!("the {device}: {detail}");
                text!("mtp-other", device = device)
            }
        }
    }
}

fn held(device: &str) -> String {
    if cfg!(target_os = "macos") {
        text!("mtp-held-mac", device = device)
    } else if cfg!(target_os = "windows") {
        text!("mtp-held-windows", device = device)
    } else {
        text!("mtp-held-linux", device = device)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SkipReason {
    ChangedOnDevice,
    GoneFromDevice,
    Refused,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Skipped {
    pub path: String,
    pub reason: SkipReason,
}

impl Skipped {
    pub fn message(&self, device: &str) -> String {
        let file = self.path.as_str();
        match self.reason {
            SkipReason::ChangedOnDevice => text!("mtp-changed", device = device, file = file),
            SkipReason::GoneFromDevice => text!("mtp-gone-file", device = device, file = file),
            SkipReason::Refused => text!("mtp-refused", device = device, file = file),
        }
    }
}
