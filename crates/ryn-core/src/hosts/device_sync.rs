use std::path::{Path, PathBuf};
use std::sync::Arc;

use parking_lot::Mutex;
use ryn_api::calls::{LibraryCalls, SyncCalls};
use ryn_api::{
    ApiResult, BookId, DeviceContents, DeviceFile, DeviceOptions, FileInfo, KnownDevice, LibraryId,
    LibraryInfo, SendReport, SyncCounts, SyncDirection, SyncPreview,
};
use ryn_device_sync::devices::Ejector;
use ryn_device_sync::{DeviceSync, DeviceSyncFields, DeviceSyncHost};
use ryn_reader::ReaderDoc;
use ryn_store::{Store, StoredWord};

use crate::Core;

impl DeviceSyncHost for Core {
    fn device_sync_fields(&self) -> &DeviceSyncFields {
        &self.device_sync_fields
    }

    fn open_doc(
        &self,
        library: &LibraryId,
        book: BookId,
    ) -> ApiResult<(Arc<Mutex<ReaderDoc>>, String)> {
        self.as_reading().open_doc(library, book)
    }

    fn comic_cbz(&self, library: &LibraryId, file: &FileInfo) -> ApiResult<PathBuf> {
        self.as_reading().comic_cbz(library, file)
    }

    fn stored_words(&self) -> ApiResult<Vec<StoredWord>> {
        self.as_words().stored_words()
    }

    fn with_words(&self, f: &mut dyn FnMut(&mut Store) -> ApiResult<()>) -> ApiResult<()> {
        self.as_words().with_words(f)
    }

    fn libraries(&self) -> ApiResult<Vec<LibraryInfo>> {
        LibraryCalls::libraries(self)
    }

    fn device_options(&self) -> ApiResult<DeviceOptions> {
        SyncCalls::device_options(self)
    }

    fn device_options_for(&self, key: &str) -> ApiResult<DeviceOptions> {
        SyncCalls::device_options_for(self, key)
    }

    fn import_job(
        &self,
        library: &LibraryId,
        total: u32,
    ) -> ApiResult<Arc<ryn_device_sync::device_import::Slot>> {
        let slot = self
            .jobs
            .add_on_caller(ryn_api::JobKind::Import, library, total)?;
        Ok(slot)
    }

    fn sync_services(&self) -> Vec<(String, String)> {
        self.services
            .sync_services
            .iter()
            .map(|s| (s.id().to_owned(), s.name().to_owned()))
            .collect()
    }
}

impl From<ryn_device_sync::device_import::Work> for crate::jobs::Work {
    fn from(work: ryn_device_sync::device_import::Work) -> crate::jobs::Work {
        match work {}
    }
}

impl Core {
    pub fn device_sync(&self) -> DeviceSync<'_> {
        DeviceSync::new(self)
    }

    pub fn use_mtp_bus(&self, bus: Arc<dyn ryn_mtp::Bus>) {
        self.device_sync().use_mtp_bus(bus)
    }

    /// Only the process of the app calls it.
    pub fn use_usb_for_mtp(&self) {
        self.device_sync().use_usb_for_mtp()
    }

    pub fn mtp_refresh(&self, mount: &Path) -> ApiResult<()> {
        self.device_sync().mtp_refresh(mount)
    }

    pub fn mtp_write_back(&self, mount: &Path) -> ApiResult<()> {
        self.device_sync().mtp_write_back(mount)
    }

    pub fn options_of_mount(&self, mount: &Path) -> ApiResult<DeviceOptions> {
        self.device_sync().options_of_mount(mount)
    }

    pub fn sync_counts_with(
        &self,
        library: &LibraryId,
        mount: &Path,
        options: &DeviceOptions,
    ) -> ApiResult<SyncCounts> {
        self.device_sync().sync_counts_with(library, mount, options)
    }

    pub fn preview_sync_with(
        &self,
        library: &LibraryId,
        mount: &Path,
        direction: SyncDirection,
        options: &DeviceOptions,
    ) -> ApiResult<SyncPreview> {
        self.device_sync()
            .preview_sync_with(library, mount, direction, options)
    }

    pub fn mark_connected(&self, known: &mut [KnownDevice]) {
        self.device_sync().mark_connected(known)
    }

    pub fn forget_device_options(&self, key: &str) -> ApiResult<()> {
        self.device_sync().forget_device_options(key)
    }

    /// The device key, the path, and the device name.
    pub fn book_device_paths(
        &self,
        library: &LibraryId,
        book: BookId,
    ) -> ApiResult<Vec<(String, String, String)>> {
        self.device_sync().book_device_paths(library, book)
    }

    pub fn device_files_of(&self, paths: &[(String, String, String)]) -> Vec<DeviceFile> {
        self.device_sync().device_files_of(paths)
    }

    pub fn device_files_of_checked(
        &self,
        paths: &[(String, String, String)],
    ) -> ApiResult<Vec<DeviceFile>> {
        self.device_sync().device_files_of_checked(paths)
    }

    pub fn remove_from_device_at(
        &self,
        library: &LibraryId,
        book: BookId,
        mount: &Path,
    ) -> ApiResult<()> {
        self.device_sync()
            .remove_from_device_at(library, book, mount)
    }

    pub fn set_ejector(&self, ejector: Ejector) {
        self.device_sync().set_ejector(ejector)
    }

    pub fn send_to_device_at(
        &self,
        library: &LibraryId,
        books: &[BookId],
        mount: &Path,
        options: &DeviceOptions,
    ) -> ApiResult<SendReport> {
        self.device_sync()
            .send_to_device_at(library, books, mount, options)
    }

    pub fn device_books_at(&self, library: &LibraryId, mount: &Path) -> ApiResult<DeviceContents> {
        self.device_sync().device_books_at(library, mount)
    }
}

#[cfg(test)]
#[path = "device_sync_holds_no_library_lock_tests.rs"]
mod device_sync_holds_no_library_lock_tests;

#[cfg(test)]
#[path = "send_to_device_holds_no_library_lock_tests.rs"]
mod send_to_device_holds_no_library_lock_tests;
