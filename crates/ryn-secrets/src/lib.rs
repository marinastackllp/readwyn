//! The secret store of the system: the macOS Keychain, the Secret Service of Linux, and DPAPI
//! on Windows.
//!
//! `secrets.rs` gives the stores and the reason for each. `ryn-core` holds one
//! [`SecretStore`] in its services and re-exports the items of this crate at their old paths
//! (`ryn_core::SecretStore`, `ryn_core::system_secrets`).

#![cfg_attr(not(test), warn(clippy::unwrap_used))]

#[cfg(windows)]
mod dpapi;
mod secrets;

#[cfg(windows)]
pub use secrets::DpapiSecrets;
#[cfg(any(target_os = "macos", target_os = "linux"))]
pub use secrets::KeychainSecrets;
pub use secrets::{FileSecrets, MemorySecrets, SecretStore, system_secrets};
