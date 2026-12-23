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
    pub(crate) fn as_reading(&self) -> &dyn ReadingHost {
        self
    }

    pub fn clear_opened_files(&self) {
        self.as_reading().clear_opened_files()
    }

    pub fn open_file_in(
        &self,
        libraries: &dyn Backend,
        path: &Path,
        current: Option<&LibraryId>,
    ) -> ApiResult<FileOpening> {
        self.as_reading().open_file_in(libraries, path, current)
    }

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

    pub fn close_reader_for(
        &self,
        owner: &SessionOwner,
        library: &LibraryId,
        book: BookId,
    ) -> ApiResult<()> {
        self.as_reading().close_reader_for(owner, library, book)
    }

    pub fn end_sessions_of(&self, owner: &SessionOwner, gone: &dyn Fn() -> bool) {
        self.as_reading().end_sessions_of(owner, gone)
    }

    pub fn continue_handed_sessions(&self) {
        self.as_reading().continue_handed_sessions()
    }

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
