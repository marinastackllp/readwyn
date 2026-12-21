//! The state of the library: the libraries, the query, the rows, the facets, and the
//! Filter panel.

use std::collections::{BTreeSet, HashMap, HashSet};

use ryn_api::{
    ApiResult, Appearance, BookId, BookQuery, BookRow, Connection, ConversionReport, DeviceOptions,
    FacetKind, FacetValue, Facets, LibraryId, LibraryInfo, ReadingStatus, ServiceInfo, SortKey,
    StatusFilter,
};

use crate::asks::Asks;
use crate::format::{grouped, own_language_name, switcher_line};
use crate::library::actions::{LibraryBooksReply, RefreshReply};
use crate::library::{LibraryExtras, SearchEntry, SearchResults, running_import, search_results};
use crate::state::{Layout, Screen, ViewState};
use ryn_text::text;

/// The keys of the sort menu, in the order of the design. A new window sorts by
/// [`SortKey::Recent`].
pub const SORT_KEYS: [SortKey; 7] = [
    SortKey::Author,
    SortKey::DateAdded,
    SortKey::LastRead,
    SortKey::PercentRead,
    SortKey::Rating,
    SortKey::Recent,
    SortKey::Title,
];

pub fn sort_directions(key: SortKey) -> (&'static str, &'static str) {
    match key {
        SortKey::DateAdded | SortKey::LastRead | SortKey::Recent => {
            (text!("library-sort-newest"), text!("library-sort-oldest"))
        }
        SortKey::PercentRead => (
            text!("library-sort-most-read"),
            text!("library-sort-least-read"),
        ),
        SortKey::Rating => (text!("library-sort-highest"), text!("library-sort-lowest")),
        SortKey::Title | SortKey::Author => (text!("library-sort-z-a"), text!("library-sort-a-z")),
    }
}

/// The order of `query` in words: the key and the direction of the sort button, joined as
/// a list ("Last read, Newest first"; "最近、最新的在前"). The note of "Edit details…"
/// shows it (`EditDetailsMany.dc.html`).
pub fn order_words(query: &BookQuery) -> String {
    let (descending, ascending) = sort_directions(query.sort);
    ryn_text::join_list([
        query.sort.label(),
        if query.descending {
            descending
        } else {
            ascending
        },
    ])
}

