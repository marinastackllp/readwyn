//! The glue of `ryn-device-sync`: `impl DeviceSyncHost for Core`, which gives the e-reader
//! area its state in one field of `Core` and its calls into the other areas,
//! `Core::device_sync`, and the `pub` methods of `Core` that forward to
//! `ryn_device_sync::DeviceSync`.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use parking_lot::Mutex;
use ryn_api::calls::{LibraryCalls, SyncCalls};
use ryn_api::{
    AddReport, ApiResult, BookId, DeviceBookFacts, DeviceContents, DeviceFile, DeviceImportBooks,
    DeviceImportReport, DeviceOptions, FileInfo, KnownDevice, LibraryId, LibraryInfo, SendReport,
    SyncCounts, SyncDirection, SyncPreview,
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

    fn cover_picture(
        &self,
        folder: &Path,
        cover: &Path,
        size: ryn_host::config::ThumbBox,
    ) -> Option<PathBuf> {
        crate::covers::checked_thumbnail(folder, cover, size)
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

// `Core::device_sync`, and the `pub` forwarders to `ryn-device-sync`.
impl Core {
    /// `Core` as the host of `ryn-device-sync`.
    pub(crate) fn device_sync(&self) -> DeviceSync<'_> {
        DeviceSync::new(self)
    }

    /// Uses the bus `bus` for the MTP e-readers; the tests give virtual devices.
    pub fn use_mtp_bus(&self, bus: Arc<dyn ryn_mtp::Bus>) {
        self.device_sync().use_mtp_bus(bus)
    }

    /// Uses the USB bus of this computer for the MTP e-readers. Only the process of the app
    /// calls it.
    pub fn use_usb_for_mtp(&self) {
        self.device_sync().use_usb_for_mtp()
    }

    /// Before a call that reads the device at `mount`: brings its mirror to the state of the
    /// device.
    pub fn mtp_refresh(&self, mount: &Path) -> ApiResult<()> {
        self.device_sync().mtp_refresh(mount)
    }

    /// After a call that wrote to the device at `mount`: writes each change of its mirror to
    /// the device.
    pub fn mtp_write_back(&self, mount: &Path) -> ApiResult<()> {
        self.device_sync().mtp_write_back(mount)
    }

    /// The options of the device at `mount`: its own, or the default options.
    pub fn options_of_mount(&self, mount: &Path) -> ApiResult<DeviceOptions> {
        self.device_sync().options_of_mount(mount)
    }

    /// The change counts of both directions of a sync with the device at `mount`.
    pub fn sync_counts_with(
        &self,
        library: &LibraryId,
        mount: &Path,
        options: &DeviceOptions,
    ) -> ApiResult<SyncCounts> {
        self.device_sync().sync_counts_with(library, mount, options)
    }

    /// The preview of a sync with the device at `mount`, with the device options of the Mac
    /// that the device is connected to.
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

    /// The books of the device at `mount` that a library does not have; `matches` finds the
    /// books of the library, which can be on another computer.
    pub fn device_import_books_with(
        &self,
        mount: &Path,
        matches: &dyn Fn(&str, &[DeviceBookFacts]) -> ApiResult<Vec<bool>>,
    ) -> ApiResult<DeviceImportBooks> {
        self.device_sync().import_books(mount, matches)
    }

    /// Brings books of the device at `mount` into `library`, whose "Add books" is `add`: the
    /// library can be on another computer.
    pub fn import_device_books_with(
        &self,
        library: &LibraryId,
        mount: &Path,
        keys: &[String],
        add: &dyn Fn(&[PathBuf]) -> ApiResult<AddReport>,
    ) -> ApiResult<DeviceImportReport> {
        self.device_sync().import_as_job(library, mount, keys, add)
    }

    pub fn mark_connected(&self, known: &mut [KnownDevice]) {
        self.device_sync().mark_connected(known)
    }

    pub fn forget_device_options(&self, key: &str) -> ApiResult<()> {
        self.device_sync().forget_device_options(key)
    }

    /// The recorded device paths of a book: the device key and the path.
    pub fn book_device_paths(
        &self,
        library: &LibraryId,
        book: BookId,
    ) -> ApiResult<Vec<(String, String, String)>> {
        self.device_sync().book_device_paths(library, book)
    }

    /// The files of the recorded device paths `paths` (key, path, device name) on the
    /// devices connected to this Mac.
    pub fn device_files_of(&self, paths: &[(String, String, String)]) -> Vec<DeviceFile> {
        self.device_sync().device_files_of(paths)
    }

    /// [`Core::device_files_of`], and the fault of a folder or a file of a device that does
    /// not read.
    pub fn device_files_of_checked(
        &self,
        paths: &[(String, String, String)],
    ) -> ApiResult<Vec<DeviceFile>> {
        self.device_sync().device_files_of_checked(paths)
    }

    /// Deletes the file of a book from the device at `mount` (a mounted device, or a copy
    /// that another Mac uploaded), and the record of its path.
    pub fn remove_from_device_at(
        &self,
        library: &LibraryId,
        book: BookId,
        mount: &Path,
    ) -> ApiResult<()> {
        self.device_sync()
            .remove_from_device_at(library, book, mount)
    }

    /// Uses `ejector` in place of the eject of the system, for tests.
    pub fn set_ejector(&self, ejector: Ejector) {
        self.device_sync().set_ejector(ejector)
    }

    /// Sends books to the device at `mount`, with the device options of the Mac that the
    /// device is connected to.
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

    /// What the device at `mount` holds, matched to the books of `library`.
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
