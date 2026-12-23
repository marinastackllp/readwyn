//! The library export of Goodreads: the CSV file that "My Books › Import and export ›
//! Export Library" gives (`goodreads_library_export.csv`). "Import from Goodreads" reads it.
//!
//! Each row is one book on a shelf of the account. [`read_export`] gives each row with a
//! [`RemoteBook`], as the review list of the API gives a book, with the whole review: the API
//! gives only its first 300 characters. The columns that the import reads:
//!
//! | Column | Field |
//! |---|---|
//! | `Book Id` | [`RemoteBook::remote_id`] |
//! | `Title`, `Author`, `Additional Authors` | the title and the authors |
//! | `ISBN13`, `ISBN` | [`RemoteBook::isbn13`]: the ISBN-13, else the ISBN |
//! | `My Rating` | the rating in quarter stars; `0.0` is no rating |
//! | `Exclusive Shelf`, `Bookshelves` | the status and the other shelves |
//! | `My Review`, `Spoiler` | the review and its spoiler flag |
//! | `Date Read` | the date read, `2025/03/04` |
//!
//! The other columns (the publisher, the pages, `Date Added`, `Read Count`, `Private
//! Notes`, and others) are no part of the import.
//!
//! # Facts of the export
//!
//! The library export has these facts:
//!
//! - The file is CSV in UTF-8 with a header line. Each field can be in double quotes, and a
//!   field in quotes can hold a comma, a quote (written twice), and a line break. The
//!   import reads the columns of the table above.
//! - `Book Id` is the id of the edition on Goodreads, as the API gives it.
//! - An ISBN is a formula of a spreadsheet: `="9780441172719"`. A book without an ISBN has
//!   `=""`.
//! - `Title` ends with the series of the book: "Dune (Dune, #1)".
//! - `My Rating` gives the rating with its fraction, as `precise_rating` of the API:
//!   "3.75".
//! - `Exclusive Shelf` names the exclusive shelf. `Bookshelves` lists the other shelves,
//!   separated by ", ". It also lists an exclusive shelf other than "read".
//! - `My Review` is the whole review. Each line break is `<br/>`. The other characters stay
//!   as they are: `&`, `<3`, and `>20` are not escaped.
//! - `Spoiler` is "true" for a review with spoilers, and empty for the others.
//! - `Date Read` is a day ("2025/03/04"). It can be empty for a book on "read". `Read
//!   Count` can be 0 for a book on "read": the import does not read `Read Count`.
//! - The data export of Goodreads (the request for the personal data of an account) names
//!   the books only by their titles, with no id and no ISBN. Two editions of one book have
//!   the same title. So the import reads the library export, not the data export.

use ryn_api::{Timestamp, details};
use ryn_parse::csv::{self, CsvError, CsvLimits};
use ryn_parse::markup;
use time::macros::format_description;
use time::{Date, OffsetDateTime};

use crate::goodreads::{CUT_REVIEW, is_id, precise_rating, shelf_state};
use crate::{BookState, MAX_REVIEW, RemoteBook};

pub use ryn_api::MAX_GOODREADS_EXPORT_BYTES as MAX_EXPORT_BYTES;

/// The most books of an export: as many as one read of the shelves takes.
pub const MAX_EXPORT_BOOKS: usize = 100_000;

/// The most fields of a row. The export of 2026-12-10 has 23 columns.
const MAX_FIELDS: usize = 64;

/// The columns without which a file is no library export of Goodreads.
// not ui text: the column names of the export of Goodreads.
pub const NEEDED_COLUMNS: [&str; 4] = ["Book Id", "Title", "Exclusive Shelf", "My Review"];

/// The part of a cell of `My Review` that the API gives for sure: fewer than its 300
/// characters, because the API can count white space and markup in another way.
const REVIEW_START: usize = 250;

/// A row of the export.
#[derive(Debug, Clone, PartialEq)]
pub struct ExportBook {
    pub book: RemoteBook,
    /// The API gives only the start of the review: the fewest characters of the text of that
    /// start, without white space.
    pub review_start: Option<usize>,
}

