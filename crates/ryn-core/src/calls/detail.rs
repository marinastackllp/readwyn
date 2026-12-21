//! The area trait `DetailCalls` of [`ryn_api::Backend`] for [`Core`].

use crate::*;

impl DetailCalls for Core {
    fn fetch_metadata(&self, library: &LibraryId, book: BookId) -> ApiResult<FetchReport> {
        self.as_details().fetch_metadata(library, book)
    }

    fn count_words(&self, library: &LibraryId, book: BookId) -> ApiResult<WordCountReport> {
        self.as_add().count_words(library, book)
    }

    fn edit_details(
        &self,
        library: &LibraryId,
        book: BookId,
        edit: &BookEdit,
    ) -> ApiResult<EditReport> {
        // The new spine is read without the store: an image file, or the book file.
        let spine = self.spine_edit_preview(library, book, edit)?;
        // The new cover is checked (a decode) and stored as a blob without the store too.
        let blobs = self.with_store(library, |store| Ok(store.blobs().clone()))?;
        let cover = details::store_cover(&blobs, edit.cover.as_ref())?;
        let report = self.with_store(library, |store| {
            let current = Core::detail(store, book)?;
            let (mut events, mut report) =
                details::edit_events_with_cover(store.blobs(), book, &current, edit, cover)?;
            spines::edit_events(
                store,
                book,
                &current,
                spine,
                &mut events,
                &mut report.changed_fields,
            )?;
            // Fetched values that the save keeps record the fetch.
            if !events.is_empty() && !edit.fetched_from.is_empty() {
                events.push(Event::MetadataFetched {
                    book,
                    sources: edit.fetched_from.clone(),
                    at: store.now(),
                });
            }
            ryn_host::store::append(store, events)?;
            Ok(report)
        })?;
        // The automatic voice follows the language.
        if report.changed_fields.iter().any(|f| f == "language") {
            self.ensure_voice(library, book, true)?;
        }
        Ok(report)
    }

    fn cover_image(
        &self,
        library: &LibraryId,
        book: BookId,
        source: &CoverSource,
    ) -> ApiResult<CoverImage> {
        match source {
            CoverSource::File(path) => covers::checked_image(&read_cover_file(path)?),
            CoverSource::Pasted(bytes) => covers::checked_image(bytes),
            CoverSource::BookFile => details::book_file_cover(&self.book(library, book)?),
            CoverSource::Fetch { query } => {
                self.as_details()
                    .fetch_cover(library, book, None, query.as_ref())
            }
            CoverSource::FetchFrom { source: id, query } => {
                self.as_details()
                    .fetch_cover(library, book, Some(id), query.as_ref())
            }
        }
    }

    fn spine_image(
        &self,
        library: &LibraryId,
        book: BookId,
        source: &ryn_api::SpineSource,
    ) -> ApiResult<ryn_api::SpinePreview> {
        match source {
            ryn_api::SpineSource::File(path) => {
                spines::checked_spine(&read_image_file(path, "spine")?)
            }
            ryn_api::SpineSource::Pasted(bytes) => spines::checked_spine(bytes),
            ryn_api::SpineSource::BookFile => spines::spine_of_files(&self.book(library, book)?),
        }
    }

    fn lookup_metadata(
        &self,
        library: &LibraryId,
        book: BookId,
        query: Option<&ryn_api::FetchQuery>,
    ) -> ApiResult<MetadataLookup> {
        self.as_details().lookup_metadata(library, book, query)
    }

    fn start_find_covers(&self, library: &LibraryId, books: &[BookId]) -> ApiResult<ryn_api::Job> {
        self.as_details().begin_find_covers(library, books)
    }

    fn found_covers(&self, job: ryn_api::JobId) -> ApiResult<ryn_api::FoundCovers> {
        self.as_details().found(job)
    }

    fn apply_found_covers(&self, job: ryn_api::JobId, books: &[BookId]) -> ApiResult<u32> {
        self.as_details().apply_found(job, books)
    }

    fn fetch_taller_cover(
        &self,
        library: &LibraryId,
        book: BookId,
    ) -> ApiResult<Option<CoverImage>> {
        self.as_details().fetch_taller_cover_of(library, book)
    }

    fn book_accessibility(
        &self,
        library: &LibraryId,
        book: BookId,
    ) -> ApiResult<ryn_api::BookAccessibility> {
        let detail = self.book(library, book)?;
        let Some(file) = detail.publisher_epub() else {
            return Ok(ryn_api::BookAccessibility::default());
        };
        // The read runs without the library lock; it reads only the blob.
        ryn_formats::read_accessibility(&file.path).map_err(|e| ApiError::invalid(e.to_string()))
    }
}