/// The order rows of the sort menu, from the top: the label and whether it sorts
/// descending. Author starts with "A to Z" (`LibrarySortAuthor.dc.html`).
pub fn sort_order_rows(key: SortKey) -> [(&'static str, bool); 2] {
    let (descending, ascending) = sort_directions(key);
    if key == SortKey::Author {
        [(ascending, false), (descending, true)]
    } else {
        [(descending, true), (ascending, false)]
    }
}

/// The status tabs of the library, with their labels.
pub fn status_tabs() -> [(&'static str, Option<StatusFilter>); 6] {
    [
        (text!("library-tab-all"), None),
        (
            text!("library-tab-reading"),
            Some(StatusFilter::Is(ReadingStatus::CurrentlyReading)),
        ),
        (
            text!("library-tab-next-up"),
            Some(StatusFilter::Is(ReadingStatus::NextUp)),
        ),
        (
            text!("library-tab-to-read"),
            Some(StatusFilter::Is(ReadingStatus::ToRead)),
        ),
        (
            text!("library-tab-read"),
            Some(StatusFilter::Is(ReadingStatus::Read)),
        ),
        (
            text!("library-tab-did-not-finish"),
            Some(StatusFilter::Is(ReadingStatus::DidNotFinish)),
        ),
    ]
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FilterPanel {
    pub all_shelves: bool,
    pub all_genres: bool,
    pub author_find: String,
    pub tag_find: String,
    pub series_open: bool,
}

pub const FILTER_SHELVES: usize = 2;
pub const FILTER_GENRES: usize = 6;
pub const FILTER_TAGS: usize = 3;
pub const FILTER_TAGS_FOUND: usize = 8;
pub const FILTER_AUTHORS: usize = 3;
pub const FILTER_AUTHORS_FOUND: usize = 8;

/// How long the line of the filters stays live after it shows with new words: a screen
/// reader has said it by then ([`LibraryState::showing_speech`]).
pub const SHOWING_SAID: std::time::Duration = std::time::Duration::from_secs(2);

/// What the line of the filters ("Showing 2 of 21 books: Shelf: favorites") does for a
/// screen reader as it shows ([`LibraryState::showing_speech`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShowingSpeech {
    /// Its words are new: the line is live, and the front end calls
    /// [`LibraryState::showing_heard`] after [`SHOWING_SAID`].
    New,
    /// Its words showed less than [`SHOWING_SAID`] ago: the line stays live.
    Saying,
    /// A screen reader said its words: the line is not live. Otherwise the line that shows
    /// again after the page of a book, a menu, a sheet, or a letter of the search says the
    /// same words again before the focused control (`docs/ui/accessibility.md`, "The robots").
    Said,
}

/// The line of the filters that a screen reader heard last ([`LibraryState::showing_speech`]):
/// its count and its filters (`key`), the words of its live node (`words`, which also name
/// the status tab), and whether [`SHOWING_SAID`] went by since it showed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShowingSaid {
    pub key: String,
    pub words: String,
    pub heard: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FilterChip {
    pub kind: FacetKind,
    pub value: String,
    pub label: String,
    /// The label for a screen reader: a language says its name in the language of the app
    /// too, "Language: Tamil, தமிழ்". The name in its own script alone does not match "in
    /// Tamil" of the books, and a voice without the script may not say it
    /// (`docs/ui/accessibility.md`, "The robots").
    pub spoken: String,
}

/// The name of a language for a screen reader: its name in the language of the app, then
/// its name in its own script if that differs, "Tamil, தமிழ்". The chips show the name in
/// its own script only.
pub fn language_spoken(code: &str) -> String {
    let name = ryn_api::language_name(code);
    let own = own_language_name(code);
    if name == own {
        name.to_owned()
    } else {
        text!("library-filter-language-spoken", name = name, own = own)
    }
}

impl FilterChip {
    fn new(kind: FacetKind, value: &str) -> FilterChip {
        let shown = match kind {
            FacetKind::Language => own_language_name(value).to_owned(),
            FacetKind::Format => ryn_api::BookKind::from_value(value)
                .map_or(value, |k| k.label())
                .to_owned(),
            FacetKind::Genre => ryn_api::Genre::from_id(value)
                .map_or(value, |g| g.label())
                .to_owned(),
            _ => value.to_owned(),
        };
        let shown = shown.as_str();
        let label = match kind {
            FacetKind::Shelf | FacetKind::SmartShelf => text!("library-chip-shelf", value = shown),
            FacetKind::Author => text!("library-chip-author", value = shown),
            FacetKind::Series => text!("library-chip-series", value = shown),
            FacetKind::Language => text!("library-chip-language", value = shown),
            FacetKind::Format => text!("library-chip-format", value = shown),
            FacetKind::Genre => text!("library-chip-genre", value = shown),
            FacetKind::Tag => text!("library-chip-tag", value = shown),
        };
        let spoken = match kind {
            FacetKind::Language => text!(
                "library-chip-language",
                value = language_spoken(value).as_str()
            ),
            _ => label.clone(),
        };
        FilterChip {
            kind,
            value: value.to_owned(),
            label,
            spoken,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ShelfRow<'a> {
    pub kind: FacetKind,
    /// The value of [`LibraryState::toggle_facet`]: the name of a shelf, the ID of a smart
    /// shelf.
    pub value: &'a str,
    pub name: &'a str,
    pub count: u32,
}

/// A chip of the Filter panel: the value of its facet, and its label with the count of
/// its books ("Poetry 3").
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FacetChip {
    /// The value of [`LibraryState::toggle_facet`]: the ID of a genre
    /// (`ryn_api::Genre::id`), the code of a language, the value of a kind of book.
    pub value: String,
    pub label: String,
    /// The name of the chip for a screen reader: the count says what it counts, as the
    /// check boxes of the panel do, "Poetry, 3 books", not a bare number ("English 18")
    /// (`docs/ui/accessibility.md`, "The robots").
    pub spoken: String,
}

impl FacetChip {
    fn new(value: &str, shown: &str, spoken: &str, count: u32) -> FacetChip {
        FacetChip {
            value: value.to_owned(),
            label: format!("{} {}", shown, grouped(count.into())),
            spoken: text!(
                "library-filter-option-spoken",
                name = spoken,
                books = crate::format::books_text(count.into())
            ),
        }
    }
}

/// One chip of the row under the controls while filters are on (`LibraryFilter.dc.html`).
/// A press on a chip turns its filter off.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ShownFilter {
    Facet(FilterChip),
    /// "Only books on …", with the label of its chip.
    OnDevice(String),
}

/// What the front end loads after a change of the libraries or of the current library,
/// in the order of the fields. The list loads after the first three; the others wait
/// for it, so they do not slow it down.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct LibraryLoads {
    pub device_contents: bool,
    pub review_card: bool,
    pub stats: bool,
    pub notebook_books: bool,
    /// The check for books in an older format to convert.
    pub convert: bool,
    /// The count of Library health in the sidebar.
    pub health: bool,
    /// A file that the system gave the app at its start waits for the libraries.
    pub open_urls: bool,
}

#[derive(Debug, Clone)]
pub struct LibraryState {
    pub libraries: Vec<LibraryInfo>,
    pub current: Option<LibraryId>,
    pub query: BookQuery,
    pub layout: Layout,
    pub rows: Vec<BookRow>,
    /// Counts the changes of `rows`, so the list of books knows when to measure again.
    pub rows_version: u64,
    pub facets: Facets,
    /// The facets of the current filters and search: the counts of the status control.
    /// `None` until they are loaded.
    pub query_facets: Option<Facets>,
    pub filter_panel: FilterPanel,
    pub library_books: HashMap<LibraryId, u32>,
    /// The libraries that had books (`LibraryStats::had_books`): without a book now, they
    /// say "No books", not "No books yet".
    pub library_had_books: HashSet<LibraryId>,
    pub loaded: bool,
    pub offline: BTreeSet<BookId>,
    pub extras: LibraryExtras,
    /// The list requests. Older answers are dropped.
    pub lists_asked: Asks,
    /// The search text of the query that `rows` answer. While the answer of a new search
    /// text has not come, the rows are those of the text before.
    pub rows_text: Option<String>,
    /// The filters of the query that `rows` answer. While the answer of new filters has
    /// not come, the line "Showing 21 of 21 books: Shelf: …" counted the rows before, and
    /// a new smart shelf had its ID in place of its name.
    pub rows_filter: Option<ryn_api::Filter>,
    /// The number of the last opened sheet of a smart shelf.
    pub smart_sheets: u64,
    /// The line of the filters that a screen reader heard last ([`Self::showing_speech`]).
    pub showing_said: Option<ShowingSaid>,
    /// The removals that wait for the end of their held toast. Their books stay out of
    /// `rows` until then.
    pub removing: crate::library::removing::Removing,
}

/// What the front end runs after [`ViewState::apply_connection`], in this order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ConnectionLoaded {
    /// The connection changed: the front end tells the other windows.
    pub changed: bool,
    /// Then, if this is true, it opens the place where this device pairs
    /// (`ServerState::must_open_pairing`).
    pub open_pairing: bool,
}

/// What [`crate::library::actions::refresh_then`] needs. `generation` is the number of this
/// request: an older answer is dropped.
#[derive(Debug, Clone, PartialEq)]
pub struct RefreshRequest {
    pub library: LibraryId,
    pub query: BookQuery,
    pub generation: u64,
}

/// What the front end does after [`ViewState::apply_refresh`], in the order of the fields.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct RefreshFollowUp {
    /// A chosen smart shelf went: the list shows again.
    pub refresh_again: bool,
    pub load_detail: Option<BookId>,
    pub load_series: bool,
}

