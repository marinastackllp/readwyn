//! Reading-service sync. This code works with any [`ryn_sync::SyncService`]; it never
//! names a specific service.

use ryn_text::text;
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use parking_lot::Mutex;
use ryn_api::{
    ApiError, ApiResult, BookId, ErrorKind, ReadOutcome, ReadingStatus, ServiceBookState,
    ServiceChange, ServiceChangeLeftOut, ServiceDirection, ServiceField, ServiceLeftOut,
    ServiceLeftReason, ServiceProgressNote, ServiceProgressSent, ServiceStateChange,
    ServiceSyncPreview, ServiceSyncReport, Timestamp,
};
use ryn_store::{Event, ReadingState, ServiceBase, Store};
use ryn_sync::{
    BookState, Credentials, PendingAuth, RemoteBook, RemoteCopy, SyncError, SyncPlan, SyncService,
};

use ryn_host::reading;
use ryn_host::store::store_error;
use ryn_host::zone::{Zone, read_day, zone};
use ryn_secrets::SecretStore;

/// The error of the app for a failure of the sync service named `service` (the name that the
/// app gives it, for example "Goodreads"): what to do, in [`sync_words`]. A fault of the
/// network gives the message of the fault (`ryn_host::network::net_fault`), never the words of
/// the HTTP client. The text of [`SyncError`] is for developers, and the text of a
/// hostile service would read as words of the app, so no message takes it.
pub(crate) fn sync_error(service: &str) -> impl Fn(SyncError) -> ApiError + '_ {
    move |error| {
        if let Some(fault) = error.net_fault() {
            return ryn_host::network::web_fault_error(fault);
        }
        let kind = match error {
            // A refusal of the access asks the user to connect the account again.
            SyncError::Status(401 | 403, _) | SyncError::NotConnected => ErrorKind::NotConnected,
            // The service has no developer key: Settings › Reading services takes one.
            SyncError::NotConfigured(_) => ErrorKind::Invalid,
            // A service that does not answer is no loss of the server (`ErrorKind::Network`).
            SyncError::Network(_)
            | SyncError::Net { .. }
            | SyncError::Status(..)
            | SyncError::Parse(_) => ErrorKind::Other,
        };
        ApiError::new(kind, sync_words(service, &error))
    }
}

/// The words of an error of the reading service `service`, also for one book of a sync: the
/// message of the fault for a fault of the network (`ryn_host::network::net_fault`), else what
/// to do.
pub(crate) fn sync_words(service: &str, error: &SyncError) -> String {
    match error {
        SyncError::Net { fault, .. } => ryn_host::network::net_fault(*fault).message(),
        // The service has no developer key: Settings › Reading services takes one.
        SyncError::NotConfigured(_) => text!("core-service-needs-key", service = service),
        SyncError::NotConnected => text!("core-connect-account-first", service = service),
        SyncError::Network(_) => text!("core-service-unreachable", service = service),
        SyncError::Status(401 | 403, _) => text!("core-service-access-refused", service = service),
        SyncError::Status(429, _) => text!("core-service-busy", service = service),
        SyncError::Status(..) => text!("core-service-failed", service = service),
        SyncError::Parse(_) => text!("core-service-unreadable", service = service),
    }
}

/// Finishes the connection to the account of `service` that `begin_connect` started: the
/// exchange of the tokens, then the credentials in the secret store.
///
/// The lock of `pending_auth` stays held for the exchange. So a second finish of the same
/// connection (a second copy of the app, a second click) waits, then finds the account
/// connected, and works too. A finish without a start and without an account gives
/// `core-connect-account-first`. If the exchange or the write of the credentials fails, the
/// start stays, and the user can finish again.
pub(crate) fn finish_connect(
    pending_auth: &Mutex<()>,
    secrets: &dyn SecretStore,
    service: &dyn SyncService,
    now: Timestamp,
) -> ApiResult<()> {
    let _turn = pending_auth.lock();
    let key = secret_key(service);
    let Some(pending) = started(secrets, service, now)? else {
        return match secrets.get(&key).map_err(ApiError::other)? {
            Some(_) => Ok(()),
            None => Err(ApiError::invalid(text!(
                "core-connect-account-first",
                service = service.name()
            ))),
        };
    };
    let credentials = service
        .finish_auth(&pending)
        .map_err(sync_error(service.name()))?;
    let json = serde_json::to_string(&credentials).map_err(|e| ApiError::other(e.to_string()))?;
    // Tokens go to the Keychain, never to a library data folder.
    secrets.set(&key, &json).map_err(ApiError::other)?;
    // The account is connected: a start that stays for its day is no fault of the finish.
    let _ = secrets.delete(&started_key(service));
    Ok(())
}

/// How long a started connection waits for its finish, in milliseconds.
const STARTED_LIFETIME: i64 = 86_400_000;

/// The Keychain key that holds a connection that waits for the browser.
pub(crate) fn started_key(service: &dyn SyncService) -> String {
    format!("{}.started-connection", service.id())
}

/// Keeps the connection that `service` started at `now`, in place of an earlier start. The next
/// process that holds the libraries can finish it.
pub(crate) fn keep_started(
    secrets: &dyn SecretStore,
    service: &dyn SyncService,
    pending: &PendingAuth,
    now: Timestamp,
) -> ApiResult<()> {
    let json =
        serde_json::to_string(&(now, pending)).map_err(|e| ApiError::other(e.to_string()))?;
    secrets
        .set(&started_key(service), &json)
        .map_err(ApiError::other)
}

/// The connection that [`keep_started`] kept, for [`STARTED_LIFETIME`].
fn started(
    secrets: &dyn SecretStore,
    service: &dyn SyncService,
    now: Timestamp,
) -> ApiResult<Option<PendingAuth>> {
    let key = started_key(service);
    let stored = secrets.get(&key).map_err(ApiError::other)?;
    let kept = stored.and_then(|json| serde_json::from_str::<(Timestamp, PendingAuth)>(&json).ok());
    match kept {
        Some((at, _)) if now.0.saturating_sub(at.0) > STARTED_LIFETIME => {
            secrets.delete(&key).map_err(ApiError::other)?;
            Ok(None)
        }
        kept => Ok(kept.map(|(_, pending)| pending)),
    }
}

