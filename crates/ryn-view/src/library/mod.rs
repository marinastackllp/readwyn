//! The view state of the library boards around the grid: the search results under the
//! search field (`LibrarySearch.dc.html`), the first run (`Welcome.dc.html`), the import
//! from calibre (`Import.dc.html`, `ImportProgress.dc.html`), the toast after books are
//! added (`LibraryAdded.dc.html`), the library of another device that cannot be reached
//! (`LibraryOffline.dc.html`), its switcher (`LibrarySwitcherRemote.dc.html`), and the
//! sections of the status card (`LibraryStatusStack.dc.html`). The functions of this file
//! are pure: the backend gives the facts, this module words them. `actions` holds the
//! backend calls of the library.

pub mod actions;
pub mod book_menu;
pub mod card;
pub mod cursor;
pub mod device;
pub mod removing;
pub mod state;
pub mod table;

pub use state::{LibraryState, SearchPicked};

use std::collections::HashMap;
use std::ops::Range;
use std::path::PathBuf;

use ryn_api::server::size_label;
use ryn_api::{
    AccessRequest, BookId, BookQuery, BookRow, CalibreScan, Facets, ImportStep, Job, JobKind,
    JobState, Level, LibraryId, PendingChanges, ReadingStatus, SeriesGroup, SeriesNext, SeriesPage,
    SeriesStep, SortKey, search_marks,
};

use crate::format::books_text;
use crate::state::{grouped, level_label, whole_percent};
use ryn_text::text;

#[derive(Debug, Clone, Default)]
pub struct LibraryExtras {
    pub jobs: Vec<Job>,
    pub pending: PendingChanges,
    /// The most changes that waited since the queue was last empty: "2 of 5 changes".
    pub pending_peak: u32,
    pub only_offline: bool,
    /// The libraries of the server of this Mac, while the app shows another device.
    pub this_mac_libraries: Option<usize>,
    pub library_offline: HashMap<LibraryId, u32>,
    pub checked_message: Option<String>,
    /// The last add (`LibraryAdded.dc.html`).
    pub added: Option<Added>,
    /// The notice of the last import that ended, until the user closes it
    /// (`ImportDone.dc.html`).
    pub import_done: Option<ImportDone>,
    pub search_open: bool,
    pub search_index: usize,
}

/// The notice of an import that ended (`ImportDone.dc.html`). It shows in the library that
/// got the books until the user closes it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImportDone {
    pub library: LibraryId,
    /// "Imported 1,204 books into Calibre Library.", or "Import stopped. …".
    pub headline: String,
    /// "2 books had problems.", if a book had problems.
    pub problems: Option<String>,
    /// The first [`IMPORT_DONE_WARNINGS`] warnings of the import: "Middlemarch (12): …".
    pub warnings: Vec<String>,
    /// "3 more books had problems.", if more warnings stay hidden.
    pub more: Option<String>,
    /// What follows an import from an e-reader (`ImportDeviceDone.dc.html`).
    pub follow_up: Option<ImportFollowUp>,
}

/// The buttons of the notice of an import from an e-reader.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImportFollowUp {
    /// True if a fault stopped the import: the notice is a warning.
    pub warn: bool,
    /// "Show the new books".
    pub books: Vec<BookId>,
    /// The folder of the e-reader whose sync brings the progress and the highlights.
    pub sync: Option<PathBuf>,
}

/// The warnings that the notice of an import that ended lists.
pub const IMPORT_DONE_WARNINGS: usize = 5;

/// The last add: the books, the query that it set, the message of its toast, and the sort
/// that the user had before it (`LibraryAdded.dc.html`).
#[derive(Debug, Clone, PartialEq)]
pub struct Added {
    pub books: Vec<BookId>,
    /// Every book, by date added, newest first.
    pub query: BookQuery,
    pub message: String,
    /// The sort of the user before the add, and its order (true: descending). It comes
    /// back when the added view ends, unless the user chose a sort.
    pub sort_before: (SortKey, bool),
}

/// The most books that the results of the search of the library show under the search
/// field (`LibrarySearch.dc.html`).
pub const SEARCH_BOOKS: usize = 5;
/// The most authors, and the most series, that the results of the search show.
pub const SEARCH_NAMES: usize = 3;

