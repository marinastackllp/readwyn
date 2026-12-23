//! The backend calls of the device sync and of the reading services.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use ryn_api::fault::Fault;
use ryn_api::{
    ApiError, ApiResult, AuthStart, Backend, BookId, BookQuery, DeviceContents, DeviceInfo,
    DeviceOptions, ErrorKind, LibraryId, MAX_GOODREADS_EXPORT_BYTES, OnDeviceConnect, ServiceInfo,
    ServiceSyncReport, SyncChoices, SyncCounts, SyncDirection, SyncRecord, SyncReport,
};

use super::service_review::{
    GoodreadsImportRequest, GoodreadsPreviewReply, GoodreadsPreviewRequest, ServicePreviewReply,
    ServicePreviewRequest, ServiceSyncRequest,
};
use super::state::{
    ApplySyncRequest, DeviceOptionsRequest, DeviceRename, SyncDialog, SyncLoadRequest, SyncLoaded,
    SyncPreviewReply, SyncPreviewRequest,
};

/// The number of rows of "Recent syncs".
const RECENT: u32 = 5;

/// The check for a mounted device, which the front end repeats. A check that fails finds
/// no device.
pub fn detect_devices(backend: &dyn Backend) -> Vec<DeviceInfo> {
    backend.detect_devices().unwrap_or_default()
}

pub fn load_device_contents(
    backend: &dyn Backend,
    library: &LibraryId,
) -> ApiResult<DeviceContents> {
    backend.device_books(library)
}

/// Reads what the Sync screen and the sidebar card show beside the device contents. A
/// backend without one of them gives none.
pub fn load_sync(backend: &dyn Backend, request: &SyncLoadRequest) -> ApiResult<SyncLoaded> {
    Ok(SyncLoaded {
        counts: sync_counts_of(backend, request),
        options: device_options_of(backend, request.key.as_deref()).ok(),
        recent: recent_syncs_of(backend, request).unwrap_or_default(),
        known: backend.known_devices().unwrap_or_default(),
    })
}

/// The change counts with the device of `request`. `None` without a library or a device
/// that the app can read, or if the backend cannot count them.
pub(crate) fn sync_counts_of(
    backend: &dyn Backend,
    request: &SyncLoadRequest,
) -> Option<(PathBuf, SyncCounts)> {
    let (Some(library), Some(mount)) = (&request.library, &request.mount) else {
        return None;
    };
    let counts = backend.sync_counts(library, mount).ok()?;
    Some((mount.clone(), counts))
}

/// The recent syncs of the library of `request`: none without a library.
pub(crate) fn recent_syncs_of(
    backend: &dyn Backend,
    request: &SyncLoadRequest,
) -> ApiResult<Vec<SyncRecord>> {
    match &request.library {
        Some(library) => backend.recent_syncs(library, RECENT),
        None => Ok(Vec::new()),
    }
}

/// The options of the device of `key`. A device without a key (before its first sync) has
/// the defaults of Settings › E-readers.
pub fn device_options_of(backend: &dyn Backend, key: Option<&str>) -> ApiResult<DeviceOptions> {
    match key {
        Some(key) => backend.device_options_for(key),
        None => backend.device_options(),
    }
}

/// Reads the preview of a sync, and the books of the library for the covers of the sheet.
/// If the Sync screen had not loaded the options of the device, it reads them first: the
/// defaults, or the options of another device, would sync this device with options that are
/// not its own.
pub fn preview_sync_with(
    backend: &dyn Backend,
    request: &SyncPreviewRequest,
) -> ApiResult<SyncPreviewReply> {
    let device = match request.options {
        Some(options) => options,
        None => device_options_of(backend, request.key.as_deref())?,
    };
    let options = request.options_over(device);
    let preview = backend.preview_device_sync_with(
        &request.library,
        &request.device,
        request.direction,
        &options,
    )?;
    // The covers of the books in the preview, for the sheet.
    let rows = backend.list_books(&request.library, &BookQuery::default())?;
    Ok(SyncPreviewReply {
        preview,
        rows,
        options,
    })
}

pub fn apply_sync(backend: &dyn Backend, request: &ApplySyncRequest) -> ApiResult<SyncReport> {
    backend.apply_device_sync(&request.library, request.preview, &request.choices)
}

/// The sync Device → Readwyn of `book` alone, from the device at `mount` with the key `key`,
/// before a send or a removal replaces or removes the copy of the book on the device
/// (`crate::book::sync_first`). It is [`sync_from_device`] of the rows of that book: the
/// changes of the other books wait for the Sync screen.
pub fn sync_book_from_device(
    backend: &dyn Backend,
    library: &LibraryId,
    book: BookId,
    mount: &Path,
    key: Option<&str>,
) -> ApiResult<Option<SyncReport>> {
    sync_from_device(backend, library, Some(book), mount, key)
}

