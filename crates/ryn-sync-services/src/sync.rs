use ryn_text::text;
use std::collections::{BTreeSet, HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use parking_lot::Mutex;
use ryn_api::{
    ApiError, ApiResult, BookId, ErrorKind, ReadOutcome, ReadingStatus, ServiceBookState,
    ServiceChange, ServiceChangeLeftOut, ServiceDirection, ServiceEdition, ServiceField,
    ServiceLeftOut, ServiceLeftReason, ServiceProgressNote, ServiceProgressSent,
    ServiceStateChange, ServiceSyncPreview, ServiceSyncReport, Timestamp, same_shelf,
};
use ryn_store::{Event, ReadingState, ServiceBase, Store};
use ryn_sync::{
    BookState, Credentials, PendingAuth, RemoteBook, RemoteCopy, SyncError, SyncPlan, SyncService,
};

use ryn_host::reading;
use ryn_host::store::store_error;
use ryn_host::zone::{Zone, read_day, zone};
use ryn_secrets::SecretStore;

/// No message takes the text of [`SyncError`]: the text of a hostile service would read as words of
/// the app.
pub(crate) fn sync_error(service: &str) -> impl Fn(SyncError) -> ApiError + '_ {
    move |error| {
        if let Some(fault) = error.net_fault() {
            return ryn_host::network::web_fault_error(fault);
        }
        let kind = match error {
            SyncError::Status(401 | 403, _) | SyncError::NotConnected => ErrorKind::NotConnected,
            SyncError::NotConfigured(_) => ErrorKind::Invalid,
            // `ErrorKind::Network` is the loss of the server, not of a service.
            SyncError::Network(_)
            | SyncError::Net { .. }
            | SyncError::Status(..)
            | SyncError::Parse(_) => ErrorKind::Other,
        };
        ApiError::new(kind, sync_words(service, &error))
    }
}

pub(crate) fn sync_words(service: &str, error: &SyncError) -> String {
    match error {
        SyncError::Net { fault, .. } => ryn_host::network::net_fault(*fault).message(),
        SyncError::NotConfigured(_) => text!("core-service-needs-key", service = service),
        SyncError::NotConnected => text!("core-connect-account-first", service = service),
        SyncError::Network(_) => text!("core-service-unreachable", service = service),
        SyncError::Status(401 | 403, _) => text!("core-service-access-refused", service = service),
        SyncError::Status(429, _) => text!("core-service-busy", service = service),
        SyncError::Status(..) => text!("core-service-failed", service = service),
        SyncError::Parse(_) => text!("core-service-unreadable", service = service),
    }
}