#[derive(Debug, Clone, PartialEq)]
pub struct SearchBook {
    pub id: BookId,
    pub title: String,
    /// The parts of the title that match the search ([`ryn_api::search_marks`]).
    pub title_marks: Vec<Range<usize>>,
    /// The first author that matches, else the first author, or the series if only the
    /// series matches.
    pub sub: String,
    pub sub_marks: Vec<Range<usize>>,
    pub thumb: Option<PathBuf>,
    /// The reading status and the share read of the book, which its button in the grid
    /// says too ([`book_name`]).
    pub status: Option<ReadingStatus>,
    pub percent: Option<f32>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SearchName {
    pub name: String,
    pub marks: Vec<Range<usize>>,
    pub books: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SearchEntry {
    Book(BookId),
    Author(String),
    Series(String),
}

/// The search results under the search field (`.menu.res`): books, then authors, then
/// series.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct SearchResults {
    pub books: Vec<SearchBook>,
    pub authors: Vec<SearchName>,
    pub series: Vec<SearchName>,
}

impl SearchResults {
    pub fn len(&self) -> usize {
        self.books.len() + self.authors.len() + self.series.len()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    pub fn entry(&self, index: usize) -> Option<SearchEntry> {
        let authors = self.books.len();
        let series = authors + self.authors.len();
        if index < authors {
            Some(SearchEntry::Book(self.books[index].id))
        } else if index < series {
            Some(SearchEntry::Author(
                self.authors[index - authors].name.clone(),
            ))
        } else {
            self.series
                .get(index - series)
                .map(|s| SearchEntry::Series(s.name.clone()))
        }
    }

    /// What a screen reader says of the result at `index`: its words, its kind, and its
    /// place, for example "Middlemarch, George Eliot, book, status Reading, 28 %, result 1
    /// of 4". A book says its status and its progress, as its button in the grid does
    /// (`docs/ui/accessibility.md`, "The robots"). Empty if there is no result at `index`.
    pub fn spoken(&self, index: usize) -> String {
        let authors = self.books.len();
        let series = authors + self.authors.len();
        let words = if let Some(book) = self.books.get(index) {
            let words = if book.sub.is_empty() {
                text!("library-search-spoken-book", title = book.title.as_str())
            } else {
                text!(
                    "library-search-spoken-book-sub",
                    title = book.title.as_str(),
                    sub = book.sub.as_str()
                )
            };
            with_status(words, book.status, book.percent)
        } else {
            let (name, kind) = if index < series {
                (self.authors.get(index - authors), "author")
            } else {
                (self.series.get(index - series), "series")
            };
            let Some(name) = name else {
                return String::new();
            };
            text!(
                "library-search-spoken-name",
                name = name.name.as_str(),
                kind = kind,
                books = books_text(name.books.into())
            )
        };
        text!(
            "library-search-spoken",
            words = words,
            place = index + 1,
            count = self.len()
        )
    }

    /// What the live status of the search says of the result at `index`: [`Self::spoken`],
    /// and after the first result also the keys of the results, which the foot of the menu
    /// shows ("↑ ↓ to move · Return to open"), with what Return does for that result: it
    /// opens the page of a book, and it shows only the books of an author or a series.
    /// "Result 1 of 1" alone leaves the reader to guess the way to the result, and "Return
    /// opens" alone does not say what it opens (`docs/ui/accessibility.md`, "The robots").
    pub fn said(&self, index: usize) -> String {
        let spoken = self.spoken(index);
        if index != 0 || spoken.is_empty() {
            return spoken;
        }
        match self.entry(index) {
            Some(SearchEntry::Book(_)) => {
                text!("library-search-spoken-keys-book", result = spoken)
            }
            Some(_) => text!("library-search-spoken-keys-name", result = spoken),
            None => spoken,
        }
    }
}

/// The search results of `query`. `rows` are the books that the search shows (the
/// backend matched them); `facets` count the books of each author and series of the
/// library. The line under the title of a book shows the first author with a mark, else the
/// first author. It shows the series only if the series has a mark and the title and the
/// authors have none. An author or a series shows if each word is in it
/// (`ryn_api::matching_values`).
pub fn search_results(rows: &[BookRow], facets: &Facets, query: &str) -> SearchResults {
    let books = ryn_api::book_rows(rows)
        .take(SEARCH_BOOKS)
        .map(|row| {
            let title_marks = search_marks(&row.title, query);
            let (author, author_marks) = row
                .authors
                .iter()
                .map(|a| (a, search_marks(a, query)))
                .find(|(_, marks)| !marks.is_empty())
                .or_else(|| row.authors.first().map(|a| (a, Vec::new())))
                .map(|(a, marks)| (a.clone(), marks))
                .unwrap_or_default();
            let series = row.series.as_ref().map(|s| s.name.as_str());
            let series_marks = series.map(|s| search_marks(s, query)).unwrap_or_default();
            let series_only =
                title_marks.is_empty() && author_marks.is_empty() && !series_marks.is_empty();
            let (sub, sub_marks) = match series {
                Some(series) if series_only => (series.to_owned(), series_marks),
                _ => (author, author_marks),
            };
            SearchBook {
                id: row.id,
                title: row.title.clone(),
                title_marks,
                sub,
                sub_marks,
                thumb: row.thumb_path.clone(),
                status: row.status,
                percent: row.percent_read,
            }
        })
        .collect();
    let names = |values: &[ryn_api::FacetValue]| {
        ryn_api::matching_values(values, query, SEARCH_NAMES)
            .into_iter()
            .map(|(v, marks)| SearchName {
                name: v.value.clone(),
                marks,
                books: v.count,
            })
            .collect::<Vec<SearchName>>()
    };
    SearchResults {
        books,
        authors: names(&facets.authors),
        series: names(&facets.series),
    }
}

/// The line with the count of the matches while a search is on (`LibrarySearch.dc.html`): it
/// takes the place of the status tabs and of the Filter, Sort, and view controls.
pub fn search_line(count: u32, query: &str) -> String {
    text!(
        "library-search-line",
        count = count,
        shown = grouped(count.into()),
        query = query.trim()
    )
}

/// The second line of an author or a series in the search results: its books, and what a
/// click does.
pub fn search_name_line(books: u32) -> String {
    text!("library-search-name-line", books = books_text(books.into()))
}

/// The name of a status tab for a screen reader: "All, 21 books", or its label alone
/// before the first list. `filtered` is true while filters of the Filter panel are on:
/// the tab then counts only their books, "All, 5 books with the filters".
pub fn status_tab_spoken(label: &str, count: Option<u32>, filtered: bool) -> String {
    let Some(count) = count else {
        return label.to_owned();
    };
    let books = books_text(count.into());
    if filtered {
        text!(
            "library-status-tab-spoken-filtered",
            label = label,
            books = books
        )
    } else {
        text!("library-status-tab-spoken", label = label, books = books)
    }
}

/// The name of the Filter button for a screen reader: "Filter, 1 filter on".
pub fn filter_button_spoken(on: u32) -> String {
    text!("library-filter-spoken", count = on)
}

/// The count of the filters that are on, in the head of the Filter panel.
pub fn filters_on(on: u32) -> String {
    text!("library-filters-on", count = on)
}

/// The line under the cover of a tile: every author of the book, "Mira Okafor, Tomas
/// Lindqvist" (`ComicImportError.dc.html`). The tile cuts a long line with "…".
pub fn tile_authors(row: &BookRow) -> String {
    ryn_text::join_list(&row.authors)
}

/// The second line of the tile of a series: "5 of 6 · 2 read": the books that match, the
/// size of the series, and the books that match and that the reader finished
/// (`LibraryGroupSeries.dc.html`). Without a size, it reads "2 books · 1 read". With none
/// read, it leaves out "· 0 read".
pub fn series_tile_line(group: &SeriesGroup) -> String {
    let books = group.rows.len() as u64;
    let count = match group.size {
        Some(size) => text!(
            "library-series-of",
            books = grouped(books),
            size = grouped(size.into())
        ),
        None => books_text(books),
    };
    with_read(count, group.read)
}

/// The progress cell of a row of the list (`LibraryList.dc.html`).
#[derive(Debug, Clone, PartialEq)]
pub enum ProgressCell {
    /// A bar filled to `percent`, then the text of the percent.
    Bar { percent: f32, text: String },
    /// The text alone: the percent, or "–" without one. A book that the reader gave up
    /// has its percent, without the bar.
    Text(String),
}

/// The progress and the rating cells of a row of the list (`LibraryList.dc.html`).
#[derive(Debug, Clone, PartialEq)]
pub struct ListCells {
    pub progress: ProgressCell,
    /// The rating in quarter stars, or `None`: the cell shows "–".
    pub rating: Option<u8>,
}

pub fn list_cells(row: &BookRow) -> ListCells {
    let progress = if row.in_progress() && row.status != Some(ReadingStatus::DidNotFinish) {
        ProgressCell::Bar {
            percent: row.percent_read.unwrap_or(0.),
            text: whole_percent(row.percent_read),
        }
    } else {
        ProgressCell::Text(match row.percent_read {
            Some(_) => whole_percent(row.percent_read),
            None => "–".to_owned(),
        })
    };
    ListCells {
        progress,
        rating: row.rating.filter(|r| *r > 0),
    }
}

/// The line of the chips of the filters for a screen reader: the line, and the filters that
/// its colon names, "Showing 2 of 21 books: Tamil, Comics". The line alone ends in its
/// colon, as if words were missing (`docs/ui/accessibility.md`, "The robots").
pub fn showing_spoken(line: &str, filters: &[String]) -> String {
    let Some((first, rest)) = filters.split_first() else {
        return line.to_owned();
    };
    let filters = rest.iter().fold(first.clone(), |all, filter| {
        text!(
            "library-book-facts-and",
            facts = all,
            fact = filter.as_str()
        )
    });
    text!("library-showing-spoken", line = line, filters = filters)
}

/// The line of the chips of the filters for a screen reader with the chosen status tab
/// (`tab`, none for All) first among the filters: "Showing 0 of 21 books: Reading tab,
/// Shelf: favorites". The tab also narrows the books: a line that names only the chips says
/// that the shelf is empty (`docs/ui/accessibility.md`, "The robots").
pub fn showing_spoken_in_tab(line: &str, tab: Option<&str>, filters: &[String]) -> String {
    let mut all: Vec<String> = Vec::new();
    if let Some(tab) = tab {
        all.push(text!("library-showing-tab", tab = tab));
    }
    all.extend(filters.iter().cloned());
    showing_spoken(line, &all)
}

/// The words of a search that matches no book for a screen reader, while a status tab other
/// than All (`tab`) is chosen: the line, the tab, and the books that match in All (`all`).
/// The tabs do not show during a search, but the chosen tab still narrows it: "No books
/// match" alone is wrong for a book of the library in another tab (`docs/ui/accessibility.md`,
/// "The robots"). With All chosen, the line alone.
pub fn search_none_spoken(line: &str, tab: Option<&str>, all: u32) -> String {
    match tab {
        Some(tab) => text!(
            "library-search-none-tab",
            line = line,
            tab = tab,
            all = all,
            shown = grouped(all.into())
        ),
        None => line.to_owned(),
    }
}

/// The name of a book of the grid and of the list for a screen reader: its title (`title`:
/// the name of its series for the row of a series), its authors, its status, and its
/// progress (`crate::format::book_spoken`). A book without a status says so in its name
/// too, so that the books of one grid sound the same. A status says the word "status":
/// "Walden, by Henry David Thoreau, status Next up". After the authors alone, "Next up"
/// sounds like a part of the names, and a bare "No status" like the name of another button:
/// a book without a status says "no reading status" (`docs/ui/accessibility.md`, "The
/// robots").
pub fn book_name(title: &str, row: &BookRow) -> String {
    let book = crate::format::book_spoken(title, &row.authors, None, None);
    with_status(book, row.status, row.percent_read)
}

/// The name of a series of the grid and of the list for a screen reader: the series, the
/// word "series", and the authors of the book that gives it its place, "Dune series, by
/// Frank Herbert". The status and the progress of that one book are not said: the series
/// does not have the name of a book, "Dune, by Frank Herbert, status Reading, 45 %"
/// (`docs/ui/accessibility.md`, "The robots").
pub fn series_name(series: &str, row: &BookRow) -> String {
    crate::format::book_spoken(
        &text!("library-series-item", series = series),
        &row.authors,
        None,
        None,
    )
}

/// The words of a book (`book`) with its status and its progress, as [`book_name`] says
/// them: "…, status Reading, 28 %", or "…, no reading status".
fn with_status(book: String, status: Option<ReadingStatus>, percent: Option<f32>) -> String {
    let book = match status {
        Some(status) => text!(
            "library-book-spoken-status",
            book = book,
            status = status.label()
        ),
        None => text!(
            "format-book-spoken-status",
            book = book,
            status = text!("library-book-no-status")
        ),
    };
    match percent.filter(|p| *p > 0.0 && *p < 100.0) {
        Some(percent) => text!(
            "format-book-spoken-percent",
            book = book,
            percent = percent.round().to_string()
        ),
        None => book,
    }
}

/// What a screen reader says of a book of the grid and of the list after its name
/// ([`book_name`]): the facts that the name leaves out, so that the reader does not have to
/// open the page of each book. The series and the number in it, the rating, "Comic" for a
/// comic, and the languages: "4 of 5 stars, Comic, in Tamil". A language alone ("English")
/// does not tell what it names (`docs/ui/accessibility.md`, "The robots").
pub fn book_description(row: &BookRow) -> String {
    let mut facts: Vec<String> = Vec::new();
    // The number in its series names the series as a series: "Dune, book 3" sounds like the
    // book Dune, and "book" also counts the books shown (`docs/ui/accessibility.md`, "The
    // robots").
    if let Some(series) = &row.series {
        facts.push(text!(
            "library-book-series",
            series = series.name.as_str(),
            number = series_number(series.index)
        ));
    }
    if row.rating.is_some_and(|r| r > 0) {
        facts.push(crate::format::rating_words(row.rating));
    }
    if ryn_api::BookKind::of(&row.formats) == ryn_api::BookKind::Comic {
        facts.push(text!("library-book-comic").to_owned());
    }
    let mut languages: Vec<&str> = Vec::new();
    for code in &row.languages {
        let name = ryn_api::language_name(code);
        if !languages.contains(&name) {
            languages.push(name);
        }
    }
    for language in languages {
        facts.push(text!("library-book-language", language = language));
    }
    let mut facts = facts.into_iter();
    let Some(first) = facts.next() else {
        return String::new();
    };
    facts.fold(first, |all, fact| {
        text!("library-book-facts-and", facts = all, fact = fact)
    })
}

/// Where a book of the grid or of the list is, for [`book_item_description`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BookItem<'a> {
    /// The place of the book among the items that show, from 1, and the count of them. A
    /// series that shows as one tile or one row is one item.
    pub place: (usize, usize),
    /// The book is in the selection.
    pub selected: bool,
    /// The row of a series: the facts of the one book that gives it its place are not
    /// said, and the series says what it counts.
    pub series: bool,
    /// A row of the list: the time by which its dates are worded, as its columns Last read
    /// and Added show them. `None` for a tile of the grid.
    pub list_at: Option<ryn_api::Timestamp>,
    /// The book of another computer is kept on this computer: its tile shows the icon of
    /// a kept book (`LibraryOffline.dc.html`).
    pub kept: bool,
    /// The book of another computer is not kept on this computer: the name of that
    /// computer, where alone the book is ([`crate::state::ViewState::book_only_on`]).
    pub only_on: Option<&'a str>,
    /// The audiobook of the book, while it is being made or once it is ready.
    pub audiobook: Option<BookAudiobook>,
}

/// The audiobook of a book of the grid or of the list, for [`book_item_description`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BookAudiobook {
    Making,
    Ready,
}

