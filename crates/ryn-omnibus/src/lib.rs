//! The merge and the split of EPUB books of a library: the new books, their records, and the
//! removal of the source books.
//!
//! `ryn_convert::omnibus` makes the EPUB of each new book. This crate stores it, writes the
//! records of the new books, and gives the reports of the calls `HealthCalls::merge_books`,
//! `split_outline`, and `split_book` (`crates/ryn-core/src/calls/health.rs`), which reach it
//! through [`OmnibusHost`] (`crates/ryn-core/src/hosts/omnibus.rs`).

#![cfg_attr(not(test), warn(clippy::unwrap_used))]

mod omnibus;

use ryn_api::{ApiResult, BookDetail, BookId, LibraryId};
use ryn_host::Host;

/// The handles of this crate beyond [`Host`]: the book with the facts of the core, which
/// the split reads. `ryn-core` implements it for `Core`.
pub trait OmnibusHost: Host {
    /// The detail of `book` of `library` (`BookCalls::book` of `Core`).
    fn book(&self, library: &LibraryId, book: BookId) -> ApiResult<BookDetail>;
}

impl dyn OmnibusHost + '_ {
    /// Runs `f` with the store of a library ([`ryn_host::with_store`]).
    fn with_store<T>(
        &self,
        library: &LibraryId,
        f: impl FnOnce(&mut ryn_store::Store) -> ApiResult<T>,
    ) -> ApiResult<T> {
        ryn_host::with_store(self, library, f)
    }
}
