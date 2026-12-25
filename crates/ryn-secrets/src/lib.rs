//! The secret store of the system: the macOS Keychain, the Secret Service of Linux, and DPAPI on
//! Windows.

#![cfg_attr(not(test), warn(clippy::unwrap_used))]

#[cfg(windows)]
mod dpapi;
mod secrets;

#[cfg(windows)]
pub use secrets::DpapiSecrets;
#[cfg(any(target_os = "macos", target_os = "linux"))]
pub use secrets::KeychainSecrets;
pub use secrets::{
    FileSecrets, MemorySecrets, SecretStore, never_reads, refused_item, system_secrets,
};