impl BookAudiobook {
    /// The audiobook that a book of the list says, from the state of its audiobook. A book
    /// without an audiobook, or whose audiobook failed, says none. The share that is done
    /// is not said: Orca says each new description of the focused book.
    pub fn of(state: &ryn_api::AudiobookState) -> Option<BookAudiobook> {
        match state {
            ryn_api::AudiobookState::Creating { .. } => Some(BookAudiobook::Making),
            ryn_api::AudiobookState::Ready { .. } => Some(BookAudiobook::Ready),
            _ => None,
        }
    }
}

/// The description of a book of the grid or of the list for a screen reader: "selected" for
/// a book in the selection, the facts of [`book_description`], "available offline" for a
/// kept book, its audiobook, the dates of a row of the list, the place of the book, and
/// what Return does: "selected, 4 of 5 stars, in English, Last read Today, Added 9 Oct,
/// position 2 of 21, Return opens its page". The place says "position": "2 of 21 books
/// shown" sounds like a count of the filters, and it calls a series of several books one
/// book (`docs/ui/accessibility.md`, "The robots"). A book is a push button, and Orca 46 says
/// neither the selected state nor the place of a push button, so the description says which
/// books are selected and that the arrow keys reach more books. The dates that the columns
/// of a row show, a kept book, an audiobook, and the page of the book are said here too. A
/// book that only another computer has says so: "only on readwyn-robots". The row of a
/// series ends with "Return opens the page of the series": "its page" does not say which
/// page.
pub fn book_item_description(row: &BookRow, item: BookItem<'_>) -> String {
    let mut parts: Vec<String> = Vec::new();
    if item.selected {
        parts.push(text!("library-book-selected").to_owned());
    }
    if item.series {
        // A series says that it is a series, and what its tile counts, not only its drawn
        // texts, "Dune 2 of 3 · 1 read" (`docs/ui/accessibility.md`, "The robots").
        if let Some(group) = row.series_group.as_deref() {
            parts.push(series_spoken(group));
        }
    } else {
        let facts = book_description(row);
        if !facts.is_empty() {
            parts.push(facts);
        }
    }
    if item.kept {
        parts.push(text!("library-book-kept").to_owned());
    }
    if let Some(device) = item.only_on {
        parts.push(text!("library-book-only-on", device = device));
    }
    match item.audiobook {
        Some(BookAudiobook::Making) => {
            parts.push(text!("library-book-audiobook-making").to_owned())
        }
        Some(BookAudiobook::Ready) => parts.push(text!("library-book-audiobook-ready").to_owned()),
        None => {}
    }
    if let Some(now) = item.list_at {
        parts.push(match row.last_read {
            Some(_) => text!(
                "library-book-last-read",
                date = crate::format::short_date(row.last_read, now)
            ),
            None => text!("library-book-not-read").to_owned(),
        });
        parts.push(text!(
            "library-book-added",
            date = crate::format::short_date(Some(row.date_added), now)
        ));
    }
    parts.push(text!(
        "library-book-place",
        index = item.place.0,
        count = item.place.1
    ));
    parts.push(if item.series {
        text!("library-series-opens-page").to_owned()
    } else {
        text!("library-book-opens-page").to_owned()
    });
    let mut parts = parts.into_iter();
    let first = parts.next().unwrap_or_default();
    parts.fold(first, |all, part| {
        text!("library-book-facts-and", facts = all, fact = part)
    })
}

