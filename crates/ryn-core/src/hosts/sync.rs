//! The glue of `ryn-sync-services`: `impl SyncHost for Core`, and the developer keys that
//! `Core::new` loads.

use std::collections::HashSet;
use std::sync::Arc;

use ryn_sync::SyncService;
use ryn_sync_services::{SyncFields, SyncHost};

use crate::{Core, SecretStore, Services};

/// Gives each reading service the developer key that the user saved
/// (`ryn_sync_services::load_developer_keys`). `Core::new` calls it.
pub(crate) fn load_developer_keys(services: &Services) -> HashSet<&'static str> {
    ryn_sync_services::load_developer_keys(&services.sync_services, services.secrets.as_ref())
}

impl SyncHost for Core {
    fn sync_services(&self) -> &[Arc<dyn SyncService>] {
        &self.services.sync_services
    }

    fn secrets(&self) -> &dyn SecretStore {
        self.services.secrets.as_ref()
    }

    fn sync_fields(&self) -> &SyncFields {
        &self.sync_fields
    }
}
