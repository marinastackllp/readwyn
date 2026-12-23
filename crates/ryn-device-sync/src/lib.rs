//! The e-readers in the app (the detection, the send, the sync with a library, and the eject),
//! above the files of each e-reader in `ryn-device`, and apart from the reading services of
//! `ryn-sync-services`.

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

pub(crate) use ryn_host::store::store_error;
pub(crate) use ryn_host::{blobs, config, fault_probe, reading};

pub struct DeviceSyncFields {
    pub(crate) pending_sync: Mutex<Vec<device_sync::PendingSync>>,
    /// Held for the whole of a sync preview and of a sync apply: a preview never reads an e-reader
    /// while an apply writes it.
    pub(crate) device_sync_turn: Mutex<()>,
    pub(crate) next_preview: AtomicU64,
    pub(crate) ejector: Mutex<devices::SharedEjector>,
    pub(crate) mtp: ryn_mtp::Devices,
    pub(crate) import_covers: std::sync::OnceLock<PathBuf>,
}

impl DeviceSyncFields {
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

    pub fn pending_mount(&self, preview: u64) -> Option<PathBuf> {
        self.pending_sync
            .lock()
            .iter()
            .find(|p| p.id == preview)
            .map(|p| p.mount.clone())
    }
}

#[cfg(any(test, feature = "test-support"))]
pub mod doors {
    use std::sync::atomic::AtomicU64;

    use parking_lot::Mutex;

    use super::DeviceSyncFields;
    use crate::device_sync::PendingSync;

    pub fn pending_sync(fields: &DeviceSyncFields) -> &Mutex<Vec<PendingSync>> {
        &fields.pending_sync
    }

    pub fn next_preview(fields: &DeviceSyncFields) -> &AtomicU64 {
        &fields.next_preview
    }
}

pub trait DeviceSyncHost: Host {
    fn device_sync_fields(&self) -> &DeviceSyncFields;
    fn open_doc(
        &self,
        library: &LibraryId,
        book: BookId,
    ) -> ApiResult<(Arc<Mutex<ReaderDoc>>, String)>;
    fn comic_cbz(&self, library: &LibraryId, file: &FileInfo) -> ApiResult<PathBuf>;
    fn stored_words(&self, of: Option<&LibraryId>) -> ApiResult<Vec<StoredWord>>;
    fn with_words(&self, f: &mut dyn FnMut(&mut Store) -> ApiResult<()>) -> ApiResult<()>;
    fn libraries(&self) -> ApiResult<Vec<LibraryInfo>>;
    fn device_options(&self) -> ApiResult<DeviceOptions>;
    fn device_options_for(&self, key: &str) -> ApiResult<DeviceOptions>;
    fn import_job(&self, library: &LibraryId, total: u32) -> ApiResult<Arc<device_import::Slot>>;
    fn sync_services(&self) -> Vec<(String, String)>;
}

pub struct DeviceSync<'h> {
    host: &'h dyn DeviceSyncHost,
}

impl<'h> DeviceSync<'h> {
    pub fn new(host: &'h dyn DeviceSyncHost) -> DeviceSync<'h> {
        DeviceSync { host }
    }
}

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
        color: annotation.color.unwrap_or_default(),
        context: capture.context,
        anchor: capture.anchor,
        location: capture.location,
    }
}