/// What [`crate::library::actions::load_library_books`] needs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LibraryBooksRequest {
    pub libraries: Vec<LibraryId>,
    /// True while the app shows another device.
    pub remote: bool,
}

/// While an import brings books, at most this many empty tiles stand for the next ones
/// (`ImportProgress.dc.html`).
pub const IMPORT_PLACEHOLDERS: usize = 2;

/// What the front end does after [`LibraryState::apply_search_entry`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SearchPicked {
    /// A book: the front end selects it. The search stays.
    Book(BookId),
    /// An author or a series: the search went and its filter is on. The front end empties
    /// the search field and loads the list.
    Filter,
}

impl Default for LibraryState {
    fn default() -> LibraryState {
        LibraryState {
            libraries: Vec::new(),
            current: None,
            query: BookQuery {
                sort: SortKey::Recent,
                descending: true,
                ..BookQuery::default()
            },
            layout: Layout::default(),
            rows: Vec::new(),
            rows_version: 0,
            facets: Facets::default(),
            query_facets: None,
            filter_panel: FilterPanel::default(),
            library_books: HashMap::new(),
            library_had_books: HashSet::new(),
            loaded: false,
            offline: BTreeSet::new(),
            extras: LibraryExtras::default(),
            lists_asked: Asks::default(),
            rows_text: None,
            rows_filter: None,
            smart_sheets: 0,
            showing_said: None,
            removing: Default::default(),
        }
    }
}

impl LibraryState {
    pub fn current_library(&self) -> Option<&LibraryInfo> {
        let id = self.current.as_ref()?;
        self.libraries.iter().find(|l| &l.id == id)
    }

    pub fn set_status_tab(&mut self, status: Option<StatusFilter>) {
        self.query.filter.status = status;
    }

    pub fn status_tab_on(&self, status: Option<StatusFilter>) -> bool {
        self.query.filter.status == status
    }

    /// The place of the library that the window shows, for a screen reader: its name and
    /// its line ("Comics, No books yet"). `None` before the libraries load.
    pub fn spoken_place(&self) -> Option<String> {
        let library = self.current_library()?;
        let line = self.library_line(&library.id);
        Some(text!(
            "library-welcome-spoken",
            name = library.name.as_str(),
            line = line.as_str()
        ))
    }

    /// What a live status of the library window says when "Open" of Settings › Libraries
    /// brought it to the front on `library`: "The window now shows Comics, No books yet."
    /// The window takes the focus before Orca handles the key, and Orca says only "Readwyn
    /// frame" (`docs/ui/accessibility.md`, "The robots"). `None` until the window shows
    /// `library` with a list of books that came after `rows_version` (the version of the
    /// rows as the library opened), so that the line counts its books.
    pub fn opened_library_spoken(&self, library: &LibraryId, rows_version: u64) -> Option<String> {
        if self.current.as_ref() != Some(library)
            || !self.loaded
            || self.rows_version == rows_version
        {
            return None;
        }
        let place = self.spoken_place()?;
        Some(text!(
            "window-library-opened-spoken",
            place = place.as_str()
        ))
    }

    pub fn library_line(&self, library: &LibraryId) -> String {
        let books = if self.current.as_ref() == Some(library) && self.loaded {
            Some(u64::from(self.facets.total))
        } else {
            self.library_books.get(library).map(|&n| u64::from(n))
        };
        switcher_line(
            &ryn_api::Connection::this_mac(""),
            books,
            self.library_had_books.contains(library),
        )
    }

    pub fn library_total(&self) -> u32 {
        self.facets.total
    }

    /// The count that the status tab of `status` shows, or none while the first list of the
    /// library has not come: a count of 0 then would be wrong, and a screen reader would
    /// say it (`docs/ui/accessibility.md`, "The robots").
    pub fn status_tab_shown_count(&self, status: Option<StatusFilter>) -> Option<u32> {
        (self.loaded && self.query_facets.is_some()).then(|| self.status_tab_count(status))
    }

    /// True if the rows answer the search text of the query now. While a new search text
    /// waits for its answer, the results under the search field are those of the text
    /// before, and a screen reader must not say them.
    pub fn rows_answer_search(&self) -> bool {
        self.rows_text == self.query.filter.text
    }