/// The Keychain key that holds a service's credentials.
pub(crate) fn secret_key(service: &dyn SyncService) -> String {
    format!("{}.credentials", service.id())
}

/// The Keychain key that holds the developer key that the user saved for a service.
pub(crate) fn developer_key_secret(service: &dyn SyncService) -> String {
    format!("{}.developer-key", service.id())
}

/// The longest developer key and secret that the app takes, in bytes each. A key of
/// Goodreads has 20 to 40 characters; the key goes into each request.
pub(crate) const MAX_DEVELOPER_KEY: usize = 1024;

/// The service-independent view of a book's reading data.
pub(crate) fn book_state(state: &ReadingState) -> BookState {
    let last_dated = reading::last_dated_read(state);
    let current = reading::current_read(state);
    BookState {
        status: state.status,
        shelves: state.shelves.clone(),
        rating: state.rating,
        review: state.review.clone(),
        review_spoilers: state.review_spoilers,
        percent_read: state.percent_read,
        started_at: current.and_then(|r| r.started),
        read_at: last_dated.and_then(|r| r.finished),
    }
    .normalized()
}

/// The reading data of a book as a service gets it. A service keeps a start and a finish
/// as a date: the day of the reader in the time zone of this computer, as Stats counts it,
/// at midnight UTC: a finish at 09:00 on 1 January in Sydney is the date read 1 January. The
/// sync compares days. A time at exactly midnight UTC is already a date and keeps its UTC
/// date.
pub(crate) fn service_state(state: &ReadingState, zone: &dyn Zone) -> BookState {
    let mut local = book_state(state);
    local.started_at = local.started_at.map(|at| service_day(zone, at));
    local.read_at = local.read_at.map(|at| service_day(zone, at));
    local
}

/// The day of `at` for the reader, at midnight UTC ([`service_state`]).
fn service_day(zone: &dyn Zone, at: Timestamp) -> Timestamp {
    Timestamp(read_day(zone, at).days_from_epoch() * 86_400_000)
}

/// The file of the copy of the shelves of the account of `service` ([`RemoteCopy`]):
/// `<cache>/services/<id>.json`. It is a cache: without it, the next read reads the whole
/// list.
pub(crate) fn copy_file(cache_root: &Path, service: &dyn SyncService) -> PathBuf {
    cache_root
        .join("services")
        .join(format!("{}.json", service.id()))
}

/// The copy of the shelves that the last read kept. `None` if there is none, or if it does
/// not read (a copy of another version, a cut file).
pub(crate) fn load_copy(file: &Path) -> Option<RemoteCopy> {
    let bytes = std::fs::read(file).ok()?;
    serde_json::from_slice(&bytes).ok()
}

/// Keeps `copy` for the next read. If the write fails, the old copy goes too: a copy that
/// misses the changes of this read would hide them from the next one, and without a copy
/// the next read reads the whole list.
pub(crate) fn save_copy(file: &Path, copy: &RemoteCopy) {
    let written = file.parent().is_some_and(|folder| {
        ryn_host::config::make_folders(folder, 1).is_ok()
            && serde_json::to_vec(copy)
                .is_ok_and(|bytes| ryn_api::fs_temp::replace(file, &bytes).is_ok())
    });
    if !written {
        let _ = std::fs::remove_file(file);
    }
}

/// The copy after the pushes of `outcomes`: each book that the sync sent to has the state
/// that the push made ([`RemoteCopy::pushed`]).
pub(crate) fn copy_after_pushes(copy: &mut RemoteCopy, outcomes: &[Outcome]) {
    for outcome in outcomes.iter().filter(|o| o.pushed) {
        let Some(done) = &outcome.done else {
            continue;
        };
        if let Some(sent) = &done.to_service {
            copy.pushed(&done.remote_id, &done.title, &sent.after);
        }
    }
}

/// One book to sync: its local state and the remote book, if any.
pub(crate) struct Candidate {
    pub book: BookId,
    pub title: String,
    pub remote_id: Option<String>,
    pub isbn: Option<String>,
    pub local: BookState,
    pub changed_at: Option<Timestamp>,
    pub last_synced: Option<Timestamp>,
    /// The value of each field that the last sync sent or took.
    pub base: Option<ServiceBase>,
    /// The last progress that the app sent to the service.
    pub progress_sent: Option<ServiceProgressSent>,
    /// The account cannot keep the status of the book ([`RemoteCopy::takes_status`]): it never
    /// goes there, and the status there replaces it only if the user ticks that change.
    pub status_stays: bool,
}

impl Candidate {
    /// The candidate for a sync with the account of `copy`. What the last sync kept of another
    /// account does not count: the first sync with this one merges the book. The records stay,
    /// so the other account goes on from them if the user connects it again before that sync.
    pub(crate) fn for_account(mut self, copy: &RemoteCopy) -> Candidate {
        if self.base.as_ref().is_some_and(|b| !b.is_of(&copy.account)) {
            self.base = None;
            self.last_synced = None;
            self.progress_sent = None;
        }
        self.status_stays = self.local.status.is_some_and(|s| !copy.takes_status(s));
        self
    }
}

pub(crate) fn candidates(store: &Store, service: &dyn SyncService) -> ApiResult<Vec<Candidate>> {
    let cache = store.cache();
    let zone = zone(None);
    let mut out = Vec::new();
    for book in cache.all_book_ids().map_err(store_error)? {
        let Some(detail) = cache.book(book, store.blobs()).map_err(store_error)? else {
            continue;
        };
        let Some(state) = cache.reading_state(book).map_err(store_error)? else {
            continue;
        };
        out.push(Candidate {
            book,
            title: detail.row.title.clone(),
            remote_id: detail.identifiers.get(service.identifier_scheme()).cloned(),
            isbn: detail.identifiers.get("isbn").cloned(),
            local: service_state(&state, zone.as_ref()),
            changed_at: state.changed_at,
            last_synced: cache
                .service_synced(book, service.id())
                .map_err(store_error)?,
            base: cache
                .service_base(book, service.id())
                .map_err(store_error)?,
            progress_sent: cache
                .service_progress_sent(book, service.id())
                .map_err(store_error)?,
            status_stays: false,
        });
    }
    Ok(out)
}

