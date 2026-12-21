//! The checks of Library health (`docs/library/health.md`, "Checks"). The checks of
//! details are queries on the rows of the cache; the file checks read the results that
//! the cache keeps.

use ryn_text::text;
use std::collections::{BTreeMap, HashMap, HashSet};

use ryn_api::health::{Check, DetailField};
use ryn_api::{BookId, SeriesRef};
use ryn_store::HealthRow;

use super::names::{OneCase, author_key, file_name_like, fold, isbn13, one_case, series_in_title};

/// A cover lower than this is small (`ryn_api::health::SMALL_COVER`).
pub(crate) const SMALL_COVER: u32 = ryn_api::health::SMALL_COVER;

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Found {
    pub book: BookId,
    pub detail: String,
}

/// What the file checks keep, for each book.
#[derive(Debug, Default)]
pub(crate) struct FileFacts {
    pub failures: Vec<(BookId, ryn_api::conversion::ConversionFailure)>,
    /// The books whose file converted in part, with the notes of the converter.
    pub partial: Vec<(BookId, Vec<ryn_api::conversion::ConversionNote>)>,
    /// The book, the reasons that its EPUB is broken (one per line), and DRM.
    pub checks: Vec<(BookId, Option<String>, bool)>,
}

/// The findings of every check, before the ignored and the settled ones go.
pub(crate) fn run(
    rows: &[HealthRow],
    fields: &[DetailField],
    files: &FileFacts,
    duplicate_pairs: &HashSet<(u64, u64)>,
) -> BTreeMap<Check, Vec<Found>> {
    let mut out: BTreeMap<Check, Vec<Found>> =
        Check::ALL.iter().map(|c| (*c, Vec::new())).collect();
    let mut push = |check: Check, book: BookId, detail: String| {
        out.entry(check).or_default().push(Found { book, detail });
    };
    for row in rows {
        let missing: Vec<&str> = fields
            .iter()
            .filter(|f| row.is_missing(**f))
            .map(|f| f.missing())
            .collect();
        if !missing.is_empty() {
            push(
                Check::MissingDetails,
                row.id,
                text!(
                    "core-health-missing",
                    fields = ryn_text::join_list(&missing)
                ),
            );
        }
        // A cover that the user chose stays, as "Find better covers" keeps it. A cover
        // without a recorded origin counts.
        if let Some(height) = row.cover_height
            && height < SMALL_COVER
            && !row.cover_chosen
        {
            push(
                Check::SmallCover,
                row.id,
                text!("core-health-small-cover", height = height),
            );
        }
        if let Some(isbn) = row.identifiers.get("isbn")
            && isbn13(isbn).is_none()
        {
            let digits = isbn.chars().filter(char::is_ascii_alphanumeric).count();
            let why = if digits == 10 || digits == 13 {
                "digit"
            } else {
                "length"
            };
            push(
                Check::InvalidIsbn,
                row.id,
                text!("core-health-isbn", why = why, isbn = isbn.as_str()),
            );
        }
        if row.series.is_none()
            && let Some(found) = series_in_title(&row.title)
        {
            let title = row.title.trim();
            let part = title[found.title.len()..]
                .trim()
                .trim_start_matches([',', ':', '-', '–'])
                .trim()
                .to_owned();
            push(
                Check::SeriesInTitle,
                row.id,
                text!("core-health-series-in-title", part = part.as_str()),
            );
        }
        let mut cases = Vec::new();
        // A title that is a file name is not a title in one case: "Fix case" would keep
        // the file name.
        if !file_name_like(&row.title)
            && let Some(case) = one_case(&row.title)
        {
            cases.push(text!("core-health-title-case", case = case_key(case)).to_owned());
        }
        for author in &row.authors {
            if let Some(case) = one_case(author) {
                cases.push(text!(
                    "core-health-author-case",
                    case = case_key(case),
                    author = author.as_str()
                ));
            }
        }
        if !cases.is_empty() {
            push(Check::Case, row.id, cases.join(" · "));
        }
    }
    series_checks(rows, duplicate_pairs, &mut push);
    spellings(rows, &mut push);
    for (book, reason) in &files.failures {
        push(Check::DidNotConvert, *book, reason.message());
    }
    for (book, notes) in &files.partial {
        let detail = match notes.as_slice() {
            [] => continue,
            [note] => note.message(),
            [first, rest @ ..] => {
                text!(
                    "core-health-more-problems",
                    first = first.message(),
                    more = rest.len()
                )
            }
        };
        push(Check::PartlyConverted, *book, detail);
    }
    for (book, broken, drm) in &files.checks {
        // The finding shows the first problem, then "And 2 more problems." if the EPUB has
        // more.
        if let Some(broken) = broken {
            let lines: Vec<&str> = broken.lines().collect();
            let detail = match lines.len() {
                0 | 1 => broken.clone(),
                n => text!("core-health-more-problems", first = lines[0], more = n - 1),
            };
            push(Check::BrokenEpub, *book, detail);
        }
        if *drm {
            push(Check::Drm, *book, text!("core-health-drm").to_owned());
        }
    }
    out
}

