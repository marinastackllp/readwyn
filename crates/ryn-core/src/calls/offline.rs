//! The area trait `OfflineCalls` of [`ryn_api::Backend`] for [`Core`].

use crate::*;

impl OfflineCalls for Core {
    fn set_available_offline(
        &self,
        _library: &LibraryId,
        _book: BookId,
        _on: bool,
    ) -> ApiResult<()> {
        // Not UI text: an error for developers: the app does not make this call on the core.
        Err(ApiError::other("available offline is not supported"))
    }

    fn offline_books(&self, _library: &LibraryId) -> ApiResult<Vec<BookId>> {
        Ok(Vec::new())
    }

    fn offline_storage(&self) -> ApiResult<ryn_api::OfflineBooks> {
        Ok(ryn_api::OfflineBooks::default())
    }

    fn remove_offline_books(&self) -> ApiResult<()> {
        Ok(())
    }

    fn send_queued(&self, mark: &str, change: &ryn_api::Queued) -> ApiResult<()> {
        self.send_queued_for(&reading_time::SessionOwner::ThisMac, mark, change)
    }
}