/// What a screen reader says of a series of the grid and of the list, in its description:
/// "2 of its 3 books here, 1 read". It counts the books that the list shows, as the tile
/// does ([`series_tile_line`]). Its name says that it is a series ([`series_name`]).
fn series_spoken(group: &SeriesGroup) -> String {
    let books = group.rows.len() as u64;
    let count = match group.size {
        Some(size) => text!(
            "library-book-series-group",
            books = grouped(books),
            size = size
        ),
        None => text!("library-book-series-group-books", books = books_text(books)),
    };
    match group.read {
        Some(read) if read > 0 => text!(
            "library-book-series-group-read",
            group = count,
            read = grouped(read.into())
        ),
        _ => count,
    }
}

/// The line under the title of the page of a series: "Anthony Trollope · 5 of 6 books
/// here · 2 read" (`LibrarySeries.dc.html`). Without a size, it reads "2 books here".
pub fn series_page_line(page: &SeriesPage) -> String {
    let count = match page.size {
        Some(size) if size > 1 => text!(
            "library-series-page-of",
            books = page.books,
            size = grouped(size.into())
        ),
        _ => text!(
            "library-series-page-here",
            books = books_text(page.books.into())
        ),
    };
    let line = with_read(count, page.read);
    if page.authors.is_empty() {
        line
    } else {
        format!("{} · {line}", ryn_text::join_list(&page.authors))
    }
}

