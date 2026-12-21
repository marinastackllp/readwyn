//! The mark of a journeys VM.
//!
//! The guest deletes the library of the app and its Keychain items (`clear`), and its
//! faults act as root: a mount over the app folder, a route, the packet filter, an alias
//! of `lo0`. On the computer of a user, each of them would destroy data or break the
//! network. So the guest runs only where the host put the marker [`MARKER`] when it
//! installed the guest in a VM of a lease.
//!
//! The marker is a fixed path in `/etc`, not a file in the home folder: only root writes
//! there, no program of Readwyn writes it, and a home folder that a user copies or
//! restores from a backup does not bring it along.

use std::path::Path;

use crate::journey::Result;

/// The marker of a journeys VM.
pub const MARKER: &str = "/etc/ryn-journeys-vm";

/// The text of the marker.
const TEXT: &str =
    "A VM of the Readwyn journeys (tools/journeys). The guest refuses to run without this file.";

/// The lines of a script of root that put the marker in place.
pub fn mark_script() -> String {
    format!("printf '%s\\n' '{TEXT}' > {MARKER}\n")
}

/// An error if this machine has no marker: it is no journeys VM.
pub fn guard() -> Result<()> {
    guard_at(Path::new(MARKER))
}

/// An error if the marker `marker` is not there.
pub fn guard_at(marker: &Path) -> Result<()> {
    if marker.is_file() {
        Ok(())
    } else {
        Err(format!(
            "this machine is no journeys VM: {} is not there. The guest deletes the library \
             of the app and acts as root, so it runs only in a VM that `ryn-journeys run` \
             installed",
            marker.display()
        ))
    }
}

#[cfg(test)]
#[path = "vm_tests.rs"]
mod tests;