/// The lock of `pending_auth` stays held for the exchange: a second finish (a second click) waits,
/// then finds the account connected.
pub(crate) fn finish_connect(
    pending_auth: &Mutex<()>,
    secrets: &dyn SecretStore,
    service: &dyn SyncService,
    now: Timestamp,
) -> ApiResult<()> {
    let _turn = pending_auth.lock();
    let key = secret_key(service);
    let Some(pending) = started(secrets, service, now)? else {
        return match unless_lost(secrets.get(&key))? {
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
    secrets.set(&key, &json).map_err(ApiError::other)?;
    // The account is connected: a start that stays for its day is no fault of the finish.
    let _ = secrets.delete(&started_key(service));
    Ok(())
}

/// In milliseconds.
const STARTED_LIFETIME: i64 = 86_400_000;

pub(crate) fn started_key(service: &dyn SyncService) -> String {
    format!("{}.started-connection", service.id())
}

/// The next process that holds the libraries can finish the connection.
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

fn unless_lost(stored: Result<Option<String>, String>) -> ApiResult<Option<String>> {
    match stored {
        Err(error) if ryn_secrets::never_reads(&error) => Ok(None),
        stored => stored.map_err(ApiError::other),
    }
}

fn started(
    secrets: &dyn SecretStore,
    service: &dyn SyncService,
    now: Timestamp,
) -> ApiResult<Option<PendingAuth>> {
    let key = started_key(service);
    let stored = unless_lost(secrets.get(&key))?;
    let kept = stored.and_then(|json| serde_json::from_str::<(Timestamp, PendingAuth)>(&json).ok());
    match kept {
        Some((at, _)) if now.0.saturating_sub(at.0) > STARTED_LIFETIME => {
            secrets.delete(&key).map_err(ApiError::other)?;
            Ok(None)
        }
        kept => Ok(kept.map(|(_, pending)| pending)),
    }
}

pub(crate) fn secret_key(service: &dyn SyncService) -> String {
    format!("{}.credentials", service.id())
}

pub(crate) fn developer_key_secret(service: &dyn SyncService) -> String {
    format!("{}.developer-key", service.id())
}

/// The longest developer key and secret, in bytes each. A key of Goodreads has 20 to 40 characters.
pub(crate) const MAX_DEVELOPER_KEY: usize = 1024;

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

/// A service keeps a date: the day of the reader in the time zone of this computer, at midnight
/// UTC.
pub(crate) fn service_state(state: &ReadingState, zone: &dyn Zone) -> BookState {
    let mut local = book_state(state);
    local.started_at = local.started_at.map(|at| service_day(zone, at));
    local.read_at = local.read_at.map(|at| service_day(zone, at));
    local
}

fn service_day(zone: &dyn Zone, at: Timestamp) -> Timestamp {
    Timestamp(read_day(zone, at).days_from_epoch() * 86_400_000)
}

pub(crate) fn copy_file(cache_root: &Path, service: &dyn SyncService) -> PathBuf {
    cache_root
        .join("services")
        .join(format!("{}.json", service.id()))
}

pub(crate) fn load_copy(file: &Path) -> Option<RemoteCopy> {
    let bytes = std::fs::read(file).ok()?;
    serde_json::from_slice(&bytes).ok()
}

/// If the write fails, the old copy goes too: it would hide the changes of this read from the next
/// one.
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

pub(crate) fn copy_after_pushes(copy: &mut RemoteCopy, outcomes: &[Outcome]) {
    for outcome in outcomes {
        let Some(done) = &outcome.done else {
            continue;
        };
        let Some(sent) = &done.to_service else {
            continue;
        };
        if let Some(to) = &sent.after.edition
            && let Some(from) = sent.before.as_ref().and_then(|b| b.edition.as_ref())
        {
            copy.switched(&from.id, to);
        }
        if outcome.pushed {
            copy.pushed(&outcome.entry_id, &done.title, &sent.after);
        }
    }
}

pub(crate) struct Candidate {
    pub book: BookId,
    pub title: String,
    pub remote_id: Option<String>,
    pub isbn: Option<String>,
    pub local: BookState,
    pub changed_at: Option<Timestamp>,
    pub last_synced: Option<Timestamp>,
    pub base: Option<ServiceBase>,
    pub progress_sent: Option<ServiceProgressSent>,
    pub status_stays: bool,
    pub last_read_has_no_day: bool,
}

impl Candidate {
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

fn last_read_has_no_day(state: &ReadingState) -> bool {
    reading::last_finished_read(state).is_some_and(|r| r.finished.is_none())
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
            last_read_has_no_day: last_read_has_no_day(&state),
        });
    }
    Ok(out)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ReviewOnService {
    None,
    At(Timestamp),
    /// The time is of the whole entry: it dates the review only if no date is stored.
    Unchanged(Timestamp),
    Sent,
}

pub(crate) struct Outcome {
    pub book: BookId,
    pub changed_at: Option<Timestamp>,
    pub remote_id: Option<String>,
    /// The edition that the user has on the service after the sync.
    pub entry_id: String,
    pub new_identifier: bool,
    pub pull: Option<(BookState, Option<Timestamp>)>,
    pub pushed: bool,
    pub base: Option<ServiceBookState>,
    pub compared: Compared,
    pub complete: bool,
    pub review: ReviewOnService,
    pub done: Option<ServiceChange>,
}

pub(crate) struct Compared {
    local: ServiceBookState,
    on_service: ServiceBookState,
    remote_updated: Option<Timestamp>,
    to_library: Vec<ServiceField>,
}

/// The push moved the last change on the service to a time after the change in the library. With
/// the old base, the plan would see the sent value as a newer change of the service, and replace
/// the change of the user with it.
pub(crate) fn base_of_changed_book(
    compared: &Compared,
    state: &ReadingState,
    zone: &dyn Zone,
) -> ServiceBookState {
    let mut now = service_state(state, zone).shown();
    // `plan_books` hid the day of an earlier read: that day is no change of the user.
    if compared.local.read_at.is_none() && last_read_has_no_day(state) {
        now.read_at = None;
    }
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

pub(crate) fn books_with_reading_data(candidates: &[Candidate]) -> HashSet<BookId> {
    candidates
        .iter()
        .filter(|c| has_reading_data(&c.local))
        .map(|c| c.book)
        .collect()
}

pub(crate) struct Planned<'a> {
    pub candidate: Candidate,
    pub remote_id: String,
    pub new_identifier: bool,
    /// It can be another edition of the work than `remote_id`.
    pub remote_book: Option<&'a RemoteBook>,
    pub plan: SyncPlan,
    pub change: Option<ServiceChange>,
    pub to_send: BookState,
}

struct ShelfWorks<'a> {
    remote: &'a [RemoteBook],
    by_work: Option<HashMap<String, &'a RemoteBook>>,
}

