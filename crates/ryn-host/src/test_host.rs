//! The host of the tests of an area crate: a [`Host`] with the folders of the app in a
//! temporary folder, a fake HTTP client, and libraries with real stores. The feature
//! `test-support` gives it, and only a test build turns that feature on.

use std::collections::BTreeMap;
use std::path::Path;
use std::sync::Arc;

use parking_lot::Mutex;
use ryn_api::{ApiError, ApiResult, BookDetail, BookId, LibraryId, LibraryInfo};
use ryn_http::FakeHttp;
use ryn_store::Store;

use crate::Host;
use crate::config::Paths;
use crate::store::{LibrarySlot, StoreLock, libraries_closed, store_error};

/// A [`Host`] for a test. The folders of the app are in a temporary folder, which goes when
/// the host drops. Each request goes to the fake client [`TestHost::http`], which answers
/// 404 to a request without a route. A library of [`TestHost::add_library`] has a real
/// store in the temporary folder. The first host of a process starts the check for
/// deadlocks of the `parking_lot` locks (`ryn_test_rules::deadlock`).
pub struct TestHost {
    /// The folders of the app, under the temporary folder.
    pub paths: Paths,
    /// The fake client: a test adds its routes, and reads the requests.
    pub http: Arc<FakeHttp>,
    /// The clock of the stores and of [`Host::clock`]: the clock of the system, unless the
    /// test sets another one before it adds a library.
    pub clock: Arc<dyn ryn_store::Clock>,
    /// The owner of the changes ([`Host::owner`]).
    pub owner: String,
    /// The ID of this computer ([`Host::device_id`]).
    pub device: String,
    /// True: the libraries are with another process, and [`Host::store`] and
    /// [`Host::refuse_if_released`] give `libraries_closed`.
    pub released: std::sync::atomic::AtomicBool,
    // The libraries of [`TestHost::add_library`], with the slot of each store.
    libraries: Mutex<BTreeMap<LibraryId, (LibraryInfo, Arc<LibrarySlot>)>>,
    // The temporary folder of `paths` and of the libraries. It goes when the host drops.
    _home: tempfile::TempDir,
}

impl TestHost {
    /// A host with the folder of the app and the cache folder made, a fake client without
    /// routes, and no library. Panics if the temporary folder cannot be made: a test without
    /// its folder cannot run.
    pub fn new() -> TestHost {
        ryn_test_rules::deadlock::start();
        let home = tempfile::tempdir().expect("a temporary folder");
        let paths = Paths::for_home(home.path());
        for folder in [&paths.app_support, &paths.cache_root] {
            std::fs::create_dir_all(folder).expect("the folders of the app");
        }
        TestHost {
            paths,
            http: Arc::new(FakeHttp::new()),
            clock: Arc::new(ryn_store::SystemClock),
            owner: "owner".to_owned(),
            device: "device".to_owned(),
            released: std::sync::atomic::AtomicBool::new(false),
            libraries: Mutex::new(BTreeMap::new()),
            _home: home,
        }
    }

    /// Adds a library with the name `name` and an empty data folder in the temporary folder,
    /// beside the folder of the app. Its store opens at the first [`Host::store`]. Panics if
    /// the folder cannot be made.
    pub fn add_library(&self, name: &str) -> LibraryId {
        let id = LibraryId(format!("library-{name}"));
        let data_folder = self._home.path().join("test-libraries").join(&id.0);
        std::fs::create_dir_all(&data_folder).expect("the folder of the library");
        let info = LibraryInfo {
            id: id.clone(),
            name: name.to_owned(),
            data_folder,
        };
        self.libraries
            .lock()
            .insert(id.clone(), (info, Arc::new(LibrarySlot::new())));
        id
    }
}

impl Default for TestHost {
    fn default() -> TestHost {
        TestHost::new()
    }
}

impl Host for TestHost {
    fn paths(&self) -> &Paths {
        &self.paths
    }

    fn clock(&self) -> Arc<dyn ryn_store::Clock> {
        self.clock.clone()
    }

    fn http(&self) -> Arc<dyn ryn_http::HttpClient> {
        self.http.clone()
    }

    fn owner(&self) -> &str {
        &self.owner
    }

    fn device_id(&self) -> &str {
        &self.device
    }

    fn store(&self, library: &LibraryId) -> ApiResult<Arc<StoreLock>> {
        self.refuse_if_released()?;
        let info = self.library(library)?;
        let slot = self
            .store_slot(library)
            // Not UI text: an error of a test.
            .ok_or_else(|| ApiError::not_found(format!("no library {}", library.0)))?;
        let mut held = slot.store.lock();
        if let Some(store) = held.as_ref() {
            return Ok(store.clone());
        }
        let store = Store::open(
            &info.data_folder,
            &self.paths.cache_file(library),
            self.clock.clone(),
            &self.owner,
        )
        .map_err(store_error)?;
        let store = Arc::new(StoreLock::new(store));
        *held = Some(store.clone());
        Ok(store)
    }