/// What a sync knows of the review of a book on the service.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ReviewOnService {
    None,
    /// The review changed last at this time.
    At(Timestamp),
    /// The sync sent the review: it changed now.
    Sent,
}

/// The decided work for one book after the network calls.
pub(crate) struct Outcome {
    pub book: BookId,
    /// The time of the last local change of the book when the sync read it. A later
    /// change makes the outcome stale.
    pub changed_at: Option<Timestamp>,
    pub remote_id: Option<String>,
    pub new_identifier: bool,
    pub pull: Option<(BookState, Option<Timestamp>)>,
    pub pushed: bool,
    /// The base that the book keeps after the sync. `None` if the push failed: the book
    /// keeps its old base, so the next review shows its changes again.
    pub base: Option<ServiceBookState>,
    /// What the sync compared, for the base of a book that it sent and that changed in the
    /// library at the same time ([`base_of_changed_book`]).
    pub compared: Compared,
    /// The sync left out nothing of the book: it gets its time of sync.
    pub complete: bool,
    pub review: ReviewOnService,
    /// What the sync sent and took of the book.
    pub done: Option<ServiceChange>,
}

/// The two sides of a book as the sync compared them, and what its push made of them.
pub(crate) struct Compared {
    /// The library when the sync read it.
    local: ServiceBookState,
    /// The service with each field that the sync sent, and with the whole review if the
    /// service gives its start.
    on_service: ServiceBookState,
    /// The time of the last change on the service before the push. The push moves it.
    remote_updated: Option<Timestamp>,
    /// The fields that the plan takes from the service and that the sync did not send, and a
    /// date read there that the library cannot take yet.
    to_library: Vec<ServiceField>,
}

/// The base of a book that the sync sent and that changed in the library while the sync ran
/// (`state` is the book now). The sync took nothing of it.
///
/// The push moved the last change of the book on the service to a time after the change in
/// the library. With the old base, the plan would see the sent value as a newer change of the
/// service, and replace the change of the user with it. So the base has the value on the
/// service of each field, and what changed here goes there at the next sync. A field on its
/// way into the library keeps the value of the library, and comes at the next sync. If the
/// user changed that field too, and later than the service did, the change goes there.
pub(crate) fn base_of_changed_book(
    compared: &Compared,
    state: &ReadingState,
    zone: &dyn Zone,
) -> ServiceBookState {
    let now = service_state(state, zone).shown();
    let newer = state.changed_at >= compared.remote_updated;
    let mut base = compared.on_service.clone();
    for field in &compared.to_library {
        if !newer || now.same(&compared.local, field) {
            base.take(field, &now);
        }
    }
    base
}

fn has_reading_data(state: &BookState) -> bool {
    state.status.is_some()
        || !state.shelves.is_empty()
        || state.rating.is_some()
        || state.review.is_some()
}

/// A book that the sync planned: its remote book, its plan, and the change that the review
/// shows. A book without a change (`change` is `None`) syncs without a tick.
pub(crate) struct Planned<'a> {
    pub candidate: Candidate,
    pub remote_id: String,
    pub new_identifier: bool,
    pub remote_book: Option<&'a RemoteBook>,
    pub plan: SyncPlan,
    pub change: Option<ServiceChange>,
}

/// The edition on the shelves of each work, for the search of the edition of a book
/// ([`search_edition`]). The plan asks for the works only if a search finds an edition that
/// is on no shelf, and only once.
struct ShelfWorks<'a> {
    remote: &'a [RemoteBook],
    /// The first edition on the shelves of each work, in the order of the shelves.
    by_work: Option<HashMap<String, &'a RemoteBook>>,
}

impl<'a> ShelfWorks<'a> {
    fn new(remote: &'a [RemoteBook]) -> ShelfWorks<'a> {
        ShelfWorks {
            remote,
            by_work: None,
        }
    }

    /// The edition of `work` on the shelves, if any. The work of an edition that the
    /// shelves do not name comes from [`SyncService::work_ids`], in one call for all.
    fn edition_of(
        &mut self,
        service: &dyn SyncService,
        credentials: &Credentials,
        work: &str,
    ) -> Result<Option<&'a RemoteBook>, SyncError> {
        if self.by_work.is_none() {
            let unnamed: Vec<String> = self
                .remote
                .iter()
                .filter(|r| r.work_id.is_none())
                .map(|r| r.remote_id.clone())
                .collect();
            let asked = if unnamed.is_empty() {
                HashMap::new()
            } else {
                service.work_ids(credentials, &unnamed)?
            };
            let mut by_work = HashMap::new();
            for book in self.remote {
                let work = book.work_id.as_ref().or_else(|| asked.get(&book.remote_id));
                if let Some(work) = work {
                    by_work.entry(work.clone()).or_insert(book);
                }
            }
            self.by_work = Some(by_work);
        }
        Ok(self
            .by_work
            .as_ref()
            .and_then(|by_work| by_work.get(work).copied()))
    }
}

/// The remote id of a book without an identifier of the service. If the edition that the
/// search of its ISBN finds is on a shelf of the account, the book links to it. Else the work
/// of that edition ([`SyncService::work_ids`]) is compared with the works of the editions on
/// the shelves, and the book links to the first edition of the same work in the order of the
/// shelves. So the sync adds no second edition of a book that the account has, and the
/// review shows the changes to that edition, not an "Add".
///
/// If no shelf has the work, or the service does not know the work, the edition of the
/// search stays: the service lists the editions of a work only with an extra permission. A
/// review sends at most one request for the work of each searched book, and the requests
/// for the works of the shelves ([`ShelfWorks::edition_of`]) at most once. If a question of
/// the works fails, [`plan_books`] leaves the book out with the fault: without its work, the
/// sync cannot know that no shelf has the book.
fn search_edition(
    service: &dyn SyncService,
    credentials: &Credentials,
    isbn: &str,
    by_id: &HashMap<&str, &RemoteBook>,
    shelf_works: &mut ShelfWorks,
) -> Result<Option<String>, SyncError> {
    let Some(found) = service.find_remote_id(credentials, isbn)? else {
        return Ok(None);
    };
    if by_id.contains_key(found.as_str()) {
        return Ok(Some(found));
    }
    let Some(work) = service
        .work_ids(credentials, std::slice::from_ref(&found))?
        .remove(&found)
    else {
        return Ok(Some(found));
    };
    Ok(Some(
        shelf_works
            .edition_of(service, credentials, &work)?
            .map_or(found, |shelved| shelved.remote_id.clone()),
    ))
}

