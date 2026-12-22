//! The base that the area crates of `ryn-core` share: the folders and the settings of the app,
//! the downloads of pinned files, the JSON files that keep the keys of a newer version, and
//! `Host`, the handles that an area crate takes from the core.
//!
//! `ryn-core` implements [`Host`] for `Core` and re-exports the items of this crate that other
//! crates use at their old paths (`ryn_core::config`, `ryn_core::kept_json`,
//! `ryn_core::reading`). An area crate
//! depends on this crate, never on `ryn-core`. The other modules are the helpers of a call:
//! the store of a library as the calls use it (`store`), the events of the
//! reading data (`reading`), the probe of a fault of the computer (`fault_probe`), the faults
//! of the network (`network`), the time zones (`zone`), the conversion of a book file to
//! EPUB 3 (`convert`), the automatic voice of a book (`voice`), the files of a run of
//! "Add books" that Library health gives to "Add books" (`add_files`), a job of the job list
//! as an area runs it (`jobs`), and the identity file of a library (`library_file`).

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
pub mod fault_probe;
pub mod jobs;
pub mod kept_json;
#[cfg(windows)]
pub mod known_folders;
pub mod library_file;
pub mod network;
pub mod reading;
pub mod settings_upgrade;
pub mod store;
#[cfg(any(test, feature = "test-support"))]
mod test_host;
pub mod voice;
pub mod zone;

#[cfg(any(test, feature = "test-support"))]
pub use test_host::TestHost;

/// The types that [`forward_host!`] names, at a path that the crate of a test reaches
/// through `ryn-host` alone.
#[cfg(any(test, feature = "test-support"))]
#[doc(hidden)]
pub mod forwarded {
    pub use ryn_api::{ApiError, ApiResult, BookDetail, BookId, LibraryId, LibraryInfo};
    pub use ryn_http::HttpClient;
    pub use ryn_store::{Clock, Store};
}

use config::Paths;
use store::{LibrarySlot, StoreLock, lock_store};

/// The handles that an area crate takes from the core of the app. `ryn-core` implements it for
/// `Core` (`crates/ryn-core/src/hosts/mod.rs`).
pub trait Host: Send + Sync {
    /// The folders of the app.
    fn paths(&self) -> &Paths;
    /// The clock of the app; a test gives a fake.
    fn clock(&self) -> Arc<dyn ryn_store::Clock>;
    /// The HTTP client of the app (`ryn_http`); a test gives a fake.
    fn http(&self) -> Arc<dyn ryn_http::HttpClient>;
    /// The owner of the server. Every change that the core writes belongs to the owner.
    fn owner(&self) -> &str;
    /// The ID of this computer: the ID of its server.
    fn device_id(&self) -> &str;
    /// The store of a library, opened at its first use (`Core::store`). A call takes its lock
    /// with [`store::lock_store`], or runs with [`with_store`].
    fn store(&self, library: &LibraryId) -> ApiResult<Arc<StoreLock>>;
    /// The slot of the store of a library if a call opened it since the last close, else
    /// `None`. A close of the library closes the slot first.
    fn store_slot(&self, library: &LibraryId) -> Option<Arc<LibrarySlot>>;
    /// `error` of a step of a library, with the fault that a probe of the folder of the
    /// library and of its cache finds if the words of `error` do not tell it
    /// ([`fault_probe`]). A library that is not in the list gives `error` as it is, without
    /// the probe: the import from calibre calls it before it removes its library, so the
    /// import never meets that case.
    fn refine_store_error(&self, library: &LibraryId, error: ApiError) -> ApiError;
    /// The library with the id `id` from the list of libraries.
    fn library(&self, id: &LibraryId) -> ApiResult<LibraryInfo>;
    /// The detail of `book` with the facts that the core adds to the cache (`Core::detail`):
    /// the estimate of the page count, the section of the 3D library, the origin of a book of
    /// calibre, and the page of each annotation.
    fn detail(&self, store: &Store, book: BookId) -> ApiResult<BookDetail>;
    /// In the App Sandbox: opens the selected folder that holds `path`. True outside the
    /// sandbox, and if the process has access.
    fn open_access(&self, path: &Path) -> bool;
    /// In the App Sandbox: opens the bookmark of a file that the system gave the app.
    /// Nothing outside the sandbox.
    fn sandbox_open(&self, path: &Path);
    /// In the App Sandbox: forgets the bookmark of a file that the app read. Nothing outside
    /// the sandbox.
    fn sandbox_forget(&self, path: &Path);
    /// Fails with [`store::libraries_closed`] while another process holds the libraries.
    fn refuse_if_released(&self) -> ApiResult<()>;
}

/// Runs `f` with the store of a library (`Core::with_store`). Calls on one library run one at
/// a time. An error of `f` gets the fault that [`Host::refine_store_error`] finds. A free
/// function, because a trait object takes no generic method.
pub fn with_store<T>(
    host: &dyn Host,
    library: &LibraryId,
    f: impl FnOnce(&mut Store) -> ApiResult<T>,
) -> ApiResult<T> {
    let store = host.store(library)?;
    let mut store = lock_store(&store)?;
    f(&mut store).map_err(|e| host.refine_store_error(library, e))
}

/// Runs `f`, and gives `None` if it panics. A reader or a converter that panics on a bad
/// file then fails that file only (`docs/security.md`).
pub fn contained<T>(f: impl FnOnce() -> T) -> Option<T> {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)).ok()
}

/// The time of a file of the system as a [`Timestamp`]: `None` for a time before 1970 or
/// past the range of a timestamp.
pub fn timestamp(time: std::time::SystemTime) -> Option<Timestamp> {
    let millis = time.duration_since(std::time::UNIX_EPOCH).ok()?.as_millis();
    i64::try_from(millis).ok().map(Timestamp)
}

#[cfg(test)]
#[path = "lib_file_time_fits_a_timestamp_tests.rs"]
mod file_time_fits_a_timestamp_tests;
