//! The backend calls of the Notebook and My Words.

use ryn_api::notebook::anchor_chapter;
use ryn_api::{
    Annotation, ApiResult, Backend, BookDetail, BookId, BookQuery, BookRow, HighlightExport,
    HighlightHits, LibraryId, PlacedHighlight, ReaderBook, ReaderSettings,
};

use crate::book::highlights::with_reader_pages;

use super::state::{
    ExportRequest, NotebookSelect, SpeechRequest, WordsReply, WordsRequest, dictionary_ready,
};

pub fn load_notebook_books(backend: &dyn Backend, library: &LibraryId) -> ApiResult<Vec<BookRow>> {
    backend.list_books(library, &BookQuery::highlighted())
}

/// The terms of the Words view, and if a dictionary is ready. A failed list of the
/// dictionaries counts as ready: the terms then say only that they have no entry.
pub fn load_words(backend: &dyn Backend, request: &WordsRequest) -> ApiResult<WordsReply> {
    let words = if request.query.trim().is_empty() {
        backend.my_words(request.only.as_ref())?
    } else {
        backend.search_words(request.only.as_ref(), &request.query)?
    };
    let ready = match backend.dictionaries() {
        Ok(list) => dictionary_ready(&list),
        Err(_) => true,
    };
    Ok(WordsReply {
        words,
        dictionary_ready: ready,
    })
}

pub fn select_notebook_book(
    backend: &dyn Backend,
    asked: &NotebookSelect,
) -> ApiResult<BookDetail> {
    backend.book(&asked.library, asked.book)
}

pub fn remove_word_group(backend: &dyn Backend, terms: &[String]) -> ApiResult<()> {
    backend.remove_words(terms)
}

/// Speaks a headword. This call blocks its thread until the speech ends or stops.
pub fn speak(backend: &dyn Backend, request: &SpeechRequest) -> ApiResult<()> {
    backend.speak(&request.headword, request.book.as_ref())
}

pub fn stop_speaking(backend: &dyn Backend) -> ApiResult<()> {
    backend.stop_speaking()
}

pub fn export_notebook_book(
    backend: &dyn Backend,
    request: &ExportRequest,
) -> ApiResult<HighlightExport> {
    let mut detail = backend.book(&request.library, request.book)?;
    detail.annotations = with_reader_pages(&detail.annotations, request.pages.as_ref());
    Ok(ryn_api::export_highlights(&detail, request.format))
}

/// Opens `book` in the reader. For "Show in book" of the highlight `at`, the reply also
/// gives the highlights of the chapter of its anchor as the reader places them, so that
/// the reader opens where it shows the highlight ([`super::state::apply_open_at`]).
pub fn open_book_at(
    backend: &dyn Backend,
    library: &LibraryId,
    book: BookId,
    at: Option<&Annotation>,
) -> ApiResult<(ReaderBook, ReaderSettings, Vec<PlacedHighlight>)> {
    let reader = backend.open_reader(library, book)?;
    // The reader is open now. A chapter that does not load gives no placement: the
    // reader opens at the stored place, and it shows the error of the chapter itself.
    let placed = at
        .and_then(|at| anchor_chapter(&reader.chapters, at))
        .and_then(|chapter| backend.reader_chapter(library, book, chapter).ok())
        .map(|chapter| chapter.highlights)
        .unwrap_or_default();
    Ok((reader, backend.reader_settings()?, placed))
}

pub fn search_highlights(
    backend: &dyn Backend,
    library: &LibraryId,
    query: &str,
) -> ApiResult<Vec<HighlightHits>> {
    backend.search_highlights(library, query)
}