    /// True if the rows answer the filters of the query now: the line of the filters says
    /// its count only then (`docs/ui/accessibility.md`, "The robots").
    pub fn rows_answer_filters(&self) -> bool {
        self.rows_filter.as_ref() == Some(&self.query.filter)
    }

    /// What the line of the filters does for a screen reader as it shows with its count and
    /// its filters (`key`), and the words of its live node (`words`: `key` and the status
    /// tab). A new `key` is live for [`SHOWING_SAID`]; a `key` that a screen reader said is
    /// not said again when the line shows again. A change of the status tab alone keeps the
    /// `key`: the tab says its own count, and otherwise the line says the same count again
    /// after each arrow key on the tabs (`docs/ui/accessibility.md`, "The robots").
    pub fn showing_speech(&mut self, key: &str, words: &str) -> ShowingSpeech {
        match &self.showing_said {
            Some(said) if said.key == key && said.heard => ShowingSpeech::Said,
            Some(said) if said.key == key => ShowingSpeech::Saying,
            _ => {
                self.showing_said = Some(ShowingSaid {
                    key: key.to_owned(),
                    words: words.to_owned(),
                    heard: false,
                });
                ShowingSpeech::New
            }
        }
    }

    /// The live line of the filters while its words are new: its key and the words that it
    /// showed with. The live node keeps them, also while the rows wait for a new status tab
    /// and when the tab changes its words: a live node that left the tree, or whose name
    /// changed, was said again (`docs/ui/accessibility.md`, "The rules that the robots
    /// showed").
    pub fn showing_live(&self) -> Option<&ShowingSaid> {
        self.showing_said.as_ref().filter(|said| !said.heard)
    }

    /// [`SHOWING_SAID`] went by since the line of the filters showed with `key`. A key
    /// that changed since then stays live.
    pub fn showing_heard(&mut self, key: &str) {
        if let Some(said) = &mut self.showing_said
            && said.key == key
        {
            said.heard = true;
        }
    }

