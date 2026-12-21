use ryn_api::{
    ApiResult, Appearance, BookId, BookQuery, BookRow, Facets, Level, LibraryId, LibraryInfo,
    SortKey,
};

pub use crate::format::*;
pub use crate::import::add_message;
pub use crate::library::card::*;
pub use crate::library::state::*;
pub use crate::notebook::state::{
    ContextDisplay, context_display, first_sense, highlight_rgb, label_drawn, pronunciation_text,
    remove_words_label, word_date,
};
pub use crate::sync::state::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Layout {
    List,
    #[default]
    Grid,
}

/// The place that the window shows. The rail switches between Library, Notebook and
/// Sync; a book opens from the library. Settings is its own window (`crate::settings`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Screen {
    #[default]
    Library,
    Book,
    Notebook,
    Sync,
    /// The 3D library: it fills the window, without the sidebar (`docs/library/3d.md`).
    Library3d,
    /// Reading stats and the years of year in review (`docs/reading/stats.md`).
    Stats,
    /// Library health: the duplicates and the checks (`docs/library/health.md`).
    Health,
    /// The page of a series (`LibrarySeries.dc.html`).
    Series,
}

impl Screen {
    /// The place that the sidebar highlights: a book, the 3D library, and the page of a
    /// series are in Library.
    pub fn sidebar_place(self) -> Screen {
        match self {
            Screen::Book | Screen::Library3d | Screen::Series => Screen::Library,
            other => other,
        }
    }

    /// True if the 3D library stays open while the window shows this screen: the 3D
    /// library itself, and the book screen of a book that the user took out of it.
    pub fn keeps_library_3d(self) -> bool {
        matches!(self, Screen::Library3d | Screen::Book)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum BookTab {
    #[default]
    Overview,
    Highlights,
    Review,
    Details,
    /// The accessibility metadata of the book file (`BookAccessibility.dc.html`,
    /// `BookAccessibilityNone.dc.html`): the last tab, after Details, at each level, also on a
    /// Guest Mac ([`crate::book::tabs`]). Its first line
    /// ([`crate::book::accessibility::lead`]) says that the publisher states the information.
    Accessibility,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum NotebookView {
    #[default]
    Highlights,
    Words,
}

/// The composition of the state of the window: one component for each feature, and the
/// few values that belong to no feature.
#[derive(Debug, Clone, Default)]
pub struct ViewState {
    pub library: crate::library::LibraryState,
    pub book: crate::book::BookState,
    pub series: crate::series::SeriesState,
    pub notebook: crate::notebook::NotebookState,
    pub sync: crate::sync::SyncState,
    pub server: crate::server::ServerState,
    pub notices: Notices,
    pub stats: crate::stats::StatsState,
    pub health: crate::health::HealthState,
    pub selection: crate::many::Selection,
    pub screen: Screen,
    /// True while the book screen shows a book that the user took out in the 3D
    /// library: "‹ Library" goes back to the 3D library.
    pub from_3d: bool,
    /// True while the book screen shows a book that the user opened from Books finished of
    /// Stats: Back and Escape go back to Stats.
    pub from_stats: bool,
    pub appearance: Appearance,
    /// The notices of a new version on Linux, the app first (`docs/platforms/linux.md`, "Updates").
    pub updates: Vec<ryn_api::UpdateNotice>,
    /// The card of the last time that Readwyn closed unexpectedly.
    pub crash: crate::crash::CrashNotice,
    /// The run of "Find better covers", and its review.
    pub find_covers: crate::covers::FindCovers,
    /// The run of "Fetch missing details", and its review.
    pub fetch_details: crate::health::fetch::FetchDetails,
    /// The runs of "Add books" that go on, and the progress of their busy toast.
    pub adding: crate::import::Adding,
    /// The question of a quit while an import from calibre runs in the app.
    pub quit: crate::import::QuitQuestion,
    /// The language and the fonts of the scripts: the offer of a language at the top of the
    /// library and the offer of a font in the reader.
    pub languages: crate::languages::LanguagesState,
}

/// What the window tells the user about its calls: the busy line and the toast.
#[derive(Debug, Clone, Default)]
pub struct Notices {
    pub busy: Option<String>,
    pub message: Option<String>,
    pub is_error: bool,
    /// The number of calls that run now.
    pub pending: usize,
    /// The number of messages that `info` and `error` gave. The adapter of a call compares
    /// it before and after the reply: only a reply that gave a message starts the time of a
    /// new toast. A reply that gave none leaves the toast that shows, and its Undo, as they
    /// are.
    pub given: u64,
    /// The held toasts: each holds a change that has not gone to the backend yet, and
    /// shows over the message toast (`docs/ui/components.md`, "The toast stack").
    pub held: crate::toasts::HeldToasts,
}

impl Notices {
    /// Shows `message` in the message toast. A new message replaces the message that shows.
    pub fn info(&mut self, message: impl Into<String>) {
        self.message = Some(message.into());
        self.is_error = false;
        self.given += 1;
    }

    /// Shows `message` as an error in the message toast, in place of the message that shows.
    pub fn error(&mut self, message: impl Into<String>) {
        self.message = Some(message.into());
        self.is_error = true;
        self.given += 1;
    }
}

/// What the toast shows (`LibraryAdded.dc.html`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Toast {
    pub text: String,
    pub error: bool,
    /// The text is the busy line of a call that runs: the toast has no "Dismiss".
    pub busy: bool,
    /// The text says that something is done: the toast has a check.
    pub checked: bool,
}

/// What the window loads when it goes to a place (`ViewState::screen_loads`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ScreenLoads {
    /// The highlights of the book that the notebook shows, if a book shows.
    pub highlights: bool,
    pub notebook_books: bool,
    /// The words of My Words: a word saved in the reader shows, and the tab counts the
    /// words.
    pub words: bool,
    pub device_contents: bool,
    pub stats: bool,
    pub health: bool,
    /// The 3D library comes back: the book stands on its shelf.
    pub library_3d: bool,
    pub series: bool,
}

/// What the front end runs when the user opens a book of a list
/// (`ViewState::book_open`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BookOpen {
    /// The book is not available offline: the front end says so
    /// (`ServerState::note_book_away`), and the book does not open.
    Away,
    /// The front end opens the book.
    Open,
}

