//! The reading services of the app, their developer keys, and the accounts that connect to
//! them.

use std::collections::HashSet;
use std::sync::Arc;

use ryn_api::{ApiError, ApiResult, ErrorKind, LibraryId, ServiceKey, Timestamp};
use ryn_host::Host;
use ryn_host::config::Settings;
use ryn_secrets::SecretStore;
use ryn_text::text;

use crate::SyncHost;
use crate::sync;

pub fn default_sync_services(
    http: Arc<dyn ryn_http::HttpClient>,
    goodreads_key: ryn_sync::DeveloperKey,
) -> Vec<Arc<dyn ryn_sync::SyncService>> {
    vec![Arc::new(ryn_sync::GoodreadsService::new(
        http,
        goodreads_key,
    ))]
}

/// Gives each reading service the developer key that the user saved, from the secret store.
/// The core calls it at the start. Returns the ids of the services whose saved key did not
/// read: the core reads it again at the next use (`read_saved_key`).
pub fn load_developer_keys(
    sync_services: &[Arc<dyn ryn_sync::SyncService>],
    secrets: &dyn SecretStore,
) -> HashSet<&'static str> {
    let mut unread = HashSet::new();
    for service in sync_services {
        match saved_developer_key(secrets, service.as_ref()) {
            Ok(Some(key)) => {
                service.use_saved_key(Some(key));
            }
            Ok(None) => {}
            Err(_) => {
                unread.insert(service.id());
            }
        }
    }
    unread
}

/// The developer key that the user saved for `service`, or the fault of the store. A saved
/// key that does not parse is no key.
fn saved_developer_key(
    secrets: &dyn SecretStore,
    service: &dyn ryn_sync::SyncService,
) -> Result<Option<ryn_sync::DeveloperKey>, String> {
    Ok(secrets
        .get(&sync::developer_key_secret(service))?
        .and_then(|json| serde_json::from_str::<ServiceKey>(&json).ok())
        .map(|saved| ryn_sync::DeveloperKey {
            key: saved.key,
            secret: saved.secret,
        }))
}

pub(crate) fn sync_service_by_id(
    host: &dyn SyncHost,
    id: &str,
) -> ApiResult<Arc<dyn ryn_sync::SyncService>> {
    host.sync_services()
        .iter()
        .find(|s| s.id() == id)
        .cloned()
        // Not UI text: an error for developers: the app names only a service of the list.
        .ok_or_else(|| ApiError::not_found(format!("no reading service `{id}`")))
}

/// Reads the saved developer key of `service` again if it did not read before
/// (`unread_keys`). A saved key that does not read (a locked Keychain, a DPAPI file in use, a
/// disk error) is no missing key: the key in use is not known. A read that works gives the
/// service its key, and the tokens of the account stay: they belong to that key. A read that
/// fails stops the call with the fault of the store, so that no call uses the key of the
/// configuration in its place. The calls `services`, `begin_connect`, `finish_connect`,
/// `send_service_progress`, the review, and the sync ([`service_sync_inputs`]) read the key
/// first.
///
/// The store is read without the lock of `unread_keys`: the keychain can show a prompt,
/// and every call of a reading service takes the lock. Two reads at once read the same
/// key. A read whose key another call settled meanwhile (a read, or a change of the key)
/// keeps the key of that call.
pub(crate) fn read_saved_key(
    host: &dyn SyncHost,
    service: &dyn ryn_sync::SyncService,
) -> ApiResult<()> {
    if !host.sync_fields().unread_keys.lock().contains(service.id()) {
        return Ok(());
    }
    let saved = saved_developer_key(host.secrets(), service).map_err(ApiError::other)?;
    let mut unread = host.sync_fields().unread_keys.lock();
    if unread.remove(service.id())
        && let Some(key) = saved
    {
        service.use_saved_key(Some(key));
    }
    Ok(())
}

/// The error of `config.json` if it hides the developer key of `service`: the file did not
/// read, and the user saved no key in the app.
pub(crate) fn config_fault<'a>(
    host: &'a dyn SyncHost,
    service: &dyn ryn_sync::SyncService,
) -> Option<&'a ApiError> {
    let fault = host.sync_fields().config_fault.as_ref();
    fault.filter(|_| service.developer_key().is_missing())
}

/// [`read_saved_key`], then the error of [`config_fault`]: a call that uses the key starts here.
pub(crate) fn know_key(host: &dyn SyncHost, service: &dyn ryn_sync::SyncService) -> ApiResult<()> {
    read_saved_key(host, service)?;
    config_fault(host, service).map_or(Ok(()), |fault| Err(fault.clone()))
}