/// The books that sync: one for each remote id of `found` (the book, its remote id, and
/// whether that id is new to the book). `by_id` gives the books on the shelves of the service.
/// The book that has the identifier of the service wins, then the book whose values the last
/// sync kept, then the book with reading data, then the first one. So the same book wins at
/// each sync. A book that has nothing to send and nothing to take keeps no other book out.
fn syncing_books(
    found: &[(Candidate, String, bool)],
    by_id: &HashMap<&str, &RemoteBook>,
) -> HashSet<BookId> {
    let rank = |(candidate, id, new_identifier): &(Candidate, String, bool)| {
        let no_data = !has_reading_data(&candidate.local);
        let synced = candidate
            .base
            .as_ref()
            .is_some_and(|b| b.state != ServiceBookState::default());
        (
            no_data && !by_id.contains_key(id.as_str()),
            *new_identifier,
            !synced,
            no_data,
        )
    };
    let mut first: HashMap<&str, &(Candidate, String, bool)> = HashMap::new();
    for book in found {
        let best = first.entry(book.1.as_str()).or_insert(book);
        if rank(book) < rank(best) {
            *best = book;
        }
    }
    first.values().map(|(c, _, _)| c.book).collect()
}

/// Plans each book. It holds no library lock, and it sends no change: its only requests
/// are the searches of an ISBN of a book with reading data and without an identifier of the
/// service, and the works of the editions (`search_edition`).
/// `known` gives the remote id of a book without a stored identifier whose change the user
/// ticked: the review searched for its ISBN already.
///
/// Two books of the library can find one remote book: two editions of a work, or two copies.
/// Only one of them syncs with it ([`syncing_books`]), and `left_out` names each other one
/// that has reading data. Else the state of one book would replace the state of the other on
/// the service, and then in the library.
pub(crate) fn plan_books<'a>(
    service: &dyn SyncService,
    credentials: &Credentials,
    candidates: Vec<Candidate>,
    remote: &'a [RemoteBook],
    known: &HashMap<BookId, String>,
    left_out: &mut Vec<ServiceLeftOut>,
) -> Vec<Planned<'a>> {
    let by_id: HashMap<&str, &RemoteBook> =
        remote.iter().map(|r| (r.remote_id.as_str(), r)).collect();
    let by_isbn: HashMap<&str, &RemoteBook> = remote
        .iter()
        .filter_map(|r| r.isbn13.as_deref().map(|i| (i, r)))
        .collect();
    let mut found = Vec::new();
    let mut shelf_works = ShelfWorks::new(remote);
    // The words of an error that stops the searches ([`SyncError::stops_the_sync`]): each
    // later book that needs a search is left out with them, without a request.
    let mut stopped: Option<String> = None;
    for candidate in candidates {
        // The stored identifier of the service is the remote book. It comes from the
        // calibre importer, an edit by the user, a metadata fetch, or an earlier sync.
        // "Add books" keeps no identifier of a reading service from a book file, because
        // a file can name any remote book.
        let mut remote_id = candidate.remote_id.clone();
        let mut new_identifier = false;
        if remote_id.is_none()
            && let Some(isbn) = candidate.isbn.as_deref()
        {
            if let Some(found) = by_isbn.get(isbn) {
                remote_id = Some(found.remote_id.clone());
            } else if let Some(found) = known.get(&candidate.book) {
                remote_id = Some(found.clone());
            } else if let Some(reason) = stopped
                .as_ref()
                .filter(|_| has_reading_data(&candidate.local))
            {
                left_out.push(ServiceLeftOut {
                    book: candidate.book,
                    title: candidate.title.clone(),
                    reason: reason.clone(),
                });
            } else if has_reading_data(&candidate.local) {
                match search_edition(service, credentials, isbn, &by_id, &mut shelf_works) {
                    Ok(found) => remote_id = found,
                    Err(e) => {
                        let reason = sync_words(service.name(), &e);
                        if e.stops_the_sync() {
                            stopped = Some(reason.clone());
                        }
                        left_out.push(ServiceLeftOut {
                            book: candidate.book,
                            title: candidate.title.clone(),
                            reason,
                        });
                    }
                }
            }
            new_identifier = remote_id.is_some();
        }
        if let Some(id) = remote_id {
            found.push((candidate, id, new_identifier));
        }
    }
    let syncing = syncing_books(&found, &by_id);
    let mut planned = Vec::new();
    for (candidate, id, new_identifier) in found {
        if !syncing.contains(&candidate.book) {
            if has_reading_data(&candidate.local) {
                left_out.push(ServiceLeftOut {
                    book: candidate.book,
                    title: candidate.title,
                    reason: text!("core-service-another-book", service = service.name()),
                });
            }
            continue;
        }
        let remote_book = by_id.get(id.as_str()).copied();
        // A book that was on the service at its last sync and is on no shelf there now
        // left the service: the review offers to add it back or to clear it here, each
        // without a tick. A book with an empty base was not on the service.
        let removed = remote_book.is_none()
            && !new_identifier
            && candidate
                .base
                .as_ref()
                .map_or(candidate.last_synced.is_some(), |b| {
                    b.state != ServiceBookState::default()
                });
        let mut plan = ryn_sync::plan(
            &candidate.local,
            candidate.changed_at,
            remote_book,
            candidate.last_synced,
            candidate.base.as_ref().map(|b| &b.state),
        );
        if candidate.status_stays {
            plan.to_service.retain(|f| *f != ServiceField::Status);
        }
        let review_cut = remote_book
            .is_some_and(|r| r.review_cut && !has_whole_review(&candidate, &r.state.shown()));
        let change = change_of(&candidate, &id, remote_book, &plan, removed, review_cut);
        planned.push(Planned {
            candidate,
            remote_id: id,
            new_identifier,
            remote_book,
            plan,
            change,
        });
    }
    planned
}

