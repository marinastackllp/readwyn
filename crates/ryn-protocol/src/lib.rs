//! The protocol between the Readwyn apps and the Readwyn servers.

#![cfg_attr(not(test), warn(clippy::unwrap_used))]

pub mod cpace;
pub mod keys;
pub mod local;
pub mod tls;
pub mod wire;
