//! Readwyn server: the libraries of one Mac, for that Mac and the Macs that pair with it.

#![cfg_attr(not(test), warn(clippy::unwrap_used))]

pub mod client_side;
pub mod config;
pub mod limits;
pub mod macs;
pub mod network_marks;
pub mod opds;
pub mod pairing;
pub mod removal;
pub mod server;

pub use config::ServerConfig;
pub use server::{LibraryLock, Peer, Server, lock_path, socket_path};

// fuzz_api start
#[doc(hidden)]
pub mod fuzz_api {
    pub use crate::opds::catalogue::description_html as opds_description_html;
}
// fuzz_api end