impl crate::book::BookState {
    /// Opens the Review tab with its text in edit.
    pub fn edit_review(&mut self) {
        self.book_tab = BookTab::Review;
        self.editing_review = true;
    }
}

impl ViewState {
    /// Takes the job of a run of "Fetch missing details" or "Find better covers" that
    /// started: the run of its kind starts again, and the job joins the jobs.
    pub fn apply_fetch_started(&mut self, job: ryn_api::Job) {
        crate::health::fetch::apply_fetch_started(
            &mut self.fetch_details,
            &mut self.find_covers,
            &mut self.library.extras.jobs,
            job,
        );
    }

    /// Marks one call as running, and shows `busy` until the call ends.
    pub fn begin_call(&mut self, busy: Option<&str>) {
        if let Some(busy) = busy {
            self.notices.busy = Some(busy.to_owned());
        }
        self.notices.pending += 1;
    }

    /// Ends one call. An error goes to the toast. Returns the value of a call that worked.
    pub fn finish_call<T>(&mut self, shows_busy: bool, result: ApiResult<T>) -> Option<T> {
        self.end_call(shows_busy);
        match result {
            Ok(value) => Some(value),
            Err(error) => {
                self.notices.error(error.message);
                None
            }
        }
    }

    /// Ends one call and leaves its result to the caller: the apply method of an optimistic
    /// change confirms the change or rolls it back, and gives the toast of an error.
    pub fn end_call(&mut self, shows_busy: bool) {
        self.notices.pending = self.notices.pending.saturating_sub(1);
        if shows_busy {
            self.notices.busy = None;
        }
    }