/// The key of `case` in the messages `core-health-title-case` and `core-health-author-case`.
fn case_key(case: OneCase) -> &'static str {
    match case {
        OneCase::Upper => "upper",
        OneCase::Lower => "lower",
    }
}

/// The number of a series as the UI writes it: "2", "2.5".
fn number(index: f64) -> String {
    format!("{index}")
}

fn year(pubdate: &str) -> Option<i32> {
    pubdate.get(..4).and_then(|y| y.parse().ok())
}

fn series_checks(
    rows: &[HealthRow],
    duplicate_pairs: &HashSet<(u64, u64)>,
    push: &mut impl FnMut(Check, BookId, String),
) {
    /// The series of a book of the list `series`: the list holds only books with a series.
    fn of(row: &HealthRow) -> &SeriesRef {
        row.series
            .as_ref()
            .expect("the list of a series holds only books with a series")
    }
    let mut series: BTreeMap<String, Vec<&HealthRow>> = BTreeMap::new();
    for row in rows {
        if let Some(s) = &row.series
            && !fold(&s.name).is_empty()
        {
            series.entry(fold(&s.name)).or_default().push(row);
        }
    }
    for books in series.values_mut() {
        books.sort_by(|a, b| {
            let (x, y) = (of(a).index, of(b).index);
            x.total_cmp(&y).then(a.id.0.cmp(&b.id.0))
        });
        let name = &of(books[0]).name;
        // Gaps: the whole numbers between the lowest and the highest that no book has.
        let mut have: Vec<i64> = books
            .iter()
            .map(|b| of(b).index)
            .filter(|i| i.fract() == 0.0 && *i >= 0.0)
            .map(|i| i as i64)
            .collect();
        have.dedup();
        for pair in have.windows(2) {
            if pair[1] - pair[0] > 1 {
                // A number too large for `i64` does not come back from the cast: it gives
                // no gap.
                let Some(after) = books.iter().find(|b| of(b).index == pair[1] as f64) else {
                    continue;
                };
                let missing = if pair[1] - pair[0] == 2 {
                    text!(
                        "core-health-series-gap-one",
                        series = name.as_str(),
                        number = pair[0] + 1
                    )
                } else {
                    text!(
                        "core-health-series-gap",
                        series = name.as_str(),
                        first = pair[0] + 1,
                        last = pair[1] - 1
                    )
                };
                push(Check::SeriesGap, after.id, missing);
            }
        }
        // The same number twice, for books that are not duplicates.
        for (i, book) in books.iter().enumerate() {
            let index = of(book).index;
            if let Some(first) = books[..i].iter().find(|b| {
                of(b).index == index
                    && !duplicate_pairs.contains(&(b.id.0.min(book.id.0), b.id.0.max(book.id.0)))
            }) {
                push(
                    Check::SeriesSameNumber,
                    book.id,
                    text!(
                        "core-health-series-same",
                        number = number(index),
                        series = name.as_str(),
                        title = first.title.as_str()
                    ),
                );
            }
        }
        // A book that came out before a book with a lower number.
        let mut latest: Option<(i32, &HealthRow)> = None;
        for book in books.iter() {
            let Some(y) = book.pubdate.as_deref().and_then(year) else {
                continue;
            };
            if let Some((before, earlier)) = latest
                && y < before
                && of(earlier).index < of(book).index
            {
                push(
                    Check::SeriesOrder,
                    book.id,
                    text!(
                        "core-health-series-order",
                        number = number(of(book).index),
                        year = y,
                        before = number(of(earlier).index),
                        before_year = before
                    ),
                );
            }
            if latest.is_none_or(|(before, _)| y > before) {
                latest = Some((y, book));
            }
        }
    }
}

