//! The calls of the reading services of `ryn_api::calls::SyncCalls`: the accounts, the
//! developer keys, the review and the sync of a library, the import of a Goodreads export, and
//! the progress that a book sends. `crates/ryn-core/src/calls/sync.rs` gives each call to the
//! function of the same name.

use std::collections::HashMap;

use ryn_api::{
    ApiError, ApiResult, AuthStart, BookId, DeveloperKeyState, ErrorKind, GoodreadsImportPreview,
    LibraryId, ServiceChange, ServiceChangeLeftOut, ServiceDirection, ServiceInfo, ServiceKey,
    ServiceLeftReason, ServiceProgressSent, ServiceSyncPreview, ServiceSyncReport,
};
use ryn_host::store::{append, store_error};
use ryn_host::with_store;
use ryn_store::{Event, ServiceBase};
use ryn_text::text;

use crate::services::{
    change_key, config_fault, credentials, forget_account, know_key, note_service_sync,
    read_saved_key, service_last_synced, service_sync_inputs, sync_service_by_id,
};
use crate::{SyncHost, goodreads_import, sync};

pub fn services(host: &dyn SyncHost) -> ApiResult<Vec<ServiceInfo>> {
    host.sync_services()
        .iter()
        .map(|service| {
            read_saved_key(host, service.as_ref())?;
            Ok(ServiceInfo {
                id: service.id().to_owned(),
                name: service.name().to_owned(),
                connected: credentials(host, service.as_ref())?.is_some(),
                last_synced: service_last_synced(host, service.id()),
                // The user put a key in a `config.json` that does not read: the row offers
                // Connect, whose error names the file, and does not ask for a key.
                developer_key: match config_fault(host, service.as_ref()) {
                    Some(_) => DeveloperKeyState::Configured,
                    None => service.developer_key(),
                },
            })
        })
        .collect()
}

pub fn begin_connect(host: &dyn SyncHost, service: &str) -> ApiResult<AuthStart> {
    let service = sync_service_by_id(host, service)?;
    know_key(host, service.as_ref())?;
    let pending = service
        .begin_auth()
        .map_err(sync::sync_error(service.name()))?;
    let _turn = host.sync_fields().pending_auth.lock();
    sync::keep_started(
        host.secrets(),
        service.as_ref(),
        &pending,
        host.clock().now(),
    )?;
    Ok(AuthStart { url: pending.url })
}

pub fn finish_connect(host: &dyn SyncHost, service: &str) -> ApiResult<()> {
    let service = sync_service_by_id(host, service)?;
    read_saved_key(host, service.as_ref())?;
    sync::finish_connect(
        &host.sync_fields().pending_auth,
        host.secrets(),
        service.as_ref(),
        host.clock().now(),
    )
}

pub fn disconnect_service(host: &dyn SyncHost, service: &str) -> ApiResult<()> {
    let service = sync_service_by_id(host, service)?;
    forget_account(host, service.as_ref())
}

pub fn set_service_key(host: &dyn SyncHost, service: &str, key: &ServiceKey) -> ApiResult<()> {
    let service = sync_service_by_id(host, service)?;
    let name = service.name();
    // A key copied from a page often ends in a space or a line break.
    let key = ryn_sync::DeveloperKey {
        key: key.key.trim().to_owned(),
        secret: key.secret.trim().to_owned(),
    };
    if key.secret.is_empty() || key.is_placeholder() {
        return Err(ApiError::invalid(text!("core-service-key-blank")));
    }
    if key.key.len() > sync::MAX_DEVELOPER_KEY || key.secret.len() > sync::MAX_DEVELOPER_KEY {
        return Err(ApiError::invalid(text!(
            "core-service-key-too-long",
            service = name
        )));
    }
    service.check_key(&key).map_err(|error| match error {
        ryn_sync::SyncError::Status(401 | 403, _) => {
            ApiError::invalid(text!("core-service-key-refused", service = name))
        }
        other => sync::sync_error(name)(other),
    })?;
    let json = serde_json::to_string(&ServiceKey {
        key: key.key.clone(),
        secret: key.secret.clone(),
    })
    .map_err(|e| ApiError::other(e.to_string()))?;
    // The key goes to the Keychain, never to a library data folder or `config.json`.
    let secret = sync::developer_key_secret(service.as_ref());
    change_key(host, service.as_ref(), Some(key), |secrets| {
        secrets.set(&secret, &json)
    })
}