fn with_read(count: String, read: Option<u32>) -> String {
    match read {
        Some(read) if read > 0 => text!(
            "library-with-read",
            count = count,
            read = grouped(read.into())
        ),
        _ => count,
    }
}

pub fn series_next_label(next: &SeriesNext) -> String {
    let title = next.title.as_str();
    match next.step {
        SeriesStep::Start => text!("library-series-start", title = title),
        SeriesStep::Continue => text!("library-series-continue", title = title),
        SeriesStep::ReadAgain => text!("library-series-read-again", title = title),
    }
}

pub fn series_number(number: f64) -> String {
    number.to_string()
}

pub fn series_gap_labels(from: u32, to: u32) -> (String, String) {
    if from == to {
        (
            from.to_string(),
            text!("library-series-gap-book", number = from),
        )
    } else {
        (
            format!("{from}–{to}"),
            text!("library-series-gap-books", from = from, to = to),
        )
    }
}

/// The message of an empty book list, or none. `search_line`: the line of a search shows
/// over the list, and it already says that no book matches (`LibrarySearch.dc.html`).
pub fn empty_books_text(
    loaded: bool,
    only_on_device: bool,
    search_line: bool,
) -> Option<&'static str> {
    if !loaded {
        Some(text!("library-loading"))
    } else if only_on_device {
        Some(text!("library-empty-on-device"))
    } else if search_line {
        None
    } else {
        Some(text!("library-empty"))
    }
}

