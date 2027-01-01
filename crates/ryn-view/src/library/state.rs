use std::collections::{BTreeSet, HashMap, HashSet};

use ryn_api::{
    ApiResult, Appearance, BookId, BookQuery, BookRow, Connection, ConversionReport, DeviceOptions,
    FacetKind, FacetValue, Facets, LibraryId, LibraryInfo, ReadingStatus, ServiceInfo, SortKey,
    StatusFilter,
};

use crate::asks::Asks;
use crate::format::{grouped, own_language_name, switcher_line};
use crate::library::actions::{LibraryBooksReply, RefreshReply, TabBooks};
use crate::library::{LibraryExtras, SearchEntry, SearchResults, running_import, search_results};
use crate::state::{Layout, NotebookView, Screen, ViewState};
use ryn_text::text;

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

pub fn sort_order_rows(key: SortKey) -> [(&'static str, bool); 2] {
    let (descending, ascending) = sort_directions(key);
    if key == SortKey::Author {
        [(ascending, false), (descending, true)]
    } else {
        [(descending, true), (ascending, false)]
    }
}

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

/// A screen reader has said the line of the filters by then.
pub const SHOWING_SAID: std::time::Duration = std::time::Duration::from_secs(2);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShowingSpeech {
    New,
    Saying,
    Said,
}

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
    /// A language gives its name in the language of the app too: a voice without the script may not
    /// say "தமிழ்".
    pub spoken: String,
}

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
    pub value: &'a str,
    pub name: &'a str,
    pub count: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FacetChip {
    pub value: String,
    pub label: String,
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

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ShownFilter {
    Facet(FilterChip),
    OnDevice(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct LibraryLoads {
    pub device_contents: bool,
    pub review_card: bool,
    pub notebook_books: bool,
    pub convert: bool,
    pub health: bool,
    pub words: bool,
    pub open_urls: bool,
}

#[derive(Debug, Clone)]
pub struct LibraryState {
    pub libraries: Vec<LibraryInfo>,
    pub current: Option<LibraryId>,
    pub query: BookQuery,
    pub layout: Layout,
    pub rows: Vec<BookRow>,
    /// Goes up with each change of `rows`: the list of books measures again only then.
    pub rows_version: u64,
    pub facets: Facets,
    pub query_facets: Option<Facets>,
    /// `None` if "Only books on" the device is off, or if its list did not come yet.
    pub tab_books: Option<TabBooks>,
    pub filter_panel: FilterPanel,
    pub library_books: HashMap<LibraryId, u32>,
    pub library_had_books: HashSet<LibraryId>,
    pub loaded: bool,
    /// Unlike `loaded`, a switch of the library keeps it: files and links from outside wait only
    /// for the first list of the window.
    pub first_list_came: bool,
    pub offline: BTreeSet<BookId>,
    pub extras: LibraryExtras,
    pub lists_asked: Asks,
    pub rows_text: Option<String>,
    pub rows_filter: Option<ryn_api::Filter>,
    pub rows_of: Option<(LibraryId, BookQuery)>,
    /// Goes up if `rows` answer another library or query, or hold books that the user added: the
    /// list of books then starts at its top.
    pub rows_start: u64,
    pub smart_sheets: u64,
    pub showing_said: Option<ShowingSaid>,
    pub removing: crate::library::removing::Removing,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ConnectionLoaded {
    pub changed: bool,
    pub open_pairing: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct RefreshRequest {
    pub library: LibraryId,
    pub query: BookQuery,
    pub generation: u64,
    pub counts_tab_books: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct RefreshFollowUp {
    pub refresh_again: bool,
    pub load_detail: Option<BookId>,
    pub load_series: bool,
    pub open_search_result: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LibraryBooksRequest {
    pub libraries: Vec<LibraryId>,
    pub remote: bool,
}

pub const IMPORT_PLACEHOLDERS: usize = 2;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SearchPicked {
    Book(BookId),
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
            tab_books: None,
            filter_panel: FilterPanel::default(),
            library_books: HashMap::new(),
            library_had_books: HashSet::new(),
            loaded: false,
            first_list_came: false,
            offline: BTreeSet::new(),
            extras: LibraryExtras::default(),
            lists_asked: Asks::default(),
            rows_text: None,
            rows_filter: None,
            rows_of: None,
            rows_start: 0,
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

    pub fn spoken_place(&self) -> Option<String> {
        let library = self.current_library()?;
        let line = self.library_line(&library.id);
        Some(text!(
            "library-welcome-spoken",
            name = library.name.as_str(),
            line = line.as_str()
        ))
    }

    /// The window takes the focus before Orca handles the key, and Orca says only "Readwyn frame".
    /// `rows_version` is the version of the rows as `library` opened: the line waits for the rows
    /// of that library.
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

    pub fn rows_answer_search(&self) -> bool {
        self.rows_text == self.query.filter.text
    }

    pub fn rows_answer_filters(&self) -> bool {
        self.rows_filter.as_ref() == Some(&self.query.filter)
    }

    /// `words` is `key` and the status tab. A change of the tab alone keeps the `key`: otherwise a
    /// screen reader says the same count again after each arrow key on the tabs.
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

    /// The live node keeps the words that it showed with: a live node that leaves the tree, or
    /// whose name changes, is said again.
    pub fn showing_live(&self) -> Option<&ShowingSaid> {
        self.showing_said.as_ref().filter(|said| !said.heard)
    }

    pub fn showing_heard(&mut self, key: &str) {
        if let Some(said) = &mut self.showing_said
            && said.key == key
        {
            said.heard = true;
        }
    }

    pub fn chosen_status_tab(&self) -> Option<&'static str> {
        let filter = &self.query.filter;
        let status = filter.status.filter(|_| filter.text.is_none())?;
        status_tabs()
            .into_iter()
            .find(|(_, s)| *s == Some(status))
            .map(|(label, _)| label)
    }

    pub fn forget_showing(&mut self) {
        self.showing_said = None;
    }

    pub fn filter_shelves_shown(&self) -> usize {
        let filter = &self.query.filter;
        let chosen = filter.chosen_shelves().len() + filter.smart_shelves.len();
        FILTER_SHELVES.max(chosen)
    }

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

    pub fn clear_search(&mut self) {
        self.set_search("");
        self.extras.search_open = false;
    }

    pub fn clear_filters(&mut self) {
        let text = self.query.filter.text.take();
        self.query.filter = Default::default();
        self.query.filter.text = text;
    }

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

    pub fn filter_genre_rows(&self) -> (Vec<FacetChip>, Option<String>) {
        let other = ryn_api::Genre::Other.id();
        let mut genres: Vec<&FacetValue> = self.facets.genres.iter().collect();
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

    pub fn shows_format_filter(&self) -> bool {
        self.facets.kinds.len() >= 2 || self.query.filter.kind.is_some()
    }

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

    /// A result that the user moved to is on the screen, so it needs no wait.
    fn first_result_comes(&self) -> bool {
        self.extras.search_index == 0 && !self.rows_answer_search()
    }

    pub fn move_search(&mut self, step: isize) -> bool {
        self.extras.return_waits_for = None;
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

    pub fn search_down_leaves(&mut self) -> bool {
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

    pub fn chosen_search_book(&self) -> Option<BookId> {
        if self.first_result_comes() {
            return None;
        }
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

    fn take_search_entry(&mut self, index: Option<usize>) -> Option<SearchEntry> {
        if index.is_none() {
            if !self.extras.search_open {
                return None;
            }
            if self.first_result_comes() {
                self.extras.return_waits_for = self.query.filter.text.clone();
                return None;
            }
        }
        let results = self.search_results();
        let index = index.unwrap_or(self.extras.search_index);
        let entry = results.entry(index.min(results.len().saturating_sub(1)))?;
        self.extras.search_open = false;
        Some(entry)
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
    pub fn status_tab_shown_count(&self, status: Option<StatusFilter>) -> Option<u32> {
        (self.library.loaded && self.library.query_facets.is_some() && self.tabs_counted())
            .then(|| self.status_tab_count(status))
    }

    fn tabs_counted(&self) -> bool {
        !self.sync.only_on_device || self.library.tab_books.is_some()
    }

    pub fn status_tab_count(&self, status: Option<StatusFilter>) -> u32 {
        if self.sync.only_on_device {
            return self.device_tab_count(status);
        }
        let facets = self
            .library
            .query_facets
            .as_ref()
            .unwrap_or(&self.library.facets);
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

    fn device_tab_count(&self, status: Option<StatusFilter>) -> u32 {
        let (Some(books), Some(contents)) = (&self.library.tab_books, &self.sync.device_contents)
        else {
            return 0;
        };
        let counts = |book: &&BookId| {
            books.get(book).is_some_and(|of_book| match status {
                None => true,
                Some(StatusFilter::Is(status)) => *of_book == Some(status),
                Some(StatusFilter::NoStatus) => false,
            })
        };
        contents.in_library.iter().filter(counts).count() as u32
    }

    pub fn status_tab_shows(&self, status: Option<StatusFilter>) -> bool {
        status.is_none()
            || self.library.status_tab_on(status)
            || self.filter_count() == 0
            || !self.tabs_counted()
            || self.status_tab_count(status) > 0
    }

    pub fn apply_search_entry(&mut self, index: Option<usize>) -> Option<SearchPicked> {
        let (kind, value) = match self.library.take_search_entry(index)? {
            SearchEntry::Book(book) => return Some(SearchPicked::Book(book)),
            SearchEntry::Author(name) => (FacetKind::Author, name),
            SearchEntry::Series(name) => (FacetKind::Series, name),
        };
        self.library_with(kind, &value);
        Some(SearchPicked::Filter)
    }

    pub fn refresh_request(&mut self) -> Option<RefreshRequest> {
        self.end_added();
        let library = self.library.current.clone()?;
        Some(RefreshRequest {
            library,
            query: self.list_query(),
            generation: self.library.lists_asked.ask(),
            counts_tab_books: self.sync.only_on_device,
        })
    }

    pub fn apply_refresh(&mut self, mut reply: RefreshReply, generation: u64) -> RefreshFollowUp {
        if !self.library.lists_asked.is_latest(generation) {
            return RefreshFollowUp::default();
        }
        self.uncount_removed(&reply.rows, &mut reply.query_facets);
        self.library.offline = reply.offline.into_iter().collect();
        // A change can take the open book out of the list, for example a new status under a status
        // tab. Without this, the page shows "Loading…" for good.
        let page = (self.screen == Screen::Book || self.holds_menu_book())
            .then(|| (self.book.selected, self.book.detail.take()));
        self.set_rows(reply.rows, reply.facets);
        if let Some((selected, detail)) = page {
            self.book.selected = selected;
            self.book.detail = detail;
        }
        self.library.query_facets = Some(reply.query_facets);
        self.library.tab_books = reply
            .tab_books
            .map(|books| self.tab_books_without_removed(books));
        self.library.rows_text = self.library.query.filter.text.clone();
        self.library.rows_filter = Some(self.library.query.filter.clone());
        let answer = self.library.current.clone().zip(Some(self.list_query()));
        if self.library.rows_of != answer {
            self.library.rows_of = answer;
            self.library.rows_start += 1;
        }
        let refresh_again = self.library.drop_gone_smart_shelves();
        let waits = self.library.extras.return_waits_for.take();
        self.notebook.counts = reply.notebook_counts;
        RefreshFollowUp {
            refresh_again,
            load_detail: self.book.selected,
            load_series: self.screen == Screen::Series,
            open_search_result: waits.is_some()
                && waits == self.library.rows_text
                && self.library.extras.search_open
                && self.screen == Screen::Library,
        }
    }

    pub fn refresh_failed(&mut self, generation: u64) {
        if self.library.lists_asked.is_latest(generation) {
            self.library.extras.return_waits_for = None;
        }
    }

    pub fn empty_books_message(&self) -> Option<&'static str> {
        let search_line = self.library.query.filter.text.is_some() && !self.unreachable();
        crate::library::empty_books_text(self.library.loaded, self.sync.only_on_device, search_line)
    }

    pub fn apply_connection_unread(&mut self, why: String) {
        if self.library.libraries.is_empty() {
            self.server.connection_unread = Some(why);
        } else {
            self.notices
                .error(ryn_text::text!("server-not-loaded", reason = why.as_str()));
        }
    }

    /// The error of the failed tries ends before the libraries load: another computer can be slow.
    pub fn connection_reads_again(&mut self) -> bool {
        let Some(why) = &self.server.connection_unread else {
            return false;
        };
        let reason = why.as_str();
        for failure in [
            ryn_text::text!("server-not-loaded", reason = reason),
            ryn_text::text!("server-not-connected", reason = reason),
            ryn_text::text!("library-libraries-not-loaded", reason = reason),
            ryn_text::text!("library-list-not-updated", reason = reason),
        ] {
            self.notices.end_error(&failure);
        }
        true
    }

    pub fn apply_connection(&mut self, connection: Connection) -> ConnectionLoaded {
        let changed = self.connection_reads_again();
        self.server.connection_unread = None;
        let mut loaded = ConnectionLoaded {
            changed,
            ..ConnectionLoaded::default()
        };
        if connection != self.server.connection {
            self.stats.kept.clear();
            let before = std::mem::replace(&mut self.server.connection, connection);
            if self.server.connection.is_other_server_than(&before) {
                self.forget_jobs_of_server();
            }
            loaded = ConnectionLoaded {
                changed: true,
                open_pairing: self
                    .server
                    .must_open_pairing(&before, self.server.connection_seen),
            };
        }
        self.server.connection_seen = true;
        self.drop_hidden_status_filter();
        self.end_only_offline();
        loaded
    }

    pub fn apply_libraries(
        &mut self,
        libraries: Vec<LibraryInfo>,
        services: ApiResult<Vec<ServiceInfo>>,
        device_options: Option<ApiResult<DeviceOptions>>,
    ) -> LibraryLoads {
        let before = self.library.current.clone();
        self.set_libraries(libraries);
        let changed = self.library.current != before;
        if changed {
            self.notebook.clear_library();
        }
        match services {
            Ok(services) => self.sync.services = services,
            Err(error) => self.notices.failure(error, |reason| {
                ryn_text::text!("sync-services-not-loaded", reason = reason)
            }),
        }
        match device_options {
            Some(Ok(options)) => {
                self.sync.apply_options_of(None, options);
            }
            Some(Err(error)) => self.notices.failure(error, |reason| {
                ryn_text::text!("sync-not-loaded", reason = reason)
            }),
            None => {}
        }
        if self.library.current.is_none() {
            self.library.loaded = true;
            self.library.first_list_came = true;
        }
        LibraryLoads {
            device_contents: true,
            review_card: true,
            notebook_books: true,
            convert: changed,
            health: self.screen == Screen::Health,
            words: self.screen == Screen::Notebook && self.notebook_view() == NotebookView::Words,
            open_urls: true,
        }
    }

    pub fn choose_library(&mut self, id: LibraryId) -> LibraryLoads {
        self.select_library(id);
        self.book.drop_highlights();
        LibraryLoads {
            device_contents: true,
            review_card: true,
            notebook_books: true,
            convert: true,
            health: true,
            words: false,
            open_urls: false,
        }
    }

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

    /// True if the list loads again: this filter turns "Group series" off and on (`list_query`), and
    /// the status tabs count the books on the device from `tab_books`.
    pub fn toggle_only_on_device(&mut self) -> bool {
        self.sync.only_on_device = !self.sync.only_on_device;
        self.library.tab_books = None;
        self.sync.only_on_device || self.appearance.group_series
    }

    pub fn set_only_offline(&mut self, only: bool) -> bool {
        self.library.extras.only_offline = only;
        self.appearance.group_series
    }

    pub(crate) fn end_only_offline(&mut self) {
        self.library.extras.only_offline &= self.unreachable();
    }

    pub fn convert_request(&self) -> Option<LibraryId> {
        if !self.server.connection.converts_books() {
            return None;
        }
        self.library.current.clone()
    }

    pub fn apply_convert(&mut self, result: ApiResult<ConversionReport>) -> bool {
        match result {
            Ok(report) => !report.converted.is_empty(),
            Err(error) => {
                // A file that does not read stops no other book: the list can have changed.
                self.notices.failure(error, |reason| {
                    ryn_text::text!("library-not-all-converted", reason = reason)
                });
                true
            }
        }
    }

    pub fn book_kept(&self, book: BookId) -> bool {
        self.server.connection.shows_another_mac() && self.library.offline.contains(&book)
    }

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

    pub fn apply_appearance(&mut self, appearance: Appearance) -> bool {
        let accent_changed = appearance.accent != self.appearance.accent;
        self.appearance = appearance;
        accent_changed
    }
}

#[cfg(test)]
#[path = "state_tests.rs"]
mod tests;