    /// True while a sheet or an alert of a book or of the current library shows: the
    /// sheet "Create audiobook", the alerts of "Remove…" of the book and of its audiobook,
    /// the highlights dialog, the review of a device sync, the review of a sync with a reading
    /// service, the reviews of "Find better covers" and "Fetch missing details", and the
    /// sheets of Library health. A switch of the library closes them (the sheets of Library health with
    /// [`crate::health::HealthState::clear`]).
    pub fn shows_library_sheet(&self) -> bool {
        self.shows_sheet_over_screen() || self.book.highlights.is_some()
    }

    /// True while a sheet or an alert shows over the screen: each of
    /// [`ViewState::shows_library_sheet`] but the highlights of a book, which are a tab of
    /// its page and show on no other screen.
    pub fn shows_sheet_over_screen(&self) -> bool {
        self.book.audiobook_voice.is_some()
            || self.book.confirm_audiobook_removal
            || self.book.confirm_remove
            || self.book.confirm_device_removal.is_some()
            || self.book.confirm_send_again.is_some()
            || self.sync.dialog.is_some()
            || self.sync.service_review.is_some()
            || self.find_covers.reviewing
            || self.fetch_details.reviewing
            || self.health.sheet.is_some()
            || self.health.review.is_some()
    }

    /// Closes each sheet and alert of [`ViewState::shows_library_sheet`]. Their buttons act
    /// on the current library: over the library after a switch, they would act on a book
    /// with the same ID, or with a choice that the user made for another book. A run of
    /// "Find better covers" or "Fetch missing details" keeps what it found: its review
    /// opens again from its library.
    fn close_library_sheets(&mut self) {
        self.book.audiobook_voice = None;
        self.book.confirm_audiobook_removal = false;
        self.book.confirm_remove = false;
        self.book.confirm_device_removal = None;
        self.book.confirm_send_again = None;
        self.book.drop_highlights();
        self.sync.dialog = None;
        self.sync.service_review = None;
        self.find_covers.reviewing = false;
        self.fetch_details.reviewing = false;
    }

    pub fn select_library(&mut self, id: LibraryId) {
        if self.library.current.as_ref() != Some(&id) {
            self.library.current = Some(id);
            // The replies of the changes of the library before are stale.
            self.book
                .unconfirmed
                .keep_library(self.library.current.as_ref());
            self.library.query.filter = Default::default();
            self.library.rows.clear();
            self.library.rows_version += 1;
            self.library.facets = Facets::default();
            self.book.selected = None;
            self.book.detail = None;
            // The files on the devices and the audiobook are of a book of the library before.
            self.book.device_files = Default::default();
            self.book.audiobook = Default::default();
            self.close_library_sheets();
            // The counts, the recent syncs, and the device contents of the Sync screen.
            self.sync.clear_library();
            self.series.name = None;
            self.series.page = None;
            self.series.from_series = false;
            // Book IDs belong to one library.
            self.selection.clear();
            self.health.clear();
            self.notebook.clear_library();
            // The card of year in review is of the library before: it goes at once. The
            // front end loads the card of this library.
            self.stats.card = None;
            if matches!(self.screen, Screen::Book | Screen::Series) {
                self.screen = Screen::Library;
            }
        }
    }

    /// The query of the book list: the sort and the filters, with "Group series" of the
    /// Sort menu. "Only books on" and "Available offline" apply to the rows here, not in
    /// the backend, so they show each book.
    pub fn list_query(&self) -> BookQuery {
        BookQuery {
            group_series: self.appearance.group_series && !self.row_filter_on(),
            ..self.library.query.clone()
        }
    }

    /// The text of the search field changed: the results under the field show while the
    /// text has more than spaces, from the first result.
    pub fn type_search(&mut self, text: &str) {
        self.library.set_search(text);
        self.library.extras.search_open = !text.trim().is_empty();
        self.library.extras.search_index = 0;
    }

