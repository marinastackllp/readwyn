//! The area trait `LibraryCalls` of [`ryn_api::Backend`] for [`Core`].

use crate::*;

impl LibraryCalls for Core {
    fn libraries(&self) -> ApiResult<Vec<LibraryInfo>> {
        Ok(self.registry.lock().libraries.clone())
    }

    fn version(&self, library: Option<&LibraryId>) -> ApiResult<u64> {
        use std::hash::{Hash, Hasher};
        let mut hasher = std::collections::hash_map::DefaultHasher::new();
        for info in &self.registry.lock().libraries {
            info.id.0.hash(&mut hasher);
            info.name.hash(&mut hasher);
        }
        if let Some(library) = library {
            let store = self.store(library)?;
            lock_store(&store)?.version().hash(&mut hasher);
        }
        Ok(hasher.finish())
    }

    fn unread_libraries(&self) -> ApiResult<Vec<String>> {
        Ok(self.registry.lock().unread_messages())
    }

    fn create_library(&self, name: &str) -> ApiResult<LibraryInfo> {
        self.create_library_marked(name, false)
    }

    fn rename_library(&self, library: &LibraryId, name: &str) -> ApiResult<LibraryInfo> {
        self.rename(library, name)
    }

    fn delete_library(&self, library: &LibraryId) -> ApiResult<()> {
        self.delete(library)
    }

    fn set_library_order(&self, libraries: &[LibraryId]) -> ApiResult<()> {
        self.set_order(libraries)
    }

    fn library_stats(&self, library: &LibraryId) -> ApiResult<ryn_api::LibraryStats> {
        self.stats(library)
    }

    fn default_calibre_library(&self) -> PathBuf {
        ryn_importer::default_library_location(&self.paths.home)
    }

    fn import_calibre(&self, source: Option<PathBuf>) -> ApiResult<ImportReport> {
        self.as_add().import_now(source)
    }

    fn compact(&self, library: &LibraryId) -> ApiResult<CompactReport> {
        let (report, at) = self.with_store(library, |store| {
            let report = store.compact().map_err(store_error)?;
            Ok((report, store.take_finished_compaction()))
        })?;
        // The compaction is done and its change stays. The time of its commit goes into the
        // list of libraries; if that write fails, the commit file stays and the next open of
        // the library records the same time (`jobs::note_compaction`).
        let at = at.unwrap_or_else(|| self.services.clock.now());
        if crate::jobs::note_compaction(&self.registry, &self.paths, library, at).is_ok() {
            // The time is recorded: the commit file goes.
            let _ = self.with_store(library, |store| store.end_compaction().map_err(store_error));
        }
        self.listening.remove_gone_audiobooks(self, self, library);
        Ok(report)
    }

    fn scan_calibre(&self, source: Option<PathBuf>) -> ApiResult<ryn_api::CalibreScan> {
        self.as_add().scan(source)
    }

    fn calibre_matches(
        &self,
        library: &LibraryId,
        books: &[ryn_api::CalibreBook],
    ) -> ApiResult<Vec<bool>> {
        self.as_add().match_calibre(library, books)
    }

    fn start_import(
        &self,
        source: Option<PathBuf>,
        into: &ryn_api::ImportInto,
        skip: &[BookId],
    ) -> ApiResult<ryn_api::Job> {
        self.as_add().begin_import(source, into, skip)
    }

    fn start_compact(&self, library: &LibraryId) -> ApiResult<ryn_api::Job> {
        self.library(library)?;
        self.listening.remove_gone_audiobooks(self, self, library);
        self.begin_compact(library)
    }

    fn jobs(&self) -> ApiResult<Vec<ryn_api::Job>> {
        Ok(self.all_jobs())
    }

    fn app_jobs(&self) -> ApiResult<Vec<ryn_api::Job>> {
        self.jobs()
    }

    fn stop_job(&self, job: ryn_api::JobId) -> ApiResult<()> {
        self.stop(job)
    }

    fn this_mac_libraries(&self) -> ApiResult<Vec<LibraryInfo>> {
        self.libraries()
    }
}
