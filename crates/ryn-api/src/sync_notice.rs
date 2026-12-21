//! A notice of a device sync: what the user must do on the device for the changes to
//! show. A classic Kindle loads a written collections file only at its next restart
//! (`docs/devices/kindle.md`, "Collections").

use serde::{Deserialize, Serialize};

/// The notice at the top of the review of a sync (`SyncKindleCollections.dc.html`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SyncNotice {
    /// For example "Restart the Kindle to see the collections".
    pub title: String,
    /// What to do, step by step.
    pub text: String,
    /// The changes that the notice belongs to are experimental: the review shows the tag
    /// "Experimental".
    pub experimental: bool,
}