    /// The label of the chosen status tab, or none for All.
    pub fn chosen_status_tab(&self) -> Option<&'static str> {
        let status = self.query.filter.status?;
        status_tabs()
            .into_iter()
            .find(|(_, s)| *s == Some(status))
            .map(|(label, _)| label)
    }

    /// No filter is on: the line of the next filters is said, also with the same words.
    pub fn forget_showing(&mut self) {
        self.showing_said = None;
    }

    /// The shelves that the Shelf section of the Filter panel shows before "Show all":
    /// [`FILTER_SHELVES`], or every chosen shelf. After "Show all", the shelf at this place
    /// is the first that was hidden.
    pub fn filter_shelves_shown(&self) -> usize {
        let filter = &self.query.filter;
        let chosen = filter.chosen_shelves().len() + filter.smart_shelves.len();
        FILTER_SHELVES.max(chosen)
    }

    /// The count of the books of the tab of `status`. It follows the other filters and the
    /// search ([`Self::query_facets`]).
    pub fn status_tab_count(&self, status: Option<StatusFilter>) -> u32 {
        let facets = self.query_facets.as_ref().unwrap_or(&self.facets);
        match status {
            None => facets.total,
            Some(StatusFilter::Is(status)) => facets
                .statuses
                .iter()
                .find(|(s, _)| *s == status)
                .map_or(0, |(_, count)| *count),
            Some(StatusFilter::NoStatus) => 0,
        }
    }

    /// The chips of the filters that are on (`LibraryFilter.dc.html`): "Shelf:
    /// Victorian", "Author: George Eliot", in the order of the Filter panel.
    pub fn filter_chips(&self) -> Vec<FilterChip> {
        let f = &self.query.filter;
        let mut chips = Vec::new();
        for shelf in f.chosen_shelves() {
            chips.push(FilterChip::new(FacetKind::Shelf, shelf));
        }
        for id in &f.smart_shelves {
            let mut chip = FilterChip::new(FacetKind::SmartShelf, id);
            if let Some(shelf) = self.facets.smart_shelves.iter().find(|s| s.id == *id) {
                chip.label = text!("library-chip-shelf", value = shelf.name.as_str());
                chip.spoken = chip.label.clone();
            }
            chips.push(chip);
        }
        if let Some(genre) = &f.genre {
            chips.push(FilterChip::new(FacetKind::Genre, genre));
        }
        for tag in f.chosen_tags() {
            chips.push(FilterChip::new(FacetKind::Tag, tag));
        }
        for author in f.chosen_authors() {
            chips.push(FilterChip::new(FacetKind::Author, author));
        }
        if let Some(series) = &f.series {
            chips.push(FilterChip::new(FacetKind::Series, series));
        }
        if let Some(language) = &f.language {
            chips.push(FilterChip::new(FacetKind::Language, language));
        }
        if let Some(kind) = f.kind {
            chips.push(FilterChip::new(FacetKind::Format, kind.value()));
        }
        chips
    }

    pub fn toggle_status(&mut self, status: StatusFilter) {
        self.query.filter.toggle_status(status);
    }

    pub fn toggle_facet(&mut self, kind: FacetKind, value: &str) {
        self.query.filter.toggle_facet(kind, value);
    }

    pub fn facet_active(&self, kind: FacetKind, value: &str) -> bool {
        self.query.filter.facet_active(kind, value)
    }

    /// Clicking the active sort key reverses the direction. Another key sorts with the
    /// natural direction for that key: newest, highest, or most read first, titles and
    /// authors A to Z.
    pub fn choose_sort(&mut self, key: SortKey) {
        if self.query.sort == key {
            self.query.descending = !self.query.descending;
        } else {
            self.query.sort = key;
            self.query.descending = key.starts_descending();
        }
    }

    pub fn sort_by(&mut self, key: SortKey) {
        if self.query.sort != key {
            self.choose_sort(key);
        }
    }

    pub fn set_search(&mut self, text: &str) {
        let text = text.trim();
        self.query.filter.text = (!text.is_empty()).then(|| text.to_owned());
    }

    /// The search turns off, and its results close. The chosen result stays.
    pub fn clear_search(&mut self) {
        self.set_search("");
        self.extras.search_open = false;
    }

    pub fn clear_filters(&mut self) {
        let text = self.query.filter.text.take();
        self.query.filter = Default::default();
        self.query.filter.text = text;
    }

    /// The shelf rows of the Filter panel: each chosen shelf first, then the smart shelves
    /// and the shelves, each by name. The panel shows [`FILTER_SHELVES`] rows and every
    /// chosen shelf, or all of them after "Show all". The second value is the text of the
    /// link, if shelves stay hidden.
    pub fn filter_shelf_rows(&self) -> (Vec<ShelfRow<'_>>, Option<String>) {
        let smart = self.facets.smart_shelves.iter().map(|s| ShelfRow {
            kind: FacetKind::SmartShelf,
            value: &s.id,
            name: &s.name,
            count: s.count,
        });
        let plain = self.facets.shelves.iter().map(|v| ShelfRow {
            kind: FacetKind::Shelf,
            value: &v.value,
            name: &v.value,
            count: v.count,
        });
        let mut shelves: Vec<ShelfRow<'_>> = smart.chain(plain).collect();
        let other = |row: &ShelfRow<'_>| !self.facet_active(row.kind, row.value);
        shelves.sort_by(|a, b| {
            other(a)
                .cmp(&other(b))
                .then_with(|| {
                    (b.kind == FacetKind::SmartShelf).cmp(&(a.kind == FacetKind::SmartShelf))
                })
                .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
        });
        let shown = self.filter_shelves_shown();
        if self.filter_panel.all_shelves || shelves.len() <= shown {
            return (shelves, None);
        }
        let total = shelves.len();
        shelves.truncate(shown);
        (
            shelves,
            Some(text!("library-show-all-shelves", count = total)),
        )
    }

    /// The rows of the Author section of the Filter panel. The reader can choose more than
    /// one author. The section shows [`FILTER_AUTHORS`] rows, or one row for each chosen
    /// author if more are chosen: the chosen authors first, then the authors with the most
    /// books. With text in "Find an author", it shows at most [`FILTER_AUTHORS_FOUND`]
    /// authors that hold the text. While authors stay hidden and the field is empty, a line
    /// under the rows counts them ([`Self::filter_authors_more`]).
    pub fn filter_author_rows(&self) -> Vec<&FacetValue> {
        let find = self.filter_panel.author_find.trim().to_lowercase();
        let mut authors: Vec<&FacetValue> = self
            .facets
            .authors
            .iter()
            .filter(|a| find.is_empty() || a.value.to_lowercase().contains(&find))
            .collect();
        authors.sort_by(|a, b| {
            let chosen = |v: &FacetValue| !self.facet_active(FacetKind::Author, &v.value);
            chosen(a)
                .cmp(&chosen(b))
                .then_with(|| b.count.cmp(&a.count))
                .then_with(|| a.value.cmp(&b.value))
        });
        let limit = if find.is_empty() {
            FILTER_AUTHORS.max(self.query.filter.chosen_authors().len())
        } else {
            FILTER_AUTHORS_FOUND
        };
        authors.truncate(limit);
        authors
    }

    /// The genre chips of the Filter panel: the chosen genre first, then the genres with the
    /// most books, and Other last. The panel shows [`FILTER_GENRES`] chips, or all of them
    /// after "All N". The second value is the text of the link, if genres stay hidden. A genre
    /// is the primary genre of a book (`ryn_library3d::genre::primary_genre`), and a chip names
    /// it as the list does ("Literary fiction"), not with the words of a metadata source. It is
    /// `Filter::genre`, the filter that a top genre of Stats sets: one genre at a time, with
    /// one chip above the books. If every book is Other and no genre filter is on, the section
    /// does not show.
    pub fn filter_genre_rows(&self) -> (Vec<FacetChip>, Option<String>) {
        let other = ryn_api::Genre::Other.id();
        let mut genres: Vec<&FacetValue> = self.facets.genres.iter().collect();
        // A library without any genre has only Other: the section says nothing.
        if genres.iter().all(|g| g.value == other) && self.query.filter.genre.is_none() {
            return (Vec::new(), None);
        }
        let label = |value: &str| {
            ryn_api::Genre::from_id(value)
                .map_or(value, |g| g.label())
                .to_owned()
        };
        genres.sort_by(|a, b| {
            let rest = |v: &FacetValue| !self.facet_active(FacetKind::Genre, &v.value);
            rest(a)
                .cmp(&rest(b))
                .then_with(|| (a.value == other).cmp(&(b.value == other)))
                .then_with(|| b.count.cmp(&a.count))
                .then_with(|| label(&a.value).cmp(&label(&b.value)))
        });
        let total = genres.len();
        let more = (!self.filter_panel.all_genres && total > FILTER_GENRES).then(|| {
            genres.truncate(FILTER_GENRES);
            text!("library-all-genres", count = total)
        });
        let chips = genres
            .into_iter()
            .map(|g| {
                let name = label(&g.value);
                FacetChip::new(&g.value, &name, &name, g.count)
            })
            .collect();
        (chips, more)
    }

    /// The language chips of the Filter panel, in the order of the facets. A chip shows
    /// the name in its own script, and says the name in the language of the app too
    /// ([`language_spoken`]).
    pub fn filter_language_rows(&self) -> Vec<FacetChip> {
        self.facets
            .languages
            .iter()
            .map(|value| {
                FacetChip::new(
                    &value.value,
                    own_language_name(&value.value),
                    &language_spoken(&value.value),
                    value.count,
                )
            })
            .collect()
    }

    /// The format chips of the Filter panel: each kind of book and its chip, "Comics 12".
    pub fn filter_format_rows(&self) -> Vec<(ryn_api::BookKind, FacetChip)> {
        self.facets
            .kinds
            .iter()
            .map(|(kind, count)| {
                (
                    *kind,
                    FacetChip::new(kind.value(), kind.label(), kind.label(), *count),
                )
            })
            .collect()
    }

    /// The rows of the Tag section of the Filter panel: the list `tags` of Edit details. The
    /// reader can choose more than one tag, and a book matches if it has any of them. The
    /// section shows [`FILTER_TAGS`] rows, or one row for each chosen tag if more are
    /// chosen: the chosen tags first, then the tags with the most books, each part by name.
    /// With text in "Find a tag", it shows at most [`FILTER_TAGS_FOUND`] tags that hold the
    /// text. While tags stay hidden and the field is empty, a line under the rows counts
    /// them ([`Self::filter_tags_more`]).
    pub fn filter_tag_rows(&self) -> Vec<&FacetValue> {
        let find = self.filter_panel.tag_find.trim().to_lowercase();
        let mut tags: Vec<&FacetValue> = self
            .facets
            .tags
            .iter()
            .filter(|t| find.is_empty() || t.value.to_lowercase().contains(&find))
            .collect();
        let rest = |v: &FacetValue| !self.facet_active(FacetKind::Tag, &v.value);
        tags.sort_by(|a, b| {
            rest(a)
                .cmp(&rest(b))
                .then_with(|| b.count.cmp(&a.count))
                .then_with(|| a.value.cmp(&b.value))
        });
        let limit = if find.is_empty() {
            FILTER_TAGS.max(self.query.filter.tags.len())
        } else {
            FILTER_TAGS_FOUND
        };
        tags.truncate(limit);
        tags.sort_by(|a, b| {
            rest(a)
                .cmp(&rest(b))
                .then_with(|| a.value.to_lowercase().cmp(&b.value.to_lowercase()))
        });
        tags
    }

    /// The line under the rows of the Tag section while tags stay hidden and no text is in
    /// "Find a tag": "3 of 41 tags · type to find more".
    pub fn filter_tags_more(&self) -> Option<String> {
        let total = self.facets.tags.len();
        let shown = self.filter_tag_rows().len();
        (self.filter_panel.tag_find.trim().is_empty() && total > shown).then(|| {
            text!(
                "library-filter-more-tags",
                shown = shown,
                count = total,
                total = grouped(total as u64)
            )
        })
    }

    /// The line under the rows of the Author section while authors stay hidden and no text
    /// is in "Find an author": "3 of 96 authors · type to find more".
    pub fn filter_authors_more(&self) -> Option<String> {
        let total = self.facets.authors.len();
        let shown = self.filter_author_rows().len();
        (self.filter_panel.author_find.trim().is_empty() && total > shown).then(|| {
            text!(
                "library-filter-more-authors",
                shown = shown,
                count = total,
                total = grouped(total as u64)
            )
        })
    }

    pub fn has_filters(&self) -> bool {
        self.query.filter.has_panel_filters()
    }

    /// The choice of the Series section of the Filter panel. The section has one choice:
    /// `None` ("Any series") turns the series filter off, and a series that is on stays
    /// on. The list of the section closes.
    pub fn choose_series(&mut self, series: Option<&str>) {
        match series {
            None => {
                if let Some(series) = self.query.filter.series.clone() {
                    self.toggle_facet(FacetKind::Series, &series);
                }
            }
            Some(series) => {
                if !self.facet_active(FacetKind::Series, series) {
                    self.toggle_facet(FacetKind::Series, series);
                }
            }
        }
        self.filter_panel.series_open = false;
    }

    /// True if the Format section of the Filter panel shows: the library has two or more
    /// kinds of book, or a kind filter is on.
    pub fn shows_format_filter(&self) -> bool {
        self.facets.kinds.len() >= 2 || self.query.filter.kind.is_some()
    }

    /// The count of the empty tiles that stand for the next books of the import that runs
    /// in the current library. Only the grid without filters shows them.
    pub fn import_placeholders(&self) -> usize {
        match running_import(&self.extras.jobs, self.current.as_ref()) {
            Some(job) if self.layout == Layout::Grid && !self.has_filters() => {
                (job.total.saturating_sub(job.done) as usize).min(IMPORT_PLACEHOLDERS)
            }
            _ => 0,
        }
    }

    pub fn search_results(&self) -> SearchResults {
        let query = self.query.filter.text.clone().unwrap_or_default();
        search_results(&self.rows, &self.facets, &query)
    }

    /// Moves the chosen search result by `step`, and opens the results. Returns false if
    /// no result shows: nothing changes.
    pub fn move_search(&mut self, step: isize) -> bool {
        let count = self.search_results().len();
        if count == 0 {
            return false;
        }
        let extras = &mut self.extras;
        extras.search_open = true;
        let index = extras.search_index.min(count - 1) as isize + step;
        extras.search_index = index.clamp(0, count as isize - 1) as usize;
        true
    }

    /// True if Down in the search field leaves it for the books: no result shows, or the
    /// chosen result of the open results is the last one. A screen reader that hears
    /// "result 1 of 1" expects Down to reach the book (`docs/ui/accessibility.md`, "The
    /// robots"). The results close.
    pub fn search_down_leaves(&mut self) -> bool {
        // An empty search shows no results.
        let count = if self.query.filter.text.is_some() {
            self.search_results().len()
        } else {
            0
        };
        let leaves = count == 0
            || (self.extras.search_open && self.extras.search_index.min(count - 1) + 1 >= count);
        if leaves {
            self.extras.search_open = false;
        }
        leaves
    }

    /// The book of the chosen search result, if the chosen result is a book.
    pub fn chosen_search_book(&self) -> Option<BookId> {
        let results = self.search_results();
        let index = self
            .extras
            .search_index
            .min(results.len().saturating_sub(1));
        match results.entry(index)? {
            SearchEntry::Book(book) => Some(book),
            _ => None,
        }
    }

    /// Opens the search result `index`, else the chosen result. The results close. An
    /// author or a series turns the search off and its filter on. `None` if nothing
    /// changes: Return with the results closed keeps the search as it is.
    pub fn apply_search_entry(&mut self, index: Option<usize>) -> Option<SearchPicked> {
        if index.is_none() && !self.extras.search_open {
            return None;
        }
        let results = self.search_results();
        let index = index.unwrap_or(self.extras.search_index);
        let entry = results.entry(index.min(results.len().saturating_sub(1)))?;
        self.extras.search_open = false;
        let (kind, value) = match entry {
            SearchEntry::Book(book) => return Some(SearchPicked::Book(book)),
            SearchEntry::Author(name) => (FacetKind::Author, name),
            SearchEntry::Series(name) => (FacetKind::Series, name),
        };
        self.set_search("");
        if !self.facet_active(kind, &value) {
            self.toggle_facet(kind, &value);
        }
        Some(SearchPicked::Filter)
    }

    /// True if a status tab shows. With filters of the Filter panel on, a tab without
    /// books goes, unless it is the chosen tab (`LibraryFilter.dc.html`).
    pub fn status_tab_shows(&self, status: Option<StatusFilter>) -> bool {
        status.is_none()
            || self.status_tab_on(status)
            || self.filter_chips().is_empty()
            || self.status_tab_count(status) > 0
    }

    pub fn drop_gone_smart_shelves(&mut self) -> bool {
        let known = &self.facets.smart_shelves;
        let chosen = &mut self.query.filter.smart_shelves;
        let before = chosen.len();
        chosen.retain(|id| known.iter().any(|s| s.id == *id));
        chosen.len() != before
    }

    pub fn offline_tab_counts(&self) -> (u32, u32) {
        (self.facets.total, self.offline.len() as u32)
    }

    pub fn apply_library_books(&mut self, reply: LibraryBooksReply) {
        for (id, books, had_books) in reply.counts {
            if had_books {
                self.library_had_books.insert(id.clone());
            } else {
                self.library_had_books.remove(&id);
            }
            self.library_books.insert(id, books);
        }
        self.extras.library_offline.extend(reply.offline);
        self.extras.this_mac_libraries = reply.this_mac;
    }
}