    pub fn open_series(&mut self, name: &str) {
        if self.series.name.as_deref() != Some(name) {
            self.series.page = None;
        }
        self.series.name = Some(name.to_owned());
        self.go(Screen::Series);
    }

    pub fn open_book_from_series(&mut self, book: BookId) {
        self.open_book(book);
        self.series.from_series = true;
    }

    pub fn update_notice(&self) -> Option<&ryn_api::UpdateNotice> {
        self.updates.first()
    }

    pub fn level(&self) -> Level {
        self.server.connection.effective_level()
    }

    /// True if the sidebar shows Stats: stats are reading data, and a Guest device does not
    /// see them (`docs/reading/stats.md`).
    pub fn shows_stats(&self) -> bool {
        self.level().sees_stats()
    }

    pub fn is_admin(&self) -> bool {
        self.level().is_admin()
    }

    pub fn can_save(&self) -> bool {
        self.level().can_save()
    }

    /// True if each book opens in private reading: a Guest Mac saves nothing.
    pub fn reads_privately(&self) -> bool {
        self.level().reads_privately()
    }

    /// True if the book screen shows the reading history. A Guest Mac saves no
    /// reading data, so it shows none (`BookGuest.dc.html`).
    pub fn shows_reading_history(&self) -> bool {
        self.can_save()
    }

    pub fn unreachable(&self) -> bool {
        self.server.connection.is_unreachable()
    }

    pub fn book_away(&self, book: BookId) -> bool {
        self.unreachable() && !self.library.offline.contains(&book)
    }

    /// The user opens `book` of a list. A book that is not available offline does not open.
    pub fn book_open(&self, book: BookId) -> BookOpen {
        if self.book_away(book) {
            BookOpen::Away
        } else {
            BookOpen::Open
        }
    }

    /// Goes to a place. A place other than the book screen and the 3D library ends the way
    /// back to the 3D library. An open menu is desk state: the desktop closes it
    /// (`LibraryWindow::nav`).
    pub fn go(&mut self, screen: Screen) {
        self.screen = screen;
        self.book.confirm_remove = false;
        self.book.confirm_device_removal = None;
        self.book.confirm_send_again = None;
        // The book of the menu of a book in a list stays picked only on that list.
        self.book.picked = None;
        if !matches!(screen, Screen::Book | Screen::Library3d) {
            self.from_3d = false;
        }
        if screen != Screen::Book {
            self.series.from_series = false;
            self.leave_stats_book(screen);
        }
    }

    /// What the window loads when it goes to `screen`, or `None` if the window does not go
    /// there: a device that does not see stats does not go to Stats.
    pub fn screen_loads(&self, screen: Screen) -> Option<ScreenLoads> {
        if screen == Screen::Stats && !self.shows_stats() {
            return None;
        }
        let none = ScreenLoads::default();
        Some(match screen {
            Screen::Notebook => ScreenLoads {
                highlights: true,
                notebook_books: true,
                words: true,
                ..none
            },
            Screen::Sync => ScreenLoads {
                device_contents: true,
                ..none
            },
            Screen::Stats => ScreenLoads {
                stats: true,
                ..none
            },
            Screen::Health => ScreenLoads {
                health: true,
                ..none
            },
            Screen::Library3d => ScreenLoads {
                library_3d: true,
                ..none
            },
            Screen::Series => ScreenLoads {
                series: true,
                ..none
            },
            Screen::Library | Screen::Book => none,
        })
    }

    pub fn open_book_from_3d(&mut self, book: BookId) {
        self.open_book(book);
        self.from_3d = true;
    }

    /// The 3D library selects `book` before it opens the book screen or the reader.
    pub fn select_book_from_3d(&mut self, book: BookId) {
        self.book.selected = Some(book);
    }

    /// The 3D library closes. If the window shows the 3D library or a book that came from
    /// it, the library shows. Returns true if the place changed.
    pub fn leave_library_3d(&mut self) -> bool {
        let went = self.screen == Screen::Library3d || self.from_3d;
        if went {
            self.go(Screen::Library);
        }
        self.from_3d = false;
        went
    }