    fn store_slot(&self, library: &LibraryId) -> Option<Arc<LibrarySlot>> {
        self.libraries
            .lock()
            .get(library)
            .map(|(_, slot)| slot.clone())
    }

    /// The error as it is: the test host probes no folder.
    fn refine_store_error(&self, _library: &LibraryId, error: ApiError) -> ApiError {
        error
    }

    fn library(&self, id: &LibraryId) -> ApiResult<LibraryInfo> {
        self.libraries
            .lock()
            .get(id)
            .map(|(info, _)| info.clone())
            // Not UI text: an error of a test.
            .ok_or_else(|| ApiError::not_found(format!("no library {}", id.0)))
    }

    /// The detail of the cache, without the facts that `Core::detail` adds.
    fn detail(&self, store: &Store, book: BookId) -> ApiResult<BookDetail> {
        store
            .cache()
            .book(book, store.blobs())
            .map_err(store_error)?
            // Not UI text: an error of a test.
            .ok_or_else(|| ApiError::not_found(format!("no book {book}")))
    }

    /// True: the test host runs outside the App Sandbox.
    fn open_access(&self, _path: &Path) -> bool {
        true
    }

    fn sandbox_open(&self, _path: &Path) {}

    fn sandbox_forget(&self, _path: &Path) {}

    fn refuse_if_released(&self) -> ApiResult<()> {
        if self.released.load(std::sync::atomic::Ordering::SeqCst) {
            Err(libraries_closed())
        } else {
            Ok(())
        }
    }
}

/// Implements [`Host`] for the struct `$type` by forwarding each method to its field
/// `$field`, which holds a [`Host`], most often a [`TestHost`]. The test of an area crate
/// keeps the state of the area beside the host and implements only the host trait of the
/// area:
///
/// ```ignore
/// struct TestStatsHost { host: ryn_host::TestHost, figures: Mutex<Vec<Figure>> }
/// ryn_host::forward_host!(TestStatsHost, host);
/// impl StatsHost for TestStatsHost { /* the methods of the area */ }
/// ```
///
/// The test `the_macro_forwards_each_method_of_host` (`test_host_tests.rs`) calls each method
/// through a wrapper: a new method of [`Host`] without its line here does not compile.
#[macro_export]
macro_rules! forward_host {
    ($type:ty, $field:ident) => {
        impl $crate::Host for $type {
            fn paths(&self) -> &$crate::config::Paths {
                $crate::Host::paths(&self.$field)
            }
            fn clock(&self) -> ::std::sync::Arc<dyn $crate::forwarded::Clock> {
                $crate::Host::clock(&self.$field)
            }
            fn http(&self) -> ::std::sync::Arc<dyn $crate::forwarded::HttpClient> {
                $crate::Host::http(&self.$field)
            }
            fn owner(&self) -> &str {
                $crate::Host::owner(&self.$field)
            }
            fn device_id(&self) -> &str {
                $crate::Host::device_id(&self.$field)
            }
            fn store(
                &self,
                library: &$crate::forwarded::LibraryId,
            ) -> $crate::forwarded::ApiResult<::std::sync::Arc<$crate::store::StoreLock>> {
                $crate::Host::store(&self.$field, library)
            }
            fn store_slot(
                &self,
                library: &$crate::forwarded::LibraryId,
            ) -> ::std::option::Option<::std::sync::Arc<$crate::store::LibrarySlot>> {
                $crate::Host::store_slot(&self.$field, library)
            }
            fn refine_store_error(
                &self,
                library: &$crate::forwarded::LibraryId,
                error: $crate::forwarded::ApiError,
            ) -> $crate::forwarded::ApiError {
                $crate::Host::refine_store_error(&self.$field, library, error)
            }
            fn library(
                &self,
                id: &$crate::forwarded::LibraryId,
            ) -> $crate::forwarded::ApiResult<$crate::forwarded::LibraryInfo> {
                $crate::Host::library(&self.$field, id)
            }
            fn detail(
                &self,
                store: &$crate::forwarded::Store,
                book: $crate::forwarded::BookId,
            ) -> $crate::forwarded::ApiResult<$crate::forwarded::BookDetail> {
                $crate::Host::detail(&self.$field, store, book)
            }
            fn open_access(&self, path: &::std::path::Path) -> bool {
                $crate::Host::open_access(&self.$field, path)
            }
            fn sandbox_open(&self, path: &::std::path::Path) {
                $crate::Host::sandbox_open(&self.$field, path)
            }
            fn sandbox_forget(&self, path: &::std::path::Path) {
                $crate::Host::sandbox_forget(&self.$field, path)
            }
            fn refuse_if_released(&self) -> $crate::forwarded::ApiResult<()> {
                $crate::Host::refuse_if_released(&self.$field)
            }
        }
    };
}

#[cfg(test)]
#[path = "test_host_tests.rs"]
mod tests;