impl ViewState {
    /// Starts a new list request: an answer to an older request is dropped. It first ends
    /// an added view that no longer shows ([`ViewState::end_added`]). `None` if no
    /// library is open.
    pub fn refresh_request(&mut self) -> Option<RefreshRequest> {
        self.end_added();
        let library = self.library.current.clone()?;
        Some(RefreshRequest {
            library,
            query: self.list_query(),
            generation: self.library.lists_asked.ask(),
        })
    }

    /// Shows the answer of the list request `generation`. An older answer changes nothing.
    pub fn apply_refresh(&mut self, mut reply: RefreshReply, generation: u64) -> RefreshFollowUp {
        if !self.library.lists_asked.is_latest(generation) {
            return RefreshFollowUp::default();
        }
        // The status tabs do not count the books of a pending removal.
        self.uncount_removed(&reply.rows, &mut reply.query_facets);
        self.library.offline = reply.offline.into_iter().collect();
        // The page of a book keeps its book when a change takes the book out of the list: a
        // new status under a status tab, a new title under a search. Otherwise the page
        // loses its book and shows "Loading…" for good (`docs/ui/accessibility.md`, "The
        // robots"). So does the book of a menu over the library or Stats
        // ([`ViewState::hold_book_menu`]).
        let page = (self.screen == Screen::Book || self.holds_menu_book())
            .then(|| (self.book.selected, self.book.detail.take()));
        self.set_rows(reply.rows, reply.facets);
        if let Some((selected, detail)) = page {
            self.book.selected = selected;
            self.book.detail = detail;
        }
        self.library.query_facets = Some(reply.query_facets);
        self.library.rows_text = self.library.query.filter.text.clone();
        self.library.rows_filter = Some(self.library.query.filter.clone());
        let refresh_again = self.library.drop_gone_smart_shelves();
        self.notebook.counts = reply.notebook_counts;
        RefreshFollowUp {
            refresh_again,
            load_detail: self.book.selected,
            load_series: self.screen == Screen::Series,
        }
    }

