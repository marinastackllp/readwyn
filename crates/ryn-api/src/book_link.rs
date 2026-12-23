//! The link of a book of a library, with which `readwyn-cli book open` names a book to the app.

use crate::{BookId, LibraryId};

/// `readwyn://book/LIBRARY/ID`. The URL of the file cannot name the book: two libraries can
/// have the same file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BookLink {
    pub library: LibraryId,
    pub book: BookId,
}

const START: &str = "readwyn://book/";

impl BookLink {
    pub fn url(&self) -> String {
        format!("{START}{}/{}", self.library, self.book.0)
    }

    pub fn parse(url: &str) -> Option<BookLink> {
        let (library, book) = url.strip_prefix(START)?.rsplit_once('/')?;
        if library.is_empty() {
            return None;
        }
        Some(BookLink {
            library: LibraryId(library.to_owned()),
            book: BookId(book.parse().ok()?),
        })
    }
}

#[cfg(test)]
#[path = "book_link_tests.rs"]
mod tests;
