//! The glue between `Core` and the area crates: `impl ryn_host::Host for Core`, and one file
//! for each area crate with the methods of `Core` that forward to it
//! (`docs/information/architecture.md`, "`ryn-core` and the area crates").
//!
//! A host trait of an area (`ReadingHost`, `HealthHost`, …) is imported only in the glue file
//! of its area, never at the root of `ryn-core`: `calls/*.rs` import `crate::*`, and two host
//! traits with a method of the same name (`known_thumbs`, `book`) make a call ambiguous
//! (E0034). A module of `ryn-core` reaches an area through `Core::as_<area>` (for example
//! `self.as_reading().open_doc(…)`) or `Core::device_sync`.

use std::path::Path;
use std::sync::Arc;

use ryn_api::{ApiError, ApiResult, BookDetail, BookId, LibraryId, LibraryInfo};
use ryn_store::Store;

use crate::config::Paths;
use crate::{Core, LibrarySlot, StoreLock};

mod add;
mod details;
mod device_sync;
mod health;
mod jobs;
mod library_list;
mod listening;
mod omnibus;
mod platform;
mod reading;
mod spines;
mod stats;
mod sync;
mod words;

pub(crate) use sync::load_developer_keys;

impl ryn_host::Host for Core {
    fn paths(&self) -> &Paths {
        &self.paths
    }

    fn clock(&self) -> Arc<dyn ryn_store::Clock> {
        self.services.clock.clone()
    }

    fn http(&self) -> Arc<dyn ryn_http::HttpClient> {
        self.services.http.clone()
    }

    fn owner(&self) -> &str {
        &self.owner
    }

    fn device_id(&self) -> &str {
        &self.device
    }

    fn store(&self, library: &LibraryId) -> ApiResult<Arc<StoreLock>> {
        Core::store(self, library)
    }

    fn store_slot(&self, library: &LibraryId) -> Option<Arc<LibrarySlot>> {
        self.stores.lock().get(library).cloned()
    }

    fn refine_store_error(&self, library: &LibraryId, error: ApiError) -> ApiError {
        match Core::library(self, library) {
            Ok(info) => Core::refine_store_error(self, library, &info.data_folder, error),
            Err(_) => error,
        }
    }

    fn library(&self, id: &LibraryId) -> ApiResult<LibraryInfo> {
        Core::library(self, id)
    }

    fn detail(&self, store: &Store, book: BookId) -> ApiResult<BookDetail> {
        Core::detail(store, book)
    }

    fn open_access(&self, path: &Path) -> bool {
        Core::open_access(self, path)
    }

    fn sandbox_open(&self, path: &Path) {
        if let Some(access) = &self.access {
            access.open(path);
        }
    }

    fn sandbox_forget(&self, path: &Path) {
        if let Some(access) = &self.access {
            access.forget(path);
        }
    }

    fn refuse_if_released(&self) -> ApiResult<()> {
        Core::refuse_if_released(self)
    }
}