/// The notice over the library of another device that cannot be reached
/// (`LibraryOffline.dc.html`): the title and the text. `name` is the name of the device.
pub fn unreachable_notice(name: &str) -> (String, String) {
    (
        text!("library-unreachable", name = name),
        text!("library-unreachable-text", name = name),
    )
}

pub fn scan_line(scan: &CalibreScan) -> String {
    if scan.books == 0 {
        return text!("library-scan-none").to_owned();
    }
    text!(
        "library-scan",
        books = books_text(scan.books.into()),
        size = size_label(scan.bytes)
    )
}

pub fn estimate_line(seconds: u64) -> String {
    if seconds < 60 {
        return text!("library-estimate-short").to_owned();
    }
    let minutes = seconds.saturating_add(30) / 60;
    if minutes < 60 {
        return text!("library-estimate-minutes", minutes = minutes);
    }
    let mut hours = minutes / 60;
    let mut rest = (minutes % 60 + 2) / 5 * 5;
    if rest == 60 {
        hours += 1;
        rest = 0;
    }
    match rest {
        0 => text!("library-estimate-hours", hours = hours),
        m => text!("library-estimate-hours-minutes", hours = hours, minutes = m),
    }
}

pub fn import_label(scan: Option<&CalibreScan>) -> String {
    match scan {
        Some(scan) if scan.books > 0 => {
            text!(
                "library-import-books",
                books = books_text(scan.books.into())
            )
        }
        _ => text!("library-import").to_owned(),
    }
}

