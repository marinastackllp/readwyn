//! The app's side of Readwyn server.

#![cfg_attr(not(test), warn(clippy::unwrap_used))]

mod book_downloads;
mod chosen_server;
pub mod client;
pub mod conn;
pub mod device;
pub mod files;
pub mod offline;
mod sent_notes;
pub mod start;
mod waiting_notes;
#[cfg(test)]
#[path = "lib_waits_tests.rs"]
mod waits;
pub mod wired;

pub use client::{Agent, Client, Host, HostFinder, NoAgent};
pub use conn::{Endpoint, Identity, Link, Pool};
pub use start::{find_running_server, host_of_this_mac, running_server, stop_command_host};
pub use wired::Wired;
