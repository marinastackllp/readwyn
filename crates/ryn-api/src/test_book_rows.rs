//! The rows of books that the tests of the crates share.

use crate::{BookId, BookRow, Format, Timestamp};

/// A readable EPUB book without other facts. A test that needs more uses struct update syntax.
pub fn book_row(id: u64, title: &str) -> BookRow {
    BookRow {
        id: BookId(id),
        title: title.into(),
        authors: Vec::new(),
        series: None,
        status: None,
        shelves: Vec::new(),
        rating: None,
        percent_read: None,
        last_read: None,
        date_added: Timestamp(0),
        languages: Vec::new(),
        formats: vec![Format::Epub],
        readable: true,
        cover_path: None,
        thumb_path: None,
        highlights: 0,
        notes: 0,
        reviewed: false,
        series_group: None,
    }
}

/// [`book_row`] with the title "Book {id}".
pub fn numbered_row(id: u64) -> BookRow {
    book_row(id, &format!("Book {id}"))
}