/// Changes the developer key in use of `service` to `key` (`None`: the key of the
/// configuration), with `store` the change of the secret store. Each step that fails
/// stops the change, and the steps before it leave a state that works:
///
/// 1. If the key in use changes, the tokens of the old key go
///    (`forget_account`). If the key in use is not known (the saved key does not
///    read), the tokens stay.
/// 2. `store` writes or deletes the saved key.
/// 3. The service uses the new key.
///
/// The same key again keeps the tokens (`SyncService::changes_key`).
pub(crate) fn change_key(
    host: &dyn SyncHost,
    service: &dyn ryn_sync::SyncService,
    key: Option<ryn_sync::DeveloperKey>,
    store: impl FnOnce(&dyn SecretStore) -> Result<(), String>,
) -> ApiResult<()> {
    let known = read_saved_key(host, service).is_ok();
    if known && service.changes_key(key.as_ref()) {
        forget_account(host, service)?;
    }
    store(host.secrets()).map_err(ApiError::other)?;
    service.use_saved_key(key);
    host.sync_fields().unread_keys.lock().remove(service.id());
    Ok(())
}

/// Forgets the account of `service`: its tokens and a connection that waits for the
/// browser. The tokens of an account belong to the developer key that connected it.
pub(crate) fn forget_account(
    host: &dyn SyncHost,
    service: &dyn ryn_sync::SyncService,
) -> ApiResult<()> {
    let _turn = host.sync_fields().pending_auth.lock();
    for key in [sync::started_key(service), sync::secret_key(service)] {
        host.secrets().delete(&key).map_err(ApiError::other)?;
    }
    Ok(())
}

pub(crate) fn credentials(
    host: &dyn SyncHost,
    service: &dyn ryn_sync::SyncService,
) -> ApiResult<Option<ryn_sync::Credentials>> {
    let stored = host
        .secrets()
        .get(&sync::secret_key(service))
        .map_err(ApiError::other)?;
    Ok(stored.and_then(|json| serde_json::from_str(&json).ok()))
}

/// What a review and a sync of a library with a reading service start from: the
/// service, the credentials of the account, the books of the library
/// ([`sync::Candidate::for_account`]), and the books on the shelves of the account. The network calls run without the library lock.
#[allow(clippy::type_complexity)]
pub(crate) fn service_sync_inputs(
    host: &dyn SyncHost,
    library: &LibraryId,
    service: &str,
) -> ApiResult<(
    Arc<dyn ryn_sync::SyncService>,
    ryn_sync::Credentials,
    Vec<sync::Candidate>,
    Vec<ryn_sync::RemoteBook>,
    ryn_sync::RemoteCopy,
)> {
    let service = sync_service_by_id(host, service)?;
    know_key(host, service.as_ref())?;
    let credentials = credentials(host, service.as_ref())?.ok_or_else(|| {
        ApiError::new(
            ErrorKind::NotConnected,
            text!("core-connect-account-first", service = service.name()),
        )
    })?;
    let candidates = ryn_host::with_store(host, library, |store| {
        sync::candidates(store, service.as_ref())
    })?;
    // The read of the shelves reads only what changed since the copy of the last read
    // (`ryn_sync::read_library`).
    let file = sync::copy_file(&host.paths().cache_root, service.as_ref());
    let now = host.clock().now();
    let (copy, _) =
        ryn_sync::read_library(service.as_ref(), &credentials, sync::load_copy(&file), now)
            .map_err(sync::sync_error(service.name()))?;
    sync::save_copy(&file, &copy);
    let candidates = candidates
        .into_iter()
        .map(|c| c.for_account(&copy))
        .collect();
    let remote = copy.books.clone();
    Ok((service, credentials, candidates, remote, copy))
}

/// The time of the last sync with `service` on this computer (`Settings::service_syncs`).
pub(crate) fn service_last_synced(host: &dyn Host, service: &str) -> Option<Timestamp> {
    Settings::load(host.paths())
        .service_syncs
        .get(service)
        .copied()
}

/// Records `at` as the time of the last sync with `service` (`Settings::service_syncs`).
pub(crate) fn note_service_sync(host: &dyn Host, service: &str, at: Timestamp) -> ApiResult<()> {
    Settings::update(host.paths(), |settings| {
        settings.service_syncs.insert(service.to_owned(), at);
        Ok(())
    })
}