/// Whether the library or the last sync has the whole of the review of which `there`, the book
/// on the service, gives the start. A review of the library that begins with the start that the
/// last sync kept is no whole one: the user wrote on from that start.
fn has_whole_review(candidate: &Candidate, there: &ServiceBookState) -> bool {
    let same = |state: &ServiceBookState| state.same(there, &ServiceField::Review);
    let longer = |state: &ServiceBookState| {
        !same(state) && state.same_on_service(there, &ServiceField::Review, true)
    };
    match candidate.base.as_ref().map(|b| &b.state) {
        Some(base) if same(base) => false,
        Some(base) if longer(base) => true,
        _ => longer(&candidate.local.shown()),
    }
}

/// The state that a push of `fields` makes on the service: the state there, with the
/// local value of each of `fields`.
fn pushed_state(
    remote_book: Option<&RemoteBook>,
    local: &BookState,
    fields: &[ServiceField],
) -> BookState {
    remote_book
        .map(|r| r.state.clone())
        .unwrap_or_default()
        .with(fields, local)
}

/// The change of a book as the review shows it: what the push sends and what the pull
/// takes, field by field, and the changes that tick together. Each field that the plan
/// moves stands in both directions: the direction that the plan picked starts with a tick,
/// the other one without. Each change of a book that left the service (`removed`) starts
/// without a tick: it can go back to the service, or the library can clear it. A status of
/// the service starts without a tick over a status that the account cannot keep
/// ([`Candidate::status_stays`]), and so does a review over one of which the library does
/// not have the whole (`review_cut`). The date read
/// stands only in a direction that can take it ([`ryn_sync::date_read_goes`]): a status "read"
/// of the service brings its date, also if the plan sends the status of the library.
fn change_of(
    candidate: &Candidate,
    remote_id: &str,
    remote_book: Option<&RemoteBook>,
    plan: &SyncPlan,
    removed: bool,
    review_cut: bool,
) -> Option<ServiceChange> {
    if plan.is_empty() {
        return None;
    }
    let local = &candidate.local;
    let shown = local.shown();
    let mut moved: Vec<ServiceField> = plan.to_service.clone();
    for field in &plan.from_service {
        if !moved.contains(field) {
            moved.push(field.clone());
        }
    }
    // A status goes to the service only if the library has one (`ryn_sync::plan`) and the
    // account can keep it.
    let status_goes = shown.status.is_some() && !candidate.status_stays;
    let to: Vec<ServiceField> = moved
        .iter()
        .filter(|f| **f != ServiceField::Status || status_goes)
        .filter(|f| {
            **f != ServiceField::DateRead
                || ryn_sync::date_read_goes(&shown, shown.status, ServiceDirection::ToService)
        })
        .cloned()
        .collect();
    let from: Vec<ServiceField> = match remote_book {
        // A review that the service can have cut and that is the start of the review of the
        // library is that review (`ryn_api::same_review_on_service`): taking it would cut the
        // review. The plan never picks it.
        Some(r) => {
            let there = r.state.shown();
            let mut from: Vec<ServiceField> = moved
                .iter()
                .filter(|f| **f != ServiceField::DateRead)
                .filter(|f| {
                    **f != ServiceField::Review || !shown.same_on_service(&there, f, r.review_cut)
                })
                .cloned()
                .collect();
            let with_status = moved.contains(&ServiceField::Status);
            let status = if with_status {
                there.status
            } else {
                shown.status
            };
            if (with_status || moved.contains(&ServiceField::DateRead))
                && !shown.same(&there, &ServiceField::DateRead)
                && ryn_sync::date_read_goes(&shown, status, ServiceDirection::FromService)
            {
                from.push(ServiceField::DateRead);
            }
            from
        }
        None if removed => moved.clone(),
        None => Vec::new(),
    };
    let remote_state = remote_book.map(|r| r.state.clone()).unwrap_or_default();
    let to_service = (!to.is_empty()).then(|| ServiceStateChange {
        before: remote_book.map(|r| r.state.shown()),
        after: pushed_state(remote_book, local, &to).shown(),
    });
    let from_service = (!from.is_empty()).then(|| ServiceStateChange {
        before: Some(local.shown()),
        after: local.with(&from, &remote_state).shown(),
    });
    let all = SyncPlan {
        to_service: to.clone(),
        from_service: from.clone(),
    };
    let links = ryn_sync::links(&all, remote_book.is_some());
    // A link starts with a tick only if the plan picked each of its fields.
    let mut unpicked = Vec::new();
    for (direction, fields) in [
        (ServiceDirection::ToService, &to),
        (ServiceDirection::FromService, &from),
    ] {
        let picked = plan.fields(direction);
        let starts_ticked = |f: &ServiceField| {
            let waits = match direction {
                ServiceDirection::ToService => review_cut && *f == ServiceField::Review,
                ServiceDirection::FromService => {
                    candidate.status_stays && *f == ServiceField::Status
                }
            };
            picked.contains(f) && !waits
        };
        for field in fields {
            let link = links
                .iter()
                .find(|l| l.direction == direction && l.fields.contains(field))
                .map_or_else(|| vec![field.clone()], |l| l.fields.clone());
            if removed || !link.iter().all(starts_ticked) {
                unpicked.push((direction, field.clone()));
            }
        }
    }
    Some(ServiceChange {
        book: candidate.book,
        title: candidate.title.clone(),
        remote_id: remote_id.to_owned(),
        to_service,
        from_service,
        remote_updated: remote_book.and_then(|r| r.updated_at),
        links,
        unpicked,
        removed,
    })
}

/// The progress of a planned book on currently-reading, in percent, if it differs from the
/// last progress sent to the service.
fn progress_note(p: &Planned) -> Option<ServiceProgressNote> {
    let local = &p.candidate.local;
    if local.status != Some(ReadingStatus::CurrentlyReading) {
        return None;
    }
    let percent = ryn_api::progress_percent(local.percent_read?);
    let last_sent = p.candidate.progress_sent;
    (last_sent.map(|s| s.percent) != Some(percent)).then(|| ServiceProgressNote {
        book: p.candidate.book,
        title: p.candidate.title.clone(),
        percent,
        last_sent,
    })
}

