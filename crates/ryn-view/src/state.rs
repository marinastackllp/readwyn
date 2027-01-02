use std::collections::HashMap;

use ryn_api::{
    ApiError, ApiResult, Appearance, BookId, BookQuery, BookRow, Facets, Level, LibraryId,
    LibraryInfo, SortKey,
};

use crate::failure::{Place, Step, Try};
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

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Screen {
    #[default]
    Library,
    Book,
    Notebook,
    Sync,
    Library3d,
    Stats,
    Health,
    Series,
    BookSources,
}

impl Screen {
    pub fn sidebar_place(self) -> Screen {
        match self {
            Screen::Book | Screen::Library3d | Screen::Series | Screen::BookSources => {
                Screen::Library
            }
            other => other,
        }
    }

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
    Accessibility,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum NotebookView {
    #[default]
    Highlights,
    Words,
}

#[derive(Debug, Clone, Default)]
pub struct ViewState {
    pub library: crate::library::LibraryState,
    pub book: crate::book::BookState,
    pub series: crate::series::SeriesState,
    pub book_sources: crate::book_sources::BookSourcesState,
    pub notebook: crate::notebook::NotebookState,
    pub sync: crate::sync::SyncState,
    pub server: crate::server::ServerState,
    pub notices: Notices,
    pub stats: crate::stats::StatsState,
    pub health: crate::health::HealthState,
    pub undos: crate::undos::Undos,
    pub selection: crate::many::Selection,
    pub selection_changes: Vec<crate::many::open_changes::SelectionChange>,
    pub screen: Screen,
    pub from_3d: bool,
    pub from_stats: bool,
    pub appearance: Appearance,
    pub updates: Vec<ryn_api::UpdateNotice>,
    pub crash: crate::crash::CrashNotice,
    pub find_covers: HashMap<LibraryId, crate::covers::FindCovers>,
    pub fetch_details: HashMap<LibraryId, crate::health::fetch::FetchDetails>,
    pub replace_found: Option<crate::health::fetch::ReplaceFound>,
    pub adding: crate::import::Adding,
    pub quit: crate::import::QuitQuestion,
    pub languages: crate::languages::LanguagesState,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Wait {
    Kept,
    /// "Eject the device" is false after an eject, so a later message takes its place for good.
    Replaceable,
}

#[derive(Debug, Clone, Default)]
pub struct Notices {
    pub busy: Option<String>,
    busy_under: Vec<String>,
    pub message: Option<String>,
    pub is_error: bool,
    over_busy: bool,
    busy_over: Vec<String>,
    was_hidden: bool,
    waits: Option<Wait>,
    next_waits: Option<Wait>,
    covered: Vec<String>,
    /// An information covers them only for its time.
    failures: crate::failure::Failures,
    failures_since: u64,
    has_ended_error: bool,
    ended_step: Option<Step>,
    open_tries: Vec<Try>,
    pub pending: usize,
    pub given: u64,
    pub held: crate::toasts::HeldToasts,
}

impl Notices {
    pub fn info(&mut self, message: impl Into<String>) {
        self.end_dismissed();
        self.give(message.into(), false);
    }

    /// The message shows after the present one. True: it shows now.
    pub fn info_after(&mut self, message: impl Into<String>) -> bool {
        let message = message.into();
        if self.message.is_none() {
            self.info(message);
            return true;
        }
        self.covered.push(message);
        false
    }

    /// The failures that did not end come before this one.
    pub fn error(&mut self, message: impl Into<String>) {
        let step = self.ended_step.clone();
        self.begin_failure();
        self.failures.add_of(message.into(), step);
        self.show_failures();
    }

    fn begin_failure(&mut self) {
        self.end_dismissed();
        self.failures.next_comes();
        if self.failures.is_empty() {
            self.failures_since = self.given + 1;
        }
    }

