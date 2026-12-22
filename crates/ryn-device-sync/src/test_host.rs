//! The host of the tests of the area: a [`TestHost`] and the state of the area that `Core`
//! holds in the app.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use parking_lot::Mutex;
use ryn_api::{ApiError, ApiResult, BookId, DeviceOptions, FileInfo, LibraryId, LibraryInfo};
use ryn_host::TestHost;
use ryn_reader::ReaderDoc;
use ryn_store::{Store, StoredWord};

use crate::{DeviceSyncFields, DeviceSyncHost};

/// A [`DeviceSyncHost`] for a test: the folders of `host`, an empty list of MTP devices, and
/// an ejector that refuses each eject until the test sets its own. The calls into the other
/// areas fail: a test of this crate does not reach them.
pub(crate) struct TestDeviceSyncHost {
    pub(crate) host: TestHost,
    fields: DeviceSyncFields,
}

ryn_host::forward_host!(TestDeviceSyncHost, host);

impl TestDeviceSyncHost {
    /// The host of a test over `host`.
    pub(crate) fn new(host: TestHost) -> TestDeviceSyncHost {
        let mtp = ryn_mtp::Devices::new(host.paths.app_support.join(crate::mtp::MIRRORS_FOLDER));
        // Not UI text: an error of a test.
        let ejector = Arc::new(|_: &Path| Err(ApiError::other("no eject in a test")));
        TestDeviceSyncHost {
            host,
            fields: DeviceSyncFields::new(mtp, ejector),
        }
    }
}

/// The error of a call into another area, which the test host does not have.
fn not_in_the_test_host() -> ApiError {
    // Not UI text: an error of a test.
    ApiError::other("not in the test host of ryn-device-sync")
}

impl DeviceSyncHost for TestDeviceSyncHost {
    fn device_sync_fields(&self) -> &DeviceSyncFields {
        &self.fields
    }

    fn open_doc(
        &self,
        _library: &LibraryId,
        _book: BookId,
    ) -> ApiResult<(Arc<Mutex<ReaderDoc>>, String)> {
        Err(not_in_the_test_host())
    }

    fn comic_cbz(&self, _library: &LibraryId, _file: &FileInfo) -> ApiResult<PathBuf> {
        Err(not_in_the_test_host())
    }

    fn stored_words(&self) -> ApiResult<Vec<StoredWord>> {
        Err(not_in_the_test_host())
    }

    fn with_words(&self, _f: &mut dyn FnMut(&mut Store) -> ApiResult<()>) -> ApiResult<()> {
        Err(not_in_the_test_host())
    }

    fn libraries(&self) -> ApiResult<Vec<LibraryInfo>> {
        Err(not_in_the_test_host())
    }

    fn device_options(&self) -> ApiResult<DeviceOptions> {
        Err(not_in_the_test_host())
    }

    fn device_options_for(&self, _key: &str) -> ApiResult<DeviceOptions> {
        Err(not_in_the_test_host())
    }

    fn import_job(
        &self,
        _library: &LibraryId,
        _total: u32,
    ) -> ApiResult<Arc<crate::device_import::Slot>> {
        Err(not_in_the_test_host())
    }

    fn cover_picture(
        &self,
        _folder: &Path,
        _cover: &Path,
        _size: ryn_host::config::ThumbBox,
    ) -> Option<PathBuf> {
        None
    }

    fn sync_services(&self) -> Vec<(String, String)> {
        Vec::new()
    }
}