/// The changes of the review of a sync.
pub(crate) fn preview(planned: &[Planned], left_out: Vec<ServiceLeftOut>) -> ServiceSyncPreview {
    ServiceSyncPreview {
        changes: planned.iter().filter_map(|p| p.change.clone()).collect(),
        left_out,
        progress: planned.iter().filter_map(progress_note).collect(),
    }
}

/// The remote ids of the ticked changes, for [`plan_books`].
pub(crate) fn known_ids(chosen: &[ServiceChange]) -> HashMap<BookId, String> {
    chosen
        .iter()
        .map(|c| (c.book, c.remote_id.clone()))
        .collect()
}

/// The ticked fields of one direction that the sync sends or takes. A ticked field goes
/// only if it changes now as it changed in the review, and only with each field of its
/// link: a link goes whole or stays out. The rest of the ticked fields changed after the
/// review.
pub(crate) fn accepted(
    change: Option<&ServiceChange>,
    ticked: Option<&ServiceChange>,
    direction: ServiceDirection,
) -> (Vec<ServiceField>, Vec<ServiceField>) {
    let ticked_fields = ticked.map(|t| t.fields(direction)).unwrap_or_default();
    let mut accepted = Vec::new();
    if let (Some(change), Some(ticked)) = (change, ticked)
        && let (Some(now), Some(then)) = (change.direction(direction), ticked.direction(direction))
    {
        for field in now.fields() {
            if accepted.contains(&field) {
                continue;
            }
            let link = change.linked(direction, &field);
            let same = link
                .iter()
                .all(|f| ticked_fields.contains(f) && then.same_field(now, f));
            if same {
                accepted.extend(link);
            }
        }
    }
    let changed = ticked_fields
        .into_iter()
        .filter(|f| !accepted.contains(f))
        .collect();
    (accepted, changed)
}

/// Sends the ticked changes. Of a book whose change `chosen` names, each ticked change that
/// is still the same goes, with its link; a ticked change that differs changed after the
/// review and goes into `report.left_out`. A change that `chosen` does not tick stays out,
/// and its book counts in `report.unticked`. Each book keeps a base for its next sync:
/// a change that stayed out shows again. A book without a change syncs: it gets its
/// identifier and its time of sync. It holds no library lock.
pub(crate) fn exchange(
    service: &Arc<dyn SyncService>,
    credentials: &Credentials,
    planned: Vec<Planned>,
    chosen: &[ServiceChange],
    report: &mut ServiceSyncReport,
) -> Vec<Outcome> {
    let mut seen = HashSet::new();
    let mut outcomes = Vec::new();
    // The words of an error that stopped the sync ([`SyncError::stops_the_sync`]).
    let mut stopped: Option<String> = None;
    for p in planned {
        let book = p.candidate.book;
        let ticked = chosen.iter().find(|c| c.book == book);
        if ticked.is_some() {
            seen.insert(book);
        }
        // After a stop, a book sends nothing and takes nothing: it stays as it is, with
        // its old base and its old time of sync. A book with a ticked change is left out
        // with the reason of the stop.
        if let Some(words) = &stopped {
            if let Some(change) = ticked {
                report.errors.push(text!(
                    "core-service-book-error",
                    title = p.candidate.title.as_str(),
                    reason = words.as_str()
                ));
                report.failed.push(ServiceLeftOut {
                    book,
                    title: p.candidate.title.clone(),
                    reason: words.clone(),
                });
                report.left_out.push(ServiceChangeLeftOut {
                    change: change.clone(),
                    reason: ServiceLeftReason::Failed(words.clone()),
                });
            }
            continue;
        }
        let change = p.change.as_ref();
        let (to, to_changed) = accepted(change, ticked, ServiceDirection::ToService);
        let (from, from_changed) = accepted(change, ticked, ServiceDirection::FromService);
        if let Some(left) = ticked.and_then(|t| t.only(&to_changed, &from_changed)) {
            report.left_out.push(ServiceChangeLeftOut {
                change: left,
                reason: ServiceLeftReason::Changed,
            });
        }
        // A change that the user did not tick.
        let unticked = [
            (ServiceDirection::ToService, &to),
            (ServiceDirection::FromService, &from),
        ]
        .into_iter()
        .any(|(direction, _)| {
            // A field that went in the other direction is no change left: both tabs show
            // it.
            let ticked_fields: Vec<ServiceField> = ticked
                .map(|t| {
                    let mut all = t.fields(ServiceDirection::ToService);
                    all.extend(t.fields(ServiceDirection::FromService));
                    all
                })
                .unwrap_or_default();
            p.plan
                .fields(direction)
                .iter()
                .any(|f| !to.contains(f) && !from.contains(f) && !ticked_fields.contains(f))
        });
        if unticked {
            report.unticked += 1;
        }
        // A book of which nothing goes stays as it is: no identifier, no base, no time of
        // sync. The next review plans it the same way.
        if change.is_some() && to.is_empty() && from.is_empty() {
            continue;
        }
        let remote_book = p.remote_book;
        let local = &p.candidate.local;
        let mut pushed = false;
        let mut failed = false;
        let remote_review = remote_book.filter(|r| r.state.review.is_some());
        let mut review = match remote_review.and_then(|r| r.updated_at) {
            Some(at) => ReviewOnService::At(at),
            None => ReviewOnService::None,
        };
        if !to.is_empty() {
            let to_send = pushed_state(remote_book, local, &to);
            match service.push(credentials, &p.remote_id, remote_book, &to_send) {
                Ok(()) => {
                    pushed = true;
                    let before = remote_book.map(|r| (&r.state.review, r.state.review_spoilers));
                    if before != Some((&to_send.review, to_send.review_spoilers)) {
                        review = if to_send.review.is_some() {
                            ReviewOnService::Sent
                        } else {
                            ReviewOnService::None
                        };
                    }
                }
                Err(e) => {
                    let words = sync_words(service.name(), &e);
                    if e.stops_the_sync() {
                        stopped = Some(words.clone());
                    }
                    report.errors.push(text!(
                        "core-service-book-error",
                        title = p.candidate.title.as_str(),
                        reason = words.as_str()
                    ));
                    report.failed.push(ServiceLeftOut {
                        book,
                        title: p.candidate.title.clone(),
                        reason: words.clone(),
                    });
                    if let Some(left) = change.and_then(|c| c.only(&to, &[])) {
                        report.left_out.push(ServiceChangeLeftOut {
                            change: left,
                            reason: ServiceLeftReason::Failed(words),
                        });
                    }
                    failed = true;
                }
            }
        }
        // A book that left the service takes the empty state: the library clears it.
        let pull = (!from.is_empty()).then(|| {
            let remote_state = remote_book.map(|r| r.state.clone()).unwrap_or_default();
            (
                local.with(&from, &remote_state),
                remote_book.and_then(|r| r.updated_at),
            )
        });
        let sent: &[ServiceField] = if pushed { &to } else { &[] };
        let done = change.and_then(|c| c.only(sent, &from));
        // The service keeps the fields as they went.
        let shown = local.shown();
        let mut on_service = remote_book.map(|r| r.state.shown()).unwrap_or_default();
        for field in sent {
            on_service.take(field, &shown);
        }
        // The user did not set the status that the service gives to a new book: with that status
        // in the base, the next sync does not take it as a change there.
        if remote_book.is_none() && on_service.status.is_none() {
            on_service.status = ryn_sync::status_of_new_book(sent);
        }
        // The service gives only the start of a long review. With the start in the base, the next
        // sync would send an unchanged review again. The library has the whole review, or, if a
        // change of the review stays out, the last base has it.
        let whole = if !p.plan.to_service.contains(&ServiceField::Review) {
            Some(&shown)
        } else if sent.contains(&ServiceField::Review) || from.contains(&ServiceField::Review) {
            None
        } else {
            p.candidate.base.as_ref().map(|b| &b.state)
        };
        let cut = remote_book.is_some_and(|r| r.review_cut);
        if let Some(whole) =
            whole.filter(|w| w.same_on_service(&on_service, &ServiceField::Review, cut))
        {
            on_service.take(&ServiceField::Review, whole);
        }
        let mut to_library = p.plan.from_service;
        // A date read that the library cannot take is on its way too: it comes when the book
        // is read (`ryn_sync::date_read_goes`). With that date in the base, the date of the
        // library would look like a change of the user, and go over it.
        if remote_book.is_some()
            && !shown.same(&on_service, &ServiceField::DateRead)
            && !p.plan.to_service.contains(&ServiceField::DateRead)
            && !to_library.contains(&ServiceField::DateRead)
        {
            to_library.push(ServiceField::DateRead);
        }
        to_library.retain(|f| !sent.contains(f));
        // The base: the value on the service, with the local value of each field that
        // went there and of each field that stayed out on its way here. A change that
        // stayed out thus goes the same way at the next sync.
        let base = (!failed).then(|| {
            let mut base = on_service.clone();
            for field in to_library.iter().filter(|f| !from.contains(f)) {
                base.take(field, &shown);
            }
            base
        });
        outcomes.push(Outcome {
            book,
            changed_at: p.candidate.changed_at,
            remote_id: Some(p.remote_id),
            new_identifier: p.new_identifier,
            pull,
            pushed,
            base,
            compared: Compared {
                local: shown,
                on_service,
                remote_updated: remote_book.and_then(|r| r.updated_at),
                to_library,
            },
            complete: !failed && !unticked && to_changed.is_empty() && from_changed.is_empty(),
            review,
            done,
        });
    }
    // A ticked book that is no planned book now: it changed after the review.
    for change in chosen {
        if seen.insert(change.book) {
            report.left_out.push(ServiceChangeLeftOut {
                change: change.clone(),
                reason: ServiceLeftReason::Changed,
            });
        }
    }
    outcomes
}