    /// For those of a book that closed. They show at once only in an error that shows already:
    /// [`Self::show_covered`] shows them after the other messages of the close.
    pub fn keep_failures(&mut self, failures: crate::failure::Failures) {
        self.end_dismissed();
        if self.failures.is_empty() {
            self.failures_since = self.given + 1;
        }
        self.failures.append(failures);
        self.show_rest();
    }

    /// Over an information. False: there is no failure.
    pub fn show_failures(&mut self) -> bool {
        let text = self.failures.text();
        let shows = text.is_some();
        if let Some(text) = text {
            self.give(text, true);
        }
        shows
    }

    fn end_dismissed(&mut self) {
        if self.message.is_none() && std::mem::take(&mut self.is_error) {
            self.has_ended_error = true;
            self.failures.dismiss_shown();
        }
    }

    /// A try of this step ended: the next failure is of it, until [`Self::uncover`]. The failures
    /// of its earlier tries end there at the latest.
    pub fn reply_of(&mut self, step: Step) {
        self.failures.try_again(&step);
        self.ended_step = Some(step);
    }

    pub fn has_failures(&self) -> bool {
        !self.failures.is_empty()
    }

    /// The same value means that there was a failure all the time between the two calls.
    pub fn failures_shown_since(&self) -> Option<u64> {
        (self.is_error && self.message.is_some()).then_some(self.failures_since)
    }

    pub fn failure(&mut self, error: ApiError, failed: impl FnOnce(&str) -> String) {
        self.error(crate::failure::not_done(failed)(error).message);
    }

    /// The Undo of the message runs or waits. The failures that stay show again after it.
    pub fn end_for_undo(&mut self) {
        self.failures.next_comes();
        self.message = None;
        self.is_error = false;
        self.has_ended_error = false;
    }

    /// For a failure that waits with its Undo while another message shows.
    pub(crate) fn error_of_undo(&mut self, error: &str) {
        let step = self.ended_step.clone();
        self.begin_failure();
        self.failures.add_with_undo(error.to_owned(), step);
        self.show_failures();
    }

    pub fn end_error(&mut self, error: &str) {
        self.end_failures(|failures| failures.end(error));
    }

    /// The window sees an error that ends here with [`Self::take_ended_error`].
    fn end_failures(&mut self, end: impl FnOnce(&mut crate::failure::Failures)) {
        self.end_dismissed();
        end(&mut self.failures);
        self.show_rest();
    }

    /// True once after an error ended, also if no "Dismiss" ended it: what waits under it can show.
    pub fn take_ended_error(&mut self) -> bool {
        self.end_dismissed();
        std::mem::take(&mut self.has_ended_error)
    }

    fn show_rest(&mut self) {
        if self.is_error {
            self.message = self.failures.text();
        }
    }

    /// Call [`Self::saved`], [`Self::refused`], or [`Self::replaced`] at its end.
    pub fn begin_try(&mut self, tried: Try) -> Try {
        let tried = tried.with_those_of(&self.open_tries);
        self.open_tries.push(tried.clone());
        tried
    }

    /// A newer try holds the choice of this one, or another window shows its refusal.
    pub fn replaced(&mut self, tried: &Try) {
        let at = self.open_tries.iter().position(|open| open == tried);
        at.map(|at| self.open_tries.remove(at));
    }

    pub fn saved(&mut self, tried: &Try) {
        self.replaced(tried);
        self.end_failures(|failures| failures.end_saved(tried));
    }

    pub fn refused(&mut self, tried: &Try, error: &str) {
        self.replaced(tried);
        self.begin_failure();
        self.failures.add_refused(tried, error);
        self.show_failures();
    }

