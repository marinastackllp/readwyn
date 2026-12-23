//! The marker is in `/etc`, not in the home folder: only root writes there, and a home folder that
//! a user copies or restores does not bring it along.

use std::path::Path;

use crate::journey::Result;

pub const MARKER: &str = "/etc/ryn-journeys-vm";

const TEXT: &str =
    "A VM of the Readwyn journeys (tools/journeys). The guest refuses to run without this file.";

pub fn mark_script() -> String {
    format!("printf '%s\\n' '{TEXT}' > {MARKER}\n")
}

pub fn guard() -> Result<()> {
    guard_at(Path::new(MARKER))
}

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
