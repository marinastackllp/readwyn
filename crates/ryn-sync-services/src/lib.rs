//! The sync of the libraries with the reading services, and its state: the developer keys and
//! the accounts in the secret store, the copies of the shelves, and the import of a Goodreads
//! export (`ryn-sync` is the protocol of the services and stores nothing).
//!
//! `docs/information/conversion.md`, "Goodreads and other reading services", gives the rules
//! for the keys and the decisions of the owner. This crate joins `ryn-sync` to the libraries
//! and to the secret store. `ryn-core` gives it the state of the services through
//! [`SyncHost`] (`crates/ryn-core/src/hosts/sync.rs`).

#![cfg_attr(not(test), warn(clippy::unwrap_used))]

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use parking_lot::Mutex;
use ryn_api::ApiError;
use ryn_host::Host;
use ryn_secrets::SecretStore;
use ryn_sync::{PendingAuth, SyncService};

pub mod calls;
mod goodreads_import;
mod services;
mod sync;

pub use services::{default_sync_services, load_developer_keys};

/// The state of the accounts and of the developer keys. `Core` holds it as one field.
pub struct SyncFields {
    /// The connection of each service that waits for the browser, by the id of the service.
    pub(crate) pending_auth: Mutex<HashMap<String, PendingAuth>>,
    /// The ids of the reading services whose saved developer key did not read: the key in use
    /// is not known (`read_saved_key`).
    pub(crate) unread_keys: Mutex<HashSet<&'static str>>,
    /// The error of a `config.json` that did not read at the start (`AppConfig::fault`).
    pub config_fault: Option<ApiError>,
}

impl SyncFields {
    /// The state before the first connection: no connection waits, and the developer keys of
    /// `unread_keys` did not read (`load_developer_keys`).
    pub fn new(unread_keys: HashSet<&'static str>) -> SyncFields {
        SyncFields {
            pending_auth: Mutex::new(HashMap::new()),
            unread_keys: Mutex::new(unread_keys),
            config_fault: None,
        }
    }
}

/// What the sync of the reading services takes from the core beyond [`Host`]: the services,
/// the secret store, and the state of the accounts and of the developer keys.
pub trait SyncHost: Host {
    /// The reading services, in the order of the app.
    fn sync_services(&self) -> &[Arc<dyn SyncService>];
    /// The secret store of the credentials and of the developer keys.
    fn secrets(&self) -> &dyn SecretStore;
    /// The state of the accounts and of the developer keys, which `Core` holds.
    fn sync_fields(&self) -> &SyncFields;
}
