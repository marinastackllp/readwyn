//! The series of a library: the row of a series in a list with
//! [`crate::BookQuery::group_series`] ("Group series" of the Sort menu), and the page of a
//! series. The docs of these types give the rules, and the functions of this module apply
//! them. These functions work on rows, so the client makes the same result from the rows
//! that it keeps offline.

use std::cmp::Ordering;
use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::{BookId, BookQuery, BookRow, ReadingStatus, SortKey};

/// What a row of a grouped list says about its series. It counts the books that match the
/// query.
///
/// Each series with two or more matching rows becomes one row. The rows are in the order of
/// the query, after the status tab, the filters, and the search: a series with one matching
/// book stays a normal book. A series takes the place of its first book in that order: the
/// most recent book for Recent, Last read, and Date added ("Newest first"), the oldest for
/// "Oldest first", the highest rating, the highest percent, the first last name for Author.
/// So a book in progress brings its series to the front when "Last read" sorts the latest
/// first. With the sort by title, the series takes the place of its own name. The row shows
/// the status, the progress, the rating, and the dates of the book that gives it its place;
/// with the sort by title, of its first book. An offline Mac groups the rows that it keeps,
/// and makes the page from them.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SeriesGroup {
    pub name: String,
    /// The books that match, in the order of the series.
    pub rows: Vec<BookRow>,
    /// The size of the series: the books of the library in the series, plus the whole numbers
    /// from 1 to the highest number that the library does not have. Two books of one number
    /// both count. The size counts every book of the series in the library, also when filters
    /// narrow the tile. `None` (no size) if the lowest number is above 4 (the numbers do not
    /// count from 1) or a number is above 9,999 (they are no count of books). An offline Mac
    /// knows only the rows that it keeps, so its size can be smaller.
    pub size: Option<u32>,
    /// The books that match and that the reader finished. `None` on a Guest Mac.
    pub read: Option<u32>,
}

impl SeriesGroup {
    /// The books of the stack of the tile: the first three matching books in the order of
    /// the series, and the first one lies in front.
    pub fn stack(&self) -> &[BookRow] {
        &self.rows[..self.rows.len().min(STACK)]
    }
}

/// The most covers of the stack of a series.
pub const STACK: usize = 3;

/// The page of a series. It shows every book of the series in the library, whatever the
/// library view filters.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct SeriesPage {
    pub name: String,
    /// The first authors of the books, at most two. No names if the series has more.
    pub authors: Vec<String>,
    /// The books of the series in the library.
    pub books: u32,
    /// The size of the series, as [`SeriesGroup::size`].
    pub size: Option<u32>,
    /// The books that the reader finished. `None` on a Guest Mac.
    pub read: Option<u32>,
    /// The book that the button of the page opens.
    pub next: Option<SeriesNext>,
    /// The books and the empty places, in the order of the numbers.
    pub places: Vec<SeriesPlace>,
}

impl SeriesPage {
    /// The page as a Guest Mac gets it: without reading values. Its button starts the
    /// first book.
    pub fn without_reading(mut self) -> SeriesPage {
        self.read = None;
        for place in &mut self.places {
            if let SeriesPlace::Book { row, finished, .. } = place {
                *finished = false;
                row.status = None;
                row.percent_read = None;
                row.last_read = None;
                row.rating = None;
                row.reviewed = false;
            }
        }
        self.next = self.places.iter().find_map(|place| match place {
            SeriesPlace::Book { row, .. } => Some(SeriesNext {
                step: SeriesStep::Start,
                book: row.id,
                title: row.title.clone(),
            }),
            SeriesPlace::Missing { .. } => None,
        });
        self
    }
}

/// One place of the page of a series. A page holds few places, so the size of the variants
/// does not matter. The places are the books in the order of the series, and an empty place
/// ("Not in this library") for the numbers between them.
///
/// - A book with a number such as 1.5 is a place of its own and leaves no gap. If the whole
///   number under it is missing, that number has its empty place.
/// - A number under 1 (a prequel, number 0) comes first and makes no empty place.
/// - A run of more than 3 missing numbers is one place: "Books 4 to 9". A run of at most 3
///   numbers has single places only while the page has room for all of them within 12 single
///   places. Otherwise the run is one place.
/// - If the lowest number is above 4, the page starts at that number, with no empty place
///   before it: number 732 or 2019 gives no empty places before it. A number above
///   4294967295 also gives no empty place before it, because `Missing` counts in `u32`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[allow(clippy::large_enum_variant)]
#[serde(rename_all = "kebab-case")]
pub enum SeriesPlace {
    Book {
        number: f64,
        row: BookRow,
        finished: bool,
    },
    /// The numbers `from` to `to` that the library does not have: one place, also for
    /// more than one number.
    Missing { from: u32, to: u32 },
}

