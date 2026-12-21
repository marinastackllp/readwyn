//! The glue of `ryn-omnibus`: `impl OmnibusHost for Core`, and `Core` as its host.

use ryn_api::{ApiResult, BookDetail, BookId, LibraryId};
use ryn_omnibus::OmnibusHost;

use crate::Core;

impl OmnibusHost for Core {
    fn book(&self, library: &LibraryId, book: BookId) -> ApiResult<BookDetail> {
        ryn_api::calls::BookCalls::book(self, library, book)
    }
}

impl Core {
    /// `Core` as the host of `ryn-omnibus`.
    pub(crate) fn as_omnibus(&self) -> &dyn OmnibusHost {
        self
    }
}
