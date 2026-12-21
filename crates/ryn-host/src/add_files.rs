//! The files of a run of "Add books" as Library health and "Add books" give them to each other
//! (`HealthHost::add_book_files` of `ryn-health`, `add_book_files` of `ryn-add`): the mode of
//! each file, and a file that waits for the review. No call of `Backend` carries them.

use ryn_api::{BookId, Format};

/// A file that waits for the review of "Add books", before the core adds the row of the
/// book that it matches.
pub struct Review {
    pub book: BookId,
    pub strength: ryn_api::health::MatchStrength,
    pub title: String,
    pub authors: Vec<String>,
    pub format: Format,
}

/// The mode of one file of "Add books": checked against the books of the library, added as
/// a new book, or added as another format of a book.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AddMode {
    /// A file that matches a book of the library waits for the review.
    Check,
    /// "Add as a new book": a new book without the check.
    New,
    /// "Add to that book": another format of the book.
    Into(BookId),
}
