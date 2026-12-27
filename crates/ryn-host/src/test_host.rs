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

type StoreHook = Box<dyn FnOnce(&TestHost) + Send>;

pub struct TestHost {
    pub paths: Paths,
    pub http: Arc<FakeHttp>,
    pub clock: Arc<dyn ryn_store::Clock>,
    pub owner: String,
    pub device: String,
    pub released: std::sync::atomic::AtomicBool,
    libraries: Mutex<BTreeMap<LibraryId, (LibraryInfo, Arc<LibrarySlot>)>>,
    store_hook: Mutex<Option<(usize, StoreHook)>>,
    other_http: Mutex<Option<Arc<dyn ryn_http::HttpClient>>>,
    _home: tempfile::TempDir,
}

impl TestHost {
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
            store_hook: Mutex::new(None),
            other_http: Mutex::new(None),
            _home: home,
        }
    }

    /// In place of `http`, for example a client of a server on this computer.
    pub fn use_http(&self, http: Arc<dyn ryn_http::HttpClient>) {
        *self.other_http.lock() = Some(http);
    }

    pub fn after_store_calls(&self, skip: usize, hook: impl FnOnce(&TestHost) + Send + 'static) {
        *self.store_hook.lock() = Some((skip, Box::new(hook)));
    }

    fn run_store_hook(&self) {
        let mut held = self.store_hook.lock();
        match held.as_mut() {
            Some((0, _)) => {}
            Some((skip, _)) => return *skip -= 1,
            None => return,
        }
        let hook = held.take();
        drop(held);
        if let Some((_, hook)) = hook {
            hook(self);
        }
    }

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
        let other = self.other_http.lock().clone();
        other.unwrap_or_else(|| self.http.clone())
    }

    fn owner(&self) -> &str {
        &self.owner
    }

    fn device_id(&self) -> &str {
        &self.device
    }

    fn store(&self, library: &LibraryId) -> ApiResult<Arc<StoreLock>> {
        self.run_store_hook();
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

    fn detail(&self, store: &Store, book: BookId) -> ApiResult<BookDetail> {
        store
            .cache()
            .book(book, store.blobs())
            .map_err(store_error)?
            // Not UI text: an error of a test.
            .ok_or_else(|| ApiError::not_found(format!("no book {book}")))
    }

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