/// The spellings of each author, by normalized name, with their books.
pub(crate) fn spellings_of(rows: &[HealthRow]) -> HashMap<String, BTreeMap<String, Vec<BookId>>> {
    let mut by_key: HashMap<String, BTreeMap<String, Vec<BookId>>> = HashMap::new();
    let mut keys: HashMap<&str, String> = HashMap::new();
    for row in rows {
        for author in &row.authors {
            let key = keys
                .entry(author.as_str())
                .or_insert_with(|| author_key(author))
                .clone();
            if key.is_empty() || key == "unknown" {
                continue;
            }
            by_key
                .entry(key)
                .or_default()
                .entry(author.clone())
                .or_default()
                .push(row.id);
        }
    }
    by_key.retain(|_, names| names.len() > 1);
    by_key
}

/// The spellings of one name, the most books first. In a tie, a name in the order of
/// reading ("Jane Austen") comes before a name in the sort order ("Austen, Jane", or
/// "Austen| Jane" of calibre), then by name.
pub(crate) fn ranked(names: &BTreeMap<String, Vec<BookId>>) -> Vec<(&String, &Vec<BookId>)> {
    let sort_order = |name: &str| name.contains([',', '|']);
    let mut ranked: Vec<(&String, &Vec<BookId>)> = names.iter().collect();
    ranked.sort_by(|a, b| {
        b.1.len()
            .cmp(&a.1.len())
            .then(sort_order(a.0.as_str()).cmp(&sort_order(b.0.as_str())))
            .then(a.0.cmp(b.0))
    });
    ranked
}

/// The main spelling of a name: the spelling of the most books ([`ranked`]).
fn main_spelling(names: &BTreeMap<String, Vec<BookId>>) -> Option<&str> {
    ranked(names).first().map(|(name, _)| name.as_str())
}

/// The name that the finding of `row` names, with the spellings of that name: the first
/// author of the book whose spelling is not the main spelling of its name. `None` if each
/// author of the book has the main spelling, or a name with one spelling. "Use one name…"
/// of the finding offers the same spellings.
pub(crate) fn finding_name<'a>(
    row: &'a HealthRow,
    spellings: &'a HashMap<String, BTreeMap<String, Vec<BookId>>>,
) -> Option<(&'a str, &'a BTreeMap<String, Vec<BookId>>)> {
    row.authors.iter().find_map(|author| {
        let names = spellings.get(&author_key(author))?;
        (main_spelling(names)? != author).then_some((author.as_str(), names))
    })
}

/// One finding for each book with a spelling that is not the spelling of the most books
/// ([`finding_name`]).
fn spellings(rows: &[HealthRow], push: &mut impl FnMut(Check, BookId, String)) {
    let spellings = spellings_of(rows);
    let mut found: Vec<(BookId, String)> = rows
        .iter()
        .filter_map(|row| {
            let (name, names) = finding_name(row, &spellings)?;
            let main = main_spelling(names)?;
            Some((
                row.id,
                text!("core-health-spelling", name = name, main = main),
            ))
        })
        .collect();
    found.sort();
    found.dedup_by_key(|f| f.0);
    for (book, detail) in found {
        push(Check::AuthorSpellings, book, detail);
    }
}

#[cfg(test)]
#[path = "checks_file_name_title_tests.rs"]
mod checks_file_name_title_tests;
#[cfg(test)]
#[path = "checks_one_name_tie_tests.rs"]
mod checks_one_name_tie_tests;
#[cfg(test)]
#[path = "checks_series_number_keeps_its_value_tests.rs"]
mod checks_series_number_keeps_its_value_tests;