    fn give(&mut self, message: String, is_error: bool) {
        let can_wait = self.busy.is_some() && !is_error;
        let waits = self.next_waits.filter(|_| can_wait);
        self.covered.retain(|covered| *covered != message);
        if waits == Some(Wait::Kept) && self.over_busy && self.message.is_some() {
            self.covered.push(message);
            return;
        }
        if !is_error {
            self.failures.next_comes();
        }
        if self.waits == Some(Wait::Kept)
            && let Some(covered) = self.message.take().filter(|covered| *covered != message)
        {
            self.covered.push(covered);
        }
        self.over_busy = self.busy.is_some() && waits.is_none();
        self.busy_over.clear();
        self.was_hidden = false;
        self.waits = waits;
        self.message = Some(message);
        self.is_error = is_error;
        self.has_ended_error = false;
        self.given += 1;
    }

    pub fn begin_busy(&mut self, step: impl Into<Step>) {
        let step = step.into();
        self.failures.try_again(&step);
        let Some(line) = step.line() else {
            return;
        };
        if !self.runs(line) {
            self.busy_over.push(line.to_owned());
        } else if self.is_error {
            // The error can be of an earlier try of this action: it must not come back when the
            // new try works.
            self.over_busy = false;
        }
        self.busy_under.extend(self.busy.replace(line.to_owned()));
        self.was_hidden |= self.hidden_by_busy();
    }

    pub fn end_busy(&mut self, step: impl Into<Step>) {
        let step = step.into();
        self.end_line(&step);
        self.reply_of(step);
    }

    fn end_line(&mut self, step: &Step) {
        let Some(line) = step.line() else {
            return;
        };
        if self.busy.as_deref() == Some(line) {
            self.busy = self.busy_under.pop();
        } else if let Some(at) = self.busy_under.iter().rposition(|under| under == line) {
            self.busy_under.remove(at);
        }
        if !self.runs(line) {
            self.busy_over.retain(|over| over != line);
        }
    }

    pub fn message_over_busy(&self) -> bool {
        self.over_busy && self.busy_over.is_empty() && self.message.is_some()
    }

    pub fn hidden_by_busy(&self) -> bool {
        self.busy.is_some() && self.message.is_some() && !self.message_over_busy()
    }

    /// True once after a busy line hid the message: a second true would restart its time.
    pub fn shows_again(&mut self) -> bool {
        !self.hidden_by_busy() && std::mem::take(&mut self.was_hidden) && self.message.is_some()
    }

    pub fn runs(&self, line: &str) -> bool {
        self.busy.iter().chain(&self.busy_under).any(|l| l == line)
    }

    /// For the messages of this reply, until [`Self::uncover`]. An error shows at once.
    pub fn hold(&mut self, wait: Wait) {
        self.next_waits = Some(wait);
    }

    pub fn waits_for_busy(&self) -> bool {
        self.waits.is_some() && self.message.is_some()
    }

    pub fn uncover(&mut self) -> bool {
        self.next_waits = None;
        if let Some(step) = self.ended_step.take() {
            self.end_failures(|failures| failures.end_tried_again(&step));
        }
        if self.busy.is_some() {
            return false;
        }
        let waited = self.waits_for_busy();
        self.waits = None;
        self.over_busy = false;
        waited
    }

