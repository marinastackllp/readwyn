//! The protocol between the Readwyn apps and the Readwyn servers. The server (`ryn-server`)
//! and the client (`ryn-client`) both use it.
//!
//! [`wire`] holds the frames and the calls, [`keys`] the hybrid keys and the messages that
//! they sign, [`tls`] TLS 1.3 of the protocol port, and [`cpace`] the exchange of the
//! pairing code. `docs/information/server.md`, "A change of the protocol", gives the rules
//! for a change of a frame or a call.

#![cfg_attr(not(test), warn(clippy::unwrap_used))]

pub mod cpace;
pub mod keys;
pub mod local;
pub mod tls;
pub mod wire;
