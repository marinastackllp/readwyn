//! Listening on this computer: the voice packs, the reading aloud, the audiobooks, and the
//! narrations of a book (`docs/reading/listening.md`).
//!
//! `ryn-core` holds one [`Listening`] in `Core` and gives it the paths and the HTTP client of
//! the app through [`ryn_host::Host`] (`crates/ryn-core/src/hosts/listening.rs`). The path
//! `ryn_core::listening` re-exports this crate.

#![cfg_attr(not(test), warn(clippy::unwrap_used))]

mod listening;
mod narration;

pub use listening::*;