/// Why a text is no library export that the import reads.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ExportError {
    /// The text is not CSV.
    #[error("the file is not CSV: {0}")]
    NotCsv(CsvError),
    /// The first row has no column of this name ([`NEEDED_COLUMNS`]).
    #[error("the file has no column {0}")]
    NoColumn(&'static str),
    /// The text is larger than [`MAX_EXPORT_BYTES`].
    #[error("the file is too large")]
    TooLarge,
}

/// The books of the library export `text`, in the order of the file. A row without a
/// valid `Book Id` is no book. A field that does not read is no value: a rating that is no
/// number, a date that is no date.
///
/// The text reads with `ryn_parse::csv`. A text without the columns of [`NEEDED_COLUMNS`]
/// is no export ([`ExportError::NoColumn`], which the core shows as
/// `core-goodreads-export-no-column`). The review loses its `<br/>` marks as line breaks
/// (`review_text`). The read takes up to [`MAX_EXPORT_BYTES`] (64 MiB) and
/// [`MAX_EXPORT_BOOKS`] books.
pub fn read_export(text: &str) -> Result<Vec<ExportBook>, ExportError> {
    if text.len() > MAX_EXPORT_BYTES {
        return Err(ExportError::TooLarge);
    }
    let rows = csv::records(
        text,
        CsvLimits {
            fields: MAX_FIELDS,
            records: MAX_EXPORT_BOOKS + 1,
        },
    )
    .map_err(ExportError::NotCsv)?;
    let mut rows = rows.into_iter();
    let headings = rows.next().unwrap_or_default();
    let column = |name: &'static str| headings.iter().position(|h| h.trim() == name);
    for name in NEEDED_COLUMNS {
        column(name).ok_or(ExportError::NoColumn(name))?;
    }
    // not ui text: the column names of the export of Goodreads.
    let columns = Columns {
        id: column("Book Id"),
        title: column("Title"),
        author: column("Author"),
        additional: column("Additional Authors"),
        isbn: column("ISBN"),
        isbn13: column("ISBN13"),
        rating: column("My Rating"),
        exclusive: column("Exclusive Shelf"),
        shelves: column("Bookshelves"),
        review: column("My Review"),
        spoiler: column("Spoiler"),
        read: column("Date Read"),
    };
    Ok(rows.filter_map(|row| columns.book(&row)).collect())
}

/// The place of each column that the import reads.
struct Columns {
    id: Option<usize>,
    title: Option<usize>,
    author: Option<usize>,
    additional: Option<usize>,
    isbn: Option<usize>,
    isbn13: Option<usize>,
    rating: Option<usize>,
    exclusive: Option<usize>,
    shelves: Option<usize>,
    review: Option<usize>,
    spoiler: Option<usize>,
    read: Option<usize>,
}

impl Columns {
    fn book(&self, row: &[String]) -> Option<ExportBook> {
        let field = |column: Option<usize>| -> &str {
            column
                .and_then(|i| row.get(i))
                .map_or("", |value| value.trim())
        };
        let remote_id = field(self.id);
        if !is_id(remote_id) {
            return None;
        }
        let exclusive = field(self.exclusive);
        // The exclusive shelf sets the status. `Bookshelves` names it too for some books
        // ("to-read", "currently-reading"): it counts once.
        let others = field(self.shelves)
            .split(',')
            .map(str::trim)
            .filter(|name| !name.is_empty() && *name != exclusive);
        let (status, shelves) = shelf_state(
            std::iter::once((exclusive, Some("true")))
                .filter(|(name, _)| !name.is_empty())
                .chain(others.map(|name| (name, Some("false")))),
        );
        // The title and the authors show in the review ("Not imported"), so they get
        // the clean text rule.
        let mut authors: Vec<String> = Some(field(self.author))
            .into_iter()
            .chain(field(self.additional).split(','))
            .filter_map(ryn_parse::clean::clean_value)
            .collect();
        authors.dedup();
        let isbn13 = [self.isbn13, self.isbn]
            .into_iter()
            .find_map(|column| isbn_of(field(column)));
        let review = review_text(field(self.review));
        let book = RemoteBook {
            remote_id: remote_id.to_owned(),
            work_id: None,
            review_id: None,
            isbn13,
            title: ryn_parse::clean::clean_value(field(self.title)).unwrap_or_default(),
            authors,
            state: BookState {
                status,
                shelves,
                rating: precise_rating(field(self.rating)),
                review_spoilers: review.is_some() && field(self.spoiler) == "true",
                review,
                percent_read: None,
                started_at: None,
                read_at: export_date(field(self.read)),
            },
            review_cut: false,
            updated_at: None,
        };
        Some(ExportBook {
            book,
            review_start: review_start(field(self.review)),
        })
    }
}

