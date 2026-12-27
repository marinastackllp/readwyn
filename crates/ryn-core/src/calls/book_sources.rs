use std::collections::BTreeMap;

use ryn_api::{
    BookEntry, BookList, BookQueue, BookQueueControl, BookSource, BookSourceCover, FileHash,
    SourceFile,
};

use crate::*;

impl BookSourceCalls for Core {
    fn books_with_files(
        &self,
        library: &LibraryId,
        files: &[FileHash],
    ) -> ApiResult<BTreeMap<FileHash, BookId>> {
        self.as_book_sources().books_with_files(library, files)
    }

    fn book_sources(&self) -> ApiResult<Vec<BookSource>> {
        Ok(self.as_book_sources().book_sources())
    }

    fn book_list(&self, source: &str) -> ApiResult<BookList> {
        self.as_book_sources().book_list(source)
    }

    fn kept_book_list(&self, source: &str) -> ApiResult<Option<Vec<BookEntry>>> {
        self.as_book_sources().kept_book_list(source)
    }

    fn book_source_cover(
        &self,
        source: &str,
        cover: &SourceFile,
    ) -> ApiResult<Option<BookSourceCover>> {
        self.as_book_sources().cover(source, cover)
    }

    fn start_book_downloads(
        &self,
        source: &str,
        books: &[BookEntry],
        library: &LibraryId,
    ) -> ApiResult<()> {
        self.as_book_sources()
            .start_downloads(source, books, library)
    }

    fn book_queue(&self) -> ApiResult<BookQueue> {
        self.as_book_sources().queue()
    }

    fn control_book_queue(&self, control: &BookQueueControl) -> ApiResult<()> {
        self.as_book_sources().control_queue(control)
    }
}
