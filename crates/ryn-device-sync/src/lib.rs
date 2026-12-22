//! The e-readers in the app (the detection, the send, the sync with a library, and the eject),
//! above the files of each e-reader in `ryn-device`, and apart from the reading services of
//! `ryn-sync-services`.
//!
//! The core of the app re-exports the items of this crate that other crates use at the paths
//! of its old modules (`ryn_core::devices`), and its glue file
//! (`crates/ryn-core/src/hosts/device_sync.rs`) gives each call of this area its host: the
//! state of the area, which stays in one field of `Core` ([`DeviceSyncFields`]), and the calls
//! into the other areas ([`DeviceSyncHost`]). Each call of the area is a method of [`DeviceSync`].

#![cfg_attr(not(test), warn(clippy::unwrap_used))]

use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::AtomicU64;

use parking_lot::Mutex;
use ryn_api::{ApiResult, BookId, DeviceOptions, FileInfo, LibraryId, LibraryInfo};
use ryn_host::Host;
use ryn_reader::ReaderDoc;
use ryn_store::{Event, Store, StoredWord};

pub mod device_import;
pub mod device_sync;
pub mod devices;
pub mod eject;
pub mod ereader;
mod kindle_send;
pub mod mtp;
mod send_paths;
pub mod send_to_device;
mod tolino;
mod tolino_send;
mod word_sync;

#[cfg(test)]
mod test_host;

// The helpers of `ryn-host` at the paths that the code of the area names (`crate::…`).
pub(crate) use ryn_host::store::store_error;
pub(crate) use ryn_host::{blobs, config, fault_probe, reading};

/// The state of the e-reader area. `Core` holds it as one field.
pub struct DeviceSyncFields {
    /// The plan of the last sync preview of each direction of one device and library, until
    /// a sync applies (`device_sync`). The apply of a preview that a later preview replaced
    /// gives `core-sync-out-of-date`, and the user opens the sync again.
    pub(crate) pending_sync: Mutex<Vec<device_sync::PendingSync>>,
    /// Held for the whole of a sync preview and of a sync apply: a preview never reads an
    /// e-reader while an apply writes it, and two applies never write at once. A second copy
    /// of the app syncs through the server of the first copy, so both syncs take this turn in
    /// one core.
    pub(crate) device_sync_turn: Mutex<()>,
    /// The number of the next sync preview.
    pub(crate) next_preview: AtomicU64,
    /// Ejects a device: `eject::system_eject`, or a fake in tests. An eject takes a copy and
    /// runs it without the lock, so two devices eject at once.
    pub(crate) ejector: Mutex<devices::SharedEjector>,
    /// The e-readers that connect over MTP, with their mirrors in the app folder (`mtp`).
    pub(crate) mtp: ryn_mtp::Devices,
    /// The folder of the covers that the list of an import shows (`device_import`).
    pub(crate) import_covers: std::sync::OnceLock<PathBuf>,
}

impl DeviceSyncFields {
    /// The state of the area before the first preview, with the e-readers over MTP `mtp` and
    /// the eject `ejector`.
    pub fn new(mtp: ryn_mtp::Devices, ejector: devices::SharedEjector) -> DeviceSyncFields {
        DeviceSyncFields {
            pending_sync: Mutex::new(Vec::new()),
            device_sync_turn: Mutex::new(()),
            next_preview: AtomicU64::new(1),
            ejector: Mutex::new(ejector),
            mtp,
            import_covers: std::sync::OnceLock::new(),
        }
    }

    /// The mount of the device of the sync preview `preview`, or `None` if no plan of that
    /// preview waits (a later preview replaced it, or a sync applied it).
    pub fn pending_mount(&self, preview: u64) -> Option<PathBuf> {
        self.pending_sync
            .lock()
            .iter()
            .find(|p| p.id == preview)
            .map(|p| p.mount.clone())
    }
}

/// The private state of the area that the tests of `Core` in `ryn-core` read
/// (`crates/ryn-core/src/hosts/device_sync_holds_no_library_lock_tests.rs`). Only the feature
/// `test-support` gives them.
#[cfg(any(test, feature = "test-support"))]
pub mod doors {
    use std::sync::atomic::AtomicU64;

    use parking_lot::Mutex;

    use super::DeviceSyncFields;
    use crate::device_sync::PendingSync;

