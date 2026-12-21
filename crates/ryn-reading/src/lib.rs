//! The books that the readers have open, kept by the core with their time read, where
//! `ryn-reader` parses one book and `ryn-view` shows it. The crate holds the documents and the
//! comics of the readers, the files from the desktop, the bookmarks, the highlights, the find,
//! and the sessions of the reading time.
//!
//! `ryn-core` keeps the state of this crate in one field of `Core` ([`ReadingFields`]), and gives
//! it to this crate through [`ReadingHost`] (`crates/ryn-core/src/hosts/reading.rs`). The path
//! `ryn_core::reading_time` re-exports the items of `reading_time` that other crates use. This
//! crate is not `ryn_core::reading`: that module is `ryn_host::reading`, the events of the status,
//! the progress, and the rating of a book.

#![cfg_attr(not(test), warn(clippy::unwrap_used))]

use ryn_api::LibraryId;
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

/// The state of the open books of the readers. `Core` holds it as one field.
#[derive(Default)]
pub struct ReadingFields {
    /// The book that the reader has open.
    pub(crate) reader: reader::OpenBookSlot,
    /// The last book that a call other than the open of the reader opened. A series of calls
    /// on one book (highlights of another Mac, a search) then opens the file once, not once for
    /// each call (`docs/security.md`).
    pub(crate) recent: reader::OpenBookSlot,
    /// The book files that are open outside the libraries.
    pub(crate) files: open_file::OpenFiles,
    /// The comics that readers have open, a few at once.
    pub(crate) comic: comics::OpenComicSlot,
    /// The open reading sessions, for the time read.
    pub(crate) sessions: reading_time::Sessions,
    /// The word count of each chapter of the book that the reader asked about last.
    pub(crate) chapter_words: reading_time::ChapterWords,
}

impl ReadingFields {
    /// Empties the slot of the book that the reader has open: the libraries close
    /// (`Core::close_all`), and the next open of the reader reads the book file again.
    pub fn empty_reader(&self) {
        *self.reader.lock() = None;
    }
}

/// The handles of this crate beyond [`Host`]: the state of the open books, which `Core` holds,
/// and the call into the stats of a library. `ryn-core` implements it for `Core`.
pub trait ReadingHost: Host {
    /// The state of the open books, which `Core` holds.
    fn reading_fields(&self) -> &ReadingFields;
    /// The time read changed `library`: the next visit of Stats counts its facts again
    /// (`recount_kept_facts` of `ryn-stats`).
    fn recount_kept_facts(&self, library: &LibraryId);
}

impl dyn ReadingHost + '_ {
    /// Runs `f` with the store of a library ([`ryn_host::with_store`]).
    pub(crate) fn with_store<T>(
        &self,
        library: &LibraryId,
        f: impl FnOnce(&mut ryn_store::Store) -> ryn_api::ApiResult<T>,
    ) -> ryn_api::ApiResult<T> {
        ryn_host::with_store(self, library, f)
    }

    /// Closes the books and the comics of `library` that the readers have open: the library is
    /// deleted (`Core::delete`).
    pub fn close_library(&self, library: &LibraryId) {
        reader::close_library(&self.reading_fields().reader, library);
        reader::close_library(&self.reading_fields().recent, library);
        self.reading_fields().comic.lock().close_library(library);
    }
}
