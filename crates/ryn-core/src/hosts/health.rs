//! The glue of `ryn-health`: `impl HealthHost for Core`, and `Core::as_health`, the way of the
//! modules of `ryn-core` to Library health (`ryn_health`).

use std::path::PathBuf;

use ryn_api::health::DetailField;
use ryn_api::{AddReport, ApiResult, BookDetail, BookId, Job, LibraryId};
use ryn_covers::KnownThumbs;
use ryn_health::{HealthHost, KnownHealth};
use ryn_host::add_files::{AddMode, Review};

use crate::Core;

impl HealthHost for Core {
    fn known_health(&self) -> &KnownHealth {
        &self.known_health
    }

    fn known_thumbs(&self) -> &KnownThumbs {
        &self.known_thumbs
    }

    fn add_book_files(
        &self,
        library: &LibraryId,
        files: &[(PathBuf, AddMode)],
    ) -> ApiResult<(AddReport, Vec<(PathBuf, Review)>)> {
        self.as_add().add_book_files(library, files)
    }

    fn begin_find_covers(&self, library: &LibraryId, books: &[BookId]) -> ApiResult<Job> {
        self.as_details().begin_find_covers(library, books)
    }

    fn begin_fetch_details(
        &self,
        library: &LibraryId,
        books: Vec<(BookId, Vec<DetailField>)>,
    ) -> ApiResult<Job> {
        self.as_details().begin_fetch_details(library, books)
    }

    fn book(&self, library: &LibraryId, book: BookId) -> ApiResult<BookDetail> {
        ryn_api::calls::BookCalls::book(self, library, book)
    }

    fn forget_comics(&self, library: &LibraryId, hashes: &[String]) {
        self.as_reading().forget_comics(library, hashes)
    }

    fn detect_voice(&self, library: &LibraryId, book: BookId) -> ApiResult<()> {
        self.ensure_voice(library, book, true).map(|_| ())
    }
}

impl Core {
    /// `Core` as the host of `ryn-health`.
    pub(crate) fn as_health(&self) -> &dyn HealthHost {
        self
    }
}

#[cfg(test)]
#[path = "health_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "health_merge_panic_tests.rs"]
mod merge_panic_tests;
