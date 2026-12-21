//! The report of the last time that Readwyn closed unexpectedly
//! (`ryn_platform::crash::pending`): the card in the sidebar of the next start
//! (`LibraryClosedUnexpectedly.dc.html`).

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

/// A report file that the panic hook of the app or of the background server wrote, and that
/// the user did not dismiss yet.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CrashReport {
    /// The report file on this computer.
    pub path: PathBuf,
}
