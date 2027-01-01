use std::collections::BTreeMap;

use ryn_api::{
    ApiResult, Backend, BookEntry, BookId, BookList, BookQueue, BookQueueControl, BookSource,
    BookSourceCover, FileHash, LibraryId, SourceFile,
};
use ryn_text::text;

use crate::failure::not_done;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FilesRequest {
    pub library: LibraryId,
    pub files: Vec<FileHash>,
    pub seq: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum QueueRequest {
    Start {
        source: String,
        books: Vec<BookEntry>,
        library: LibraryId,
    },
    Control(BookQueueControl),
}

impl QueueRequest {
    pub fn starts_downloads(&self) -> bool {
        use BookQueueControl::{Continue, TryAgain, TryAgainAll};
        match self {
            QueueRequest::Start { .. } => true,
            QueueRequest::Control(control) => {
                matches!(control, Continue | TryAgain(_) | TryAgainAll)
            }
        }
    }
}

pub fn load_sources(backend: &dyn Backend) -> ApiResult<Vec<BookSource>> {
    backend.book_sources()
}

pub fn load_kept_list(backend: &dyn Backend, source: &str) -> ApiResult<Option<Vec<BookEntry>>> {
    backend.kept_book_list(source)
}

pub fn load_list(backend: &dyn Backend, source: &str) -> ApiResult<BookList> {
    backend.book_list(source)
}

pub fn load_files(
    backend: &dyn Backend,
    request: &FilesRequest,
) -> ApiResult<BTreeMap<FileHash, BookId>> {
    backend.books_with_files(&request.library, &request.files)
}

pub fn load_cover(
    backend: &dyn Backend,
    source: &str,
    cover: &SourceFile,
) -> ApiResult<Option<BookSourceCover>> {
    backend.book_source_cover(source, cover)
}

pub fn load_queue(backend: &dyn Backend) -> ApiResult<BookQueue> {
    backend.book_queue()
}

/// The queue after the request: the window shows the change without a wait for the next look.
pub fn send_queue(backend: &dyn Backend, request: &QueueRequest) -> ApiResult<BookQueue> {
    change_queue(backend, request)?;
    queue_after(backend)
}

pub fn change_queue(backend: &dyn Backend, request: &QueueRequest) -> ApiResult<()> {
    match request {
        QueueRequest::Start {
            source,
            books,
            library,
        } => backend.start_book_downloads(source, books, library),
        QueueRequest::Control(control) => backend.control_book_queue(control),
    }
    .map_err(not_done(|reason| {
        text!("book-sources-queue-not-changed", reason = reason)
    }))
}

pub fn queue_after(backend: &dyn Backend) -> ApiResult<BookQueue> {
    backend.book_queue().map_err(not_done(|reason| {
        text!("book-sources-queue-not-loaded", reason = reason)
    }))
}
