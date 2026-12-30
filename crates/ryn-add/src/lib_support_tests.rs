use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use parking_lot::Mutex;
use ryn_api::{
    ApiError, ApiResult, BookDetail, BookId, Format, JobKind, LibraryId, LibraryInfo, SpinePreview,
};
use ryn_formats::comic::ComicScan;
use ryn_host::TestHost;
use ryn_host::add_files::AddMode;

use crate::books::SpineReader;
use crate::import::{Hooks, Slot};
use crate::{AddFields, AddHost};

pub(crate) struct TestAddHost {
    pub(crate) host: TestHost,
    pub(crate) fields: AddFields,
    pub(crate) comics: Mutex<Vec<String>>,
    pub(crate) put_back: Mutex<Vec<BookId>>,
}

ryn_host::forward_host!(TestAddHost, host);

impl TestAddHost {
    pub(crate) fn new() -> TestAddHost {
        TestAddHost {
            host: TestHost::new(),
            fields: AddFields::default(),
            comics: Mutex::new(Vec::new()),
            put_back: Mutex::new(Vec::new()),
        }
    }
}

impl AddHost for TestAddHost {
    fn add_fields(&self) -> &AddFields {
        &self.fields
    }

    fn service_schemes(&self) -> Vec<&str> {
        Vec::new()
    }

    fn keep_comic(&self, _: &LibraryId, hash: &str, _: &Path, _: &ComicScan) -> ApiResult<()> {
        self.comics.lock().push(hash.to_owned());
        Ok(())
    }

    fn file_put_back(&self, _: &LibraryId, book: BookId) {
        self.put_back.lock().push(book);
    }

    fn book_file_spine(&self) -> SpineReader {
        no_spine
    }

    fn book(&self, _: &LibraryId, _: BookId) -> ApiResult<BookDetail> {
        // Not UI text: an error of a test.
        Err(ApiError::not_found("no book in this test"))
    }

    fn add_job(&self, _: JobKind, _: &LibraryId, _: u32) -> ApiResult<Arc<Slot>> {
        // Not UI text: an error of a test.
        Err(ApiError::other("no job list in this test"))
    }

    fn add_job_on_caller(&self, _: JobKind, _: &LibraryId, _: u32) -> ApiResult<Arc<Slot>> {
        // Not UI text: an error of a test.
        Err(ApiError::other("no job list in this test"))
    }

    fn import_hooks(&self) -> Hooks {
        Hooks {
            spine: no_spine,
            // Not UI text: the errors of a test.
            spine_event: |_, _, _| Err(ApiError::other("no spine in this test")),
            keep_comic_in: |_, _, _, _| Ok(()),
            detail: |_, _| Err(ApiError::not_found("no book in this test")),
        }
    }

    fn comics_folder(&self, library: &LibraryId) -> PathBuf {
        ryn_host::Host::paths(self).cache_root.join(&library.0)
    }

    fn sandboxed(&self) -> bool {
        false
    }

    fn default_calibre_library(&self) -> PathBuf {
        PathBuf::new()
    }

    fn create_library_marked(&self, _: &str, _: bool) -> ApiResult<LibraryInfo> {
        // Not UI text: an error of a test.
        Err(ApiError::other("no new library in this test"))
    }

    fn create_library_with(&self, _: bool, _: &mut crate::NameOf<'_>) -> ApiResult<LibraryInfo> {
        // Not UI text: an error of a test.
        Err(ApiError::other("no new library in this test"))
    }

    fn remove_unfinished_library(&self, _: &LibraryId) {}

    fn read_libraries_again(&self) -> ApiResult<()> {
        Ok(())
    }

    fn registered_libraries(&self) -> Vec<LibraryInfo> {
        Vec::new()
    }

    fn registered_folders(&self) -> Vec<PathBuf> {
        Vec::new()
    }

    fn handed_import_libraries(&self) -> ApiResult<HashSet<LibraryId>> {
        Ok(HashSet::new())
    }
}

pub(crate) fn no_spine(_: &Path, _: Format) -> Option<SpinePreview> {
    None
}

pub(crate) fn three_files(folder: &Path) -> Vec<(PathBuf, AddMode)> {
    ryn_fixtures::books::add_run_files(folder)
        .into_iter()
        .map(|path| (path, AddMode::Check))
        .collect()
}
