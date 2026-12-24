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

pub use services::{default_sync_services, read_saved_keys_again};

pub struct SyncFields {
    /// Held for each change of a started connection in the secret store.
    pub(crate) pending_auth: Mutex<()>,
    pub(crate) unread_keys: Mutex<HashSet<&'static str>>,
    pub config_fault: Option<ApiError>,
}

impl SyncFields {
    pub fn new(services: &[Arc<dyn SyncService>]) -> SyncFields {
        SyncFields {
            pending_auth: Mutex::new(()),
            unread_keys: Mutex::new(services::ids(services)),
            config_fault: None,
        }
    }
}

pub trait SyncHost: Host {
    fn sync_services(&self) -> &[Arc<dyn SyncService>];
    fn secrets(&self) -> &dyn SecretStore;
    fn sync_fields(&self) -> &SyncFields;
}
