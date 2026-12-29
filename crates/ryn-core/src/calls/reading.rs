use crate::*;

impl ReadingCalls for Core {
    fn set_status(
        &self,
        library: &LibraryId,
        book: BookId,
        status: Option<ReadingStatus>,
    ) -> ApiResult<()> {
        self.with_store(library, |store| {
            reading::set_app_status(store, book, status, None)
        })
    }

    fn set_shelf(&self, library: &LibraryId, book: BookId, shelf: &str, on: bool) -> ApiResult<()> {
        self.with_store(library, |store| {
            // Reads one row, not every shelf of the book, so a book on many shelves costs the same.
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
            let events = reading::app_rating_events(book, &state, rating, store.now())?;
            ryn_host::store::append(store, events)
        })
    }

    fn set_review(
        &self,
        library: &LibraryId,
        book: BookId,
        review: Option<String>,
    ) -> ApiResult<()> {
        reading::check_review(review.as_deref())?;
        self.with_store(library, |store| {
            let state = ryn_host::store::reading_state(store, book)?;
            let events = reading::review_events(book, &state, review, store.now());
            ryn_host::store::append(store, events)
        })
    }

    fn change_review(
        &self,
        library: &LibraryId,
        book: BookId,
        change: &ryn_api::ReviewChange,
    ) -> ApiResult<ryn_api::ReviewAnswer> {
        reading::check_review(change.review.as_deref())?;
        self.with_store(library, |store| {
            let state = ryn_host::store::reading_state(store, book)?;
            if !change.may_replace(state.review.as_deref()) {
                return Ok(ryn_api::ReviewAnswer::Other(state.review));
            }
            let events = reading::review_events(book, &state, change.review.clone(), store.now());
            ryn_host::store::append(store, events)?;
            Ok(ryn_api::ReviewAnswer::Stored)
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
        self.with_store(library, |store| {
            reading::set_progress(store, book, percent, None)
        })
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
