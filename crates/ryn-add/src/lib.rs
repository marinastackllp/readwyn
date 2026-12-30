//! "Add books": the add of book files to a library, with their conversion to EPUB 3, their
//! progress, and the review of a file that matches a book; the word count of a book; and the import
//! from calibre.

#![cfg_attr(not(test), warn(clippy::unwrap_used))]

mod add_progress;
pub mod books;
pub mod conversion;
pub mod import;
pub mod import_marks;
pub mod voice;

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use parking_lot::Mutex;
use ryn_api::{AddProgress, ApiResult, BookDetail, BookId, JobKind, LibraryId, LibraryInfo};
use ryn_formats::comic::ComicScan;
use ryn_host::Host;

use books::SpineReader;

pub trait AddHost: Host {
    fn add_fields(&self) -> &AddFields;
    fn service_schemes(&self) -> Vec<&str>;
    fn keep_comic(
        &self,
        library: &LibraryId,
        hash: &str,
        archive: &Path,
        scan: &ComicScan,
    ) -> ApiResult<()>;
    /// An open book still reads the damaged file that a good one replaced.
    fn file_put_back(&self, library: &LibraryId, book: BookId);
    fn book_file_spine(&self) -> SpineReader;
    fn book(&self, library: &LibraryId, book: BookId) -> ApiResult<BookDetail>;
    fn add_job(
        &self,
        kind: JobKind,
        library: &LibraryId,
        total: u32,
    ) -> ApiResult<Arc<import::Slot>>;
    fn add_job_on_caller(
        &self,
        kind: JobKind,
        library: &LibraryId,
        total: u32,
    ) -> ApiResult<Arc<import::Slot>>;
    fn import_hooks(&self) -> import::Hooks;
    fn comics_folder(&self, library: &LibraryId) -> PathBuf;
    fn sandboxed(&self) -> bool;
    fn default_calibre_library(&self) -> PathBuf;
    fn create_library_marked(&self, name: &str, importing: bool) -> ApiResult<LibraryInfo>;
    /// `name_of` runs under the lock of the list of libraries, as the creation does.
    fn create_library_with(
        &self,
        importing: bool,
        name_of: &mut NameOf<'_>,
    ) -> ApiResult<LibraryInfo>;
    fn remove_unfinished_library(&self, library: &LibraryId);
    fn read_libraries_again(&self) -> ApiResult<()>;
    fn registered_libraries(&self) -> Vec<LibraryInfo>;
    /// Also of each entry that does not read: a newer version of the app opens it again.
    fn registered_folders(&self) -> Vec<PathBuf>;
    fn handed_import_libraries(&self) -> ApiResult<HashSet<LibraryId>>;
}

impl dyn AddHost + '_ {
    fn with_store<T>(
        &self,
        library: &LibraryId,
        f: impl FnOnce(&mut ryn_store::Store) -> ApiResult<T>,
    ) -> ApiResult<T> {
        ryn_host::with_store(self, library, f)
    }
}

pub type NameOf<'a> = dyn FnMut(&dyn Fn(&str) -> bool) -> ApiResult<String> + 'a;

#[derive(Default)]
pub struct AddFields {
    pub(crate) conversion_checked: Mutex<HashMap<LibraryId, u64>>,
    pub(crate) add_runs: add_progress::AddRuns,
}

#[cfg(any(test, feature = "test-support"))]
pub mod doors {
    use std::path::PathBuf;

    use ryn_api::{AddProgress, AddReport, ApiResult, LibraryId};
    use ryn_host::add_files::{AddMode, Review};

    use crate::AddHost;

    pub fn add_book_files_seen(
        host: &dyn AddHost,
        library: &LibraryId,
        files: &[(PathBuf, AddMode)],
        seen: &mut dyn FnMut(AddProgress),
    ) -> ApiResult<(AddReport, Vec<(PathBuf, Review)>)> {
        host.add_book_files_seen(library, files, seen)
    }

    thread_local! {
        pub static PANIC_AT_A_BOOK: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    }
}

impl AddFields {
    pub fn add_progress(&self, library: &LibraryId) -> Option<AddProgress> {
        self.add_runs.get(library)
    }
}

#[cfg(test)]
#[path = "lib_support_tests.rs"]
mod support;