/// The ISBN of a cell of the export. Goodreads writes it as a formula, `="9780156012195"`,
/// so that a spreadsheet keeps its zeros; an empty one is `=""`. Only digits and a final
/// `X` count.
fn isbn_of(cell: &str) -> Option<String> {
    let isbn = cell
        .strip_prefix('=')
        .unwrap_or(cell)
        .trim_matches('"')
        .trim();
    let valid = matches!(isbn.len(), 10 | 13)
        && isbn.char_indices().all(|(i, c)| {
            c.is_ascii_digit() || (i == isbn.len() - 1 && c.eq_ignore_ascii_case(&'X'))
        });
    valid.then(|| isbn.to_ascii_uppercase())
}

/// The review of a cell of `My Review`. The export of 2026-12-10 gives a review as its
/// text, with `<br/>` for each line break and every other character as it was written:
/// "&", "<3", and ">20" stay. So each `<br>`, `<br/>`, and `<br />` is one line break, and
/// a blank line stays. A review with other markup after that (a tag of a review written
/// with formatting) is HTML: it reads as a review of the API does
/// (`ryn_api::details::description_text`). A review over [`MAX_REVIEW`] or without a word
/// is no review.
fn review_text(cell: &str) -> Option<String> {
    let mut text = String::with_capacity(cell.len());
    let mut rest = cell;
    while let Some(start) = rest.find('<') {
        text.push_str(&rest[..start]);
        let tail = &rest[start..];
        match line_break(tail) {
            Some(len) => {
                text.push('\n');
                rest = &tail[len..];
            }
            None => {
                text.push('<');
                rest = &tail[1..];
            }
        }
    }
    text.push_str(rest);
    let text = if details::is_html(&text) {
        details::description_text(cell)
    } else {
        text.trim().to_owned()
    };
    (text.len() <= MAX_REVIEW && text.chars().any(|c| !c.is_whitespace())).then_some(text)
}

/// The length of the `<br>`, `<br/>`, or `<br />` at the start of `text`.
fn line_break(text: &str) -> Option<usize> {
    ["<br />", "<br/>", "<br>"].into_iter().find_map(|tag| {
        text.get(..tag.len())
            .is_some_and(|start| start.eq_ignore_ascii_case(tag))
            .then_some(tag.len())
    })
}

/// [`ExportBook::review_start`] of a cell of `My Review`. The API counts no line break.
fn review_start(cell: &str) -> Option<usize> {
    let (mut at, mut count, mut end) = (0, 0, 0);
    while let Some(c) = cell[at..].chars().next() {
        at += line_break(&cell[at..]).unwrap_or_else(|| {
            count += 1;
            c.len_utf8()
        });
        if count <= REVIEW_START {
            end = at;
        }
    }
    if count < CUT_REVIEW {
        return None;
    }
    // A tag that the end cuts is no text.
    let mut from = 0;
    while from < end
        && let Some(tag) = markup::next_tag(&cell[from..])
    {
        if from + tag.end > end {
            end = end.min(from + tag.start);
        }
        from += tag.end;
    }
    let text = review_text(&cell[..end]).unwrap_or_default();
    Some(text.chars().filter(|c| !c.is_whitespace()).count())
}

/// The date of a cell of `Date Read`, `2025/03/04`, at midnight UTC: a date read of a
/// reading service is a date (`ryn_api::ServiceBookState`).
fn export_date(cell: &str) -> Option<Timestamp> {
    // Not UI text: the format of a date of the Goodreads export.
    let format = format_description!("[year]/[month]/[day]");
    let date = Date::parse(cell, format).ok()?;
    Some(Timestamp::from_datetime(OffsetDateTime::new_utc(
        date,
        time::Time::MIDNIGHT,
    )))
}

#[cfg(test)]
#[path = "goodreads_export_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "goodreads_export_bare_bracket_tests.rs"]
mod bare_bracket_tests;
