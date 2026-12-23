//! The state of the connection and of the server, and the requests and the apply methods
//! of their actions.

use std::path::PathBuf;

use ryn_api::{
    ApiResult, BookId, ConnectedMacs, Connection, DeviceOptions, Level, LibraryId, RefusedBook,
    ServerStatus, ShowRequest, Timestamp,
};

use crate::state::ViewState;
use crate::sync::{DeviceOptionsApplied, EreadersChanged, EreadersReloaded};

/// What happens to the files of the queue of URLs to open.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum QueuedFiles {
    /// The queue has no file.
    NoFile,
    /// The files open now.
    Open(Vec<PathBuf>),
    /// The libraries are not loaded: these file URLs go back into the queue.
    Wait(Vec<String>),
}

#[derive(Debug, Clone)]
pub struct ServerState {
    pub connection: Connection,
    pub status: Option<ServerStatus>,
    pub macs: ConnectedMacs,
    /// The level of each request, as the owner chose it before Allow.
    pub request_levels: Vec<(String, Level)>,
    /// The version of the libraries and of the current library at the last check. Another
    /// Mac can change them.
    pub seen_version: Option<SeenVersion>,
    /// The ID of the last page that the menu bar icon asked for (`ServerStatus::show`).
    /// The first status sets it, so an old request does not open a page at launch.
    pub seen_show: Option<u64>,
    /// True once the window loaded the connection: at launch, a connection that must pair
    /// again opens the place where this device pairs.
    pub connection_seen: bool,
}

impl Default for ServerState {
    fn default() -> ServerState {
        ServerState {
            connection: Connection::this_mac(ryn_text::text!("server-this-mac").to_owned()),
            status: None,
            macs: ConnectedMacs::default(),
            request_levels: Vec::new(),
            seen_version: None,
            seen_show: None,
            connection_seen: false,
        }
    }
}

/// The version of the libraries and of the current library at a check
/// (`Backend::version`).
pub type SeenVersion = (Option<LibraryId>, u64);

#[derive(Debug, Clone, PartialEq)]
pub struct ServerLoad {
    pub status: Option<ServerStatus>,
    pub macs: ConnectedMacs,
    pub connection: Connection,
}

/// What a change of the connection means for the front end.
#[derive(Debug, Clone, PartialEq)]
pub struct ConnectionChange {
    pub before: Connection,
    /// The books of another server are other books.
    pub other_server: bool,
    /// The front end loads the libraries: another server, or the same one that can be reached
    /// again.
    pub load_libraries: bool,
}

/// The request of `answer_request`: the answer to a request to pair.
#[derive(Debug, Clone, PartialEq)]
pub struct PairAnswer {
    pub id: String,
    pub at: Timestamp,
    pub allow: bool,
    pub level: Level,
}

/// The request of `answer_access`: the answer to an access request of a paired device.
#[derive(Debug, Clone, PartialEq)]
pub struct AccessAnswer {
    pub id: String,
    pub level: Level,
    pub at: Timestamp,
    pub allow: bool,
}

/// The reply of `answer_access`.
#[derive(Debug, Clone)]
pub struct AccessAnswered {
    pub answer: ApiResult<()>,
    pub macs: ConnectedMacs,
}

/// The request of one check of the server.
#[derive(Debug, Clone, PartialEq)]
pub struct PollRequest {
    /// The check asks the other Mac. If false, the check reads the state that this Mac
    /// knows.
    pub check: bool,
    pub remote: bool,
    /// A Mac that cannot be reached gets the check above, not a call each tick.
    pub away: bool,
    /// The list of the requests to pair shows requests.
    pub asks: bool,
    pub library: Option<LibraryId>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ServerPoll {
    pub connection: Option<Connection>,
    pub status: Option<ServerStatus>,
    pub macs: Option<ConnectedMacs>,
    pub version: Option<SeenVersion>,
    /// The books whose changes from offline the other Mac refused since the last check
    /// (`Backend::take_refused_books`). Empty while the app shows this Mac.
    pub refused: Vec<RefusedBook>,
}

/// The button of the card of a Guest device that asks the other device for the next level.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AskButton {
    pub label: String,
    pub disabled: bool,
}

/// The toast of a book that is not available offline. A book without a known title is
/// "This book".
pub fn not_available_offline(title: Option<&str>) -> String {
    match title {
        Some(title) => ryn_text::text!("server-not-offline", title = title),
        None => ryn_text::text!("server-not-offline-untitled").to_owned(),
    }
}

