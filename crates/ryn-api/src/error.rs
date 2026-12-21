//! The error of every call of the API.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ErrorKind {
    NotFound,
    Invalid,
    Io,
    /// The connection between the app and its server failed. A web service that does not
    /// answer the server (a metadata source, a reading service) is [`ErrorKind::Other`] with
    /// the error of the service: the server answered the call, so the connection stays
    /// `Connected`, the call does not go again, and the message names the service, not the
    /// other Mac.
    Network,
    NotConnected,
    /// The level of this Mac does not allow the change.
    Forbidden,
    /// Any other error. A kind of a newer version that this version does not know reads
    /// as `Other`, so the reply still reads (`docs/engine/server.md`, "Versions").
    #[serde(other)]
    Other,
}

/// A mark of an error that a program reads: unlike the message, it does not depend on the
/// language of the process that made the error.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ErrorMark {
    /// The server refused the call before it ran: the call changed nothing
    /// (`docs/engine/server.md`, "The drain").
    NotRun,
    /// The call ran until the process gave up the libraries: it may have done a part of its
    /// work.
    LibrariesClosed,
    /// The server does not know the call: the app is newer than the server. The call did
    /// not run, and the connection goes on (`docs/engine/server.md`, "Versions").
    UnknownCall,
    /// A file of the app reads but does not parse: a newer version wrote it, or it is
    /// damaged (`ryn_core::config::unreadable_file_error`). The app keeps the file as it is,
    /// and Settings can offer to reset it (`docs/storage.md`, "A reset of a file that does
    /// not parse").
    FileDoesNotParse,
    /// A mark of a newer version that this version does not know.
    #[serde(other)]
    Unknown,
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error, Serialize, Deserialize)]
#[error("{message}")]
pub struct ApiError {
    pub kind: ErrorKind,
    pub message: String,
    /// The mark that a program reads, not the message: the process that gives up the
    /// libraries can answer in another language. The wire is JSON and the field is left
    /// out when it is empty, so a peer without the mark ignores it. A mark that this version
    /// does not know reads as [`ErrorMark::Unknown`].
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

    /// The error with `mark`.
    pub fn marked(mut self, mark: ErrorMark) -> Self {
        self.mark = Some(mark);
        self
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
