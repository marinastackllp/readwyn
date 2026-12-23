//! The sync of the libraries with the reading services, and its state: the developer keys and the
//! accounts in the secret store, the copies of the shelves, and the import of a Goodreads export
//! (`ryn-sync` is the protocol of the services and stores nothing).

#![cfg_attr(not(test), warn(clippy::unwrap_used))]

use std::collections::HashSet;
use std::sync::Arc;

use parking_lot::Mutex;
use ryn_api::ApiError;
use ryn_host::Host;
use ryn_secrets::SecretStore;
use ryn_sync::SyncService;

pub mod calls;
mod goodreads_import;
mod services;
mod sync;

pub use services::{default_sync_services, load_developer_keys};

pub struct SyncFields {
    /// Held for each change of a connection that waits for the browser. The connection is in
    /// the secret store (`sync::keep_started`).
    pub(crate) pending_auth: Mutex<()>,
    pub(crate) unread_keys: Mutex<HashSet<&'static str>>,
    pub config_fault: Option<ApiError>,
}

impl SyncFields {
    /// The state at the start: the developer keys of `unread_keys` did not read
    /// (`load_developer_keys`).
    pub fn new(unread_keys: HashSet<&'static str>) -> SyncFields {
        SyncFields {
            pending_auth: Mutex::new(()),
            unread_keys: Mutex::new(unread_keys),
            config_fault: None,
        }
    }
}

pub trait SyncHost: Host {
    fn sync_services(&self) -> &[Arc<dyn SyncService>];
    fn secrets(&self) -> &dyn SecretStore;
    fn sync_fields(&self) -> &SyncFields;
}
