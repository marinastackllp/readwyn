use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ErrorKind {
    NotFound,
    Invalid,
    Io,
    /// Only the connection between the app and its server. A web service that does not answer the
    /// server is [`ErrorKind::Other`].
    Network,
    NotConnected,
    Forbidden,
    #[serde(other)]
    Other,
}

/// A program reads the mark: the message is in the language of the process that made the error.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ErrorMark {
    NotRun,
    /// The call may have done a part of its work.
    LibrariesClosed,
    DeviceGone,
    DiskFull,
    /// Another [`crate::fault::Fault`] whose cause is known.
    KnownFault,
    SyncNotPreviewed,
    UnknownCall,
    FileDoesNotParse,
    AlmostOutOfSpace,
    /// The message says what was not done, so no such sentence goes before it.
    SaysWhatFailed,
    #[serde(other)]
    Unknown,
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error, Serialize, Deserialize)]
#[error("{message}")]
pub struct ApiError {
    pub kind: ErrorKind,
    pub message: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mark: Option<ErrorMark>,
}

impl ApiError {
    pub fn new(kind: ErrorKind, message: impl Into<String>) -> Self {
        ApiError {
            kind,
            message: message.into(),
            mark: None,
        }
    }

    pub fn marked(mut self, mark: ErrorMark) -> Self {
        self.mark = Some(mark);
        self
    }

    pub fn is_known_fault(&self) -> bool {
        use ErrorMark::{DeviceGone, DiskFull, KnownFault};
        matches!(self.mark, Some(DeviceGone | DiskFull | KnownFault))
    }

    pub fn not_found(message: impl Into<String>) -> Self {
        ApiError::new(ErrorKind::NotFound, message)
    }

    pub fn invalid(message: impl Into<String>) -> Self {
        ApiError::new(ErrorKind::Invalid, message)
    }

    pub fn other(message: impl Into<String>) -> Self {
        ApiError::new(ErrorKind::Other, message)
    }
}

pub type ApiResult<T> = Result<T, ApiError>;

#[cfg(test)]
#[path = "error_tests.rs"]
mod tests;