/// Checks that the device at `mount` is still the device of the key `key`, which the alert
/// of an action named: another e-reader can take the mount point while the alert is open or
/// while the sync first runs, because every Kobo has the same volume name. An action that
/// replaces or removes data on the device runs this check just before it. A device without
/// a key (before its first sync) has only its mount point. A device that is connected but
/// that Readwyn cannot read now ([`DeviceInfo::blocked`]) gives the reason of the block: it
/// shows no key, and it did not leave.
pub fn check_device(backend: &dyn Backend, mount: &Path, key: Option<&str>) -> ApiResult<()> {
    let Some(key) = key else {
        return Ok(());
    };
    let devices = backend.detect_devices()?;
    let at_mount = || devices.iter().filter(|d| d.mount_point == mount);
    if at_mount().any(|d| d.key.as_deref() == Some(key)) {
        return Ok(());
    }
    Err(match at_mount().find_map(|d| d.blocked.as_ref()) {
        Some(blocked) => ApiError::new(ErrorKind::NotConnected, blocked.message.clone()),
        None => Fault::DeviceGone.error(),
    })
}

/// The sync Device → Readwyn from the device at `mount` with the key `key`, before an action
/// replaces data on the device: of the book `only`, or of every book if `only` is `None`
/// (the restore of a backup, `crate::settings::backups`). It runs without a review, and
/// applies the changes that the review ticks when it opens. It merges whatever "Merge
/// highlights, notes and words" of the device says: it adds to the library, and never
/// deletes a highlight, a note, or a word there. Without a change, it applies nothing and
/// gives `None`. If the device has a highlight or a note of these books that the sync cannot
/// bring to the library ([`ryn_api::SyncPreview::unread_highlights`]), it applies nothing
/// and gives an error: the action would destroy data that the library does not have. It
/// reads no other device ([`check_device`]).
pub fn sync_from_device(
    backend: &dyn Backend,
    library: &LibraryId,
    only: Option<BookId>,
    mount: &Path,
    key: Option<&str>,
) -> ApiResult<Option<SyncReport>> {
    check_device(backend, mount, key)?;
    let options = DeviceOptions {
        merge: true,
        ..device_options_of(backend, key)?
    };
    let preview =
        backend.preview_device_sync_with(library, mount, SyncDirection::FromDevice, &options)?;
    let unread = &preview.unread_highlights;
    if only.map_or(!unread.is_empty(), |book| unread.contains(&book)) {
        return Err(ApiError::invalid(ryn_text::text!(
            "book-sync-first-highlights-unread"
        )));
    }
    let id = preview.id;
    let review = SyncDialog::new(preview).with_options(options);
    let of_the_sync = |row: &ryn_api::SyncRow| only.is_none_or(|book| row.book == book);
    let ticked = |row: &ryn_api::SyncRow| {
        of_the_sync(row) && review.checkable(row) && review.is_checked(row.id)
    };
    if !review.preview.rows.iter().any(ticked) {
        return Ok(None);
    }
    let choices = SyncChoices {
        merge: true,
        unchecked: review
            .preview
            .rows
            .iter()
            .filter(|row| !of_the_sync(row) || !review.is_checked(row.id))
            .map(|row| row.id)
            .collect(),
    };
    backend.apply_device_sync(library, id, &choices).map(Some)
}

/// Reads the review of a sync with a reading service, and the books of the library for the
/// covers of the sheet. An error goes into the reply: the sheet closes and shows it
/// ([`crate::state::ViewState::apply_service_preview`]).
pub fn preview_service_sync(
    backend: &dyn Backend,
    request: &ServicePreviewRequest,
) -> ApiResult<ServicePreviewReply> {
    let outcome = backend
        .preview_service_sync(&request.library, &request.service)
        .and_then(|preview| {
            let rows = backend.list_books(&request.library, &BookQuery::default())?;
            Ok((preview, rows))
        })
        .map_err(|e| e.message);
    Ok(ServicePreviewReply {
        seq: request.seq,
        outcome,
    })
}

/// Syncs the ticked changes of the review. An error of the whole sync goes into the reply:
/// the sheet goes back to the review ([`crate::state::ViewState::apply_service_sync_failed`]).
pub fn sync_service(
    backend: &dyn Backend,
    request: &ServiceSyncRequest,
) -> ApiResult<Result<ServiceSyncReport, String>> {
    Ok(backend
        .sync_service(&request.library, &request.service, &request.changes)
        .map_err(|e| e.message))
}

/// Reads the chosen file of "Import from Goodreads", and asks the backend for the plan of
/// the export. A file that does not read, or that is no export, gives the reason: the
/// sheet shows it under the steps (`ImportGoodreadsNotExport.dc.html`).
pub fn preview_goodreads_import(
    backend: &dyn Backend,
    request: &GoodreadsPreviewRequest,
) -> ApiResult<GoodreadsPreviewReply> {
    let outcome = read_goodreads_export(&request.path).and_then(|export| {
        let preview = backend
            .preview_goodreads_import(&request.library, &export)
            .map_err(|e| e.message)?;
        let rows = backend
            .list_books(&request.library, &BookQuery::default())
            .map_err(|e| e.message)?;
        Ok((export, preview, rows))
    });
    Ok(GoodreadsPreviewReply {
        seq: request.seq,
        outcome,
    })
}

