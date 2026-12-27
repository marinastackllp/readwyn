use std::collections::{BTreeMap, HashMap, HashSet};

use ryn_api::server::download_size_label;
use ryn_api::{
    ApiResult, BookEntry, BookId, BookList, BookListFault, BookListState, BookQueue,
    BookQueueFault, BookQueueState, BookSource, FileHash, LibraryId, Timestamp,
};
use ryn_text::text;

use super::actions::FilesRequest;
use super::queue::sentence;
use super::{EntryState, Notice, SourceCovers};
use crate::asks::Asks;
use crate::format::grouped;
use crate::many::Selection;
use crate::state::{Screen, ViewState};

/// The names of the genres come from the server, and the menu draws each of its items.
const MAX_GENRES: usize = 100;

#[derive(Debug, Clone, Default, PartialEq)]
pub struct ShownList {
    /// The newest first, then in the order of the titles.
    pub entries: Vec<BookEntry>,
    /// The largest ones in the order of the alphabet, with the number of their books.
    pub genres: Vec<(String, usize)>,
    pub fault: Option<BookListFault>,
    pub arrived: Option<Timestamp>,
}

impl ShownList {
    fn new(mut entries: Vec<BookEntry>) -> ShownList {
        entries.sort_by_cached_key(|entry| {
            (
                std::cmp::Reverse(entry.added.clone()),
                entry.title.to_lowercase(),
                entry.id.clone(),
            )
        });
        let mut genres: BTreeMap<(String, &str), usize> = BTreeMap::new();
        for entry in &entries {
            let own: HashSet<&str> = entry.genres.iter().map(String::as_str).collect();
            for genre in own {
                *genres.entry((genre.to_lowercase(), genre)).or_default() += 1;
            }
        }
        let mut genres: Vec<_> = genres.into_iter().collect();
        if genres.len() > MAX_GENRES {
            genres.sort_by_key(|(_, count)| std::cmp::Reverse(*count));
            genres.truncate(MAX_GENRES);
            genres.sort();
        }
        let genres = genres
            .into_iter()
            .map(|((_, genre), count)| (genre.to_owned(), count))
            .collect();
        ShownList {
            entries,
            genres,
            fault: None,
            arrived: None,
        }
    }
}