    /// The plans of the sync previews that wait for an apply.
    pub fn pending_sync(fields: &DeviceSyncFields) -> &Mutex<Vec<PendingSync>> {
        &fields.pending_sync
    }

    /// The number of the next sync preview.
    pub fn next_preview(fields: &DeviceSyncFields) -> &AtomicU64 {
        &fields.next_preview
    }
}

/// What the e-reader area takes from the core beyond [`Host`]: its state, which stays in one field
/// of `Core` ([`DeviceSyncFields`]), and the calls into the other areas. `ryn-core` implements it
/// for `Core` (`crates/ryn-core/src/hosts/device_sync.rs`).
pub trait DeviceSyncHost: Host {
    /// The state of the e-reader area, which `Core` holds.
    fn device_sync_fields(&self) -> &DeviceSyncFields;
    /// The open book, or the book opened now, without keeping it (`open_doc` of `ryn-reading`).
    fn open_doc(
        &self,
        library: &LibraryId,
        book: BookId,
    ) -> ApiResult<(Arc<Mutex<ReaderDoc>>, String)>;
    /// The CBZ that holds the pages of the comic archive `file` (`comic_cbz` of `ryn-reading`).
    fn comic_cbz(&self, library: &LibraryId, file: &FileInfo) -> ApiResult<PathBuf>;
    /// Every term of My Words, newest first (`stored_words` of `ryn-words`).
    fn stored_words(&self) -> ApiResult<Vec<StoredWord>>;
    /// Runs `f` with the store of My Words (`with_words` of `ryn-words`).
    fn with_words(&self, f: &mut dyn FnMut(&mut Store) -> ApiResult<()>) -> ApiResult<()>;
    /// The libraries of this computer (`LibraryCalls::libraries`).
    fn libraries(&self) -> ApiResult<Vec<LibraryInfo>>;
    /// The default options of the devices (`SyncCalls::device_options`).
    fn device_options(&self) -> ApiResult<DeviceOptions>;
    /// The options of the device with the key `key` (`SyncCalls::device_options_for`).
    fn device_options_for(&self, key: &str) -> ApiResult<DeviceOptions>;
    /// A new running job of an import of `total` books into `library`, which the call runs on
    /// its own thread (`Jobs::add_on_caller` of `ryn-core`).
    fn import_job(&self, library: &LibraryId, total: u32) -> ApiResult<Arc<device_import::Slot>>;
    /// The picture of `cover` that the UI can decode for the box `size`, in `folder`
    /// (`checked_thumbnail` of `ryn-covers`).
    fn cover_picture(
        &self,
        folder: &std::path::Path,
        cover: &std::path::Path,
        size: ryn_host::config::ThumbBox,
    ) -> Option<PathBuf>;
    /// The ID and the name of each reading service of the app (`Services::sync_services`).
    fn sync_services(&self) -> Vec<(String, String)>;
}

/// The calls of the e-reader area, each on the host that holds the state of the area.
pub struct DeviceSync<'h> {
    host: &'h dyn DeviceSyncHost,
}

impl<'h> DeviceSync<'h> {
    /// The calls of the area on `host`.
    pub fn new(host: &'h dyn DeviceSyncHost) -> DeviceSync<'h> {
        DeviceSync { host }
    }
}

/// `result` of a step on the e-reader at `mount`, with the fault that a probe of the e-reader
/// finds if the words of the error do not tell it (`fault_probe::refine_device`).
fn on_device<T>(mount: &std::path::Path, result: ApiResult<T>) -> ApiResult<T> {
    result.map_err(|e| fault_probe::refine_device(e, mount))
}

pub(crate) fn annotation_event(
    book: BookId,
    annotation: &ryn_device::DeviceAnnotation,
    capture: Option<ryn_store::AnnotationCapture>,
    source: &str,
) -> Event {
    let capture = capture.unwrap_or_default();
    Event::AnnotationSet {
        book,
        id: annotation.id.clone(),
        kind: annotation.kind,
        text: annotation.text.clone(),
        note: annotation.note.clone(),
        chapter_title: annotation.chapter_title.clone(),
        chapter_index: annotation.chapter_index,
        chapter_progress: annotation.chapter_progress,
        position: annotation.position.clone(),
        created: annotation.created,
        modified: annotation.modified,
        source: source.to_owned(),
        // A device highlight without a colour comes in as yellow.
        color: annotation.color.unwrap_or_default(),
        context: capture.context,
        anchor: capture.anchor,
        location: capture.location,
    }
}
