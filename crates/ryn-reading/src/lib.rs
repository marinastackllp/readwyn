//! The books that the readers have open, kept by the core with their time read, where `ryn-reader`
//! parses one book and `ryn-view` shows it.

#![cfg_attr(not(test), warn(clippy::unwrap_used))]

use ryn_api::{BookId, LibraryId};
use ryn_host::Host;

pub mod bookmarks;
pub mod comics;
pub mod highlights;
pub mod notebook;
pub mod open_file;
pub mod page_starts;
pub mod reader;
pub mod reading_time;
pub mod search;

#[derive(Default)]
pub struct ReadingFields {
    pub(crate) reader: reader::OpenBookSlot,
    pub(crate) recent: reader::OpenBookSlot,
    pub(crate) files: open_file::OpenFiles,
    pub(crate) comic: comics::OpenComicSlot,
    pub(crate) sessions: reading_time::Sessions,
    pub(crate) chapter_words: reading_time::ChapterWords,
}

impl ReadingFields {
    pub fn empty_reader(&self) {
        *self.reader.lock() = None;
    }
}

pub trait ReadingHost: Host {
    fn reading_fields(&self) -> &ReadingFields;
    fn recount_kept_facts(&self, library: &LibraryId);
}

impl dyn ReadingHost + '_ {
    pub(crate) fn with_store<T>(
        &self,
        library: &LibraryId,
        f: impl FnOnce(&mut ryn_store::Store) -> ryn_api::ApiResult<T>,
    ) -> ryn_api::ApiResult<T> {
        ryn_host::with_store(self, library, f)
    }

    pub fn forget_open(&self, library: &LibraryId, book: BookId) {
        self.close_reader_book(library, book);
        let mut comics = self.reading_fields().comic.lock();
        comics.forget(library, book);
    }

    pub fn close_library(&self, library: &LibraryId) {
        reader::close_library(&self.reading_fields().reader, library);
        reader::close_library(&self.reading_fields().recent, library);
        self.reading_fields().comic.lock().close_library(library);
    }
}