/// What the button of the page of a series does. It opens its book in the reader.
///
/// - A book of the series in progress: "Continue" that book; of several, the one read last.
/// - No book started: "Start" the first open book.
/// - Some books finished, and none in progress: "Start" the first open book after the last
///   finished one, else the first open book. A book that the user gave up is not open.
/// - No open book left: "Read again" the first book.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SeriesNext {
    pub step: SeriesStep,
    pub book: BookId,
    pub title: String,
}

/// How the reader stands in a series.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum SeriesStep {
    /// The reader did not read this book yet: the first book of a series that the reader
    /// did not start, or the next book after the finished ones.
    Start,
    /// The reader is reading this book.
    Continue,
    /// The reader finished every book: the first book, to read it again.
    ReadAgain,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SeriesRef {
    pub name: String,
    pub index: f64,
}

/// The most numbers of a run that the page shows one by one. A longer run is one place.
const SHORT_RUN: u32 = 3;
/// The most empty places of single numbers on one page. After them, every run is one place.
const SINGLE_PLACES: u32 = 12;
/// The most numbers before the lowest number of a series that the page shows. If more
/// numbers are missing there, the numbers of the series do not count from 1: they can be
/// years, or the reader holds the end of a long series.
const MISSING_AT_THE_START: f64 = 3.0;
/// A series with a higher number says no size: such a number is no count of books.
const HIGHEST_COUNT: f64 = 9999.0;
/// The order of the books of a series: by number, then by title.
fn series_order(a: &BookRow, b: &BookRow) -> Ordering {
    let number = |r: &BookRow| r.series.as_ref().map_or(0.0, |s| s.index);
    number(a)
        .total_cmp(&number(b))
        .then_with(|| sort_name(&a.title).cmp(&sort_name(&b.title)))
        .then_with(|| a.id.cmp(&b.id))
}

/// A title or the name of a series as the sort by title reads it.
fn sort_name(name: &str) -> String {
    name.trim().to_lowercase()
}

/// True if the numbers of a series do not start near 1.
fn starts_late(lowest: f64) -> bool {
    lowest > 1.0 + MISSING_AT_THE_START
}

/// The whole numbers of `numbers` that a series has, from 1, in order, each once.
fn whole_numbers(numbers: &[f64]) -> Vec<u32> {
    let mut wholes: Vec<u32> = numbers
        .iter()
        .filter(|n| **n >= 1.0 && n.fract() == 0.0)
        .map(|n| *n as u32)
        .collect();
    wholes.sort_unstable();
    wholes.dedup();
    wholes
}

/// The books of a series with the numbers that the library does not have, or `None` if
/// the numbers say no size. `numbers` holds the number of each book of the library.
pub fn series_size(numbers: &[f64]) -> Option<u32> {
    let lowest = numbers.iter().copied().fold(f64::INFINITY, f64::min);
    let highest = numbers.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    if numbers.is_empty() || starts_late(lowest) || highest > HIGHEST_COUNT {
        return None;
    }
    let wholes = whole_numbers(numbers);
    let last = highest.max(0.0).floor() as u32;
    Some(numbers.len() as u32 + last - wholes.len() as u32)
}

/// Turns the rows of a list into the rows of a grouped list: each series with two or more
/// rows becomes one row. `rows` are in the order of the query. A series takes the place
/// of its first book in that order; with the sort by title, the place of its name.
/// `numbers` gives the numbers of all the books of each series of the library.
pub fn group_rows(
    rows: Vec<BookRow>,
    query: &BookQuery,
    numbers: &HashMap<String, Vec<f64>>,
) -> Vec<BookRow> {
    let mut members: HashMap<String, Vec<usize>> = HashMap::new();
    for (index, row) in rows.iter().enumerate() {
        if let Some(series) = &row.series {
            members.entry(series.name.clone()).or_default().push(index);
        }
    }
    members.retain(|_, books| books.len() >= 2);
    let mut slots: Vec<Option<BookRow>> = rows.into_iter().map(Some).collect();
    for (name, books) in members {
        let mut in_order: Vec<BookRow> = books.iter().filter_map(|&i| slots[i].take()).collect();
        // The first row of the list gives the place and the values of the row. By title,
        // no book gives them: the row shows the first book of the series.
        let first = in_order[0].clone();
        in_order.sort_by(series_order);
        let mut row = if query.sort == SortKey::Title {
            in_order[0].clone()
        } else {
            first
        };
        row.series_group = Some(Box::new(SeriesGroup {
            size: numbers.get(&name).and_then(|n| series_size(n)),
            read: Some(
                in_order
                    .iter()
                    .filter(|r| r.status == Some(ReadingStatus::Read))
                    .count() as u32,
            ),
            rows: in_order,
            name,
        }));
        slots[books[0]] = Some(row);
    }
    let mut grouped: Vec<BookRow> = slots.into_iter().flatten().collect();
    if query.sort == SortKey::Title {
        let name =
            |row: &BookRow| sort_name(row.series_group.as_ref().map_or(&row.title, |g| &g.name));
        grouped.sort_by_cached_key(name);
        if query.descending {
            // The sort is stable: equal names keep their order.
            grouped.reverse();
        }
    }
    grouped
}