/// What the version of one check means.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VersionStep {
    /// Nothing changes.
    Ignore,
    /// The state keeps the version.
    Remember,
    /// The front end loads the libraries again, and the detail of `load_detail` if it is
    /// set. After a new version, the state keeps the version, and `load_detail` is the book
    /// that the book screen shows. After refused changes from offline, `load_detail` is the
    /// shown book only if it is one of the refused books
    /// ([`ViewState::apply_refused_books`]).
    Reload { load_detail: Option<BookId> },
}

/// What the front end runs after a change of the connection, in this order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ConnectionFollowUp {
    /// The books of another server are other books: the front end forgets the books of
    /// the selection, and closes their sheets. The same server that can be reached again
    /// has the same books: the selection and a sheet with typed changes stay.
    pub other_server: bool,
    /// The front end loads the libraries.
    pub load_libraries: bool,
    /// The front end tells the other windows the connection. Then, if this is true, it
    /// opens the place where this device pairs (`ServerState::must_open_pairing`).
    pub open_pairing: bool,
}

/// What the front end runs after one check of the server, in this order.
#[derive(Debug, Clone, PartialEq)]
pub struct PollFollowUp {
    pub version: VersionStep,
    pub connection: Option<ConnectionFollowUp>,
    /// The page that the menu bar icon asks for: the front end opens its URLs and comes to
    /// the front.
    pub show: Option<ShowRequest>,
    /// The status or the Macs changed: the front end draws again.
    pub redraw: bool,
}

impl ServerState {
    pub fn request_level(&self, id: &str) -> Level {
        self.request_levels
            .iter()
            .find(|(r, _)| r == id)
            .map_or(Level::OF_A_REQUEST, |(_, level)| *level)
    }

    /// The answer to the request to pair of `id`, with the level that the owner chose.
    pub fn pair_answer(&self, id: String, at: Timestamp, allow: bool) -> PairAnswer {
        let level = self.request_level(&id);
        PairAnswer {
            id,
            at,
            allow,
            level,
        }
    }

    /// The level that this device can ask for, or `None` if no level is higher.
    pub fn ask_for_next_level_request(&self) -> Option<Level> {
        self.connection.effective_level().next()
    }

    /// True if the requests to pair show: this device shows its own libraries, and a
    /// request waits.
    pub fn shows_requests(&self) -> bool {
        !self.macs.requests.is_empty() && !self.connection.shows_another_mac()
    }

    /// "Ask for Read access…" of the card of a Guest device (`BookGuest.dc.html`), or
    /// `None` if no level is higher. `name` is the name of the other device. While the
    /// request waits, the button says so and does nothing. Without a connection, the
    /// button does nothing.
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
                disabled: waiting || !connected,
            })
    }

    /// Takes the status and the Macs of `load_server`. Returns the connection: the front
    /// end sets it after this.
    pub fn apply_load(&mut self, load: ServerLoad) -> Connection {
        self.status = load.status;
        self.macs = load.macs;
        load.connection
    }

    /// Takes a connection. If it did not change, returns `None`, and nothing changes.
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

    /// Takes a connection. If it did not change, returns `None`, and nothing changes. Else
    /// the window has seen the connection.
    pub fn apply_new_connection(&mut self, connection: Connection) -> Option<ConnectionFollowUp> {
        let change = self.apply_connection_change(connection)?;
        let open_pairing = self.must_open_pairing(&change.before, self.connection_seen);
        self.connection_seen = true;
        Some(ConnectionFollowUp {
            other_server: change.other_server,
            load_libraries: change.load_libraries,
            open_pairing,
        })
    }

    /// True if a change to `next` leaves the libraries of another device for the libraries
    /// of this one. A live status says it (`server-showing-this-device-libraries`): only
    /// the name of the switcher changes, and a screen reader hears nothing of it.
    pub fn leaves_another_device(&self, next: &Connection) -> bool {
        self.connection.shows_another_mac() && !next.shows_another_mac()
    }

    /// True if the front end opens the place where this device pairs: this device must pair
    /// again at launch, for a connection that the app restored without the key of the other
    /// Mac, or when the other Mac stops letting this device in. `connection_seen` is true
    /// once the window loaded the connection.
    pub fn must_open_pairing(&self, before: &Connection, connection_seen: bool) -> bool {
        let refused = !connection_seen || before.shows_another_mac();
        self.connection.must_pair() && refused
    }

    /// Takes the status of a check. Returns true if it changed.
    pub fn apply_polled_status(&mut self, status: Option<ServerStatus>) -> bool {
        if status == self.status {
            return false;
        }
        self.status = status;
        true
    }

    /// Takes the Macs of a check. Returns true if they changed.
    pub fn apply_polled_macs(&mut self, macs: ConnectedMacs) -> bool {
        if macs == self.macs {
            return false;
        }
        self.macs = macs;
        true
    }
}

