//! The ties of the app to the system: the crash reports, the check for updates, the language of the
//! system, the folders of the App Sandbox, and the command line.

#![cfg_attr(not(test), warn(clippy::unwrap_used))]

pub mod access;
pub mod command_line;
pub mod crash;
pub mod languages;
pub mod updates;
