//! Find in the open book, and the loose fold of the searches of the library ([`loose`]).
//!
//! The matching rules of [`find`]:
//!
//! - Case does not count, and the final sigma "ς" is "σ". Accents and punctuation match as typed. A
//!   letter with its accent apart (NFD) is the composed letter (NFC).
//! - A run of white space (spaces, line breaks, no-break spaces) is one space, in the query and in
//!   the text.
//! - A query matches inside words too. The matches do not overlap, and a match does not cross a
//!   chapter.
//! - An invisible character inside a word (U+00AD, U+2060, U+FEFF) is no character for a match. A
//!   match keeps the offsets of the text.
//! - The caller (`crates/ryn-reading/src/search.rs`) gives the shown text, without the text that
//!   the markup hides.

#![cfg_attr(not(test), warn(clippy::unwrap_used))]

pub mod loose;
mod matcher;

pub use matcher::{Match, Snippet, find, fold, query_chars, snippet};