    pub fn show_covered(&mut self) -> bool {
        if self.busy.is_some() || self.message.is_some() {
            return false;
        }
        self.end_dismissed();
        if self.show_failures() {
            return true;
        }
        if self.covered.is_empty() {
            return false;
        }
        let message = self.covered.remove(0);
        self.info(message);
        true
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Toast {
    pub text: String,
    pub error: bool,
    pub busy: bool,
    pub checked: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ScreenLoads {
    pub highlights: bool,
    pub notebook_books: bool,
    pub words: bool,
    pub device_contents: bool,
    pub stats: bool,
    pub health: bool,
    pub library_3d: bool,
    pub series: bool,
    pub book_list: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BookOpen {
    Away,
    Open,
}

impl crate::book::BookState {
    pub fn edit_review(&mut self) {
        self.book_tab = BookTab::Review;
        self.editing_review = true;
    }
}

impl ViewState {
    /// Take it when the change begins: the user can change the computer before the reply.
    pub fn place_of(&self, library: &LibraryId) -> Place {
        Place::library(&self.server.connection, library)
    }

    /// `None`: no library is open.
    pub(crate) fn shown_place(&self) -> Option<Place> {
        let library = self.library.current.as_ref()?;
        Some(self.place_of(library))
    }

    /// For a change of the computer that belongs to no library.
    pub fn place_of_computer(&self) -> Place {
        Place::computer(&self.server.connection)
    }

    pub fn apply_fetch_started(&mut self, job: ryn_api::Job) {
        let library = job.library.clone();
        crate::health::fetch::apply_fetch_started(
            self.fetch_details.entry(library.clone()).or_default(),
            self.find_covers.entry(library).or_default(),
            &mut self.library.extras.jobs,
            job,
        );
    }

    pub fn begin_call(&mut self, busy: Option<impl Into<Step>>) {
        if let Some(busy) = busy {
            self.notices.begin_busy(busy);
        }
        self.notices.pending += 1;
    }

    pub fn finish_call<T>(
        &mut self,
        busy: Option<impl Into<Step>>,
        failed: impl FnOnce(&str) -> String,
        result: ApiResult<T>,
    ) -> Option<T> {
        self.end_call(busy);
        match result {
            Ok(value) => Some(value),
            Err(error) => {
                self.notices.failure(error, failed);
                None
            }
        }
    }

    pub fn end_call(&mut self, busy: Option<impl Into<Step>>) {
        self.notices.pending = self.notices.pending.saturating_sub(1);
        if let Some(busy) = busy {
            self.notices.end_busy(busy);
        }
    }

    /// The check of a quit can have the reply already: [`Notices::reply_of`] tells how it ended.
    pub fn end_awaited_call(&mut self, step: Option<&Step>) {
        self.end_call(None::<Step>);
        if let Some(step) = step {
            self.notices.end_line(step);
        }
    }

    pub fn shows_library_sheet(&self) -> bool {
        self.shows_sheet_over_screen() || self.book.highlights.is_some()
    }

    pub fn shows_sheet_over_screen(&self) -> bool {
        self.book.audiobook_voice.is_some()
            || self.book.confirm_audiobook_removal
            || self.book.confirm_remove
            || self.book.confirm_device_removal.is_some()
            || self.book.confirm_send_again.is_some()
            || self.book.send_progress.is_some()
            || self.sync.dialog.is_some()
            || self.sync.service_review.is_some()
            || self.covers_here().is_some_and(|run| run.reviewing)
            || self.details_here().is_some_and(|run| run.reviewing)
            || self.replace_found.is_some()
            || self.health.sheet.is_some()
            || self.health.review.is_some()
    }

    /// The buttons of an open sheet act on the current library: after a switch they would act on
    /// another book with the same ID.
    fn close_library_sheets(&mut self) {
        self.book.close_alerts();
        self.book.drop_highlights();
        self.sync.close_review();
        self.sync.service_review = None;
        for run in self.find_covers.values_mut() {
            run.reviewing = false;
        }
        for run in self.fetch_details.values_mut() {
            run.reviewing = false;
        }
        self.replace_found = None;
    }

    pub fn select_library(&mut self, id: LibraryId) {
        if self.library.current.as_ref() != Some(&id) {
            self.library.current = Some(id);
            self.leave_added();
            self.library.query.filter = Default::default();
            self.library.rows.clear();
            self.library.rows_version += 1;
            self.library.facets = Facets::default();
            self.library.query_facets = None;
            self.library.loaded = false;
            self.book.selected = None;
            self.book.detail = None;
            self.book.device_files = Default::default();
            self.book.audiobook = Default::default();
            self.close_library_sheets();
            self.sync.clear_library();
            self.series.name = None;
            self.series.page = None;
            self.series.from_series = false;
            self.selection.clear();
            self.forget_source_library();
            self.health.clear();
            self.notebook.clear_library();
            self.stats.card = None;
            if matches!(self.screen, Screen::Book | Screen::Series) {
                self.screen = Screen::Library;
            }
        }
    }

    /// The chosen order comes back when the window shows a library that has its values.
    pub fn shown_sort(&self) -> SortKey {
        self.sees().sort_of(self.library.query.sort)
    }

    pub fn sort_keys(&self) -> impl Iterator<Item = SortKey> {
        let sees = self.sees();
        crate::library::state::SORT_KEYS
            .into_iter()
            .filter(move |key| sees.sorts(*key))
    }

    pub fn choose_sort(&mut self, key: SortKey) {
        self.library.query.sort = self.shown_sort();
        self.library.choose_sort(key);
    }

    pub fn sort_by(&mut self, key: SortKey) {
        self.library.query.sort = self.shown_sort();
        self.library.sort_by(key);
    }

    /// The status tabs do not show then, so the user could not take the filter off.
    pub(crate) fn drop_hidden_status_filter(&mut self) {
        if !self.sees().status {
            self.library.query.filter.status = None;
        }
    }

    /// The row filters apply to the rows in the window, not in the backend, so they need each book.
    pub fn list_query(&self) -> BookQuery {
        let mut query = BookQuery {
            sort: self.shown_sort(),
            group_series: self.appearance.group_series && !self.row_filter_on(),
            ..self.library.query.clone()
        };
        if self.unreachable() || query.filter.text.is_some() {
            query.filter.status = None;
        }
        query
    }

    pub fn type_search(&mut self, text: &str) {
        self.library.set_search(text);
        self.library.extras.search_open = !text.trim().is_empty();
        self.library.extras.search_index = 0;
        self.library.extras.return_waits_for = None;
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

    pub fn shows_stats(&self) -> bool {
        self.level().sees_stats()
    }

    pub fn is_admin(&self) -> bool {
        self.level().is_admin()
    }

    pub fn can_save(&self) -> bool {
        self.level().can_save()
    }

    pub fn sees(&self) -> ryn_api::GuestSees {
        self.server.connection.sees()
    }

    pub fn reads_privately(&self) -> bool {
        self.level().reads_privately()
    }

    pub fn shows_highlights(&self) -> bool {
        self.can_save()
    }

    pub fn notebook_view(&self) -> NotebookView {
        if self.shows_highlights() {
            self.notebook.view
        } else {
            NotebookView::Words
        }
    }

    pub fn shows_reading_history(&self) -> bool {
        self.can_save()
    }

    pub fn unreachable(&self) -> bool {
        self.server.connection.is_unreachable()
    }

    pub fn book_away(&self, book: BookId) -> bool {
        self.unreachable() && !self.library.offline.contains(&book)
    }

    pub fn book_open(&self, book: BookId) -> BookOpen {
        if self.book_away(book) {
            BookOpen::Away
        } else {
            BookOpen::Open
        }
    }

    pub fn go(&mut self, screen: Screen) {
        if self.screen == Screen::BookSources && screen != Screen::BookSources {
            self.leave_book_source();
        }
        self.screen = screen;
        self.book.close_alerts();
        self.book.picked = None;
        if !matches!(screen, Screen::Book | Screen::Library3d) {
            self.from_3d = false;
        }
        if screen != Screen::Book {
            self.series.from_series = false;
            self.leave_stats_book(screen);
        }
    }

    pub fn screen_loads(&self, screen: Screen) -> Option<ScreenLoads> {
        let hidden = match screen {
            Screen::Stats => !self.shows_stats(),
            Screen::Health => !self.can_save(),
            Screen::Sync => sync_place(self) == SyncPlace::Hidden,
            Screen::BookSources => !self.can_open_book_source(),
            _ => false,
        };
        if hidden {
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
            Screen::BookSources => ScreenLoads {
                book_list: true,
                ..none
            },
            Screen::Library | Screen::Book => none,
        })
    }

    pub fn open_book_from_3d(&mut self, book: BookId) {
        self.open_book(book);
        self.from_3d = true;
    }

    pub fn select_book_from_3d(&mut self, book: BookId) {
        self.book.selected = Some(book);
    }

    pub fn leave_library_3d(&mut self) -> bool {
        let went = self.screen == Screen::Library3d || self.from_3d;
        if went {
            self.go(Screen::Library);
        }
        self.from_3d = false;
        went
    }

    pub fn apply_prepared_reader(&mut self, private: bool) -> bool {
        let private = private || self.reads_privately();
        self.book.private_reading = private;
        private
    }

    pub fn can_read_privately(&self) -> bool {
        let readable = self.book.detail.as_ref().is_some_and(|d| d.row.readable);
        self.acts_on_book() && readable
    }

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

    pub fn toast(&self) -> Option<Toast> {
        let busy = self.notices.busy.as_ref();
        let busy = busy.filter(|_| !self.notices.message_over_busy());
        let (text, error, busy) = match (busy, &self.notices.message) {
            (Some(busy), _) => (format!("{}…", self.sync.busy_line(busy)), false, true),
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
        self.book.progress_given = None;
        self.book.accessibility = None;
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
        self.health
            .end_reviews_of(|id| !libraries.iter().any(|l| &l.id == id));
        self.library.libraries = libraries;
        if keep {
            return;
        }
        match self.library.libraries.first().map(|l| l.id.clone()) {
            Some(id) => {
                let first = self.library.current.take().is_none();
                let typed = self.library.query.filter.text.take().filter(|_| first);
                self.select_library(id);
                self.library.query.filter.text = typed;
            }
            None => {
                if self.library.current.take().is_some() {
                    self.library.query.filter.text = None;
                }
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

    pub fn set_rows(&mut self, rows: Vec<BookRow>, mut facets: Facets) {
        let rows = self.rows_without_removed(rows, &mut facets);
        // A set that grows leaves freed blocks of each size at each list of a large library.
        let mut listed = std::collections::HashSet::with_capacity(rows.len());
        listed.extend(ryn_api::book_rows(&rows).map(|r| r.id));
        let in_notebook =
            self.screen == Screen::Notebook && self.notebook.book == self.book.selected;
        // A book of a series page, the book screen, or the Notebook can be outside these filters.
        if let Some(selected) = self.book.selected
            && !self.series.from_series
            && self.screen != Screen::Book
            && !in_notebook
            && !listed.contains(&selected)
        {
            self.book.selected = None;
            self.book.detail = None;
        }
        self.selection.retain(|book| listed.contains(book));
        self.library.rows = rows;
        // A list that the library answered before it stored a change holds the old value.
        let place = self.shown_place();
        self.book
            .unconfirmed
            .show_in_rows(place.as_ref(), &mut self.library.rows);
        self.library.rows_version += 1;
        self.library.facets = facets;
        self.library.loaded = true;
        self.library.first_list_came = true;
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

    pub fn row_filter_on(&self) -> bool {
        self.sync.only_on_device || self.library.extras.only_offline
    }

    pub fn row_visible(&self, book: BookId) -> bool {
        (!self.sync.only_on_device || self.sync.on_device(book))
            && (!self.library.extras.only_offline || self.library.offline.contains(&book))
    }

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

    pub fn show_added(&mut self, books: Vec<BookId>, message: String) {
        let sort_before = match &self.library.extras.added {
            Some(added) if self.library.query == added.query => added.sort_before,
            _ => (self.library.query.sort, self.library.query.descending),
        };
        self.library.query.filter = Default::default();
        self.library.query.sort = SortKey::DateAdded;
        self.library.query.descending = true;
        self.sync.only_on_device = false;
        self.library.rows_of = None;
        self.library.extras.added = Some(crate::library::Added {
            books,
            query: self.library.query.clone(),
            message: message.clone(),
            sort_before,
        });
        self.checked(message);
    }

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

    pub fn end_added(&mut self) -> bool {
        self.just_added().is_none() && self.leave_added()
    }

    fn leave_added(&mut self) -> bool {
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