/// The text of the file at `path`, up to [`MAX_GOODREADS_EXPORT_BYTES`]. A larger file and
/// a file that is no UTF-8 text give the reason.
fn read_goodreads_export(path: &Path) -> Result<Arc<str>, String> {
    use std::io::Read;
    // The words of the system go to the log (`docs/ui/text.md`, "Messages of failure").
    let not_read = |e: std::io::Error| match ryn_api::fault::Fault::of_io(path, &e) {
        Some(fault) => fault.message(),
        None => {
            log::warn!("a Goodreads export: {}: {e}", path.display());
            ryn_text::text!("import-goodreads-not-read").to_owned()
        }
    };
    let file = std::fs::File::open(path).map_err(not_read)?;
    let mut bytes = Vec::new();
    file.take(MAX_GOODREADS_EXPORT_BYTES as u64 + 1)
        .read_to_end(&mut bytes)
        .map_err(not_read)?;
    if bytes.len() > MAX_GOODREADS_EXPORT_BYTES {
        return Err(ryn_text::text!(
            "import-goodreads-too-large",
            size = (MAX_GOODREADS_EXPORT_BYTES >> 20) as u64
        ));
    }
    String::from_utf8(bytes)
        .map(Arc::from)
        .map_err(|_| ryn_text::text!("import-goodreads-not-text").to_owned())
}

/// Imports the ticked changes of the review of a Goodreads export. An error of the whole
/// import goes into the reply: the sheet goes back to the review.
pub fn import_goodreads(
    backend: &dyn Backend,
    request: &GoodreadsImportRequest,
) -> ApiResult<Result<ServiceSyncReport, String>> {
    Ok(backend
        .import_goodreads(&request.library, &request.export, &request.changes)
        .map_err(|e| e.message))
}

/// Ends the connection of a service, after the user allowed access in the browser.
pub fn finish_connect(backend: &dyn Backend, service: &str) -> ApiResult<()> {
    backend.finish_connect(service)
}

/// Starts the connection of a service. The reply has the service and the page to open.
pub fn begin_connect(backend: &dyn Backend, service: &str) -> ApiResult<(String, AuthStart)> {
    Ok((service.to_owned(), backend.begin_connect(service)?))
}

/// The reading services, after another window changed them.
pub fn load_services(backend: &dyn Backend) -> ApiResult<Vec<ServiceInfo>> {
    backend.services()
}

pub fn disconnect_service(backend: &dyn Backend, service: &str) -> ApiResult<Vec<ServiceInfo>> {
    backend.disconnect_service(service)?;
    backend.services()
}

/// What the setting "When an e-reader connects" asks for.
pub fn device_connected(backend: &dyn Backend) -> ApiResult<OnDeviceConnect> {
    backend.on_device_connect()
}

/// Ejects the device at `mount`, and reads the devices again. The backend waits for a
/// write to end, at most 30 s.
pub fn eject_now(backend: &dyn Backend, mount: &Path) -> ApiResult<Vec<DeviceInfo>> {
    backend.eject_device(mount)?;
    backend.detect_devices()
}

/// "Rename…" of the Sync screen: the same call as Rename of Settings › E-readers.
pub fn rename_device(backend: &dyn Backend, request: &DeviceRename) -> ApiResult<()> {
    backend.rename_device(&request.key, Some(&request.name))
}

/// Stores the options of the device. A request without a key (a device before its first
/// sync) changes the defaults of Settings › E-readers.
pub fn toggle_device_option(
    backend: &dyn Backend,
    request: &DeviceOptionsRequest,
) -> ApiResult<DeviceOptions> {
    match &request.key {
        Some(key) => backend.set_device_options_for(key, request.options)?,
        None => backend.set_device_options(request.options)?,
    }
    Ok(request.options)
}

/// Gives the app access to the device at `mount`, through the `folder` that the user chose.
/// The sync writes books and its files to the device: the access is read-write.
pub fn choose_device_access(
    backend: &dyn Backend,
    folder: &Path,
    mount: &Path,
) -> ApiResult<Vec<DeviceInfo>> {
    if folder != mount {
        return Err(ApiError::invalid(ryn_text::text!(
            "sync-actions-select-itself",
            name = mount.file_name().map_or_else(
                || mount.display().to_string(),
                |n| n.to_string_lossy().into_owned()
            )
        )));
    }
    backend.remember_folder(folder, ryn_api::FolderUse::ReadWrite)?;
    backend.detect_devices()
}

#[cfg(test)]
#[path = "actions_tests.rs"]
mod tests;
