//! "Add books": the add of book files to a library, with their conversion to EPUB 3, their
//! progress, and the review of a file that matches a book; the word count of a book; and the
//! import from calibre.
//!
//! The import from calibre is in `import`, and the marks of an import that has not ended are in
//! `import_marks`.
//!
//! `ryn-core` keeps the state of this crate in the field `add_fields` of `Core` ([`AddFields`]),
//! and gives it to this crate through [`AddHost`] (`crates/ryn-core/src/hosts/add.rs`), with
//! the calls into the other areas: the page list of a comic (`ryn-reading`), the spine image of
//! a book file (`ryn-spines`), and the identifier schemes of the sync services; and with the
//! job list and the life of a library, which stay in `ryn-core`.

#![cfg_attr(not(test), warn(clippy::unwrap_used))]

mod add_progress;
pub mod books;
pub mod conversion;
pub mod import;
pub mod import_marks;

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use parking_lot::Mutex;
use ryn_api::{AddProgress, ApiResult, BookDetail, BookId, JobKind, LibraryId, LibraryInfo};
use ryn_formats::comic::ComicScan;
use ryn_host::Host;

use books::SpineReader;

/// The handles of this crate beyond [`Host`]: the state of "Add books", which `Core` holds,
/// and the calls into the other areas. `ryn-core` implements it for `Core`.
pub trait AddHost: Host {
    /// The state of "Add books" (`Core::add_fields`).
    fn add_fields(&self) -> &AddFields;
    /// The identifier schemes of the sync services: a book file keeps no identifier of these
    /// schemes.
    fn service_schemes(&self) -> Vec<&str>;
    /// Keeps the page list and the reading copy of the comic archive `archive` with the
    /// content hash `hash` (`keep_comic` of `ryn-reading`).
    fn keep_comic(
        &self,
        library: &LibraryId,
        hash: &str,
        archive: &Path,
        scan: &ComicScan,
    ) -> ApiResult<()>;
    /// The spine image of a book file (`book_file_spine` of `ryn-spines`). A function pointer,
    /// because the add of one file runs without the core.
    fn book_file_spine(&self) -> SpineReader;
    /// The detail of `book` of `library` (`BookCalls::book` of `Core`).
    fn book(&self, library: &LibraryId, book: BookId) -> ApiResult<BookDetail>;
    /// A new running job of `kind` on `library` in the job list, unless the library runs a
    /// job (`Jobs::add` of `ryn-core`).
    fn add_job(
        &self,
        kind: JobKind,
        library: &LibraryId,
        total: u32,
    ) -> ApiResult<Arc<import::Slot>>;
    /// A new running job that the call runs on its own thread: the hand-over waits until the
    /// call ends it (`Jobs::add_on_caller` of `ryn-core`).
    fn add_job_on_caller(
        &self,
        kind: JobKind,
        library: &LibraryId,
        total: u32,
    ) -> ApiResult<Arc<import::Slot>>;
    /// The calls of the job thread of an import into the other areas ([`import::Hooks`]).
    fn import_hooks(&self) -> import::Hooks;
    /// The comic cache folder of `library` (`comics_folder` of `ryn-reading`).
    fn comics_folder(&self, library: &LibraryId) -> PathBuf;
    /// True in the App Sandbox: the user must select the calibre folder.
    fn sandboxed(&self) -> bool;
    /// The calibre library folder that the import reads if the user selects none
    /// (`LibraryCalls::default_calibre_library`).
    fn default_calibre_library(&self) -> PathBuf;
    /// Makes a new library with the name `name`. With `importing`, its identity file has the
    /// mark of an import that has not ended (`Core::create_library_marked`).
    fn create_library_marked(&self, name: &str, importing: bool) -> ApiResult<LibraryInfo>;
    /// Makes a new library with the name that `name_of` gives. `name_of` gets a test of a
    /// free name, and runs under the lock of the list of libraries, as the creation does
    /// (`Core::create_library_with`).
    fn create_library_with(
        &self,
        importing: bool,
        name_of: &mut NameOf<'_>,
    ) -> ApiResult<LibraryInfo>;
    /// Removes a new library whose import did not end: the list of libraries first, then
    /// the folder (`Core::remove_unfinished_library`).
    fn remove_unfinished_library(&self, library: &LibraryId);
    /// Reads the list of libraries (`libraries.json`) from disk again: another process may
    /// have changed it (`Core::read_libraries_again`). A list that does not read is the error.
    fn read_libraries_again(&self) -> ApiResult<()>;
    /// The libraries of the list of libraries (`libraries.json`).
    fn registered_libraries(&self) -> Vec<LibraryInfo>;
    /// The data folders of the list of libraries, also of each entry that does not read: a
    /// newer version of the app opens it again.
    fn registered_folders(&self) -> Vec<PathBuf>;
    /// The libraries whose imports wait in `jobs-to-continue.json`
    /// (`Core::handed_import_libraries`). A list that does not read is the error.
    fn handed_import_libraries(&self) -> ApiResult<HashSet<LibraryId>>;
}