pub fn running_import<'a>(jobs: &'a [Job], library: Option<&LibraryId>) -> Option<&'a Job> {
    jobs.iter()
        .find(|j| j.runs(JobKind::Import) && library.is_none_or(|l| &j.library == l))
}

fn done_of_total(job: &Job) -> String {
    text!(
        "library-done-of-total",
        done = grouped(job.done.into()),
        total = grouped(job.total.into())
    )
}

pub fn import_headline(job: &Job) -> String {
    text!(
        "library-import-headline",
        done = grouped(job.done.into()),
        count = job.total,
        total = grouped(job.total.into())
    )
}

pub fn import_now(job: &Job) -> Option<String> {
    let title = job.current.as_ref()?.as_str();
    Some(match job.step {
        Some(ImportStep::Converting(format)) => text!(
            "library-import-now-converting",
            title = title,
            format = format.to_string()
        ),
        Some(ImportStep::Copying) => text!("library-import-now-copying", title = title),
        None => text!("library-import-now", title = title),
    })
}

/// The time left of `seconds` in the words of `library-time-*` ("1 h 20 min"), or `None`
/// under a minute.
fn time_amount(seconds: u64) -> Option<String> {
    if seconds < 60 {
        return None;
    }
    let minutes = seconds.div_ceil(60);
    Some(match (minutes / 60, minutes % 60) {
        (0, m) => text!("library-time-minutes", minutes = m),
        (h, 0) => text!("library-time-hours", hours = h),
        (h, m) => text!("library-time-hours-minutes", hours = h, minutes = m),
    })
}

/// The time left on a line of its own: "About 10 min left".
pub fn time_left(seconds: u64) -> String {
    match time_amount(seconds) {
        Some(time) => text!("library-left-about", time = time),
        None => text!("library-left-short").to_owned(),
    }
}

/// The line of an import in the status stack: "412 of 1,206 · 10 min left". The time left
/// follows the progress in one message (`library-stack-left`), so that it goes on after "·"
/// in small letters. Code that joins two messages with " · " or a space breaks in a
/// translation: a message that is also a line of its own starts with a capital letter ("214
/// van 1.206 · Nog 6 min" in Dutch). The line is one message with the parts as arguments.
pub fn import_stack_line(job: &Job) -> String {
    let progress = done_of_total(job);
    match job.seconds_left.map(time_amount) {
        Some(Some(time)) => text!("library-stack-left", progress = progress, time = time),
        Some(None) => text!("library-stack-left-short", progress = progress),
        None => progress,
    }
}

pub fn import_card_line(job: &Job) -> String {
    match job.seconds_left {
        Some(seconds) => time_left(seconds),
        None => done_of_total(job),
    }
}

pub fn import_switcher_line(job: &Job) -> String {
    text!("library-importing", progress = done_of_total(job))
}

pub fn finished_jobs<'a>(before: &[Job], after: &'a [Job]) -> Vec<&'a Job> {
    after
        .iter()
        .filter(|job| {
            job.state != JobState::Running
                && before
                    .iter()
                    .any(|b| b.id == job.id && b.state == JobState::Running)
        })
        .collect()
}

/// The notice of the import `job` that ended into the library `library` (its name)
/// (`ImportDone.dc.html`): what came in, how many books had problems (a book with several
/// warnings counts once), and the first [`IMPORT_DONE_WARNINGS`] problems. The notice
/// stays until the user closes it (`ViewState::apply_jobs_found`).
pub fn import_done(job: &Job, library: &str) -> ImportDone {
    let books = |n: u32| books_text(n.into());
    let headline = if job.state == JobState::Stopped {
        text!(
            "library-import-stopped",
            done = grouped(job.done.into()),
            books = books(job.total),
            library = library
        )
    } else {
        text!(
            "library-imported",
            books = books(job.done),
            library = library
        )
    };
    // A book can have several warnings: the line of the problems counts the books.
    let problem_books = job.problem_books;
    let hidden = job.warnings.len().saturating_sub(IMPORT_DONE_WARNINGS);
    ImportDone {
        library: job.library.clone(),
        headline,
        problems: (problem_books > 0)
            .then(|| text!("library-import-problems", count = problem_books)),
        warnings: job
            .warnings
            .iter()
            .take(IMPORT_DONE_WARNINGS)
            .cloned()
            .collect(),
        more: (hidden > 0).then(|| text!("library-import-more-problems", count = hidden)),
        follow_up: None,
    }
}

