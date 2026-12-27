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
    AccessRequest, BookId, BookQuery, BookRow, CalibreScan, Facets, GuestSees, ImportStep, Job,
    JobKind, JobState, Level, LibraryId, PendingChanges, ReadingStatus, SeriesGroup, SeriesNext,
    SeriesPage, SeriesStep, SortKey, UnseenImports, search_marks,
};

use crate::format::books_text;
use crate::state::{grouped, level_label, whole_percent};
use ryn_text::text;

#[derive(Debug, Clone, Default)]
pub struct LibraryExtras {
    pub jobs: Vec<Job>,
    pub pending: PendingChanges,
    pub pending_peak: u32,
    /// Of the same read as `pending`: the connection of the window can be older or newer.
    pub pending_waits: bool,
    pub only_offline: bool,
    pub this_mac_libraries: Option<usize>,
    pub library_offline: HashMap<LibraryId, u32>,
    pub checked_message: Option<String>,
    pub added: Option<Added>,
    pub imports_done: HashMap<LibraryId, ImportDone>,
    /// `None` until the window read them.
    pub unseen_imports: Option<UnseenImports>,
    pub search_open: bool,
    pub search_index: usize,
    pub return_waits_for: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImportDone {
    pub headline: String,
    pub problems: Option<String>,
    pub warnings: Vec<String>,
    pub more: Option<String>,
    pub follow_up: Option<ImportFollowUp>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImportFollowUp {
    pub warn: bool,
    pub books: Vec<BookId>,
    pub sync: Option<PathBuf>,
}

pub const IMPORT_DONE_WARNINGS: usize = 5;

#[derive(Debug, Clone, PartialEq)]
pub struct Added {
    pub books: Vec<BookId>,
    pub query: BookQuery,
    pub message: String,
    /// True: descending.
    pub sort_before: (SortKey, bool),
}

pub const SEARCH_BOOKS: usize = 5;
pub const SEARCH_NAMES: usize = 3;

#[derive(Debug, Clone, PartialEq)]
pub struct SearchBook {
    pub id: BookId,
    pub title: String,
    pub title_marks: Vec<Range<usize>>,
    pub sub: String,
    pub sub_marks: Vec<Range<usize>>,
    pub thumb: Option<PathBuf>,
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

    pub fn spoken(&self, index: usize, sees: GuestSees) -> String {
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
            with_status(words, book.status, book.percent, sees)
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

    pub fn said(&self, index: usize, sees: GuestSees) -> String {
        let spoken = self.spoken(index, sees);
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

pub fn search_line(count: u32, query: &str) -> String {
    text!(
        "library-search-line",
        count = count,
        shown = grouped(count.into()),
        query = query.trim()
    )
}

pub fn search_name_line(books: u32) -> String {
    text!("library-search-name-line", books = books_text(books.into()))
}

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

pub fn filter_button_spoken(on: u32) -> String {
    text!("library-filter-spoken", count = on)
}

pub fn filters_on(on: u32) -> String {
    text!("library-filters-on", count = on)
}

pub fn tile_authors(row: &BookRow) -> String {
    ryn_text::join_list(&row.authors)
}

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

#[derive(Debug, Clone, PartialEq)]
pub enum ProgressCell {
    Bar { percent: f32, text: String },
    Text(String),
}

#[derive(Debug, Clone, PartialEq)]
pub struct ListCells {
    pub progress: ProgressCell,
    /// In quarter stars.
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

pub fn showing_spoken_in_tab(line: &str, tab: Option<&str>, filters: &[String]) -> String {
    let mut all: Vec<String> = Vec::new();
    if let Some(tab) = tab {
        all.push(text!("library-showing-tab", tab = tab));
    }
    all.extend(filters.iter().cloned());
    showing_spoken(line, &all)
}

pub fn book_name(title: &str, row: &BookRow, sees: GuestSees) -> String {
    let book = crate::format::book_spoken(title, &row.authors, None, None);
    with_status(book, row.status, row.percent_read, sees)
}

pub fn series_name(series: &str, row: &BookRow) -> String {
    crate::format::book_spoken(
        &text!("library-series-item", series = series),
        &row.authors,
        None,
        None,
    )
}

fn with_status(
    book: String,
    status: Option<ReadingStatus>,
    percent: Option<f32>,
    sees: GuestSees,
) -> String {
    let book = match status {
        Some(status) => text!(
            "library-book-spoken-status",
            book = book,
            status = status.label()
        ),
        None if !sees.status => book,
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

pub fn book_description(row: &BookRow) -> String {
    let mut facts: Vec<String> = Vec::new();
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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BookItem<'a> {
    /// The place, from 1, and the count of the items. A series is one item.
    pub place: (usize, usize),
    pub selected: bool,
    pub series: bool,
    pub list_at: Option<ryn_api::Timestamp>,
    /// The host does not show the whole reading, so a missing date tells nothing.
    pub reading_hidden: bool,
    pub kept: bool,
    pub only_on: Option<&'a str>,
    pub audiobook: Option<BookAudiobook>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BookAudiobook {
    Making,
    Ready,
}

impl BookAudiobook {
    /// The share that is done is left out: Orca says each new description of the focused book.
    pub fn of(state: &ryn_api::AudiobookState) -> Option<BookAudiobook> {
        match state {
            ryn_api::AudiobookState::Creating { .. } => Some(BookAudiobook::Making),
            ryn_api::AudiobookState::Ready { .. } => Some(BookAudiobook::Ready),
            _ => None,
        }
    }
}

fn unread(row: &BookRow) -> bool {
    ryn_api::book_rows(std::slice::from_ref(row)).all(|book| {
        book.last_read.is_none()
            && book.percent_read.is_none_or(|percent| percent <= 0.0)
            && matches!(
                book.status,
                None | Some(ReadingStatus::ToRead | ReadingStatus::NextUp)
            )
    })
}

/// A book is a push button, and Orca 46 says neither the selected state nor the place of a push
/// button. So the description says both.
pub fn book_item_description(row: &BookRow, item: BookItem<'_>) -> String {
    let mut parts: Vec<String> = Vec::new();
    if item.selected {
        parts.push(text!("library-book-selected").to_owned());
    }
    if item.series {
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
        match row.last_read {
            Some(_) => parts.push(text!(
                "library-book-last-read",
                date = crate::format::short_date(row.last_read, now)
            )),
            None if item.reading_hidden => {}
            None if unread(row) => parts.push(text!("library-book-not-read").to_owned()),
            None => parts.push(text!("library-book-no-last-read").to_owned()),
        }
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
    join_facts(parts)
}

pub(crate) fn join_facts(parts: Vec<String>) -> String {
    let mut parts = parts.into_iter();
    let first = parts.next().unwrap_or_default();
    parts.fold(first, |all, part| {
        text!("library-book-facts-and", facts = all, fact = part)
    })
}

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

pub fn time_left(seconds: u64) -> String {
    match time_amount(seconds) {
        Some(time) => text!("library-left-about", time = time),
        None => text!("library-left-short").to_owned(),
    }
}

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

pub fn unseen_ends<'a>(unseen: &UnseenImports, jobs: &'a [Job]) -> Vec<&'a Job> {
    unseen
        .iter()
        .filter_map(|(library, id)| {
            // An import that a restarted server could not continue is a new job with a higher ID.
            jobs.iter()
                .filter(|job| job.kind == JobKind::Import && job.device.is_none())
                .filter(|job| &job.library == library && job.id >= *id)
                .min_by_key(|job| job.id)
        })
        .filter(|job| job.state != JobState::Running)
        .collect()
}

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
    let problem_books = job.problem_books;
    let hidden = job.warnings.len().saturating_sub(IMPORT_DONE_WARNINGS);
    ImportDone {
        headline,
        problems: (problem_books > 0)
            .then(|| text!("library-import-problems", count = problem_books)),
        warnings: job
            .warnings
            .iter()
            .take(IMPORT_DONE_WARNINGS)
            .cloned()
            .collect(),
        more: (hidden > 0).then(|| text!("library-import-more-warnings", count = hidden)),
        follow_up: None,
    }
}

pub fn import_title(job: &Job) -> String {
    match &job.device {
        Some(device) => text!("import-device-running", device = device.name.as_str()),
        None => text!("window-importing-calibre").to_owned(),
    }
}

pub fn import_note(job: &Job) -> String {
    match &job.device {
        Some(device) if device.here => {
            text!("import-device-note", device = device.name.as_str())
        }
        _ => text!("library-import-note").to_owned(),
    }
}

/// True: an error toast.
pub fn job_message(job: &Job, library: &str) -> (String, bool) {
    let plain = |text: &str| (text.to_owned(), false);
    match (job.kind, job.state) {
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
                JobKind::Other => return (reason, true),
            };
            (
                text!("library-job-failed", kind = kind, reason = reason.as_str()),
                true,
            )
        }
        (JobKind::Import, _) => {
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
        (JobKind::FindCovers, JobState::Stopped) => plain(text!("library-covers-stopped")),
        (JobKind::FindCovers, _) => plain(text!("library-covers-ended")),
        (JobKind::FetchDetails, JobState::Stopped) => plain(text!("library-details-stopped")),
        (JobKind::FetchDetails, _) => plain(text!("library-details-ended")),
        (JobKind::Other, _) => (job.message.clone().unwrap_or_default(), false),
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct QueueFound {
    pub changes: PendingChanges,
    pub away: bool,
}

impl LibraryExtras {
    pub fn apply_queue(&mut self, found: QueueFound) -> bool {
        let peak = pending_peak(self.pending_peak, &found.changes);
        let same = found.changes == self.pending
            && peak == self.pending_peak
            && found.away == self.pending_waits;
        self.pending = found.changes;
        self.pending_peak = peak;
        self.pending_waits = found.away;
        !same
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

pub fn pair_request_line(level: Level) -> String {
    text!("library-pair-request", level = level_label(level))
}

pub fn libraries_on(name: &str) -> String {
    text!("library-libraries-on", name = name)
}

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
