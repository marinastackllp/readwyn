use ryn_api::{ApiError, ApiResult, BookEntry, BookQueue, BookQueueControl, LibraryId};

use crate::BookSourcesHost;

// The queue of `docs/plan/readwyn-classics.md`, step 3, replaces these three answers. Until then no
// screen calls them.
impl dyn BookSourcesHost + '_ {
    pub fn start_downloads(
        &self,
        _source: &str,
        _books: &[BookEntry],
        _library: &LibraryId,
    ) -> ApiResult<()> {
        Err(no_queue())
    }

    pub fn queue(&self) -> ApiResult<BookQueue> {
        Ok(BookQueue::default())
    }

    pub fn control_queue(&self, _control: &BookQueueControl) -> ApiResult<()> {
        Err(no_queue())
    }
}

fn no_queue() -> ApiError {
    // Not UI text: an error for developers.
    ApiError::other("this build has no queue of book downloads")
}
