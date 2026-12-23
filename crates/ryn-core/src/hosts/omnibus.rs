use ryn_api::{ApiResult, BookDetail, BookId, LibraryId};
use ryn_omnibus::OmnibusHost;

use crate::Core;

impl OmnibusHost for Core {
    fn book(&self, library: &LibraryId, book: BookId) -> ApiResult<BookDetail> {
        ryn_api::calls::BookCalls::book(self, library, book)
    }
}

impl Core {
    pub(crate) fn as_omnibus(&self) -> &dyn OmnibusHost {
        self
    }
}