pub fn remove_service_key(host: &dyn SyncHost, service: &str) -> ApiResult<()> {
    let service = sync_service_by_id(host, service)?;
    let secret = sync::developer_key_secret(service.as_ref());
    change_key(host, service.as_ref(), None, |secrets| {
        secrets.delete(&secret)
    })
}

pub fn preview_service_sync(
    host: &dyn SyncHost,
    library: &LibraryId,
    service: &str,
) -> ApiResult<ServiceSyncPreview> {
    let (service, credentials, candidates, remote, _) =
        service_sync_inputs(host, library, service)?;
    let mut left_out = Vec::new();
    let planned = sync::plan_books(
        service.as_ref(),
        &credentials,
        candidates,
        &remote,
        &HashMap::new(),
        &mut left_out,
    );
    Ok(sync::preview(&planned, left_out))
}

pub fn sync_service(
    host: &dyn SyncHost,
    library: &LibraryId,
    service: &str,
    changes: &[ServiceChange],
) -> ApiResult<ServiceSyncReport> {
    let (service, credentials, candidates, remote, mut copy) =
        service_sync_inputs(host, library, service)?;
    let mut report = ServiceSyncReport::default();
    let mut left_out = Vec::new();
    let planned = sync::plan_books(
        service.as_ref(),
        &credentials,
        candidates,
        &remote,
        &sync::known_ids(changes),
        &mut left_out,
    );
    report.errors.extend(left_out.iter().map(|l| {
        text!(
            "core-service-book-error",
            title = l.title.as_str(),
            reason = l.reason.as_str()
        )
    }));
    report.failed.extend(left_out);
    let outcomes = sync::exchange(&service, &credentials, planned, changes, &mut report);
    sync::copy_after_pushes(&mut copy, &outcomes);
    sync::save_copy(
        &sync::copy_file(&host.paths().cache_root, service.as_ref()),
        &copy,
    );
    let zone = ryn_host::zone::zone(None);
    let report = with_store(host, library, |store| {
        for outcome in outcomes {
            let book = outcome.book;
            let Some(state) = store.cache().reading_state(book).map_err(store_error)? else {
                continue;
            };
            // A book that changed here while the network calls ran (the Review tab, or
            // another Mac) keeps its change: the pull of the older state does not apply,
            // and the book is not synced, so the next sync sends the change. If the sync
            // sent an older value of the book, the base has it (`base_of_changed_book`).
            let stale = state.changed_at != outcome.changed_at;
            let mut events = Vec::new();
            if outcome.new_identifier {
                events.push(Event::IdentifierSet {
                    book,
                    scheme: service.identifier_scheme().to_owned(),
                    value: outcome.remote_id.clone(),
                });
            }
            if !stale && let Some((pulled, updated)) = &outcome.pull {
                let pulled_events =
                    sync::pull_events(book, &state, pulled, *updated, store.now(), zone.as_ref())?;
                if !pulled_events.is_empty() {
                    report.pulled.push(book);
                }
                events.extend(pulled_events);
            }
            // The date of the review on the service, for the Review tab.
            let stored = host
                .detail(store, book)?
                .service_reviews
                .into_iter()
                .find(|r| r.service == service.id())
                .map(|r| r.updated);
            events.extend(sync::review_date_event(
                book,
                service.id(),
                stored,
                outcome.review,
                store.now(),
            ));
            let base = if !stale {
                outcome.base.clone()
            } else if outcome.pushed {
                Some(sync::base_of_changed_book(
                    &outcome.compared,
                    &state,
                    zone.as_ref(),
                ))
            } else {
                None
            }
            .map(|state| ServiceBase::new(&copy.account, state));
            if let Some(base) = &base
                && store
                    .cache()
                    .service_base(book, service.id())
                    .map_err(store_error)?
                    .as_ref()
                    != Some(base)
            {
                events.push(sync::base_event(
                    book,
                    service.id(),
                    outcome.remote_id.as_deref(),
                    base,
                ));
            }
            append(store, events)?;
            if outcome.pushed {
                report.pushed.push(book);
            }
            if let Some(done) = outcome.done {
                // A book that changed here while the sync ran took nothing.
                let taken: Vec<_> = done.fields(ServiceDirection::FromService);
                let (done, left) = if stale && !taken.is_empty() {
                    let sent = done.fields(ServiceDirection::ToService);
                    (done.only(&sent, &[]), done.only(&[], &taken))
                } else {
                    (Some(done), None)
                };
                if let Some(left) = left {
                    report.left_out.push(ServiceChangeLeftOut {
                        change: left,
                        reason: ServiceLeftReason::WhileSyncing,
                    });
                }
                report.done.extend(done);
            }
            if outcome.complete && outcome.base.is_some() && !stale {
                // The sync time comes after the pulled records, so they do not
                // count as local changes at the next sync.
                let at = store.now();
                append(
                    store,
                    vec![Event::ServiceSynced {
                        book,
                        service: service.id().to_owned(),
                        at,
                    }],
                )?;
            }
        }
        // The record of the sync, for "Recent syncs".
        let mut books = report.pushed.clone();
        books.extend(report.pulled.iter().copied());
        books.sort();
        books.dedup();
        let at = store.now();
        append(
            store,
            vec![Event::SyncApplied {
                // Not UI text: the key of a reading service.
                peer: format!("service:{}", service.id()),
                direction: None,
                changes: books.len() as u32,
                unticked: report.unticked,
                left_out: (report.errors.len() + report.changed_after_review()) as u32,
                at,
            }],
        )?;
        Ok((report, at))
    })?;
    note_service_sync(host, service.id(), report.1)?;
    Ok(report.0)
}

