//! The ties of the app to the system: the crash reports, the check for updates, the language
//! of the system, the folders of the App Sandbox, and the command line.
//!
//! The core of the app re-exports each module of this crate at the path of its old module, and
//! gives the check for updates its folders, its HTTP client, and its clock through
//! [`ryn_host::Host`].

#![cfg_attr(not(test), warn(clippy::unwrap_used))]

pub mod access;
pub mod command_line;
pub mod crash;
pub mod languages;
pub mod updates;
