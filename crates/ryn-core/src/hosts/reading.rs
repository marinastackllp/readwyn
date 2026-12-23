//! The glue of `ryn-reading`: `impl ReadingHost for Core`, `Core::as_reading`, and the `pub`
//! methods of `Core` that forward to the open books of the readers (`ryn_reading`).

use std::path::Path;

use ryn_api::{
    ApiResult, Backend, BookId, ComicBook, FileOpening, LibraryId, ReaderBook, ReadingPosition,
    Timestamp,
};
use ryn_reading::reading_time::SessionOwner;
use ryn_reading::{ReadingFields, ReadingHost};

use crate::Core;

impl ReadingHost for Core {
    fn reading_fields(&self) -> &ReadingFields {
        &self.reading_fields
    }

    fn recount_kept_facts(&self, library: &LibraryId) {
        self.as_stats().recount_kept_facts(library);
    }
}

impl Core {
    /// `Core` as the host of `ryn-reading`.
    pub(crate) fn as_reading(&self) -> &dyn ReadingHost {
        self
    }

    // A book file from the desktop (`ryn_reading::open_file`).

    /// Removes the open files of an earlier run (`ryn_reading::open_file`).
    pub fn clear_opened_files(&self) {
        self.as_reading().clear_opened_files()
    }

    /// [`ryn_api::calls::ReaderCalls::open_file`]; `libraries` answers which library has the
    /// file.
    pub fn open_file_in(
        &self,
        libraries: &dyn Backend,
        path: &Path,
        current: Option<&LibraryId>,
    ) -> ApiResult<FileOpening> {
        self.as_reading().open_file_in(libraries, path, current)
    }

    // The time read (`ryn_reading::reading_time`).

    /// Opens the reader of `book` for `owner`, and starts the clock of its session. The
    /// session of a private reading leaves no trace on the disk.
    pub fn open_reader_for(
        &self,
        owner: &SessionOwner,
        library: &LibraryId,
        book: BookId,
        private: bool,
    ) -> ApiResult<ReaderBook> {
        self.as_reading()
            .open_reader_for(owner, library, book, private)
    }

    /// Opens the page reader of the comic `book` for `owner`, and starts the clock of its
    /// session, as [`Core::open_reader_for`].
    pub fn open_comic_for(
        &self,
        owner: &SessionOwner,
        library: &LibraryId,
        book: BookId,
        private: bool,
    ) -> ApiResult<ComicBook> {
        self.as_reading()
            .open_comic_for(owner, library, book, private)
    }

    /// Closes the reader of `book` for `owner`, and writes the time of its session.
    pub fn close_reader_for(
        &self,
        owner: &SessionOwner,
        library: &LibraryId,
        book: BookId,
    ) -> ApiResult<()> {
        self.as_reading().close_reader_for(owner, library, book)
    }

    /// Ends every session of `owner` if `gone` is still true, and writes their time.
    pub fn end_sessions_of(&self, owner: &SessionOwner, gone: &dyn Fn() -> bool) {
        self.as_reading().end_sessions_of(owner, gone)
    }

    /// Takes the open reading sessions that the process before handed over with the
    /// libraries.
    pub fn continue_handed_sessions(&self) {
        self.as_reading().continue_handed_sessions()
    }

    /// Stores the position of `book` that the reader of `owner` shows.
    pub fn set_reading_position_for(
        &self,
        owner: &SessionOwner,
        library: &LibraryId,
        book: BookId,
        position: &ReadingPosition,
    ) -> ApiResult<()> {
        self.as_reading()
            .set_reading_position_for(owner, library, book, position)
    }

    /// [`Core::set_reading_position_for`] for a page turn that another Mac queued at
    /// `changed`.
    pub fn set_reading_position_at(
        &self,
        owner: &SessionOwner,
        library: &LibraryId,
        book: BookId,
        position: &ReadingPosition,
        changed: Option<Timestamp>,
    ) -> ApiResult<()> {
        self.as_reading()
            .set_reading_position_at(owner, library, book, position, changed)
    }
}

#[cfg(test)]
#[path = "reading_moved_highlight_tests.rs"]
mod moved_highlight_tests;

#[cfg(test)]
#[path = "reading_one_open_for_many_calls_tests.rs"]
mod one_open_for_many_calls_tests;

#[cfg(test)]
#[path = "reading_open_holds_no_shared_lock_tests.rs"]
mod open_holds_no_shared_lock_tests;

#[cfg(test)]
#[path = "reading_reader_panic_tests.rs"]
mod reader_panic_tests;

#[cfg(test)]
#[path = "reading_open_file_faults_tests.rs"]
mod open_file_faults_tests;

#[cfg(test)]
#[path = "reading_time_tests.rs"]
mod reading_time_tests;

#[cfg(test)]
#[path = "reading_time_sessions_and_samples_tests.rs"]
mod reading_time_sessions_and_samples_tests;

#[cfg(test)]
#[path = "reading_time_speed_and_open_books_tests.rs"]
mod reading_time_speed_and_open_books_tests;

#[cfg(test)]
#[path = "reading_time_unsaved_tests.rs"]
mod reading_time_unsaved_tests;

#[cfg(test)]
#[path = "reading_time_hand_over_tests.rs"]
mod reading_time_hand_over_tests;

#[cfg(test)]
#[path = "reading_time_page_turn_holds_no_session_lock_tests.rs"]
mod reading_time_page_turn_holds_no_session_lock_tests;
