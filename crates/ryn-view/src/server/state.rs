use std::path::PathBuf;

use ryn_api::{
    ApiResult, BookId, Computer, ConnectedMacs, Connection, DeviceOptions, Level, LibraryId,
    LinkState, RefusedBook, RefusedNote, ServerStatus, ShowRequest, Timestamp,
};

use crate::library::QueueFound;
use crate::server::refused_notes::RefusedNotes;
use crate::state::{Screen, ViewState};
use crate::sync::{DeviceOptionsApplied, EreadersChanged, EreadersReloaded};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum QueuedFiles {
    NoFile,
    Open(Vec<PathBuf>),
    Wait(Vec<String>),
}

#[derive(Debug, Clone)]
pub struct ServerState {
    pub connection: Connection,
    pub connection_unread: Option<String>,
    pub status: Option<ServerStatus>,
    pub macs: ConnectedMacs,
    pub request_levels: Vec<(String, Level)>,
    pub seen_version: Option<SeenVersion>,
    pub seen_show: Option<u64>,
    pub connection_seen: bool,
    pub refused_notes: RefusedNotes,
}

impl Default for ServerState {
    fn default() -> ServerState {
        ServerState {
            connection: Connection::this_mac(ryn_text::text!("server-this-mac").to_owned()),
            connection_unread: None,
            status: None,
            macs: ConnectedMacs::default(),
            request_levels: Vec::new(),
            seen_version: None,
            seen_show: None,
            connection_seen: false,
            refused_notes: RefusedNotes::default(),
        }
    }
}

pub type SeenVersion = (Option<LibraryId>, u64);

