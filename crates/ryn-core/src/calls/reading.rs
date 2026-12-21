//! The area trait `ReadingCalls` of [`ryn_api::Backend`] for [`Core`].

use crate::*;

impl ReadingCalls for Core {
    fn set_status(
        &self,
        library: &LibraryId,
        book: BookId,
        status: Option<ReadingStatus>,
    ) -> ApiResult<()> {
        self.with_store(library, |store| {
            let state = ryn_host::store::reading_state(store, book)?;
            let events = reading::app_status_events(book, &state, status, store.now());
            ryn_host::store::append(store, events)
        })
    }

    fn set_shelf(&self, library: &LibraryId, book: BookId, shelf: &str, on: bool) -> ApiResult<()> {
        self.with_store(library, |store| {
            // One row of the shelves, not every shelf of the book: a book on many shelves
            // costs the same for each change (`docs/security.md`).
            let has = |name: &str| match store.cache().book_on_shelf(book, name) {
                Ok(Some(on)) => Ok(on),
                // Not UI text: an error for developers: the app names only a book of the list.
                Ok(None) => Err(ApiError::not_found(format!("no book {book}"))),
                Err(error) => Err(store_error(error)),
            };
            let events = reading::shelf_events_with(book, shelf, on, has)?;
            if on {
                smart::check_not_smart(store, shelf)?;
            }
            ryn_host::store::append(store, events)
        })
    }

    fn save_smart_shelf(
        &self,
        library: &LibraryId,
        id: Option<&str>,
        name: &str,
        rules: &ryn_api::SmartRules,
    ) -> ApiResult<ryn_api::SmartShelf> {
        self.as_library_list().save_smart(library, id, name, rules)
    }

    fn remove_smart_shelf(&self, library: &LibraryId, id: &str) -> ApiResult<()> {
        self.as_library_list().drop_smart(library, id)
    }

    fn set_rating(&self, library: &LibraryId, book: BookId, rating: Option<u8>) -> ApiResult<()> {
        self.with_store(library, |store| {
            let state = ryn_host::store::reading_state(store, book)?;
            let events = reading::rating_events(book, &state, rating, store.now())?;
            ryn_host::store::append(store, events)
        })
    }

    fn set_review(
        &self,
        library: &LibraryId,
        book: BookId,
        review: Option<String>,
    ) -> ApiResult<()> {
        // A review comes from a client and goes into the append-only log
        // (`reading::MAX_REVIEW`).
        reading::check_review(review.as_deref())?;
        self.with_store(library, |store| {
            let state = ryn_host::store::reading_state(store, book)?;
            let events = reading::review_events(book, &state, review, store.now());
            ryn_host::store::append(store, events)
        })
    }

    fn set_review_spoilers(
        &self,
        library: &LibraryId,
        book: BookId,
        spoilers: bool,
    ) -> ApiResult<()> {
        self.with_store(library, |store| {
            let state = ryn_host::store::reading_state(store, book)?;
            let events = reading::spoiler_events(book, &state, spoilers, store.now());
            ryn_host::store::append(store, events)
        })
    }

    fn record_progress(&self, library: &LibraryId, book: BookId, percent: f32) -> ApiResult<()> {
        self.record_progress_at(library, book, percent, None)
    }

    fn set_books_status(
        &self,
        library: &LibraryId,
        books: &[BookId],
        status: Option<ReadingStatus>,
    ) -> ApiResult<()> {
        self.set_books_status_now(library, books, status)
    }

    fn set_books_shelf(
        &self,
        library: &LibraryId,
        books: &[BookId],
        shelf: &str,
        on: bool,
    ) -> ApiResult<()> {
        self.set_books_shelf_now(library, books, shelf, on)
    }

    fn rename_shelf(&self, library: &LibraryId, shelf: &str, name: &str) -> ApiResult<()> {
        self.rename_shelf_now(library, shelf, name)
    }

    fn remove_shelf(&self, library: &LibraryId, shelf: &str) -> ApiResult<()> {
        self.remove_shelf_now(library, shelf)
    }
}

impl Core {
    /// Records the progress `percent` of `book` that another Mac queued at `changed`
    /// (`Queued::Progress`). If the book has a newer place or progress, nothing changes.
    /// Else the progress takes the time of the change, at most the time of now. Without a
    /// time, the progress is of now.
    pub(crate) fn record_progress_at(
        &self,
        library: &LibraryId,
        book: BookId,
        percent: f32,
        changed: Option<ryn_api::Timestamp>,
    ) -> ApiResult<()> {
        self.with_store(library, |store| {
            let state = ryn_host::store::reading_state(store, book)?;
            let now = store.now();
            if let Some(changed) = changed
                && reading::has_newer_place(store, book, changed)?
            {
                return Ok(());
            }
            let at = changed.map_or(now, |changed| changed.min(now));
            let events = reading::progress_events(book, &state, percent, at)?;
            ryn_host::store::append(store, events)
        })
    }
}
