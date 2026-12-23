//! The glue of `ryn-add`: `impl AddHost for Core`, the work of an import as a variant of
//! `jobs::Work`, and `Core::as_add`, the way of the modules of `ryn-core` to "Add books" and to
//! the import from calibre (`ryn_add`).

use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use ryn_add::AddHost;
use ryn_add::books::SpineReader;
use ryn_add::import::{Hooks, Slot as ImportSlot, Work as ImportWork};
use ryn_api::{ApiResult, BookDetail, BookId, JobKind, LibraryId, LibraryInfo};
use ryn_formats::comic::ComicScan;

use crate::Core;
use crate::jobs::Work;

impl AddHost for Core {
    fn add_fields(&self) -> &ryn_add::AddFields {
        &self.add_fields
    }

    fn service_schemes(&self) -> Vec<&str> {
        self.services
            .sync_services
            .iter()
            .map(|service| service.identifier_scheme())
            .collect()
    }

    fn keep_comic(
        &self,
        library: &LibraryId,
        hash: &str,
        archive: &Path,
        scan: &ComicScan,
    ) -> ApiResult<()> {
        self.as_reading().keep_comic(library, hash, archive, scan)
    }

    fn book_file_spine(&self) -> SpineReader {
        crate::spines::book_file_spine
    }

    fn book(&self, library: &LibraryId, book: BookId) -> ApiResult<BookDetail> {
        ryn_api::calls::BookCalls::book(self, library, book)
    }

    fn add_job(
        &self,
        kind: JobKind,
        library: &LibraryId,
        total: u32,
    ) -> ApiResult<Arc<ImportSlot>> {
        let slot: Arc<ImportSlot> = self.jobs.add(kind, library, total)?;
        Ok(slot)
    }

    fn add_job_on_caller(
        &self,
        kind: JobKind,
        library: &LibraryId,
        total: u32,
    ) -> ApiResult<Arc<ImportSlot>> {
        let slot: Arc<ImportSlot> = self.jobs.add_on_caller(kind, library, total)?;
        Ok(slot)
    }

    fn import_hooks(&self) -> Hooks {
        Hooks {
            spine: crate::spines::blob_file_spine,
            spine_event: crate::spines::spine_event,
            keep_comic_in: crate::comics::keep_comic_in,
            detail: Core::detail,
        }
    }

    fn comics_folder(&self, library: &LibraryId) -> PathBuf {
        crate::comics::comics_folder(&self.paths.cache_root, library)
    }

    fn sandboxed(&self) -> bool {
        self.access.is_some()
    }

    fn default_calibre_library(&self) -> PathBuf {
        ryn_api::calls::LibraryCalls::default_calibre_library(self)
    }

    fn create_library_marked(&self, name: &str, importing: bool) -> ApiResult<LibraryInfo> {
        Core::create_library_marked(self, name, importing)
    }

    fn create_library_with(
        &self,
        importing: bool,
        name_of: &mut ryn_add::NameOf<'_>,
    ) -> ApiResult<LibraryInfo> {
        Core::create_library_with(self, importing, |registry| {
            name_of(&|candidate| {
                crate::libraries::check_name_free(registry, candidate, None).is_ok()
            })
        })
    }

    fn remove_unfinished_library(&self, library: &LibraryId) {
        Core::remove_unfinished_library(self, library);
    }

    fn read_libraries_again(&self) -> ApiResult<()> {
        Core::read_libraries_again(self)
    }

    fn registered_libraries(&self) -> Vec<LibraryInfo> {
        self.registry.lock().libraries.clone()
    }

    fn registered_folders(&self) -> Vec<PathBuf> {
        let registry = self.registry.lock();
        let read = registry.libraries.iter().map(|l| l.data_folder.clone());
        let unread = registry.unread.iter().filter_map(|u| u.data_folder());
        read.chain(unread).collect()
    }

    fn handed_import_libraries(&self) -> ApiResult<HashSet<LibraryId>> {
        Core::handed_import_libraries(self)
    }
}

/// The work of an import as the variant of the same name of `jobs::Work`, so a handed import
/// keeps its format (`hosts/jobs.rs`).
impl From<ImportWork> for Work {
    fn from(work: ImportWork) -> Work {
        match work {
            ImportWork::Import { source, at, plan } => Work::Import { source, at, plan },
        }
    }
}

impl Core {
    /// `Core` as the host of `ryn-add`.
    pub(crate) fn as_add(&self) -> &dyn AddHost {
        self
    }
}

/// "Add books" reports its progress through `BookCalls::add_progress` of the core.
#[cfg(test)]
#[path = "add_progress_tests.rs"]
mod progress_tests;
