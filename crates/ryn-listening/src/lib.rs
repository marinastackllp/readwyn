//! Listening on this computer: the voice packs, the reading aloud, the audiobooks, and the
//! narrations of a book.

#![cfg_attr(not(test), warn(clippy::unwrap_used))]

mod listening;
mod narration;
mod wanted;

pub use listening::*;