impl ViewState {
    /// The request of one check of the server, at tick `tick` of `tick_seconds` each.
    pub fn poll_request(&self, tick: u64, tick_seconds: u64) -> PollRequest {
        let connection = &self.server.connection;
        PollRequest {
            check: connection.checks_at(tick, tick_seconds),
            remote: connection.shows_another_mac(),
            away: connection.is_unreachable(),
            asks: !self.server.macs.requests.is_empty(),
            library: self.library.current.clone(),
        }
    }

    /// Decides what the version of a check means. Another Mac can change the libraries or
    /// the current library. `waits` is true while a reload must wait for the next check,
    /// for example while a book or the edit sheet is open.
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
        let load_detail = self
            .book
            .selected
            .filter(|_| self.screen == crate::state::Screen::Book);
        VersionStep::Reload { load_detail }
    }

    /// Takes one check of the server. `open` is true while a reader, a comic, or the edit
    /// sheet is open: then, as in a busy window, a reload of the libraries waits for the
    /// next check. `started` is the time at which the window started (`takes_show`). Refused
    /// changes from offline give a toast and a reload ([`ViewState::apply_refused_books`]).
    pub fn apply_poll(&mut self, poll: ServerPoll, open: bool, started: Timestamp) -> PollFollowUp {
        let ServerPoll {
            connection,
            status,
            macs,
            version,
            refused,
        } = poll;
        let version = match version {
            Some(version) => {
                let waits = open || self.notices.pending > 0;
                let step = self.version_step(self.server.seen_version.as_ref(), &version, waits);
                if step != VersionStep::Ignore {
                    self.server.seen_version = Some(version);
                }
                step
            }
            None => VersionStep::Ignore,
        };
        let connection = connection.and_then(|c| self.server.apply_new_connection(c));
        let version = match (version, self.apply_refused_books(&refused)) {
            (VersionStep::Reload { load_detail }, Some(refused)) => VersionStep::Reload {
                load_detail: load_detail.or(refused),
            },
            (_, Some(load_detail)) => VersionStep::Reload { load_detail },
            (step, None) => step,
        };
        let show = status.as_ref().and_then(|status| {
            takes_show(&mut self.server.seen_show, status.show.as_ref(), started).cloned()
        });
        let status_changed = self.server.apply_polled_status(status);
        let macs_changed = self.server.apply_polled_macs(macs.unwrap_or_default());
        PollFollowUp {
            version,
            connection,
            show,
            redraw: status_changed || macs_changed,
        }
    }

    /// Takes the books whose changes from offline the other Mac refused for good, after the
    /// connection of the same check. One error toast names them (`server-offline-refused`,
    /// `LibraryOfflineRefused.dc.html`): every refused book counts, in any library.
    ///
    /// The title of a book is [`RefusedBook::title`], else the title of its row in the list
    /// of the current library, else the title of the detail that the book screen holds. A
    /// book without a known title is not named, but it counts in "and 1 more book". If no
    /// refused book has a known title, the toast counts the books
    /// (`server-offline-refused-untitled`).
    ///
    /// Returns `None` if no refused book is in the current library. Else the front end
    /// loads the list again, and the detail of the returned book: the book that the book
    /// screen shows, if it is a refused book. The reload does not wait for a reader or a
    /// call as a new version does: the refused books come only once.
    pub fn apply_refused_books(&mut self, refused: &[RefusedBook]) -> Option<Option<BookId>> {
        let name = self.server.connection.name.as_str();
        match refused.iter().find_map(|book| self.refused_title(book)) {
            Some(title) => {
                let message = ryn_text::text!(
                    "server-offline-refused",
                    name = name,
                    title = title.as_str(),
                    more = refused.len() - 1
                );
                self.notices.error(message);
            }
            None if !refused.is_empty() => {
                let message = ryn_text::text!(
                    "server-offline-refused-untitled",
                    name = name,
                    count = refused.len()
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
            .filter(|book| self.screen == crate::state::Screen::Book && books.contains(book));
        Some(shown)
    }

    /// The title of a refused book in the toast, or `None` if it is not known
    /// ([`ViewState::apply_refused_books`]).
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

    /// The error of Try Again if the other Mac still cannot be reached. The front end then
    /// sets the connection.
    pub fn apply_try_again(&mut self, connection: &Connection) {
        if connection.is_unreachable() {
            self.notices.error(ryn_text::text!(
                "server-cant-reach",
                name = connection.name.as_str()
            ));
        }
    }

    /// The error of an answer to a request to pair. The front end then loads the requests
    /// again, also when the server refused the answer: another request replaced the shown
    /// one.
    pub fn apply_pair_answer(&mut self, answer: ApiResult<()>) {
        if let Err(error) = answer {
            self.notices.error(error.message);
        }
    }

    /// The error of an answer to an access request, and the requests after it.
    pub fn apply_access_answer(&mut self, reply: AccessAnswered) {
        if let Err(error) = reply.answer {
            self.notices.error(error.message);
        }
        self.server.macs = reply.macs;
    }

    /// The toast of `book` of the list when the other Mac cannot be reached and the book is
    /// not available offline.
    pub fn note_book_away(&mut self, book: BookId) {
        let title = self
            .library
            .rows
            .iter()
            .find(|r| r.id == book)
            .map(|r| r.title.as_str());
        self.notices.info(not_available_offline(title));
    }

    /// Another window changed the libraries: the count of books of each library is old.
    pub fn apply_libraries_changed(&mut self) {
        self.library.library_books.clear();
    }

    /// The request of the e-reader options after another window changed them, or changed
    /// the action when an e-reader connects (Settings › E-readers): the key of the device
    /// that the Sync screen shows. The backend gives the options of a device with a key: its
    /// own, or the defaults of Settings › E-readers if it has none of its own. A device
    /// without a key (before its first sync), or no device, has the defaults. An option
    /// changes no name and no record. It changes the change counts only if it changes what
    /// the device that shows counts with ([`ViewState::apply_ereader_options`]).
    pub fn ereader_options_request(&self) -> Option<String> {
        self.sync.device().and_then(|d| d.key.clone())
    }

    /// Takes the e-reader options of the device of `key` after another window changed
    /// them, or their defaults. A reply for another device than the device that shows now
    /// changes nothing.
    ///
    /// The change counts of the device that shows are old if its options now count
    /// otherwise: "Keep finished books" or the merge option changed
    /// ([`crate::sync::counts_differ`]), its own option or a default that it takes because
    /// it has no options of its own. They are old also if the Sync screen had not loaded
    /// the options of the device: it cannot tell what changed. The front end then loads
    /// the Sync screen again (`actions::load_sync`, whose request makes every earlier load
    /// stale). Another change (the KEPUB option, the action when an e-reader connects, the
    /// options of another device, a default that the device does not take) loads nothing
    /// more.
    pub fn apply_ereader_options(
        &mut self,
        key: Option<&str>,
        options: DeviceOptions,
    ) -> DeviceOptionsApplied {
        let before = self.sync.shown_options();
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

    /// The loads after another window renamed or forgot an e-reader (Settings ›
    /// E-readers). The Sync screen, the device card, and "Your e-readers" load again
    /// everything that they show of the devices: the server's records of the devices (their names), the options of the
    /// device that shows, the change counts, the recent syncs, and the contents of the
    /// device with the library's record of it. Every earlier load of them is stale.
    pub fn ereaders_changed_request(&mut self) -> EreadersChanged {
        let library = self.library.current.clone();
        EreadersChanged {
            load: self.sync.load_request(library.clone()),
            contents: self.sync.device_contents_request(library),
        }
    }

    /// Takes the reply of the loads `asked` after another window renamed or forgot an
    /// e-reader: each part that loaded. A part that the backend could not read keeps what
    /// shows. The reply of a load that a later load made stale changes nothing
    /// ([`crate::sync::SyncState::apply_ereaders_reloaded`]).
    pub fn apply_ereaders_changed(&mut self, asked: &EreadersChanged, reply: EreadersReloaded) {
        self.sync.apply_ereaders_reloaded(asked, reply);
    }

    /// Decides what happens to the files of the queue of URLs to open. A file waits for the
    /// libraries: the rules of a file need them.
    pub fn queued_files(&self, files: Vec<PathBuf>) -> QueuedFiles {
        if files.is_empty() {
            QueuedFiles::NoFile
        } else if self.library.loaded {
            QueuedFiles::Open(files)
        } else {
            QueuedFiles::Wait(files.iter().map(|path| ryn_api::file_url(path)).collect())
        }
    }
}

/// Decides if the page that the menu bar icon asks for opens, and updates `seen`, the ID of
/// the last page. The first status sets `seen`: only a request of the last 10 s before
/// `started` is for this window, for example a page asked for while the app started.
pub fn takes_show<'a>(
    seen: &mut Option<u64>,
    show: Option<&'a ShowRequest>,
    started: Timestamp,
) -> Option<&'a ShowRequest> {
    let id = show.map_or(0, |s| s.id);
    match *seen {
        None => {
            *seen = Some(id);
            let started = started.0 - 10_000;
            if !show.is_some_and(|s| s.at.0 >= started) {
                return None;
            }
        }
        Some(last) if last == id => return None,
        Some(_) => *seen = Some(id),
    }
    show
}

#[cfg(test)]
#[path = "state_device_options_tests.rs"]
mod device_options_tests;

#[cfg(test)]
#[path = "state_refused_tests.rs"]
mod refused_tests;
