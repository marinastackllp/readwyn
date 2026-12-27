//! The sources of books that the app can download, for example Readwyn Classics: the table of the
//! sources, their book lists and covers, and the queue of the downloads.

#![cfg_attr(not(test), warn(clippy::unwrap_used))]

mod book_queue;
mod covers;
mod kept;
pub mod list;
pub mod sources;

pub use book_queue::libraries::{LibraryComputer, LibraryFault, LibraryPlace, QueueLibraries};
pub use covers::{CoverFault, check_cover};

use std::collections::BTreeMap;

use ryn_api::{
    ApiError, ApiResult, BookEntry, BookId, BookList, BookSource, BookSourceCover, FileHash,
    LibraryId, MAX_BOOK_LIST_ENTRIES, SourceFile,
};
use ryn_host::Host;
use ryn_store::BlobRef;

#[derive(Default)]
pub struct BookSourcesFields {
    lists: kept::KeptLists,
    covers: covers::CoverRequests,
    queue: book_queue::QueueFields,
}

pub trait BookSourcesHost: Host {
    fn book_sources_fields(&self) -> &BookSourcesFields;
}

impl dyn BookSourcesHost + '_ {
    pub fn book_sources(&self) -> Vec<BookSource> {
        sources::all().iter().map(sources::Source::row).collect()
    }

    pub fn book_list(&self, source: &str) -> ApiResult<BookList> {
        let source = sources::find(source)?;
        let lists = &self.book_sources_fields().lists;
        Ok(kept::book_list(self, lists, &source))
    }

    pub fn kept_book_list(&self, source: &str) -> ApiResult<Option<Vec<BookEntry>>> {
        Ok(kept::kept_book_list(self, &sources::find(source)?))
    }

    pub fn cover(&self, source: &str, cover: &SourceFile) -> ApiResult<Option<BookSourceCover>> {
        let source = sources::find(source)?;
        Ok(covers::cover(
            self,
            &self.book_sources_fields().covers,
            &source,
            cover,
        ))
    }

    pub fn books_with_files(
        &self,
        library: &LibraryId,
        files: &[FileHash],
    ) -> ApiResult<BTreeMap<FileHash, BookId>> {
        if files.len() > MAX_BOOK_LIST_ENTRIES {
            // Not UI text: an error for developers: a book list has no more entries.
            return Err(ApiError::invalid("too many files in one question"));
        }
        ryn_host::with_store(self, library, |store| {
            let mut books = BTreeMap::new();
            for file in files {
                let blob = BlobRef {
                    hash: file.as_str().to_owned(),
                    extension: "epub".to_owned(),
                };
                let book = store.cache().book_with_blob(&blob);
                if let Some(book) = book.map_err(ryn_host::store::store_error)? {
                    books.insert(file.clone(), book);
                }
            }
            Ok(books)
        })
    }
}

#[cfg(test)]
#[path = "lib_support_tests.rs"]
mod support;

#[cfg(test)]
#[path = "lib_tests.rs"]
mod tests;