#[derive(Debug, Clone, PartialEq)]
pub struct ServerLoad {
    pub status: Option<ServerStatus>,
    pub macs: ConnectedMacs,
    pub connection: Connection,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ConnectionChange {
    pub before: Connection,
    pub other_server: bool,
    pub load_libraries: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct PairAnswer {
    pub id: String,
    pub at: Timestamp,
    pub allow: bool,
    pub level: Level,
}

#[derive(Debug, Clone, PartialEq)]
pub struct AccessAnswer {
    pub id: String,
    pub level: Level,
    pub at: Timestamp,
    pub allow: bool,
}

#[derive(Debug, Clone)]
pub struct AccessAnswered {
    pub answer: ApiResult<()>,
    pub macs: ConnectedMacs,
}

#[derive(Debug, Clone, PartialEq)]
pub struct PollRequest {
    pub check: bool,
    pub remote: bool,
    pub away: bool,
    pub asks: bool,
    pub words: bool,
    pub library: Option<LibraryId>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ServerPoll {
    pub connection: Option<Connection>,
    pub status: Option<ServerStatus>,
    pub macs: Option<ConnectedMacs>,
    pub version: Option<SeenVersion>,
    pub gone: Option<LibraryId>,
    pub refused: Vec<RefusedBook>,
    /// `None`: they do not read now.
    pub refused_notes: Option<Vec<RefusedNote>>,
    pub dictionaries: Option<Vec<String>>,
    pub pending: Option<QueueFound>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct TriedAgain {
    pub connection: Connection,
    pub pending: Option<QueueFound>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AskButton {
    pub label: String,
    pub disabled: bool,
}

pub fn not_available_offline(title: Option<&str>) -> String {
    match title {
        Some(title) => ryn_text::text!("server-not-offline", title = title),
        None => ryn_text::text!("server-not-offline-untitled").to_owned(),
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VersionStep {
    Ignore,
    Remember,
    Reload { load_detail: Option<BookId> },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ConnectionFollowUp {
    pub other_server: bool,
    pub load_libraries: bool,
    pub load_list: bool,
    pub open_pairing: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct PollFollowUp {
    pub version: VersionStep,
    pub connection: Option<ConnectionFollowUp>,
    pub shows: Vec<ShowRequest>,
    pub load_words: bool,
    pub redraw: bool,
}

impl ServerState {
    pub fn request_level(&self, id: &str) -> Level {
        self.request_levels
            .iter()
            .find(|(r, _)| r == id)
            .map_or(Level::OF_A_REQUEST, |(_, level)| *level)
    }

    pub fn pair_answer(&self, id: String, at: Timestamp, allow: bool) -> PairAnswer {
        let level = self.request_level(&id);
        PairAnswer {
            id,
            at,
            allow,
            level,
        }
    }

    pub fn ask_for_next_level_request(&self) -> Option<Level> {
        self.ask_is_on(!self.connection.is_unreachable())
            .then(|| self.connection.effective_level().next())
            .flatten()
    }

    fn ask_is_on(&self, connected: bool) -> bool {
        connected && self.connection.asked_for.is_none()
    }

    pub fn has_waiting_requests(&self) -> bool {
        self.status
            .as_ref()
            .is_some_and(|status| status.waiting_requests() > 0)
            || !self.macs.requests.is_empty()
            || !self.macs.access_requests.is_empty()
    }

    pub fn shows_requests(&self) -> bool {
        !self.macs.requests.is_empty() && !self.connection.shows_another_mac()
    }

    pub fn ask_button(&self, name: &str, connected: bool) -> Option<AskButton> {
        let waiting = self.connection.asked_for.is_some();
        self.connection
            .effective_level()
            .ask_for_next()
            .map(|label| AskButton {
                label: if waiting {
                    ryn_text::text!("server-waiting-for", name = name)
                } else {
                    label
                },
                disabled: !self.ask_is_on(connected),
            })
    }

    pub fn apply_load(&mut self, load: ServerLoad) -> Connection {
        self.status = load.status;
        self.macs = load.macs;
        load.connection
    }

    pub fn computer(&self) -> Computer {
        Computer::from(&self.connection)
    }

    pub fn apply_connection_change(&mut self, connection: Connection) -> Option<ConnectionChange> {
        if connection == self.connection {
            return None;
        }
        let before = std::mem::replace(&mut self.connection, connection);
        let other_server = self.connection.is_other_server_than(&before);
        let load_libraries = other_server || self.connection.is_back_since(&before);
        Some(ConnectionChange {
            before,
            other_server,
            load_libraries,
        })
    }

    pub fn apply_new_connection(&mut self, connection: Connection) -> Option<ConnectionFollowUp> {
        let change = self.apply_connection_change(connection)?;
        let open_pairing = self.must_open_pairing(&change.before, self.connection_seen);
        self.connection_seen = true;
        Some(ConnectionFollowUp {
            other_server: change.other_server,
            load_libraries: change.load_libraries,
            load_list: self.connection.is_unreachable() && !change.before.is_unreachable(),
            open_pairing,
        })
    }

    pub fn leaves_another_device(&self, next: &Connection) -> bool {
        self.connection.shows_another_mac() && !next.shows_another_mac()
    }

    pub fn must_open_pairing(&self, before: &Connection, connection_seen: bool) -> bool {
        let refused = !connection_seen || before.shows_another_mac();
        self.connection.must_pair() && refused
    }

    pub fn apply_polled_status(&mut self, status: Option<ServerStatus>) -> bool {
        if status == self.status {
            return false;
        }
        self.status = status;
        true
    }

    pub fn apply_polled_macs(&mut self, macs: ConnectedMacs) -> bool {
        if macs == self.macs {
            return false;
        }
        self.macs = macs;
        true
    }
}

impl ViewState {
    pub fn apply_new_connection(&mut self, connection: Connection) -> Option<ConnectionFollowUp> {
        let saw = self.sees();
        let follow_up = self.server.apply_new_connection(connection)?;
        let sees_other = self.sees() != saw;
        let had_status = self.library.query.filter.status.is_some();
        self.drop_hidden_status_filter();
        if follow_up.other_server {
            self.forget_jobs_of_server();
        }
        self.end_only_offline();
        if self.screen == Screen::BookSources && !self.is_admin() {
            self.go(Screen::Library);
        }
        Some(ConnectionFollowUp {
            load_list: sees_other || (follow_up.load_list && had_status),
            ..follow_up
        })
    }

    pub fn poll_request(&self, tick: u64, tick_seconds: u64) -> PollRequest {
        let connection = &self.server.connection;
        // This check can switch the server, and a held change belongs to the server of now.
        let switch_waits = connection.state == LinkState::Waiting && !self.notices.held.is_empty();
        PollRequest {
            check: !switch_waits && connection.checks_at(tick, tick_seconds),
            remote: connection.shows_another_mac(),
            away: connection.is_unreachable(),
            asks: self.server.has_waiting_requests(),
            words: self.screen == Screen::Notebook
                && self.notebook_view() == crate::state::NotebookView::Words,
            library: self.library.current.clone(),
        }
    }

    pub fn version_step(
        &self,
        seen: Option<&SeenVersion>,
        version: &SeenVersion,
        waits: bool,
    ) -> VersionStep {
        if version.0 != self.library.current {
            return VersionStep::Ignore;
        }
        let Some(seen) = seen else {
            return VersionStep::Remember;
        };
        if seen == version {
            return VersionStep::Ignore;
        }
        if seen.0 != version.0 {
            return VersionStep::Remember;
        }
        if waits {
            return VersionStep::Ignore;
        }
        let load_detail = self.book.selected.filter(|_| self.screen == Screen::Book);
        VersionStep::Reload { load_detail }
    }

    pub fn apply_poll(&mut self, poll: ServerPoll, open: bool, started: Timestamp) -> PollFollowUp {
        let ServerPoll {
            connection,
            status,
            macs,
            version,
            gone,
            refused,
            refused_notes,
            dictionaries,
            pending,
        } = poll;
        let waits = open || self.notices.pending > 0;
        let version = match version {
            Some(version) => {
                let step = self.version_step(self.server.seen_version.as_ref(), &version, waits);
                if step != VersionStep::Ignore {
                    self.server.seen_version = Some(version);
                }
                step
            }
            None if gone.is_some() && gone == self.library.current && !waits => {
                VersionStep::Reload { load_detail: None }
            }
            None => VersionStep::Ignore,
        };
        let reads_again = connection.is_some() && self.connection_reads_again();
        let connection = connection.and_then(|c| self.apply_new_connection(c));
        let version = match (version, self.apply_refused_books(&refused)) {
            (VersionStep::Ignore, None) if reads_again => VersionStep::Reload { load_detail: None },
            (VersionStep::Reload { load_detail }, Some(refused)) => VersionStep::Reload {
                load_detail: load_detail.or(refused),
            },
            (_, Some(load_detail)) => VersionStep::Reload { load_detail },
            (step, None) => step,
        };
        let shows = status.as_ref().map_or_else(Vec::new, |status| {
            takes_shows(&mut self.server.seen_show, status, started)
        });
        let status_changed = self.server.apply_polled_status(status);
        let macs_changed = self.server.apply_polled_macs(macs.unwrap_or_default());
        let pending_changed =
            pending.is_some_and(|pending| self.library.extras.apply_queue(pending));
        let notes_changed =
            refused_notes.is_some_and(|notes| self.server.refused_notes.apply_polled(notes));
        PollFollowUp {
            version,
            connection,
            shows,
            load_words: dictionaries
                .is_some_and(|ready| self.notebook.apply_polled_dictionaries(ready)),
            redraw: status_changed || macs_changed || pending_changed || notes_changed,
        }
    }

    /// This reload never waits, unlike the reload of a new version: the refused books come only
    /// once.
    /// `None`: no reload. `Some(None)`: reload the list, and no detail.
    pub fn apply_refused_books(&mut self, refused: &[RefusedBook]) -> Option<Option<BookId>> {
        let name = self.server.connection.name.as_str();
        let named: Vec<&RefusedBook> = refused.iter().filter(|book| !book.only_notes).collect();
        match named.iter().find_map(|book| self.refused_title(book)) {
            Some(title) => {
                let message = ryn_text::text!(
                    "server-offline-refused",
                    name = name,
                    title = title.as_str(),
                    more = named.len() - 1
                );
                self.notices.error(message);
            }
            None if !named.is_empty() => {
                let message = ryn_text::text!(
                    "server-offline-refused-untitled",
                    name = name,
                    count = named.len()
                );
                self.notices.error(message);
            }
            None => {}
        }
        let current = self.library.current.as_ref()?;
        let books: Vec<BookId> = refused
            .iter()
            .filter(|book| &book.library == current)
            .map(|book| book.book)
            .collect();
        if books.is_empty() {
            return None;
        }
        let shown = self
            .book
            .selected
            .filter(|book| self.screen == Screen::Book && books.contains(book));
        Some(shown)
    }

    fn refused_title(&self, book: &RefusedBook) -> Option<String> {
        let known = |title: &&str| !title.is_empty();
        if let Some(title) = book.title.as_deref().filter(known) {
            return Some(title.to_owned());
        }
        if self.library.current.as_ref() != Some(&book.library) {
            return None;
        }
        ryn_api::book_rows(&self.library.rows)
            .find(|row| row.id == book.book)
            .map(|row| row.title.as_str())
            .or_else(|| {
                self.book
                    .detail
                    .as_ref()
                    .filter(|detail| detail.row.id == book.book)
                    .map(|detail| detail.row.title.as_str())
            })
            .filter(known)
            .map(str::to_owned)
    }

    pub fn apply_try_again(&mut self, tried: TriedAgain) -> Connection {
        let TriedAgain {
            connection,
            pending,
        } = tried;
        if let Some(pending) = pending {
            self.library.extras.apply_queue(pending);
        }
        if connection.is_unreachable() {
            self.notices.error(ryn_text::text!(
                "server-cant-reach",
                name = connection.name.as_str()
            ));
        }
        connection
    }

    pub fn apply_pair_answer(&mut self, answer: ApiResult<()>) {
        if let Err(error) = answer {
            self.notices.failure(error, |reason| {
                ryn_text::text!("server-request-not-answered", reason = reason)
            });
        }
    }

    pub fn apply_access_answer(&mut self, reply: AccessAnswered) {
        if let Err(error) = reply.answer {
            self.notices.failure(error, |reason| {
                ryn_text::text!("server-request-not-answered", reason = reason)
            });
        }
        self.server.macs = reply.macs;
    }

    pub fn note_book_away(&mut self, book: BookId) {
        let title = self
            .library
            .rows
            .iter()
            .find(|r| r.id == book)
            .map(|r| r.title.as_str());
        self.notices.info(not_available_offline(title));
    }

    pub fn apply_libraries_changed(&mut self) {
        self.library.library_books.clear();
    }

    pub fn ereader_options_request(&self) -> Option<String> {
        self.sync.device().and_then(|d| d.key.clone())
    }

    pub fn apply_ereader_options(
        &mut self,
        key: Option<&str>,
        options: DeviceOptions,
    ) -> DeviceOptionsApplied {
        let before = self.sync.shown_options().and(self.sync.stored_options);
        if !self.sync.apply_options_of(key, options) {
            return DeviceOptionsApplied { load_sync: false };
        }
        let counted =
            self.library.current.is_some() && self.sync.device().is_some_and(|d| d.readable());
        DeviceOptionsApplied {
            load_sync: counted
                && before.is_none_or(|before| crate::sync::counts_differ(before, options)),
        }
    }

    pub fn ereaders_changed_request(&mut self) -> EreadersChanged {
        let library = self.library.current.clone();
        EreadersChanged {
            load: self.sync.load_request(library.clone()),
            contents: self.sync.device_contents_request(library),
        }
    }

    pub fn apply_ereaders_changed(&mut self, asked: &EreadersChanged, reply: EreadersReloaded) {
        self.sync.apply_ereaders_reloaded(asked, reply);
    }

    pub fn queued_files(&self, files: Vec<PathBuf>) -> QueuedFiles {
        if files.is_empty() {
            QueuedFiles::NoFile
        } else if self.library.first_list_came {
            QueuedFiles::Open(files)
        } else {
            QueuedFiles::Wait(files.iter().map(|path| ryn_api::file_url(path)).collect())
        }
    }
}

/// A request of the last 10 s before `started` counts: the user asked for the page while the app
/// started.
pub fn takes_shows(
    seen: &mut Option<u64>,
    status: &ServerStatus,
    started: Timestamp,
) -> Vec<ShowRequest> {
    let newest = status.show.as_ref().map_or(0, |s| s.id);
    let last = seen.replace(newest);
    let is_new = |show: &&ShowRequest| match last {
        None => show.at.0 >= started.0 - 10_000,
        // A server that started again counts from 1.
        Some(last) => show.id > last || newest < last,
    };
    let shows = status.earlier_shows.iter().chain(&status.show);
    shows.filter(is_new).cloned().collect()
}

#[cfg(test)]
#[path = "state_device_options_tests.rs"]
mod device_options_tests;

#[cfg(test)]
#[path = "state_counts_after_a_choice_tests.rs"]
mod counts_after_a_choice_tests;

#[cfg(test)]
#[path = "state_refused_tests.rs"]
mod refused_tests;