    /// A reader shows: the prepared reader of the 3D library, or the reader of an open
    /// (`OpenReaderStart::Open`, `OpenBookStart::Open`) with the private choice of that
    /// open. A private reading saves nothing. On a Guest Mac every reading is private.
    /// Returns true if the reading is private.
    pub fn apply_prepared_reader(&mut self, private: bool) -> bool {
        let private = private || self.reads_privately();
        self.book.private_reading = private;
        private
    }

    /// True if "Read privately" opens the book of the book screen, or the book of the menu
    /// of a book in the library ([`Self::acts_on_book`]): the book has a file that the
    /// reader reads.
    pub fn can_read_privately(&self) -> bool {
        let readable = self.book.detail.as_ref().is_some_and(|d| d.row.readable);
        self.acts_on_book() && readable
    }

    /// The second line of the library switcher: the progress of an import into the
    /// current library, else the books of the library or the other device.
    pub fn switcher_line(&self) -> String {
        match crate::library::running_import(
            &self.library.extras.jobs,
            self.library.current.as_ref(),
        ) {
            Some(job) => crate::library::import_switcher_line(job),
            None => switcher_line(
                &self.server.connection,
                self.library
                    .loaded
                    .then_some(u64::from(self.library.facets.total)),
                self.library
                    .current
                    .as_ref()
                    .is_some_and(|id| self.library.library_had_books.contains(id)),
            ),
        }
    }

    /// The lines of the row of `library` in the menu of the library switcher: the books,
    /// and on another device the books that are available offline.
    pub fn library_menu_row(&self, library: &LibraryId) -> (String, Option<String>) {
        if !self.server.connection.shows_another_mac() {
            return (self.library.library_line(library), None);
        }
        let on = self.library.current.as_ref() == Some(library);
        let offline = if on {
            self.library.offline.len() as u32
        } else {
            self.library
                .extras
                .library_offline
                .get(library)
                .copied()
                .unwrap_or(0)
        };
        let books = if on && self.library.loaded {
            Some(u64::from(self.library.facets.total))
        } else {
            self.library
                .library_books
                .get(library)
                .map(|&n| u64::from(n))
        };
        let had_books = self.library.library_had_books.contains(library);
        crate::library::remote_library_line(books, had_books, offline)
    }

    /// What the toast shows, or `None` if it does not show. The busy line wins over the
    /// message.
    pub fn toast(&self) -> Option<Toast> {
        let (text, error, busy) = match (&self.notices.busy, &self.notices.message) {
            (Some(busy), _) => (format!("{busy}…"), false, true),
            (None, Some(message)) => (message.clone(), self.notices.is_error, false),
            (None, None) => return None,
        };
        let checked = !busy
            && !error
            && self.library.extras.checked_message.as_deref() == Some(text.as_str());
        Some(Toast {
            text,
            error,
            busy,
            checked,
        })
    }

    pub fn back_target(&self) -> Screen {
        if self.from_3d {
            Screen::Library3d
        } else if self.from_stats && self.shows_stats() {
            Screen::Stats
        } else if self.series.from_series {
            Screen::Series
        } else {
            Screen::Library
        }
    }

    pub fn open_book(&mut self, book: BookId) {
        self.book.selected = Some(book);
        self.book.book_tab = BookTab::Overview;
        self.book.editing_review = false;
        if self.book.detail.as_ref().is_some_and(|d| d.row.id != book) {
            self.book.detail = None;
        }
        self.from_3d = false;
        self.series.from_series = false;
        self.from_stats = false;
        self.go(Screen::Book);
    }

    pub fn filter_count(&self) -> u32 {
        self.library.filter_chips().len() as u32 + u32::from(self.sync.only_on_device)
    }

