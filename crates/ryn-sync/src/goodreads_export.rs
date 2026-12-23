use ryn_api::{Timestamp, details};
use ryn_parse::csv::{self, CsvError, CsvLimits};
use time::macros::format_description;
use time::{Date, OffsetDateTime};

use crate::goodreads::{is_id, precise_rating, shelf_state};
use crate::{BookState, MAX_REVIEW, RemoteBook};

pub use ryn_api::MAX_GOODREADS_EXPORT_BYTES as MAX_EXPORT_BYTES;

/// As many as one read of the shelves takes.
pub const MAX_EXPORT_BOOKS: usize = 100_000;

/// The export has 23 columns.
const MAX_FIELDS: usize = 64;

// not ui text: the column names of the export of Goodreads.
pub const NEEDED_COLUMNS: [&str; 4] = ["Book Id", "Title", "Exclusive Shelf", "My Review"];

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ExportError {
    #[error("the file is not CSV: {0}")]
    NotCsv(CsvError),
    #[error("the file has no column {0}")]
    NoColumn(&'static str),
    #[error("the file is too large")]
    TooLarge,
}

pub fn read_export(text: &str) -> Result<Vec<RemoteBook>, ExportError> {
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
    fn book(&self, row: &[String]) -> Option<RemoteBook> {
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
        // `Bookshelves` also names the exclusive shelf for some books.
        let others = field(self.shelves)
            .split(',')
            .map(str::trim)
            .filter(|name| !name.is_empty() && *name != exclusive);
        let (status, shelves) = shelf_state(
            std::iter::once((exclusive, Some("true")))
                .filter(|(name, _)| !name.is_empty())
                .chain(others.map(|name| (name, Some("false")))),
        );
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
        Some(RemoteBook {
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
        })
    }
}

/// Goodreads writes an ISBN as a formula: `="9780156012195"`, or `=""` for none.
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

/// The export writes a line break as `<br/>` and escapes nothing: "&", "<3", and ">20" stay. Only a
/// review with other markup is HTML.
fn review_text(cell: &str) -> Option<String> {
    let mut text = String::with_capacity(cell.len());
    let mut rest = cell;
    while let Some(start) = rest.find('<') {
        text.push_str(&rest[..start]);
        let tail = &rest[start..];
        let lower: String = tail
            .chars()
            .take(6)
            .collect::<String>()
            .to_ascii_lowercase();
        let br = ["<br />", "<br/>", "<br>"]
            .into_iter()
            .find(|tag| lower.starts_with(tag));
        match br {
            Some(tag) => {
                text.push('\n');
                rest = &tail[tag.len()..];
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