    /// The message of the empty book list, or none ([`crate::library::empty_books_text`]).
    /// The line of a search shows only while the library can be reached: else the bar
    /// shows the tabs of the books available offline.
    pub fn empty_books_message(&self) -> Option<&'static str> {
        let search_line = self.library.query.filter.text.is_some() && !self.unreachable();
        crate::library::empty_books_text(self.library.loaded, self.sync.only_on_device, search_line)
    }

    /// Takes the connection that the backend gave with the libraries. After this, the window
    /// has seen the connection.
    pub fn apply_connection(&mut self, connection: Connection) -> ConnectionLoaded {
        let mut loaded = ConnectionLoaded::default();
        if connection != self.server.connection {
            // The figures that Stats kept belong to the libraries of the Mac before.
            self.stats.kept.clear();
            let before = std::mem::replace(&mut self.server.connection, connection);
            loaded = ConnectionLoaded {
                changed: true,
                open_pairing: self
                    .server
                    .must_open_pairing(&before, self.server.connection_seen),
            };
        }
        self.server.connection_seen = true;
        loaded
    }

    /// Takes the libraries, the sync services, and the defaults of Settings › E-readers
    /// ([`crate::sync::state::SyncState::apply_options_of`]). A change of the current
    /// library also converts its books.
    pub fn apply_libraries(
        &mut self,
        libraries: Vec<LibraryInfo>,
        services: ApiResult<Vec<ServiceInfo>>,
        device_options: DeviceOptions,
    ) -> LibraryLoads {
        let before = self.library.current.clone();
        self.set_libraries(libraries);
        let changed = self.library.current != before;
        if changed {
            self.notebook.clear_library();
        }
        match services {
            Ok(services) => self.sync.services = services,
            Err(error) => self.notices.error(error.message),
        }
        // The defaults of Settings › E-readers: a connected device with its own options
        // keeps them.
        self.sync.apply_options_of(None, device_options);
        if self.library.current.is_none() {
            self.library.loaded = true;
        }
        LibraryLoads {
            device_contents: true,
            review_card: true,
            stats: true,
            notebook_books: true,
            convert: changed,
            health: false,
            open_urls: true,
        }
    }

    /// The user chooses the library `id`.
    pub fn choose_library(&mut self, id: LibraryId) -> LibraryLoads {
        self.select_library(id);
        self.book.drop_highlights();
        LibraryLoads {
            device_contents: true,
            // The card of year in review is of each library.
            review_card: true,
            stats: true,
            notebook_books: true,
            convert: true,
            health: true,
            open_urls: false,
        }
    }

    /// The chips of the row under the controls: the filters of the Filter panel, then
    /// "Only books on …". The row shows if a chip shows.
    pub fn shown_filters(&self) -> Vec<ShownFilter> {
        let mut shown: Vec<ShownFilter> = self
            .library
            .filter_chips()
            .into_iter()
            .map(ShownFilter::Facet)
            .collect();
        if self.sync.only_on_device {
            shown.push(ShownFilter::OnDevice(self.sync.only_on_device_chip()));
        }
        shown
    }

    /// Turns "Only books on …" on or off. Returns true if the list loads again: the
    /// filter turns "Group series" off and on ([`ViewState::list_query`]).
    pub fn toggle_only_on_device(&mut self) -> bool {
        self.sync.only_on_device = !self.sync.only_on_device;
        self.appearance.group_series
    }

    /// Shows only the books available offline, or all books (`LibraryOffline.dc.html`).
    /// Returns true if the list loads again, as [`ViewState::toggle_only_on_device`].
    pub fn set_only_offline(&mut self, only: bool) -> bool {
        self.library.extras.only_offline = only;
        self.appearance.group_series
    }

    /// The current library, if this device converts its books in an older format.
    pub fn convert_request(&self) -> Option<LibraryId> {
        if !self.server.connection.converts_books() {
            return None;
        }
        self.library.current.clone()
    }

    /// Takes the report of [`crate::library::actions::convert_library`]. The state does
    /// not keep it. Returns true if a book changed: the list loads again.
    pub fn apply_convert(&mut self, report: &ConversionReport) -> bool {
        !report.converted.is_empty()
    }

    /// True if the tile of `book` shows that this Mac keeps it: the app shows another
    /// device, and the book is available offline.
    pub fn book_kept(&self, book: BookId) -> bool {
        self.server.connection.shows_another_mac() && self.library.offline.contains(&book)
    }

    /// The name of the other device, if the app shows it and this computer does not keep
    /// `book`: the book is only there, and a screen reader hears where it is
    /// (`docs/ui/accessibility.md`, "The robots").
    pub fn book_only_on(&self, book: BookId) -> Option<&str> {
        (self.server.connection.shows_another_mac() && !self.library.offline.contains(&book))
            .then_some(self.server.connection.name.as_str())
    }

    pub fn library_books_request(&self) -> LibraryBooksRequest {
        LibraryBooksRequest {
            libraries: self
                .library
                .libraries
                .iter()
                .map(|l| l.id.clone())
                .collect(),
            remote: self.server.connection.shows_another_mac(),
        }
    }

    /// Takes the appearance of the app. Returns true if the accent changed.
    pub fn apply_appearance(&mut self, appearance: Appearance) -> bool {
        let accent_changed = appearance.accent != self.appearance.accent;
        self.appearance = appearance;
        accent_changed
    }
}

#[cfg(test)]
#[path = "state_tests.rs"]
mod tests;