    pub fn set_libraries(&mut self, libraries: Vec<LibraryInfo>) {
        let keep = self
            .library
            .current
            .as_ref()
            .is_some_and(|id| libraries.iter().any(|l| &l.id == id));
        self.library.libraries = libraries;
        // The current library stays as it is: its screen, its book, and its filters. The
        // window reloads its rows (`reload_libraries`).
        if keep {
            return;
        }
        match self.library.libraries.first().map(|l| l.id.clone()) {
            Some(id) => {
                self.library.current = None;
                self.select_library(id);
            }
            None => {
                self.library.current = None;
                self.sync.clear_library();
                self.stats.card = None;
            }
        }
    }

    pub fn library_with(&mut self, kind: FacetKind, value: &str) {
        self.library.query.filter = ryn_api::Filter::default();
        self.sync.only_on_device = false;
        self.library.toggle_facet(kind, value);
        self.go(Screen::Library);
    }

    /// "Clear all" of the Filter panel and of the chips: every value of the panel and
    /// the books on the device go. The status tab and the search stay.
    pub fn clear_panel_filters(&mut self) {
        let status = self.library.query.filter.status;
        self.library.clear_filters();
        self.library.query.filter.status = status;
        self.sync.only_on_device = false;
    }

    pub fn showing_line(&self) -> String {
        ryn_text::text!(
            "library-showing",
            shown = grouped(self.visible_books()),
            books = books_text(u64::from(self.library.library_total()))
        )
    }

    pub fn can_edit_smart_shelves(&self) -> bool {
        self.can_save() && !self.unreachable()
    }

    /// Shows a list of the library. The books of its pending removals stay out
    /// (`crate::library::removing`). The selection stays after a save, a status, or a shelf:
    /// it keeps only the books that the list still shows.
    pub fn set_rows(&mut self, rows: Vec<BookRow>, mut facets: Facets) {
        let rows = self.rows_without_removed(rows, &mut facets);
        // The set has its size at once: a set that grows leaves freed blocks of each size
        // at each list of a large library.
        let mut listed = std::collections::HashSet::with_capacity(rows.len());
        listed.extend(ryn_api::book_rows(&rows).map(|r| r.id));
        // A book of the page of a series can be outside the filters of the list. So can the
        // book of the book screen: a change of its status, or a book from the 3D library.
        if let Some(selected) = self.book.selected
            && !self.series.from_series
            && self.screen != Screen::Book
            && !listed.contains(&selected)
        {
            self.book.selected = None;
            self.book.detail = None;
        }
        self.selection.retain(|book| listed.contains(&book));
        self.library.rows = rows;
        // A list that the library answered before a change stored it holds the value from
        // before.
        self.book
            .unconfirmed
            .show_in_rows(self.library.current.as_ref(), &mut self.library.rows);
        self.library.rows_version += 1;
        self.library.facets = facets;
        self.library.loaded = true;
    }

    pub fn visible_rows(&self) -> Vec<&BookRow> {
        self.library
            .rows
            .iter()
            .filter(|r| self.row_visible(r.id))
            .collect()
    }

    pub fn visible_books(&self) -> u64 {
        self.visible_rows()
            .iter()
            .map(|r| u64::from(r.book_count()))
            .sum()
    }

    pub fn row_selected(&self, row: &BookRow) -> bool {
        match &row.series_group {
            Some(group) => group.rows.iter().all(|r| self.selection.contains(r.id)),
            None => self.selection.contains(row.id),
        }
    }

    pub fn row_away(&self, row: &BookRow) -> bool {
        match &row.series_group {
            Some(group) => group.rows.iter().all(|r| self.book_away(r.id)),
            None => self.book_away(row.id),
        }
    }

    /// True if "Only books on" or "Available offline" is on: these filters apply to the
    /// rows in the window, not in the backend.
    pub fn row_filter_on(&self) -> bool {
        self.sync.only_on_device || self.library.extras.only_offline
    }

    pub fn row_visible(&self, book: BookId) -> bool {
        (!self.sync.only_on_device || self.sync.on_device(book))
            && (!self.library.extras.only_offline || self.library.offline.contains(&book))
    }

