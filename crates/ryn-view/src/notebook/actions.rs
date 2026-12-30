use ryn_api::notebook::anchor_chapter;
use ryn_api::{
    Annotation, ApiResult, Backend, BookDetail, BookId, BookQuery, BookRow, HighlightExport,
    HighlightHits, LibraryId, PlacedHighlight, ReaderBook, ReaderSettings,
};

use ryn_text::text;

use crate::book::highlights::with_reader_pages;

use super::state::{
    ExportRequest, NotebookSelect, SpeechRequest, WordsReply, WordsRequest, dictionary_ready,
    ready_dictionaries,
};
use crate::failure::not_done;
use crate::open_stores::{OpenStore, OpenStores, Touched};

pub fn load_notebook_books(backend: &dyn Backend, library: &LibraryId) -> ApiResult<Vec<BookRow>> {
    backend.list_books(library, &BookQuery::highlighted())
}

/// If the list of the dictionaries fails, the terms say only that they have no entry.
pub fn load_words(backend: &dyn Backend, request: &WordsRequest) -> ApiResult<WordsReply> {
    // Before the words: a dictionary that gets ready between the two reads then counts as a change.
    let dictionaries = backend.dictionaries().ok();
    let words = if request.query.trim().is_empty() {
        backend.my_words(request.only.as_ref())?
    } else {
        backend.search_words(request.only.as_ref(), &request.query)?
    };
    Ok(WordsReply {
        words,
        dictionary_ready: dictionaries.as_deref().is_none_or(dictionary_ready),
        ready_dictionaries: dictionaries.as_deref().map(ready_dictionaries),
    })
}

pub fn select_notebook_book(
    backend: &dyn Backend,
    asked: &NotebookSelect,
) -> ApiResult<BookDetail> {
    backend.book(&asked.library, asked.book)
}

pub fn begin_remove_words(stores: &OpenStores, terms: Vec<String>) -> OpenStore<ApiResult<()>> {
    stores.begin_change(Touched::words(&terms), move |backend| {
        backend.remove_words(&terms).map_err(not_done(|reason| {
            text!("reader-word-not-removed", reason = reason)
        }))
    })
}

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

pub fn open_book_at(
    backend: &dyn Backend,
    library: &LibraryId,
    book: BookId,
    at: Option<&Annotation>,
) -> ApiResult<(ReaderBook, ReaderSettings, Vec<PlacedHighlight>)> {
    let reader = backend.open_reader(library, book)?;
    // If the chapter does not load, the reader still opens, and it shows the error itself.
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