/// [`group_rows`] for rows that are all the rows the client has: the numbers come from
/// the rows too.
pub fn group_kept_rows(rows: Vec<BookRow>, query: &BookQuery) -> Vec<BookRow> {
    let mut numbers: HashMap<String, Vec<f64>> = HashMap::new();
    for row in &rows {
        if let Some(series) = &row.series {
            numbers
                .entry(series.name.clone())
                .or_default()
                .push(series.index);
        }
    }
    group_rows(rows, query, &numbers)
}

/// True if a list of `query` groups its series. A filter of one series shows its books.
pub fn groups(query: &BookQuery) -> bool {
    query.group_series && query.filter.series.is_none()
}

/// The page of the series `name`. `rows` are all its books.
pub fn page(name: &str, mut rows: Vec<BookRow>) -> SeriesPage {
    rows.sort_by(series_order);
    let numbers: Vec<f64> = rows
        .iter()
        .map(|r| r.series.as_ref().map_or(0.0, |s| s.index))
        .collect();
    let mut authors: Vec<String> = Vec::new();
    for row in &rows {
        if let Some(author) = row.authors.first()
            && !authors.contains(author)
        {
            authors.push(author.clone());
        }
    }
    if authors.len() > 2 {
        authors.clear();
    }
    let finished = |row: &BookRow| row.status == Some(ReadingStatus::Read);
    SeriesPage {
        name: name.to_owned(),
        authors,
        books: rows.len() as u32,
        size: series_size(&numbers),
        read: Some(rows.iter().filter(|r| finished(r)).count() as u32),
        next: next_book(&rows),
        places: places(rows, &numbers),
    }
}

/// The places of a page: `rows` in the order of the series, and an empty place for the
/// numbers between them. `numbers` holds the number of each row.
fn places(rows: Vec<BookRow>, numbers: &[f64]) -> Vec<SeriesPlace> {
    let mut places = Vec::with_capacity(rows.len());
    let mut singles = SINGLE_PLACES;
    let lowest = numbers.first().copied().unwrap_or(1.0);
    // The last number that has its place. A late start leaves out the numbers before it.
    let mut placed: u32 = if starts_late(lowest) {
        lowest.floor() as u32 - u32::from(lowest.fract() == 0.0)
    } else {
        0
    };
    for (row, number) in rows.into_iter().zip(numbers.iter().copied()) {
        // The empty places count in `u32`: a higher number makes none.
        if (1.0..=f64::from(u32::MAX)).contains(&number) {
            let floor = number.floor() as u32;
            // The number before a whole number, or the whole number under 1.5.
            let last_missing = floor - u32::from(number.fract() == 0.0);
            if last_missing > placed {
                empty_places(&mut places, placed + 1, last_missing, &mut singles);
            }
            placed = placed.max(floor);
        }
        let finished = row.status == Some(ReadingStatus::Read);
        places.push(SeriesPlace::Book {
            number,
            row,
            finished,
        });
    }
    places
}

/// The empty places of the numbers `from` to `to`: one place each in a short run while
/// the page has room for single places, else one place for the run.
fn empty_places(places: &mut Vec<SeriesPlace>, from: u32, to: u32, singles: &mut u32) {
    let run = to - from + 1;
    if run <= SHORT_RUN && run <= *singles {
        *singles -= run;
        places.extend((from..=to).map(|n| SeriesPlace::Missing { from: n, to: n }));
    } else {
        places.push(SeriesPlace::Missing { from, to });
    }
}

/// The book of the button of the page. `rows` are in the order of the series.
fn next_book(rows: &[BookRow]) -> Option<SeriesNext> {
    let next = |step: SeriesStep, row: &BookRow| SeriesNext {
        step,
        book: row.id,
        title: row.title.clone(),
    };
    // The book that the reader read last, of those in progress.
    let reading = rows
        .iter()
        .filter(|r| r.status == Some(ReadingStatus::CurrentlyReading))
        .max_by(|a, b| a.last_read.cmp(&b.last_read).then(series_order(b, a)));
    if let Some(row) = reading {
        return Some(next(SeriesStep::Continue, row));
    }
    let open = |r: &&BookRow| {
        !matches!(
            r.status,
            Some(ReadingStatus::Read | ReadingStatus::DidNotFinish)
        )
    };
    let after = rows
        .iter()
        .rposition(|r| r.status == Some(ReadingStatus::Read))
        .map_or(0, |last| last + 1);
    match rows[after..].iter().find(open).or(rows.iter().find(open)) {
        Some(row) => Some(next(SeriesStep::Start, row)),
        None => rows.first().map(|row| next(SeriesStep::ReadAgain, row)),
    }
}

#[cfg(test)]
#[path = "series_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "series_numbers_past_u32_make_no_empty_place_tests.rs"]
mod series_numbers_past_u32_make_no_empty_place_tests;