impl<'a> ShelfWorks<'a> {
    fn new(remote: &'a [RemoteBook]) -> ShelfWorks<'a> {
        ShelfWorks {
            remote,
            by_work: None,
        }
    }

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

/// The sync adds no second edition of a book that the account has. If a question of the works
/// fails, the book is left out: the sync cannot know that no shelf has it.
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

struct Found<'a> {
    candidate: Candidate,
    remote_id: String,
    new_identifier: bool,
    entry: Option<&'a RemoteBook>,
}

impl Found<'_> {
    fn entry_id(&self) -> &str {
        self.entry.map_or(&self.remote_id, |e| &e.remote_id)
    }

    fn is_another_edition(&self) -> bool {
        self.entry_id() != self.remote_id
    }
}

/// By the edition that the library names.
fn entries_of_other_editions<'a>(
    service: &dyn SyncService,
    credentials: &Credentials,
    candidates: &[Candidate],
    by_id: &HashMap<&str, &'a RemoteBook>,
    shelf_works: &mut ShelfWorks<'a>,
) -> Result<HashMap<String, &'a RemoteBook>, SyncError> {
    let in_library: HashSet<&str> = candidates
        .iter()
        .filter_map(|c| c.remote_id.as_deref())
        .collect();
    let not_there: Vec<String> = candidates
        .iter()
        .filter(|c| asks_for_other_editions(c, by_id))
        .filter_map(|c| c.remote_id.clone())
        .collect();
    let mut entries = HashMap::new();
    if by_id.is_empty() || not_there.is_empty() {
        return Ok(entries);
    }
    for (id, work) in service.work_ids(credentials, &not_there)? {
        if let Some(entry) = shelf_works.edition_of(service, credentials, &work)?
            && !in_library.contains(entry.remote_id.as_str())
        {
            entries.insert(id, entry);
        }
    }
    Ok(entries)
}

fn asks_for_other_editions(candidate: &Candidate, by_id: &HashMap<&str, &RemoteBook>) -> bool {
    has_reading_data(&candidate.local)
        && candidate
            .remote_id
            .as_deref()
            .is_some_and(|id| !by_id.contains_key(id))
}

/// What the review of the sync asked for: the sync does not ask for it again.
#[derive(Default)]
pub(crate) struct Known {
    ids: HashMap<BookId, String>,
    editions: HashMap<String, ServiceEdition>,
}

impl Known {
    pub(crate) fn of(chosen: &[ServiceChange]) -> Known {
        Known {
            ids: chosen
                .iter()
                .map(|c| (c.book, c.remote_id.clone()))
                .collect(),
            editions: chosen
                .iter()
                .filter_map(|c| c.to_service.as_ref()?.after.edition.clone())
                .map(|e| (e.id.clone(), e))
                .collect(),
        }
    }
}

struct EditionSwitch {
    from: ServiceEdition,
    to: ServiceEdition,
    leaves_reads: bool,
    starts_ticked: bool,
}

