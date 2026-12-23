//! Readwyn server: the libraries of one Mac, for that Mac and the Macs that pair with it.
//!
//! [`Server`] answers the protocol of [`ryn_protocol::wire`] over the business logic of
//! `ryn-core`. It keeps the paired Macs ([`macs`]) and checks the level of each call.
//! `docs/information/server.md`, "What a level can see and do", gives the rules of the levels.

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
/// The parsers that the fuzz targets of `fuzz/` call. Not an API.
#[doc(hidden)]
pub mod fuzz_api {
    pub use crate::opds::catalogue::description_html as opds_description_html;
}
// fuzz_api end