/// What the page has in the place of the grid.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ListPlace {
    Loading,
    Books,
    /// The source has no book.
    Empty,
    Missing {
        title: &'static str,
        line: &'static str,
        /// The list loads again now.
        trying: bool,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ListLoad {
    Stale,
    Shown {
        /// What a screen reader hears after "Try again".
        said: Option<String>,
        load_files: bool,
    },
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
enum Asked {
    #[default]
    Nothing,
    Silent,
    TryAgain,
}

#[derive(Debug, Clone, Default)]
pub struct BookSourcesState {
    pub source: Option<BookSource>,
    pub list: Option<ShownList>,
    missing: Option<BookListFault>,
    pub genre: Option<String>,
    /// The places in the list of the books that show.
    shown: Vec<usize>,
    pub selection: Selection<String>,
    /// The book whose page is open. It stays also if a new list does not have it.
    pub open: Option<BookEntry>,
    pub covers: SourceCovers,
    /// The books of the library of the window with a file of the list. `None`: not known.
    pub(super) owned: Option<HashMap<FileHash, BookId>>,
    pub(super) queue: BookQueue,
    pub(super) states: HashMap<String, EntryState>,
    /// The marks of the failed books after "Dismiss", until the user leaves the page.
    pub(super) marks: HashMap<String, BookQueueFault>,
    /// Books that left the queue for the library: the answer about the files is on its way.
    pub(super) arriving: HashSet<String>,
    /// The state whose words or toasts the user got.
    pub(super) told: BookQueueState,
    asked: Asked,
    list_asks: Asks,
    pub(super) files_asks: Asks,
    pub(super) queue_asks: Asks,
}

impl BookSourcesState {
    /// The answer of an earlier look cannot replace the one of a later request.
    pub fn ask_queue(&mut self) -> u64 {
        self.queue_asks.ask()
    }

    pub fn apply_sources(&mut self, sources: Vec<BookSource>) {
        self.source = sources.into_iter().next();
    }

    pub fn source_id(&self) -> Option<String> {
        self.source.as_ref().map(|source| source.id.clone())
    }

    pub fn source_name(&self) -> &str {
        self.source.as_ref().map_or("", |source| &source.name)
    }

    pub fn list_request(&mut self) -> u64 {
        self.asked = Asked::Silent;
        self.list_asks.ask()
    }

    /// `None` while an earlier try runs.
    pub fn try_again_request(&mut self) -> Option<u64> {
        if self.loads() {
            return None;
        }
        self.asked = Asked::TryAgain;
        Some(self.list_asks.ask())
    }

    pub fn loads(&self) -> bool {
        self.asked != Asked::Nothing
    }

    pub fn entries(&self) -> &[BookEntry] {
        self.list.as_ref().map_or(&[], |list| &list.entries)
    }

    pub fn entry(&self, id: &str) -> Option<&BookEntry> {
        self.open
            .as_ref()
            .filter(|entry| entry.id == id)
            .or_else(|| self.entries().iter().find(|entry| entry.id == id))
    }

    pub fn shown_count(&self) -> usize {
        self.shown.len()
    }

    pub fn shown_at(&self, place: usize) -> Option<&BookEntry> {
        self.entries().get(*self.shown.get(place)?)
    }

    pub fn shown_entries(&self) -> impl Iterator<Item = &BookEntry> {
        let entries = self.entries();
        self.shown.iter().filter_map(|&at| entries.get(at))
    }

    pub fn shown_ids(&self) -> Vec<String> {
        self.shown_entries().map(|entry| entry.id.clone()).collect()
    }

    pub fn shown_place(&self, id: &str) -> Option<usize> {
        self.shown_entries().position(|entry| entry.id == id)
    }

    fn show(&mut self, list: ShownList) {
        if let Some(genre) = &self.genre
            && !list.genres.iter().any(|(name, _)| name == genre)
        {
            self.genre = None;
        }
        if let Some(open) = &mut self.open
            && let Some(new) = list.entries.iter().find(|entry| entry.id == open.id)
        {
            *open = new.clone();
        }
        self.list = Some(list);
        self.missing = None;
        self.follow_genre();
    }

    fn follow_genre(&mut self) {
        let genre = self.genre.as_ref();
        self.shown = self
            .list
            .iter()
            .flat_map(|list| list.entries.iter().enumerate())
            .filter(|(_, entry)| genre.is_none_or(|genre| entry.genres.contains(genre)))
            .map(|(at, _)| at)
            .collect();
        let shown: HashSet<String> = self.shown_ids().into_iter().collect();
        self.selection.retain(|id| shown.contains(id));
    }

    pub fn choose_genre(&mut self, genre: Option<String>) {
        self.genre = genre;
        self.follow_genre();
    }

    /// The list of the last run, while the server answers.
    pub fn apply_kept_list(&mut self, seq: u64, kept: Option<Vec<BookEntry>>) -> bool {
        let waits = self.list.is_none() && self.list_asks.is_latest(seq);
        let Some(entries) = kept.filter(|kept| waits && !kept.is_empty()) else {
            return false;
        };
        self.asked = Asked::Silent;
        self.show(ShownList::new(entries));
        true
    }

    pub fn apply_list(&mut self, seq: u64, answer: ApiResult<BookList>) -> ListLoad {
        if !self.list_asks.is_latest(seq) {
            return ListLoad::Stale;
        }
        let asked = std::mem::take(&mut self.asked);
        let answer = answer.unwrap_or_else(|_| BookList {
            source: String::new(),
            entries: Vec::new(),
            state: BookListState::Missing(BookListFault::BadAnswer),
            arrived: None,
        });
        let fault = match answer.state {
            BookListState::Fresh => None,
            BookListState::Kept(fault) | BookListState::Missing(fault) => Some(fault),
        };
        let keeps_shown = matches!(answer.state, BookListState::Missing(_)) && self.list.is_some();
        if keeps_shown {
            if let Some(list) = &mut self.list {
                list.fault = fault;
            }
        } else if matches!(answer.state, BookListState::Missing(_)) {
            self.missing = fault;
        } else {
            self.show(ShownList {
                fault,
                arrived: answer.arrived,
                ..ShownList::new(answer.entries)
            });
        }
        if asked == Asked::TryAgain {
            self.covers.forget_failures();
        }
        ListLoad::Shown {
            said: self.said_after(asked),
            load_files: !keeps_shown && self.list.is_some(),
        }
    }

    /// A notice is a status of its own, so a list with a fault says nothing here.
    fn said_after(&self, asked: Asked) -> Option<String> {
        if asked != Asked::TryAgain {
            return None;
        }
        match self.place() {
            ListPlace::Loading => None,
            ListPlace::Empty | ListPlace::Missing { .. } => self.place_spoken(),
            ListPlace::Books => {
                let fresh = self.list.as_ref().is_some_and(|list| list.fault.is_none());
                fresh.then(|| self.books_spoken())
            }
        }
    }

    pub fn place(&self) -> ListPlace {
        match (&self.list, self.missing) {
            (Some(list), _) if list.entries.is_empty() && list.fault.is_none() => ListPlace::Empty,
            // An empty kept list is no news about the books.
            (Some(list), _) if list.entries.is_empty() => {
                self.no_list(list.fault.unwrap_or(BookListFault::BadAnswer))
            }
            (Some(_), _) => ListPlace::Books,
            (None, Some(fault)) => self.no_list(fault),
            (None, None) => ListPlace::Loading,
        }
    }

    fn no_list(&self, fault: BookListFault) -> ListPlace {
        ListPlace::Missing {
            title: text!("book-sources-no-list"),
            line: match fault {
                BookListFault::NoConnection => text!("book-sources-no-list-offline"),
                BookListFault::BadAnswer | BookListFault::NewerFormat => {
                    text!("book-sources-no-list-line")
                }
            },
            trying: self.loads(),
        }
    }

    fn place_spoken(&self) -> Option<String> {
        match self.place() {
            ListPlace::Loading | ListPlace::Books => None,
            ListPlace::Empty => Some(ryn_text::join_sentences([
                sentence(text!("book-sources-empty")),
                text!("book-sources-empty-line").to_owned(),
            ])),
            ListPlace::Missing { title, line, .. } => {
                Some(ryn_text::join_sentences([sentence(title), line.to_owned()]))
            }
        }
    }

    pub(super) fn list_notice(&self, now: Timestamp) -> Option<Notice> {
        let list = self.list.as_ref().filter(|list| !list.entries.is_empty())?;
        let date = list.arrived.map(|at| list_date(at, now));
        Some(match list.fault? {
            BookListFault::NoConnection => Notice::of_list(
                text!("book-sources-offline"),
                match date {
                    Some(date) => text!("book-sources-offline-line", date = date),
                    None => text!("book-sources-offline-line-no-date").to_owned(),
                },
                true,
            ),
            BookListFault::BadAnswer | BookListFault::NewerFormat => Notice::of_list(
                text!("book-sources-old-list"),
                match date {
                    Some(date) => text!("book-sources-old-list-line", date = date),
                    None => text!("book-sources-old-list-line-no-date").to_owned(),
                },
                false,
            ),
        })
    }

    fn books_spoken(&self) -> String {
        let (shown, all) = (self.shown.len(), self.entries().len());
        if self.genre.is_some() {
            text!(
                "book-sources-genre-spoken",
                shown = grouped(shown as u64),
                all = grouped(all as u64),
                count = all
            )
        } else {
            text!(
                "book-sources-books-spoken",
                shown = grouped(all as u64),
                count = all
            )
        }
    }

    /// After the choice of a genre.
    pub fn genre_spoken(&self) -> String {
        self.books_spoken()
    }

    pub fn genre_label(&self) -> String {
        text!(
            "book-sources-genre",
            genre = self
                .genre
                .as_deref()
                .unwrap_or(text!("book-sources-genre-all"))
        )
    }

    pub(super) fn owned_count(&self) -> usize {
        self.shown_entries()
            .filter(|entry| self.owned_book(entry).is_some())
            .count()
    }

    pub(super) fn owned_book(&self, entry: &BookEntry) -> Option<BookId> {
        self.owned.as_ref()?.get(&entry.epub.sha256).copied()
    }
}

pub fn about() -> (String, String) {
    let free = text!("book-sources-free").to_owned();
    (text!("book-sources-about", free = free.as_str()), free)
}

/// The year only if it is another one: "12 March", "12 March 2025".
fn list_date(at: Timestamp, now: Timestamp) -> String {
    let day =
        |at: Timestamp| ryn_api::stats::Day::from_epoch_days(at.local_day(ryn_api::local_offset));
    let (day, today) = (day(at), day(now));
    if day.year == today.year {
        crate::stats::day_month_long(day)
    } else {
        crate::stats::day_month_year_long(day)
    }
}

impl ViewState {
    pub fn can_open_book_source(&self) -> bool {
        self.is_admin() && self.book_sources.source.is_some()
    }

    pub fn open_book_source(&mut self) {
        self.selection.clear();
        self.go(Screen::BookSources);
    }

    /// The failed books lose their marks, and each genre shows again.
    pub(crate) fn leave_book_source(&mut self) {
        let sources = &mut self.book_sources;
        sources.open = None;
        sources.selection.clear();
        sources.marks.clear();
        sources.covers.forget_failures();
        sources.choose_genre(None);
        self.follow_source_states();
    }

    pub fn show_source_book(&mut self, id: &str) -> bool {
        let entry = self.book_sources.entry(id).cloned();
        let found = entry.is_some();
        if found {
            self.book_sources.selection.clear();
            self.book_sources.open = entry;
        }
        found
    }

    /// Back from the page of a book. The ID of the book takes the focus.
    pub fn close_source_book(&mut self) -> Option<String> {
        self.book_sources.open.take().map(|entry| entry.id)
    }

    pub fn apply_book_list(&mut self, seq: u64, answer: ApiResult<BookList>) -> ListLoad {
        let applied = self.book_sources.apply_list(seq, answer);
        self.follow_source_states();
        applied
    }

    pub fn apply_kept_book_list(&mut self, seq: u64, kept: Option<Vec<BookEntry>>) -> bool {
        let shown = self.book_sources.apply_kept_list(seq, kept);
        self.follow_source_states();
        shown
    }

    /// `None`: no library, no list, or a library that cannot answer now. The answer of before
    /// stays then.
    pub fn source_files_request(&mut self) -> Option<FilesRequest> {
        if self.unreachable() || !self.is_admin() {
            return None;
        }
        let library = self.library.current.clone()?;
        let sources = &mut self.book_sources;
        let files: Vec<FileHash> = sources
            .entries()
            .iter()
            .map(|entry| entry.epub.sha256.clone())
            .collect();
        if files.is_empty() {
            return None;
        }
        Some(FilesRequest {
            library,
            files,
            seq: sources.files_asks.ask(),
        })
    }

    pub fn apply_source_files(
        &mut self,
        asked: &FilesRequest,
        files: BTreeMap<FileHash, BookId>,
    ) -> bool {
        if !self.book_sources.files_asks.is_latest(asked.seq)
            || self.library.current.as_ref() != Some(&asked.library)
        {
            return false;
        }
        self.book_sources.owned = Some(files.into_iter().collect());
        self.book_sources.arriving.clear();
        self.follow_source_states();
        true
    }

    /// The books of another library have other files and other downloads.
    pub(crate) fn forget_source_library(&mut self) {
        let sources = &mut self.book_sources;
        sources.owned = None;
        sources.files_asks.end_all();
        sources.arriving.clear();
        sources.marks.clear();
        self.follow_source_states();
    }

    pub(crate) fn window_library(&self) -> Option<&LibraryId> {
        self.library.current.as_ref()
    }

    pub fn window_library_name(&self) -> &str {
        let current = self.library.current.as_ref();
        self.library
            .libraries
            .iter()
            .find(|library| Some(&library.id) == current)
            .map_or("", |library| &library.name)
    }

    /// "120 books · 214 MB · 2 in Home library". `None` before the list, and for an empty one.
    pub fn source_count_line(&self) -> Option<String> {
        let sources = &self.book_sources;
        if sources.place() != ListPlace::Books {
            return None;
        }
        let (shown, all) = (sources.shown_count(), sources.entries().len());
        let bytes: u64 = sources.shown_entries().map(|entry| entry.epub.size).sum();
        let size = download_size_label(bytes);
        if sources.genre.is_some() {
            return Some(text!(
                "book-sources-count-genre",
                shown = grouped(shown as u64),
                all = grouped(all as u64),
                count = all,
                size = size
            ));
        }
        let line = text!(
            "book-sources-count",
            shown = grouped(all as u64),
            count = all,
            size = size
        );
        Some(match sources.owned_count() {
            0 => line,
            owned => text!(
                "book-sources-count-owned",
                line = line,
                owned = grouped(owned as u64),
                library = self.window_library_name()
            ),
        })
    }

    /// What a screen reader hears when the page opens.
    pub fn source_opened_spoken(&self) -> Option<String> {
        let sources = &self.book_sources;
        match sources.place() {
            ListPlace::Loading => None,
            ListPlace::Books => Some(ryn_text::join_sentences([
                about().0,
                self.source_count_line()?,
            ])),
            ListPlace::Empty | ListPlace::Missing { .. } => sources.place_spoken(),
        }
    }
}

#[cfg(test)]
#[path = "state_tests.rs"]
mod tests;