fn edition_switch(
    service: &dyn SyncService,
    credentials: &Credentials,
    found: &Found,
    known: &Known,
) -> Option<EditionSwitch> {
    let entry = found.entry.filter(|_| found.is_another_edition())?;
    entry.review_id.as_ref()?;
    let id = &found.remote_id;
    let to = known
        .editions
        .get(id)
        .cloned()
        .or_else(|| service.edition(credentials, id).ok().flatten())
        .unwrap_or_else(|| ServiceEdition {
            id: id.clone(),
            title: found.candidate.title.clone(),
            isbn: found.candidate.isbn.clone(),
        });
    let reading = entry.state.status == Some(ReadingStatus::CurrentlyReading);
    // After a sync, the edition on the service is the choice of the user.
    let left_there = found
        .candidate
        .base
        .as_ref()
        .is_some_and(|b| b.state != ServiceBookState::default());
    Some(EditionSwitch {
        from: entry.edition(),
        to,
        leaves_reads: reading || entry.read_count > 0,
        starts_ticked: !reading && entry.read_count <= 1 && !left_there,
    })
}

fn syncing_books(found: &[Found]) -> HashSet<BookId> {
    let rank = |book: &Found| {
        let candidate = &book.candidate;
        let no_data = !has_reading_data(&candidate.local);
        let synced = candidate
            .base
            .as_ref()
            .is_some_and(|b| b.state != ServiceBookState::default());
        (
            no_data && book.entry.is_none(),
            book.new_identifier,
            !synced,
            no_data,
        )
    };
    let mut first: HashMap<&str, &Found> = HashMap::new();
    for book in found {
        let best = first.entry(book.entry_id()).or_insert(book);
        if rank(book) < rank(best) {
            *best = book;
        }
    }
    first.values().map(|f| f.candidate.book).collect()
}

/// By the name in the library. A push with that name would make a second shelf on the service.
fn shelf_spellings(remote: &[RemoteBook]) -> HashMap<String, &str> {
    let there: BTreeSet<&str> = remote
        .iter()
        .flat_map(|r| r.state.shelves.iter().map(String::as_str))
        .collect();
    let mut spellings = HashMap::new();
    for name in there.iter().filter(|name| !name.is_ascii()) {
        if let Ok(here) = reading::check_shelf_name(name)
            && !there.contains(here.as_str())
        {
            spellings.entry(here).or_insert(*name);
        }
    }
    spellings
}

pub(crate) fn plan_books<'a>(
    service: &dyn SyncService,
    credentials: &Credentials,
    candidates: Vec<Candidate>,
    remote: &'a [RemoteBook],
    known: &Known,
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
    let spellings = shelf_spellings(remote);
    let mut stopped: Option<String> = None;
    let mut other_editions = HashMap::new();
    let mut editions_failed: Option<String> = None;
    match entries_of_other_editions(service, credentials, &candidates, &by_id, &mut shelf_works) {
        Ok(entries) => other_editions = entries,
        Err(e) => {
            let reason = sync_words(service.name(), &e);
            if e.stops_the_sync() {
                stopped = Some(reason.clone());
            }
            editions_failed = Some(reason);
        }
    }
    for mut candidate in candidates {
        if let Some(reason) = &editions_failed
            && asks_for_other_editions(&candidate, &by_id)
        {
            left_out.push(ServiceLeftOut {
                book: candidate.book,
                title: candidate.title,
                reason: reason.clone(),
            });
            continue;
        }
        for shelf in &mut candidate.local.shelves {
            if let Some(there) = spellings.get(shelf.as_str()) {
                *shelf = (*there).to_owned();
            }
        }
        let mut remote_id = candidate.remote_id.clone();
        let mut new_identifier = false;
        if remote_id.is_none()
            && let Some(isbn) = candidate.isbn.as_deref()
        {
            if let Some(found) = by_isbn.get(isbn) {
                remote_id = Some(found.remote_id.clone());
            } else if let Some(found) = known.ids.get(&candidate.book) {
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
            let entry = by_id
                .get(id.as_str())
                .or_else(|| other_editions.get(&id))
                .copied();
            found.push(Found {
                candidate,
                remote_id: id,
                new_identifier,
                entry,
            });
        }
    }
    let syncing = syncing_books(&found);
    let mut planned = Vec::new();
    for book in found {
        let switch = syncing
            .contains(&book.candidate.book)
            .then(|| edition_switch(service, credentials, &book, known))
            .flatten();
        let Found {
            mut candidate,
            remote_id: id,
            new_identifier,
            entry: remote_book,
        } = book;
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
        // The day of an earlier read is no new date read for a service without one.
        if candidate.last_read_has_no_day
            && candidate.base.as_ref().is_some_and(|b| {
                b.state.read_at.is_none() || remote_book.is_some_and(|r| r.state.read_at.is_none())
            })
        {
            candidate.local.read_at = None;
        }
        let removed = remote_book.is_none()
            && !new_identifier
            && candidate
                .base
                .as_ref()
                .map_or(candidate.last_synced.is_some(), |b| {
                    b.state != ServiceBookState::default()
                });
        let to_send = state_to_send(&candidate, remote_book);
        let mut plan = ryn_sync::plan(
            &to_send,
            candidate.changed_at,
            remote_book,
            candidate.last_synced,
            candidate.base.as_ref().map(|b| &b.state),
        );
        if candidate.status_stays && to_send.status == candidate.local.status {
            plan.to_service.retain(|f| *f != ServiceField::Status);
        }
        if switch.is_some() {
            plan.to_service.insert(0, ServiceField::Edition);
        }
        let review_cut = remote_book
            .is_some_and(|r| r.review_cut && !has_whole_review(&candidate, &r.state.shown()));
        let change = change_of(
            &candidate,
            &to_send,
            &id,
            remote_book,
            &plan,
            removed,
            review_cut,
            switch.as_ref(),
        );
        planned.push(Planned {
            candidate,
            remote_id: id,
            new_identifier,
            remote_book,
            plan,
            change,
            to_send,
        });
    }
    planned
}