impl dyn AddHost + '_ {
    /// Runs `f` with the store of a library ([`ryn_host::with_store`]).
    fn with_store<T>(
        &self,
        library: &LibraryId,
        f: impl FnOnce(&mut ryn_store::Store) -> ApiResult<T>,
    ) -> ApiResult<T> {
        ryn_host::with_store(self, library, f)
    }
}

/// What gives the name of a new library ([`AddHost::create_library_with`]): it gets a test of
/// a free name.
pub type NameOf<'a> = dyn FnMut(&dyn Fn(&str) -> bool) -> ApiResult<String> + 'a;

/// The state of "Add books" in `Core`.
#[derive(Default)]
pub struct AddFields {
    /// For each library, the store version at the last check for books to convert.
    pub(crate) conversion_checked: Mutex<HashMap<LibraryId, u64>>,
    /// The progress of the runs of "Add books" in each library (`add_progress`).
    pub(crate) add_runs: add_progress::AddRuns,
}

/// The doors of the tests of `ryn-core`: a run of "Add books" that gives a test each progress,
/// so that the test reads the record of `Core` from inside the run
/// (`crates/ryn-core/src/hosts/add_progress_tests.rs`), and an import that panics at its first
/// book (`crates/ryn-core/src/libraries_unfinished_import_tests.rs`). Only the feature
/// `test-support` gives them.
#[cfg(any(test, feature = "test-support"))]
pub mod doors {
    use std::path::PathBuf;

    use ryn_api::{AddProgress, AddReport, ApiResult, LibraryId};
    use ryn_host::add_files::{AddMode, Review};

    use crate::AddHost;

    /// Adds files as `add_book_files` does. `seen` gets each progress of the run after the
    /// record of `BookCalls::add_progress` has it.
    pub fn add_book_files_seen(
        host: &dyn AddHost,
        library: &LibraryId,
        files: &[(PathBuf, AddMode)],
        seen: &mut dyn FnMut(AddProgress),
    ) -> ApiResult<(AddReport, Vec<(PathBuf, Review)>)> {
        host.add_book_files_seen(library, files, seen)
    }

    thread_local! {
        /// A test sets it on its own thread: the import of a call on that thread panics at its
        /// first book (`run_on_caller`).
        pub static PANIC_AT_A_BOOK: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    }
}

impl AddFields {
    /// The progress of the runs of "Add books" in `library`, added up, or `None` if no run
    /// goes on (`BookCalls::add_progress`).
    pub fn add_progress(&self, library: &LibraryId) -> Option<AddProgress> {
        self.add_runs.get(library)
    }
}

/// The host of the tests of the area, and the files of a run.
#[cfg(test)]
#[path = "lib_support_tests.rs"]
mod support;