/// Plans the books and sends every change that the review ticks at the start: the
/// direction that the plan picked. For the unit tests of the plan and the push.
#[cfg(test)]
pub(crate) fn exchange_all(
    service: &Arc<dyn SyncService>,
    credentials: &Credentials,
    candidates: Vec<Candidate>,
    remote: &[RemoteBook],
    errors: &mut Vec<String>,
) -> Vec<Outcome> {
    let mut left_out = Vec::new();
    let planned = plan_books(
        service.as_ref(),
        credentials,
        candidates,
        remote,
        &HashMap::new(),
        &mut left_out,
    );
    let chosen: Vec<ServiceChange> = planned
        .iter()
        .filter_map(|p| p.change.as_ref().and_then(ServiceChange::picked))
        .collect();
    let mut report = ServiceSyncReport::default();
    let outcomes = exchange(service, credentials, planned, &chosen, &mut report);
    errors.extend(left_out.into_iter().map(|l| {
        text!(
            "core-service-book-error",
            title = l.title.as_str(),
            reason = l.reason.as_str()
        )
    }));
    errors.extend(report.errors);
    outcomes
}

/// The record of the base of `book` on `service`.
/// `remote_id` is the book of the service that the base is of.
pub(crate) fn base_event(
    book: BookId,
    service: &str,
    remote_id: Option<&str>,
    base: &ServiceBase,
) -> Event {
    let ServiceBase {
        account,
        state: base,
    } = base;
    Event::ServiceBaseSet {
        book,
        service: service.to_owned(),
        account: account.clone(),
        remote_id: remote_id.map(str::to_owned),
        status: base.status,
        shelves: base.shelves.clone(),
        rating: base.rating,
        review: base.review.clone(),
        review_spoilers: base.review_spoilers,
        read_at: base.read_at,
    }
}

/// The refusal of a progress: at the last sync with the account, the book was not on
/// currently-reading there.
pub(crate) fn not_reading(service: &dyn SyncService) -> ApiError {
    ApiError::invalid(text!(
        "core-service-progress-not-reading",
        service = service.name()
    ))
}

