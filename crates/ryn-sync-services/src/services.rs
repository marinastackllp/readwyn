use std::collections::HashSet;
use std::sync::Arc;

use ryn_api::{ApiError, ApiResult, ErrorKind, LibraryId, ServiceKey, Timestamp};
use ryn_host::Host;
use ryn_host::config::Settings;
use ryn_secrets::{SecretStore, never_reads};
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
        // Not UI text: an error for developers.
        .ok_or_else(|| ApiError::not_found(format!("no reading service `{id}`")))
}

/// A saved key that does not read (a locked Keychain, a DPAPI file in use) is no missing key: no
/// call uses the key of the configuration in its place. A key that can never be decrypted again is
/// a missing key, but its service stays in `unread_keys`.
/// The store is read without the lock of `unread_keys`: the keychain can show a prompt, and every
/// call of a reading service takes the lock.
pub(crate) fn read_saved_key(
    host: &dyn SyncHost,
    service: &dyn ryn_sync::SyncService,
) -> ApiResult<()> {
    if !host.sync_fields().unread_keys.lock().contains(service.id()) {
        return Ok(());
    }
    let saved = match saved_developer_key(host.secrets(), service) {
        Err(error) if never_reads(&error) => {
            service.use_saved_key(None);
            return Ok(());
        }
        saved => saved.map_err(ApiError::other)?,
    };
    let mut unread = host.sync_fields().unread_keys.lock();
    if unread.remove(service.id()) {
        service.use_saved_key(saved);
    }
    Ok(())
}

/// Call it after a [`read_saved_key`] without an error.
pub(crate) fn key_is_lost(host: &dyn SyncHost, service: &dyn ryn_sync::SyncService) -> bool {
    host.sync_fields().unread_keys.lock().contains(service.id())
}

/// Another process can change the saved keys while it holds the libraries.
pub fn read_saved_keys_again(host: &dyn SyncHost) {
    *host.sync_fields().unread_keys.lock() = ids(host.sync_services());
}

pub(crate) fn ids(services: &[Arc<dyn ryn_sync::SyncService>]) -> HashSet<&'static str> {
    services.iter().map(|service| service.id()).collect()
}

pub(crate) fn config_fault<'a>(
    host: &'a dyn SyncHost,
    service: &dyn ryn_sync::SyncService,
) -> Option<&'a ApiError> {
    let fault = host.sync_fields().config_fault.as_ref();
    fault.filter(|_| service.developer_key().is_missing())
}

pub(crate) fn know_key(host: &dyn SyncHost, service: &dyn ryn_sync::SyncService) -> ApiResult<()> {
    read_saved_key(host, service)?;
    config_fault(host, service).map_or(Ok(()), |fault| Err(fault.clone()))
}

/// Keep the order: if a step fails, the steps before it leave a state that works.
pub(crate) fn change_key(
    host: &dyn SyncHost,
    service: &dyn ryn_sync::SyncService,
    key: Option<ryn_sync::DeveloperKey>,
    store: impl FnOnce(&dyn SecretStore) -> Result<(), String>,
) -> ApiResult<()> {
    let known = read_saved_key(host, service).is_ok() && !key_is_lost(host, service);
    if known && service.changes_key(key.as_ref()) {
        forget_account(host, service)?;
    }
    store(host.secrets()).map_err(ApiError::other)?;
    service.use_saved_key(key);
    host.sync_fields().unread_keys.lock().remove(service.id());
    Ok(())
}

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

pub(crate) enum Account {
    None,
    Lost,
    Connected(ryn_sync::Credentials),
}

pub(crate) fn account(
    host: &dyn SyncHost,
    service: &dyn ryn_sync::SyncService,
) -> ApiResult<Account> {
    let stored = match host.secrets().get(&sync::secret_key(service)) {
        Err(error) if never_reads(&error) => return Ok(Account::Lost),
        stored => stored.map_err(ApiError::other)?,
    };
    let credentials = stored.and_then(|json| serde_json::from_str(&json).ok());
    Ok(credentials.map_or(Account::None, Account::Connected))
}

pub(crate) fn credentials(
    host: &dyn SyncHost,
    service: &dyn ryn_sync::SyncService,
) -> ApiResult<ryn_sync::Credentials> {
    match account(host, service)? {
        Account::Connected(credentials) => Ok(credentials),
        Account::None | Account::Lost => Err(ApiError::new(
            ErrorKind::NotConnected,
            text!("core-connect-account-first", service = service.name()),
        )),
    }
}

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
    let credentials = credentials(host, service.as_ref())?;
    let candidates = ryn_host::with_store(host, library, |store| {
        sync::candidates(store, service.as_ref())
    })?;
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

pub(crate) fn service_last_synced(host: &dyn Host, service: &str) -> Option<Timestamp> {
    Settings::load(host.paths())
        .service_syncs
        .get(service)
        .copied()
}

pub(crate) fn note_service_sync(host: &dyn Host, service: &str, at: Timestamp) -> ApiResult<()> {
    Settings::update(host.paths(), |settings| {
        settings.service_syncs.insert(service.to_owned(), at);
        Ok(())
    })
}
