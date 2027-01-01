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
        let spine = self.spine_edit_preview(library, book, edit)?;
        let blobs = self.with_store(library, |store| Ok(store.blobs().clone()))?;
        let cover = details::store_cover(&blobs, edit.cover.as_ref())?;
        // The read of the book file needs no library lock.
        let mut voice = match edit.language {
            Some(_) => {
                let (current, events) = self.with_store(library, |store| {
                    let current = Core::detail(store, book)?;
                    let (events, _) =
                        details::edit_events_with_cover(store.blobs(), book, &current, edit, None)?;
                    Ok((current, events))
                })?;
                ryn_add::voice::voice_after(current, &events)
            }
            None => None,
        };
        self.with_store(library, |store| {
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
            events.extend(details::fetch_event(
                book,
                edit,
                &report.changed_fields,
                store.now(),
            ));
            if report.changed_fields.iter().any(|f| f == "language") {
                // The language of the book changed after the detection above.
                let voice = voice
                    .take()
                    .or_else(|| ryn_add::voice::voice_after(current, &events));
                events.extend(voice);
            }
            ryn_host::store::append(store, events)?;
            Ok(report)
        })
    }

    fn cover_image(
        &self,
        library: &LibraryId,
        book: BookId,
        source: &CoverSource,
    ) -> ApiResult<CoverImage> {
        match source {
            CoverSource::File(path) => {
                covers::checked_image(&covers::read_image_file(path, "cover")?)
            }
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
                spines::checked_spine(&covers::read_image_file(path, "spine")?)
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

    fn keep_typed_details(
        &self,
        _: &ryn_api::SheetOf,
        _: Option<&ryn_api::TypedDetails>,
    ) -> ApiResult<()> {
        // Not UI text: an error for developers: the app does not make this call on the core.
        Err(ApiError::other("typed details are not supported"))
    }

    fn typed_details(&self) -> ApiResult<Vec<ryn_api::TypedDetails>> {
        Ok(Vec::new())
    }

    fn apply_found_covers(
        &self,
        job: ryn_api::JobId,
        books: &[BookId],
    ) -> ApiResult<ryn_api::AppliedFound> {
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
        ryn_formats::read_accessibility(&file.path).map_err(|e| e.into_error(&file.path))
    }
}
