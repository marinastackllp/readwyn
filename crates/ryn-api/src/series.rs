use std::cmp::Ordering;
use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::{BookId, BookQuery, BookRow, ReadingStatus, SortKey};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SeriesGroup {
    pub name: String,
    pub rows: Vec<BookRow>,
    pub size: Option<u32>,
    pub read: Option<u32>,
}

impl SeriesGroup {
    pub fn stack(&self) -> &[BookRow] {
        &self.rows[..self.rows.len().min(STACK)]
    }
}

pub const STACK: usize = 3;

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct SeriesPage {
    pub name: String,
    pub authors: Vec<String>,
    pub books: u32,
    pub size: Option<u32>,
    pub read: Option<u32>,
    pub next: Option<SeriesNext>,
    pub places: Vec<SeriesPlace>,
}

impl SeriesPage {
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

/// A page holds few places, so the size of the variants does not matter.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[allow(clippy::large_enum_variant)]
#[serde(rename_all = "kebab-case")]
pub enum SeriesPlace {
    Book {
        number: f64,
        row: BookRow,
        finished: bool,
    },
    Missing {
        from: u32,
        to: u32,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SeriesNext {
    pub step: SeriesStep,
    pub book: BookId,
    pub title: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum SeriesStep {
    Start,
    Continue,
    ReadAgain,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SeriesRef {
    pub name: String,
    pub index: f64,
}

const SHORT_RUN: u32 = 3;
const SINGLE_PLACES: u32 = 12;
/// If more numbers are missing before the first book, the series does not count from 1: the numbers
/// can be years, or the reader holds the end of a long series.
const MISSING_AT_THE_START: f64 = 3.0;
const HIGHEST_COUNT: f64 = 9999.0;
fn series_order(a: &BookRow, b: &BookRow) -> Ordering {
    let number = |r: &BookRow| r.series.as_ref().map_or(0.0, |s| s.index);
    number(a)
        .total_cmp(&number(b))
        .then_with(|| sort_name(&a.title).cmp(&sort_name(&b.title)))
        .then_with(|| a.id.cmp(&b.id))
}

fn sort_name(name: &str) -> String {
    name.trim().to_lowercase()
}

fn starts_late(lowest: f64) -> bool {
    lowest > 1.0 + MISSING_AT_THE_START
}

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
        let first = in_order[0].clone();
        in_order.sort_by(series_order);
        let mut row = if query.sort == SortKey::Title {
            in_order[0].clone()
        } else {
            first
        };
        row.series_group = Some(Box::new(SeriesGroup {
            size: numbers.get(&name).and_then(|n| series_size(n)),
            read: Some(finished_count(&in_order)),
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
            grouped.reverse();
        }
    }
    grouped
}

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

/// The reader leaves a book that it read to its end at the status Reading. A user who gives such a
/// book another status plans to read it again, or did not finish it.
fn finished(row: &BookRow) -> bool {
    match row.status {
        Some(ReadingStatus::Read) => true,
        None | Some(ReadingStatus::CurrentlyReading) => row.read_to_end(),
        Some(ReadingStatus::ToRead | ReadingStatus::NextUp | ReadingStatus::DidNotFinish) => false,
    }
}

pub fn finished_count(rows: &[BookRow]) -> u32 {
    rows.iter().filter(|row| finished(row)).count() as u32
}

fn reading(row: &BookRow) -> bool {
    match row.status {
        Some(ReadingStatus::CurrentlyReading) => !row.read_to_end(),
        None | Some(ReadingStatus::ToRead | ReadingStatus::NextUp) => row.in_progress(),
        Some(ReadingStatus::Read | ReadingStatus::DidNotFinish) => false,
    }
}

pub fn groups(query: &BookQuery) -> bool {
    query.group_series && query.filter.series.is_none()
}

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
    SeriesPage {
        name: name.to_owned(),
        authors,
        books: rows.len() as u32,
        size: series_size(&numbers),
        read: Some(finished_count(&rows)),
        next: next_book(&rows),
        places: places(rows, &numbers),
    }
}

fn places(rows: Vec<BookRow>, numbers: &[f64]) -> Vec<SeriesPlace> {
    let mut places = Vec::with_capacity(rows.len());
    let mut singles = SINGLE_PLACES;
    let lowest = numbers.first().copied().unwrap_or(1.0);
    let mut placed: u32 = if starts_late(lowest) {
        lowest.floor() as u32 - u32::from(lowest.fract() == 0.0)
    } else {
        0
    };
    for (row, number) in rows.into_iter().zip(numbers.iter().copied()) {
        if (1.0..=f64::from(u32::MAX)).contains(&number) {
            let floor = number.floor() as u32;
            let last_missing = floor - u32::from(number.fract() == 0.0);
            if last_missing > placed {
                empty_places(&mut places, placed + 1, last_missing, &mut singles);
            }
            placed = placed.max(floor);
        }
        let finished = finished(&row);
        places.push(SeriesPlace::Book {
            number,
            row,
            finished,
        });
    }
    places
}

fn empty_places(places: &mut Vec<SeriesPlace>, from: u32, to: u32, singles: &mut u32) {
    let run = to - from + 1;
    if run <= SHORT_RUN && run <= *singles {
        *singles -= run;
        places.extend((from..=to).map(|n| SeriesPlace::Missing { from: n, to: n }));
    } else {
        places.push(SeriesPlace::Missing { from, to });
    }
}

fn next_book(rows: &[BookRow]) -> Option<SeriesNext> {
    let next = |step: SeriesStep, row: &BookRow| SeriesNext {
        step,
        book: row.id,
        title: row.title.clone(),
    };
    let last_read = rows
        .iter()
        .filter(|r| reading(r))
        .max_by(|a, b| a.last_read.cmp(&b.last_read).then(series_order(b, a)));
    if let Some(row) = last_read {
        return Some(next(SeriesStep::Continue, row));
    }
    let open = |r: &&BookRow| !finished(r) && r.status != Some(ReadingStatus::DidNotFinish);
    let after = rows.iter().rposition(finished).map_or(0, |last| last + 1);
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
