//! The merge and the split of EPUB books of a library: the new books, their records, and the
//! removal of the source books.

#![cfg_attr(not(test), warn(clippy::unwrap_used))]

mod omnibus;

use ryn_api::{ApiResult, BookDetail, BookId, LibraryId};
use ryn_host::Host;

pub trait OmnibusHost: Host {
    fn book(&self, library: &LibraryId, book: BookId) -> ApiResult<BookDetail>;
}

impl dyn OmnibusHost + '_ {
    fn with_store<T>(
        &self,
        library: &LibraryId,
        f: impl FnOnce(&mut ryn_store::Store) -> ApiResult<T>,
    ) -> ApiResult<T> {
        ryn_host::with_store(self, library, f)
    }
}