pub fn preview_goodreads_import(
    host: &dyn SyncHost,
    library: &LibraryId,
    export: &str,
) -> ApiResult<GoodreadsImportPreview> {
    let books = goodreads_import::read(export)?;
    let service = sync_service_by_id(host, ryn_sync::GOODREADS_ID)?;
    with_store(host, library, |store| {
        Ok(goodreads_import::plan_in(store, service.as_ref(), books)?.preview())
    })
}

pub fn import_goodreads(
    host: &dyn SyncHost,
    library: &LibraryId,
    export: &str,
    changes: &[ServiceChange],
) -> ApiResult<ServiceSyncReport> {
    let books = goodreads_import::read(export)?;
    let service = sync_service_by_id(host, ryn_sync::GOODREADS_ID)?;
    let zone = ryn_host::zone::zone(None);
    with_store(host, library, |store| {
        // The plan and the records come in one hold of the store: no book changes
        // between them.
        let plan = goodreads_import::plan_in(store, service.as_ref(), books)?;
        goodreads_import::import(&plan, changes, |found, fields| {
            let book = found.candidate.book;
            let Some(state) = store.cache().reading_state(book).map_err(store_error)? else {
                return Ok(false);
            };
            let events = goodreads_import::import_events(
                found,
                fields,
                &state,
                service.identifier_scheme(),
                service.id(),
                store.now(),
                zone.as_ref(),
            )?;
            if events.is_empty() {
                return Ok(false);
            }
            append(store, events)?;
            Ok(true)
        })
    })
}

pub fn send_service_progress(
    host: &dyn SyncHost,
    library: &LibraryId,
    service: &str,
    book: BookId,
) -> ApiResult<ServiceProgressSent> {
    let service = sync_service_by_id(host, service)?;
    know_key(host, service.as_ref())?;
    let credentials = credentials(host, service.as_ref())?.ok_or_else(|| {
        ApiError::new(
            ErrorKind::NotConnected,
            text!("core-connect-account-first", service = service.name()),
        )
    })?;
    let (base, remote_id, percent) = with_store(host, library, |store| {
        sync::progress_to_send(store, service.as_ref(), book)
    })?;
    // No library lock while the requests run.
    let account = service
        .account(&credentials)
        .map_err(sync::sync_error(service.name()))?;
    if !base.is_of(&account) {
        return Err(sync::not_reading(service.as_ref()));
    }
    service
        .send_progress(&credentials, &remote_id, percent)
        .map_err(sync::sync_error(service.name()))?;
    with_store(host, library, |store| {
        let at = store.now();
        append(
            store,
            vec![Event::ServiceProgressSent {
                book,
                service: service.id().to_owned(),
                account: base.account,
                remote_id: Some(remote_id),
                percent,
                at,
            }],
        )?;
        Ok(ServiceProgressSent { percent, at })
    })
}
