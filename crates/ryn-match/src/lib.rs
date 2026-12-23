//! The keys of a book, the match of a book to the books of a library by the edition, the text, and
//! the work, and the facts that Library health reads from a book file: the text fingerprint, the
//! checks of an EPUB, and the size of a cover.

#![cfg_attr(not(test), warn(clippy::unwrap_used))]

pub mod duplicates;
pub mod files;
pub mod names;
pub mod print;