    /// The indices in `library.rows` of the rows that show. `None` if no row filter is
    /// on: every row shows.
    pub fn visible_row_indices(&self) -> Option<Vec<usize>> {
        self.row_filter_on().then(|| {
            self.library
                .rows
                .iter()
                .enumerate()
                .filter(|(_, r)| self.row_visible(r.id))
                .map(|(i, _)| i)
                .collect()
        })
    }

    /// True if the window shows the first-run screen (`Welcome.dc.html`): there is no
    /// library, or the library shows, the current library has no books, no search or filter
    /// is on, and no import brings books.
    pub fn shows_welcome(&self) -> bool {
        if self.library.libraries.is_empty() {
            return true;
        }
        self.screen == Screen::Library
            && self.library.loaded
            && self.library.current.is_some()
            && self.library.rows.is_empty()
            && self.library.facets.total == 0
            && self.library.query.filter == ryn_api::Filter::default()
            && !self.unreachable()
            && crate::library::running_import(
                &self.library.extras.jobs,
                self.library.current.as_ref(),
            )
            .is_none()
    }

    /// Books came in: the library shows every book, newest first, and the toast with a
    /// check says what came in (`LibraryAdded.dc.html`).
    pub fn show_added(&mut self, books: Vec<BookId>, message: String) {
        // A second add keeps the sort of the user from before the first.
        let sort_before = match &self.library.extras.added {
            Some(added) if self.library.query == added.query => added.sort_before,
            _ => (self.library.query.sort, self.library.query.descending),
        };
        self.library.query.filter = Default::default();
        self.library.query.sort = SortKey::DateAdded;
        self.library.query.descending = true;
        self.sync.only_on_device = false;
        self.library.extras.added = Some(crate::library::Added {
            books,
            query: self.library.query.clone(),
            message: message.clone(),
            sort_before,
        });
        self.checked(message);
    }

    /// A toast with a check: something is done (`LibraryAdded.dc.html`,
    /// `SyncDone.dc.html`).
    pub fn checked(&mut self, message: String) {
        self.library.extras.checked_message = Some(message.clone());
        self.notices.info(message);
    }

    pub fn just_added(&self) -> Option<&[BookId]> {
        let added = self.library.extras.added.as_ref()?;
        let toast = self.notices.message.as_ref() == Some(&added.message);
        (toast
            && !self.notices.is_error
            && added.query == self.library.query
            && !self.sync.only_on_device)
            .then_some(added.books.as_slice())
    }

    /// Ends the added view once it no longer shows: its toast went, or the user changed
    /// the tab, the search, a filter, or the sort. The sort of the user from before the
    /// add comes back, unless the user chose a sort. True if the sort changed.
    pub fn end_added(&mut self) -> bool {
        if self.just_added().is_some() {
            return false;
        }
        let Some(added) = self.library.extras.added.take() else {
            return false;
        };
        let query = &mut self.library.query;
        let unchanged =
            query.sort == added.query.sort && query.descending == added.query.descending;
        let (sort, descending) = added.sort_before;
        if !unchanged || (sort, descending) == (query.sort, query.descending) {
            return false;
        }
        query.sort = sort;
        query.descending = descending;
        true
    }

    /// True if a book of `row` came in with the last add: its tile keeps an accent ring
    /// (`.tile.new`).
    pub fn row_is_new(&self, row: &BookRow) -> bool {
        self.just_added().is_some_and(|books| {
            let ids = row.book_ids();
            books.iter().any(|b| ids.contains(b))
        })
    }
}

#[cfg(test)]
#[path = "state_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "state_server_tests.rs"]
mod server_tests;

#[cfg(test)]
#[path = "state_shell_tests.rs"]
mod shell_tests;

#[cfg(test)]
#[path = "state_rows_tests.rs"]
mod rows_tests;

#[cfg(test)]
#[path = "state_book_screen_refresh_tests.rs"]
mod book_screen_refresh_tests;