/// The title of an import that runs, in the card of the sidebar.
pub fn import_title(job: &Job) -> String {
    match &job.device {
        Some(device) => text!("import-device-running", device = device.name.as_str()),
        None => text!("window-importing-calibre").to_owned(),
    }
}

/// The line under the bar of an import that runs.
pub fn import_note(job: &Job) -> String {
    match &job.device {
        Some(device) if device.here => {
            text!("import-device-note", device = device.name.as_str())
        }
        _ => text!("library-import-note").to_owned(),
    }
}

/// The toast of the job `job` that ended, and true if it is an error toast: a failed job, for
/// example a failed import, shows an error toast.
pub fn job_message(job: &Job, library: &str) -> (String, bool) {
    let plain = |text: &str| (text.to_owned(), false);
    match (job.kind, job.state) {
        // The step that stopped, then its reason (`docs/ui/text.md`, "Messages of failure").
        (kind, JobState::Failed) => {
            let reason = job
                .message
                .clone()
                .unwrap_or_else(|| text!("core-job-stopped-unexpectedly").to_owned());
            let kind = match kind {
                JobKind::Import if job.device.is_some() => return (reason, true),
                JobKind::Import => "import",
                JobKind::Compact => "compact",
                JobKind::FindCovers => "covers",
                JobKind::FetchDetails => "details",
                // A job of a newer server: this version has no name for its step, so the
                // message is the reason alone.
                JobKind::Other => return (reason, true),
            };
            (
                text!("library-job-failed", kind = kind, reason = reason.as_str()),
                true,
            )
        }
        (JobKind::Import, _) => {
            // A book can have several warnings: the toast counts the books.
            let done = import_done(job, library);
            let mut message = done.headline;
            if let Some(problems) = done.problems {
                message.push(' ');
                message.push_str(&problems);
            }
            (message, false)
        }
        (JobKind::Compact, JobState::Stopped) => plain(text!("library-compact-stopped")),
        (JobKind::Compact, _) => (text!("library-compacted", library = library), false),
        // The notice and the review of "Find better covers" tell the rest (`covers`).
        (JobKind::FindCovers, JobState::Stopped) => plain(text!("library-covers-stopped")),
        (JobKind::FindCovers, _) => plain(text!("library-covers-ended")),
        // The notice and the review of "Fetch missing details" tell the rest
        // (`health_fetch`).
        (JobKind::FetchDetails, JobState::Stopped) => plain(text!("library-details-stopped")),
        (JobKind::FetchDetails, _) => plain(text!("library-details-ended")),
        // A job of a newer server that did not fail: this version has no text for its end,
        // and shows the message of the server if it gives one.
        (JobKind::Other, _) => (job.message.clone().unwrap_or_default(), false),
    }
}

pub fn pending_peak(peak: u32, pending: &PendingChanges) -> u32 {
    match pending.total() {
        0 => 0,
        total => peak.max(total),
    }
}

pub fn sending_line(pending: &PendingChanges, peak: u32) -> String {
    let peak = peak.max(pending.total());
    let sent = peak - pending.total();
    text!(
        "library-sending",
        sent = sent,
        count = peak,
        shown = grouped(peak.into())
    )
}

pub fn access_line(request: &AccessRequest) -> String {
    text!(
        "library-access-request",
        level = level_label(request.level),
        current = level_label(request.current)
    )
}

/// The line of a device that asks to pair with this Mac in the status card: the level that
/// it gets.
pub fn pair_request_line(level: Level) -> String {
    text!("library-pair-request", level = level_label(level))
}

/// The heading of the libraries menu while the app shows the device `name`.
pub fn libraries_on(name: &str) -> String {
    text!("library-libraries-on", name = name)
}

/// The item of the libraries menu that opens the connection to the device `name`.
pub fn connection_to(name: &str) -> String {
    text!("library-connection-to", name = name)
}

pub fn this_mac_line(libraries: usize) -> String {
    text!(
        "library-libraries",
        count = libraries,
        shown = grouped(libraries as u64)
    )
}

pub fn remote_library_line(
    books: Option<u64>,
    had_books: bool,
    offline: u32,
) -> (String, Option<String>) {
    let books = crate::state::books_line(books, had_books);
    let offline =
        (offline > 0).then(|| text!("library-offline-count", count = grouped(offline.into())));
    (books, offline)
}

#[cfg(test)]
#[path = "mod_panic_tests.rs"]
mod panic_tests;
#[cfg(test)]
#[path = "mod_tests.rs"]
mod tests;
