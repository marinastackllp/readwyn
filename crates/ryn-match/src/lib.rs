//! The keys of a book, the match of a book to the books of a library by the edition, the text,
//! and the work (`docs/library/health.md`, "Duplicates"), and the facts that Library health
//! reads from a book file: the text fingerprint, the checks of an EPUB, and the size of a cover.
//!
//! Library health, the import of calibre, the add of a book, and the import of Goodreads use
//! it. `names` also gives the checks and the fixes of Library health their normalized names.

#![cfg_attr(not(test), warn(clippy::unwrap_used))]

pub mod duplicates;
pub mod files;
pub mod names;
pub mod print;
