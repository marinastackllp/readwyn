//! The helpers that the parsers and writers of Readwyn share.
//!
//! The helpers: the readers of bytes ([`bytes`]), percent-encoding ([`percent`]), character
//! references ([`entities`]), XML escapes ([`escape`]), the records of a CSV file
//! ([`csv`]), the plain formatting and the bound of a description from outside
//! ([`markup`]), the cut of a long text ([`cut`]), the clean text rule of the names that
//! the app shows ([`clean`]), the name of an author in the sort form as the app shows it
//! ([`names`]), the PCM audio of a WAVE file ([`wav`]), the `/` form of a relative path
//! ([`path`]), the classes of characters of the text of a book ([`chars`]), and the value
//! of a Roman numeral ([`roman`]).
//!
//! Each helper has one definition, here. This crate depends on no other crate, so every
//! crate and tool can use it, also `ryn-api`. Where two parsers need another rule for
//! the same input, each rule has a name here. A strict rule stays strict.

#![cfg_attr(not(test), warn(clippy::unwrap_used))]

pub mod bytes;
pub mod chars;
pub mod clean;
pub mod csv;
pub mod cut;
pub mod entities;
pub mod escape;
pub mod markup;
pub mod mountinfo;
pub mod names;
pub mod path;
pub mod percent;
pub mod roman;
pub mod wav;