/// The base of `book` on `service`, its id there, and its progress in percent, for "Send
/// progress to Goodreads". Only a book that was on currently-reading on the service at the last
/// sync sends its progress. The caller checks that the base is of the connected account
/// ([`ServiceBase::is_of`]).
pub(crate) fn progress_to_send(
    store: &Store,
    service: &dyn SyncService,
    book: BookId,
) -> ApiResult<(ServiceBase, String, u8)> {
    let cache = store.cache();
    let base = cache
        .service_base(book, service.id())
        .map_err(store_error)?
        .filter(|b| b.state.status == Some(ReadingStatus::CurrentlyReading))
        .ok_or_else(|| not_reading(service))?;
    let detail = cache
        .book(book, store.blobs())
        .map_err(store_error)?
        .ok_or_else(|| ApiError::not_found(text!("core-book-gone")))?;
    let remote_id = detail
        .identifiers
        .get(service.identifier_scheme())
        .cloned()
        .ok_or_else(|| not_reading(service))?;
    let percent = cache
        .reading_state(book)
        .map_err(store_error)?
        .and_then(|s| s.percent_read)
        .map_or(0, ryn_api::progress_percent);
    Ok((base, remote_id, percent))
}

/// The records that make the local book match a pulled state. `zone` gives the day of a
/// local start or finish ([`service_state`]).
pub(crate) fn pull_events(
    book: BookId,
    state: &ReadingState,
    pulled: &BookState,
    remote_updated: Option<Timestamp>,
    now: Timestamp,
    zone: &dyn Zone,
) -> ApiResult<Vec<Event>> {
    let local = service_state(state, zone);
    let mut events = Vec::new();
    let at = remote_updated.unwrap_or(now);
    if pulled.status != local.status {
        // A finished read ends on the date read of the service, or without a day. The time of
        // the last change is no date read: the next sync would send it to the service as one.
        // The service has no date for an abandoned read: it ends with the change.
        let finished = match pulled.status {
            Some(ReadingStatus::Read) => pulled.read_at,
            _ => remote_updated,
        };
        let status_at = match pulled.status {
            Some(ReadingStatus::CurrentlyReading) => pulled.started_at,
            _ => finished,
        }
        .or(remote_updated)
        .unwrap_or(now);
        // A finish gives the pulled rating to the read that it closes.
        events.extend(reading::status_and_rating_events(
            book,
            state,
            pulled.status,
            status_at,
            finished,
            pulled.rating,
            at,
        )?);
    } else if pulled.status == Some(ReadingStatus::Read)
        && pulled.read_at.is_some()
        && pulled.read_at.map(Timestamp::date_string) != local.read_at.map(Timestamp::date_string)
    {
        // Same status, another finish date: correct the last finished read. If that read has no
        // day, it takes only a day that can be its end: a day after the date read here, and not
        // before its start. Another day corrects the read that gave the date read. A book that
        // is read without such a read (a status from calibre) gets its read.
        let read = reading::last_finished_read(state)
            .filter(|read| {
                let start = read.started.map(|at| service_day(zone, at));
                read.finished.is_some()
                    || (pulled.read_at > local.read_at && pulled.read_at >= start)
            })
            .or_else(|| reading::last_dated_read(state))
            .map(|read| (read.number, read.started, read.rating))
            .or_else(|| reading::next_read_number(state).map(|n| (n, None, state.rating)));
        if let Some((read, started, rating)) = read {
            events.push(Event::ReadSet {
                book,
                read,
                started,
                finished: pulled.read_at,
                outcome: ReadOutcome::Finished,
                rating,
            });
        }
    }
    // A remote shelf name that is not a valid shelf here is skipped. The shelves are looked
    // up in sets, so the time grows with the count of the shelves, not with its square.
    let on: HashSet<&str> = state.shelves.iter().map(String::as_str).collect();
    let pulled_shelves: HashSet<&str> = pulled.shelves.iter().map(String::as_str).collect();
    let mut change = |shelf: &str, put_on: bool| {
        if let Ok(shelf) = reading::check_shelf_name(shelf) {
            let has = on.contains(shelf.as_str());
            events.extend(reading::shelf_change(book, shelf, has, put_on));
        }
    };
    for shelf in &pulled.shelves {
        change(shelf, true);
    }
    for shelf in &local.shelves {
        if !pulled_shelves.contains(shelf.as_str()) {
            change(shelf, false);
        }
    }
    if pulled.status == local.status {
        // After a corrected finish date: the rating keeps that date.
        let after = reading::with_reads(state, &events);
        events.extend(reading::rating_events(book, &after, pulled.rating, at)?);
    }
    events.extend(reading::review_events(
        book,
        state,
        pulled.review.clone(),
        at,
    ));
    events.extend(reading::spoiler_events(
        book,
        state,
        pulled.review_spoilers,
        at,
    ));
    Ok(events)
}

/// The record of the date of the last change of the review on `service`, if it differs from
/// the stored one: the date that the service gives, or `now` if the sync sent the review.
pub(crate) fn review_date_event(
    book: BookId,
    service: &str,
    stored: Option<Timestamp>,
    review: ReviewOnService,
    now: Timestamp,
) -> Option<Event> {
    let updated = match review {
        ReviewOnService::None => None,
        ReviewOnService::At(at) => Some(at),
        ReviewOnService::Sent => Some(now),
    };
    (updated != stored).then(|| Event::ServiceReviewUpdated {
        book,
        service: service.to_owned(),
        updated,
    })
}

#[cfg(test)]
#[path = "sync_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "sync_exchange_and_pull_tests.rs"]
mod sync_exchange_and_pull_tests;

#[cfg(test)]
#[path = "sync_review_on_both_sides_tests.rs"]
mod sync_review_on_both_sides_tests;

#[cfg(test)]
#[path = "sync_stored_remote_id_tests.rs"]
mod sync_stored_remote_id_tests;

#[cfg(test)]
#[path = "sync_net_faults_tests.rs"]
mod sync_net_faults_tests;

#[cfg(test)]
#[path = "sync_access_refused_tests.rs"]
mod sync_access_refused_tests;

#[cfg(test)]
#[path = "sync_left_out_fault_tests.rs"]
mod sync_left_out_fault_tests;

#[cfg(test)]
#[path = "sync_same_work_tests.rs"]
mod sync_same_work_tests;