/// The service puts a book with a new rating or review on "read": the change shows that status.
fn state_to_send(candidate: &Candidate, remote_book: Option<&RemoteBook>) -> BookState {
    let mut state = candidate.local.clone();
    if remote_book.is_none()
        && (state.status.is_none() || candidate.status_stays)
        && has_reading_data(&state)
    {
        let sent = ServiceBookState::default().fields_that_differ(&state.shown());
        state.status = ryn_sync::status_of_new_book(&sent).or(state.status);
    }
    state
}

/// A review of the library that begins with the start that the last sync kept is no whole one: the
/// user wrote on from that start.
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

#[allow(clippy::too_many_arguments)]
fn change_of(
    candidate: &Candidate,
    to_send: &BookState,
    remote_id: &str,
    remote_book: Option<&RemoteBook>,
    plan: &SyncPlan,
    removed: bool,
    review_cut: bool,
    switch: Option<&EditionSwitch>,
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
    let status_goes =
        to_send.status.is_some() && !(candidate.status_stays && to_send.status == local.status);
    let to: Vec<ServiceField> = moved
        .iter()
        .filter(|f| **f != ServiceField::Status || status_goes)
        .filter(|f| {
            **f != ServiceField::DateRead
                || ryn_sync::date_read_goes(&shown, to_send.status, ServiceDirection::ToService)
        })
        .cloned()
        .collect();
    let from: Vec<ServiceField> = match remote_book {
        // The service can give only the start of a long review: taking it would cut the review of
        // the library.
        Some(r) => {
            let there = r.state.shown();
            let mut from: Vec<ServiceField> = moved
                .iter()
                .filter(|f| !matches!(f, ServiceField::Edition | ServiceField::DateRead))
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
        None if removed => moved
            .iter()
            .filter(|f| {
                **f != ServiceField::Status || (shown.status.is_some() && !candidate.status_stays)
            })
            .cloned()
            .collect(),
        None => Vec::new(),
    };
    let remote_state = remote_book.map(|r| r.state.clone()).unwrap_or_default();
    let to_service = (!to.is_empty()).then(|| ServiceStateChange {
        before: remote_book.map(|r| ServiceBookState {
            edition: switch.map(|s| s.from.clone()),
            ..r.state.shown()
        }),
        after: ServiceBookState {
            edition: switch.map(|s| s.to.clone()),
            ..pushed_state(remote_book, to_send, &to).shown()
        },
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
    let mut unpicked = Vec::new();
    for (direction, fields) in [
        (ServiceDirection::ToService, &to),
        (ServiceDirection::FromService, &from),
    ] {
        let picked = plan.fields(direction);
        let starts_ticked = |f: &ServiceField| {
            let waits = match direction {
                ServiceDirection::ToService => match f {
                    ServiceField::Edition => switch.is_some_and(|s| !s.starts_ticked),
                    _ => review_cut && *f == ServiceField::Review,
                },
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
        cuts_review: review_cut && to.contains(&ServiceField::Review),
        leaves_reads: switch.is_some_and(|s| s.leaves_reads),
    })
}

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

pub(crate) fn preview(
    planned: &[Planned],
    left_out: Vec<ServiceLeftOut>,
    mut with_data: HashSet<BookId>,
) -> ServiceSyncPreview {
    for book in planned.iter().map(|p| p.candidate.book) {
        with_data.remove(&book);
    }
    for left in &left_out {
        with_data.remove(&left.book);
    }
    ServiceSyncPreview {
        unmatched: with_data.len() as u32,
        changes: planned.iter().filter_map(|p| p.change.clone()).collect(),
        left_out,
        progress: planned.iter().filter_map(progress_note).collect(),
    }
}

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

fn review_is_of_last_sync(p: &Planned) -> bool {
    let (Some(base), Some(remote)) = (&p.candidate.base, p.remote_book) else {
        return false;
    };
    let there = remote.state.shown();
    [ServiceField::Review, ServiceField::Spoilers]
        .iter()
        .all(|f| base.state.same_on_service(&there, f, remote.review_cut))
}

pub(crate) fn exchange(
    service: &Arc<dyn SyncService>,
    credentials: &Credentials,
    planned: Vec<Planned>,
    chosen: &[ServiceChange],
    report: &mut ServiceSyncReport,
) -> Vec<Outcome> {
    let mut seen = HashSet::new();
    let mut outcomes = Vec::new();
    let mut stopped: Option<String> = None;
    for p in planned {
        let book = p.candidate.book;
        let ticked = chosen.iter().find(|c| c.book == book);
        if ticked.is_some() {
            seen.insert(book);
        }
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
        let unticked = [
            (ServiceDirection::ToService, &to),
            (ServiceDirection::FromService, &from),
        ]
        .into_iter()
        .any(|(direction, _)| {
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
        if change.is_some() && to.is_empty() && from.is_empty() {
            continue;
        }
        let remote_book = p.remote_book;
        let local = &p.candidate.local;
        let mut pushed = false;
        let mut failed = false;
        let mut switched = false;
        let mut entry_id = remote_book.map_or_else(|| p.remote_id.clone(), |r| r.remote_id.clone());
        let remote_review = remote_book.filter(|r| r.state.review.is_some());
        let mut review = match remote_review.and_then(|r| r.updated_at) {
            Some(at) if review_is_of_last_sync(&p) => ReviewOnService::Unchanged(at),
            Some(at) => ReviewOnService::At(at),
            None => ReviewOnService::None,
        };
        if !to.is_empty() {
            let to_send = pushed_state(remote_book, &p.to_send, &to);
            let result = match remote_book.filter(|_| to.contains(&ServiceField::Edition)) {
                Some(entry) => service.switch_edition(credentials, entry, &p.remote_id),
                None => Ok(()),
            }
            .and_then(|()| {
                if to.contains(&ServiceField::Edition) {
                    switched = true;
                    entry_id.clone_from(&p.remote_id);
                }
                if to.iter().all(|f| *f == ServiceField::Edition) {
                    return Ok(());
                }
                service.push(credentials, &entry_id, remote_book, &to_send)
            });
            match result {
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
                    let unsent: Vec<ServiceField> = to
                        .iter()
                        .filter(|f| !switched || **f != ServiceField::Edition)
                        .cloned()
                        .collect();
                    if let Some(left) = change.and_then(|c| c.only(&unsent, &[])) {
                        report.left_out.push(ServiceChangeLeftOut {
                            change: left,
                            reason: ServiceLeftReason::Failed(words),
                        });
                    }
                    failed = true;
                }
            }
        }
        let pull = (!from.is_empty()).then(|| {
            let remote_state = remote_book.map(|r| r.state.clone()).unwrap_or_default();
            (
                local.with(&from, &remote_state),
                remote_book.and_then(|r| r.updated_at),
            )
        });
        let sent: &[ServiceField] = if pushed {
            &to
        } else if switched {
            &[ServiceField::Edition]
        } else {
            &[]
        };
        let done = change.and_then(|c| c.only(sent, &from));
        let shown = local.shown();
        let mut on_service = remote_book.map(|r| r.state.shown()).unwrap_or_default();
        let sent_state = p.to_send.shown();
        for field in sent {
            on_service.take(field, &sent_state);
        }
        // The service gives only the start of a long review. With the start in the base, the next
        // sync would send an unchanged review again.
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
        // A date read that the library cannot take yet comes when the book is read. In the base, it
        // would make the date of the library look like a change of the user.
        if remote_book.is_some()
            && !shown.same(&on_service, &ServiceField::DateRead)
            && !p.plan.to_service.contains(&ServiceField::DateRead)
            && !to_library.contains(&ServiceField::DateRead)
        {
            to_library.push(ServiceField::DateRead);
        }
        to_library.retain(|f| !sent.contains(f));
        // A field that stayed out keeps the local value in the base, so its change goes the same
        // way at the next sync.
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
            entry_id,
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
        &Known::default(),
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

pub(crate) fn not_reading(service: &dyn SyncService) -> ApiError {
    ApiError::invalid(text!(
        "core-service-progress-not-reading",
        service = service.name()
    ))
}

/// The caller checks that the base is of the connected account ([`ServiceBase::is_of`]).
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

/// The date read of the service can be of a read before the open one. The time of the last change
/// ends only an open read: the next sync would send it to the service as the date read.
fn pulled_end(
    state: &ReadingState,
    local: &BookState,
    pulled: &BookState,
    remote_updated: Option<Timestamp>,
    zone: &dyn Zone,
) -> Option<Timestamp> {
    let open = reading::current_read(state).filter(|r| r.outcome == ReadOutcome::InProgress);
    let start = open.and_then(|r| r.started);
    let start_day = start.map(|at| service_day(zone, at));
    let change =
        remote_updated.filter(|at| Some(*at) >= start && Some(service_day(zone, *at)) >= start_day);
    if pulled.status != Some(ReadingStatus::Read) {
        // The service has no date for an abandoned read.
        return change;
    }
    let date_read = pulled.shown().read_at?;
    if Some(date_read) > local.read_at && Some(date_read) >= start_day {
        return pulled.read_at;
    }
    change.filter(|_| open.is_some())
}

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
    let mut finished = None;
    if pulled.status != local.status {
        finished = pulled_end(state, &local, pulled, remote_updated, zone);
        let status_at = match pulled.status {
            Some(ReadingStatus::CurrentlyReading) => pulled.started_at,
            _ => finished,
        }
        .or(remote_updated)
        .unwrap_or(now);
        events.extend(reading::status_and_rating_events(
            book,
            state,
            pulled.status,
            status_at,
            finished,
            pulled.rating,
            at,
        )?);
    }
    let date_read = pulled.shown().read_at;
    if pulled.status == Some(ReadingStatus::Read)
        && pulled.status == local.status
        && date_read.is_none()
        && let Some(read) = reading::last_finished_read(state).filter(|r| r.finished.is_some())
    {
        events.push(Event::ReadSet {
            book,
            read: read.number,
            started: read.started,
            finished: None,
            outcome: read.outcome,
            rating: read.rating,
        });
    }
    if pulled.status == Some(ReadingStatus::Read)
        && date_read.is_some()
        && date_read != local.read_at
        && finished != pulled.read_at
    {
        // A last read without a day takes only a day after the date read here: else the old date
        // stays the date read here, and the next sync sends it back.
        let after = reading::with_reads(state, &events);
        let read = reading::last_finished_read(&after)
            .filter(|read| {
                let start = read.started.map(|at| service_day(zone, at));
                read.finished.is_none() && date_read > local.read_at && date_read >= start
            })
            .or_else(|| reading::last_dated_read(state))
            .map(|read| (read.number, read.started, read.rating))
            .or_else(|| reading::next_read_number(&after).map(|n| (n, None, pulled.rating)));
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
    let on: HashSet<&str> = state.shelves.iter().map(String::as_str).collect();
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
        if !pulled.shelves.iter().any(|s| same_shelf(s, shelf)) {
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
        ReviewOnService::Unchanged(at) => stored.or(Some(at)),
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

#[cfg(test)]
#[path = "sync_rating_without_a_status_tests.rs"]
mod sync_rating_without_a_status_tests;
