//! The base that the area crates of `ryn-core` share: the folders and the settings of the app, the
//! downloads of pinned files, the JSON files that keep the keys of a newer version, and `Host`, the
//! handles that an area crate takes from the core.

#![cfg_attr(not(test), warn(clippy::unwrap_used))]

use std::path::Path;
use std::sync::Arc;

use ryn_api::{ApiError, ApiResult, BookDetail, BookId, LibraryId, LibraryInfo, Timestamp};
use ryn_store::Store;

pub mod add_files;
pub mod blobs;
pub mod config;
pub mod convert;
pub mod downloads;
pub mod ended_jobs;
pub mod fault_probe;
pub mod jobs;
pub mod kept_json;
#[cfg(windows)]
pub mod known_folders;
pub mod library_file;
pub mod library_volume;
pub mod network;
pub mod reading;
pub mod settings_upgrade;
pub mod shared_work;
pub mod store;
#[cfg(any(test, feature = "test-support"))]
mod test_host;
pub mod voice;
pub mod zone;

#[cfg(any(test, feature = "test-support"))]
pub use test_host::TestHost;

#[cfg(any(test, feature = "test-support"))]
#[doc(hidden)]
pub mod forwarded {
    pub use ryn_api::{ApiError, ApiResult, BookDetail, BookId, LibraryId, LibraryInfo};
    pub use ryn_http::HttpClient;
    pub use ryn_store::{Clock, Store};
}

use config::Paths;
use store::{LibrarySlot, StoreLock, lock_store};

pub trait Host: Send + Sync {
    fn paths(&self) -> &Paths;
    fn clock(&self) -> Arc<dyn ryn_store::Clock>;
    fn http(&self) -> Arc<dyn ryn_http::HttpClient>;
    fn owner(&self) -> &str;
    fn device_id(&self) -> &str;
    fn store(&self, library: &LibraryId) -> ApiResult<Arc<StoreLock>>;
    /// `None` if no call opened the store since the last close.
    fn store_slot(&self, library: &LibraryId) -> Option<Arc<LibrarySlot>>;
    fn refine_store_error(&self, library: &LibraryId, error: ApiError) -> ApiError;
    fn library(&self, id: &LibraryId) -> ApiResult<LibraryInfo>;
    fn detail(&self, store: &Store, book: BookId) -> ApiResult<BookDetail>;
    fn open_access(&self, path: &Path) -> bool;
    fn sandbox_open(&self, path: &Path);
    fn sandbox_forget(&self, path: &Path);
    fn refuse_if_released(&self) -> ApiResult<()>;
}

pub fn with_store<T>(
    host: &dyn Host,
    library: &LibraryId,
    f: impl FnOnce(&mut Store) -> ApiResult<T>,
) -> ApiResult<T> {
    let store = host.store(library)?;
    let mut store = lock_store(&store)?;
    f(&mut store).map_err(|e| host.refine_store_error(library, e))
}

pub fn contained<T>(f: impl FnOnce() -> T) -> Option<T> {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)).ok()
}

pub fn timestamp(time: std::time::SystemTime) -> Option<Timestamp> {
    let millis = time.duration_since(std::time::UNIX_EPOCH).ok()?.as_millis();
    i64::try_from(millis).ok().map(Timestamp)
}

#[cfg(test)]
#[path = "lib_file_time_fits_a_timestamp_tests.rs"]
mod file_time_fits_a_timestamp_tests;
