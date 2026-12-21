//! Readwyn Help: the user manual on readwyn.com (`docs/features.md`, "The menu bar").
//! Help › Readwyn Help opens it in the browser. Linux and Windows have no menu bar: there,
//! the button "Readwyn help" at the foot of Settings › Appearance opens it
//! (`LinuxSettings.dc.html`).

use gpui::{App, actions};

actions!(readwyn_help, [OpenHelp]);

/// The address of the manual. Help › Readwyn Help opens it in the browser. On Linux and
/// Windows, the button "Readwyn help" at the foot of Settings › Appearance opens it.
pub const MANUAL: &str = "https://readwyn.com/help/";

/// Opens the manual in the browser of the system.
pub fn open(cx: &mut App) {
    cx.open_url(MANUAL);
}

#[cfg(test)]
#[path = "help_tests.rs"]
mod tests;
