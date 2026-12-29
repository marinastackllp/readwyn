use crate::*;

impl NotebookCalls for Core {
    fn create_highlight(
        &self,
        library: &LibraryId,
        book: BookId,
        highlight: &NewHighlight,
    ) -> ApiResult<Annotation> {
        self.as_reading().make_highlight(library, book, highlight)
    }

    fn update_highlight(
        &self,
        library: &LibraryId,
        book: BookId,
        id: &str,
        change: &HighlightChange,
    ) -> ApiResult<ryn_api::ChangedNote> {
        self.as_reading()
            .change_highlight(library, book, id, change)
    }

    fn highlight_to_delete(
        &self,
        library: &LibraryId,
        book: BookId,
        shown: &Annotation,
    ) -> ApiResult<Option<Annotation>> {
        Ok(self.book(library, book)?.into_highlight(&shown.id))
    }

    fn delete_highlight(&self, library: &LibraryId, book: BookId, id: &str) -> ApiResult<()> {
        self.as_reading().remove_highlight(library, book, id)
    }

    fn restore_highlight(
        &self,
        library: &LibraryId,
        book: BookId,
        annotation: &ryn_api::Annotation,
    ) -> ApiResult<()> {
        self.as_reading()
            .put_back_highlight(library, book, annotation)
    }

    fn search_highlights(
        &self,
        library: &LibraryId,
        query: &str,
    ) -> ApiResult<Vec<ryn_api::HighlightHits>> {
        self.as_reading().find_highlights(library, query)
    }

    fn export_highlights(
        &self,
        library: &LibraryId,
        book: BookId,
        format: ryn_api::ExportFormat,
    ) -> ApiResult<ryn_api::HighlightExport> {
        Ok(ryn_api::export_highlights(
            &self.book(library, book)?,
            format,
        ))
    }

    fn notebook_counts(&self, library: &LibraryId) -> ApiResult<ryn_api::NotebookCounts> {
        let (highlights, notes, books) = self.with_store(library, |store| {
            store.cache().highlight_counts().map_err(store_error)
        })?;
        let words = self.as_words().word_count()?;
        Ok(ryn_api::NotebookCounts {
            highlights,
            notes,
            books,
            words,
        })
    }

    fn save_word(&self, term: &str, library: &LibraryId, book: BookId) -> ApiResult<()> {
        self.as_words().save_term(term, library, book, None)
    }

    fn remove_words(&self, terms: &[String]) -> ApiResult<()> {
        self.as_words().remove_terms(terms)
    }

    fn my_words(&self, book: Option<&ryn_api::WordBook>) -> ApiResult<ryn_api::MyWords> {
        self.as_words().words_view(book)
    }

    fn search_words(
        &self,
        book: Option<&ryn_api::WordBook>,
        query: &str,
    ) -> ApiResult<ryn_api::MyWords> {
        Ok(self.my_words(book)?.matching(query))
    }

    fn keep_waiting_notes(
        &self,
        _notes: &[ryn_api::WaitingNote],
        _old: &[ryn_api::WaitingNote],
    ) -> ApiResult<()> {
        // Not UI text: an error for developers: the app does not make this call on the core.
        Err(ApiError::other("waiting notes are not supported"))
    }

    fn store_waiting_notes(&self, notes: &[ryn_api::WaitingNote]) -> Vec<ryn_api::WaitingNote> {
        notes.to_vec()
    }

    fn store_notes_in_libraries(
        &self,
        notes: &[ryn_api::WaitingNote],
    ) -> Vec<ryn_api::WaitingNote> {
        notes.to_vec()
    }

    fn waiting_notes_come_first(&self) -> ApiResult<()> {
        Ok(())
    }

    fn keep_undecided_review(
        &self,
        _review: &ryn_api::WaitingNote,
        _over: &[ryn_api::WaitingNote],
    ) -> ApiResult<()> {
        // Not UI text: an error for developers: the app does not make this call on the core.
        Err(ApiError::other("waiting notes are not supported"))
    }

    fn waiting_reviews(
        &self,
        _library: &LibraryId,
        _book: BookId,
        _stored: Option<&str>,
    ) -> Vec<ryn_api::WaitingNote> {
        Vec::new()
    }

    fn store_notes_of_last_run(&self) -> ApiResult<()> {
        Ok(())
    }
}
