use std::path::{Path, PathBuf};
use std::sync::Arc;

use ryn_api::fault::Fault;
use ryn_api::{
    ApiError, ApiResult, AuthStart, Backend, BookId, BookQuery, DeviceContents, DeviceInfo,
    DeviceOptions, ErrorKind, LibraryId, MAX_GOODREADS_EXPORT_BYTES, OnDeviceConnect, ServiceInfo,
    ServiceSyncReport, SyncChoices, SyncCounts, SyncDirection, SyncRecord, SyncReport,
};

use ryn_text::text;

use super::option_orders::DeviceOptionOrders;
use super::service_review::{
    GoodreadsImportRequest, GoodreadsPreviewReply, GoodreadsPreviewRequest, ServicePreviewReply,
    ServicePreviewRequest, ServiceSyncRequest,
};
use super::state::{
    ApplySyncRequest, DeviceOptionsRequest, DeviceRename, SyncDialog, SyncLoadRequest, SyncLoaded,
    SyncPreviewReply, SyncPreviewRequest,
};
use crate::failure::not_done;
use crate::open_stores::{OpenStore, OpenStores, Touched};
use crate::reader::place::setting_not_saved;

const RECENT: u32 = 5;

pub fn detect_devices(backend: &dyn Backend) -> Vec<DeviceInfo> {
    backend.detect_devices().unwrap_or_default()
}

pub fn load_device_contents(
    backend: &dyn Backend,
    library: &LibraryId,
) -> ApiResult<DeviceContents> {
    backend.device_books(library)
}

pub fn load_sync(backend: &dyn Backend, request: &SyncLoadRequest) -> ApiResult<SyncLoaded> {
    Ok(SyncLoaded {
        counts: sync_counts_of(backend, request),
        options: device_options_of(backend, request.key.as_deref()).ok(),
        recent: recent_syncs_of(backend, request).unwrap_or_default(),
        known: backend.known_devices().unwrap_or_default(),
    })
}

pub(crate) fn sync_counts_of(
    backend: &dyn Backend,
    request: &SyncLoadRequest,
) -> Option<(PathBuf, Result<SyncCounts, String>)> {
    let (Some(library), Some(mount)) = (&request.library, &request.mount) else {
        return None;
    };
    let counts = backend.sync_counts(library, mount);
    Some((mount.clone(), counts.map_err(|e| e.message)))
}

pub(crate) fn recent_syncs_of(
    backend: &dyn Backend,
    request: &SyncLoadRequest,
) -> ApiResult<Vec<SyncRecord>> {
    match &request.library {
        Some(library) => backend.recent_syncs(library, RECENT),
        None => Ok(Vec::new()),
    }
}

pub fn device_options_of(backend: &dyn Backend, key: Option<&str>) -> ApiResult<DeviceOptions> {
    match key {
        Some(key) => backend.device_options_for(key),
        None => backend.device_options(),
    }
}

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

pub fn sync_book_from_device(
    backend: &dyn Backend,
    library: &LibraryId,
    book: BookId,
    mount: &Path,
    key: Option<&str>,
) -> ApiResult<Option<SyncReport>> {
    sync_from_device(backend, library, Some(book), mount, key)
}

/// Every Kobo has the same volume name, so another e-reader can take the mount point while an alert
/// is open or a sync runs.
/// Run this just before each action that replaces or removes data on the device.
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

/// The action after this replaces data on the device, so the sync merges whatever the option of the
/// device says, and a highlight that it cannot bring over is an error.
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
            "book-sync-first-highlights-left-out"
        )));
    }
    let id = preview.id;
    let review = SyncDialog::new(preview).with_options(options);
    let of_the_sync = |row: &ryn_api::SyncRow| only.is_none_or(|book| row.book == book);
    let ticked = |row: &ryn_api::SyncRow| {
        of_the_sync(row) && review.checkable(row) && review.is_checked(row.id)
    };
    if !review.preview.rows.iter().any(ticked) && review.preview.placed_highlights == 0 {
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
        .map_err(not_done(|reason| {
            ryn_text::text!("sync-changes-not-loaded", reason = reason)
        }))
        .map_err(|e| e.message);
    Ok(ServicePreviewReply {
        seq: request.seq,
        outcome,
    })
}

pub fn sync_service(
    backend: &dyn Backend,
    request: &ServiceSyncRequest,
) -> ApiResult<Result<ServiceSyncReport, String>> {
    Ok(backend
        .sync_service(&request.library, &request.service, &request.changes)
        .map_err(not_done(|reason| {
            ryn_text::text!("sync-not-complete", reason = reason)
        }))
        .map_err(|e| e.message))
}

pub fn preview_goodreads_import(
    backend: &dyn Backend,
    request: &GoodreadsPreviewRequest,
) -> ApiResult<GoodreadsPreviewReply> {
    let outcome = read_goodreads_export(&request.path).and_then(|export| {
        let preview = backend
            .preview_goodreads_import(&request.library, &export)
            .map_err(not_done(|reason| {
                ryn_text::text!("sync-changes-not-loaded", reason = reason)
            }))
            .map_err(|e| e.message)?;
        let rows = backend
            .list_books(&request.library, &BookQuery::default())
            .map_err(not_done(|reason| {
                ryn_text::text!("sync-changes-not-loaded", reason = reason)
            }))
            .map_err(|e| e.message)?;
        Ok((export, preview, rows))
    });
    Ok(GoodreadsPreviewReply {
        seq: request.seq,
        outcome,
    })
}

fn read_goodreads_export(path: &Path) -> Result<Arc<str>, String> {
    use std::io::Read;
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

pub fn import_goodreads(
    backend: &dyn Backend,
    request: &GoodreadsImportRequest,
) -> ApiResult<Result<ServiceSyncReport, String>> {
    Ok(backend
        .import_goodreads(&request.library, &request.export, &request.changes)
        .map_err(not_done(|reason| {
            ryn_text::text!("import-goodreads-not-complete", reason = reason)
        }))
        .map_err(|e| e.message))
}

pub fn finish_connect(backend: &dyn Backend, service: &str) -> ApiResult<()> {
    backend.finish_connect(service)
}

pub fn begin_connect(backend: &dyn Backend, service: &str) -> ApiResult<(String, AuthStart)> {
    Ok((service.to_owned(), backend.begin_connect(service)?))
}

pub fn load_services(backend: &dyn Backend) -> ApiResult<Vec<ServiceInfo>> {
    backend.services()
}

pub fn disconnect_service(backend: &dyn Backend, service: &str) -> ApiResult<Vec<ServiceInfo>> {
    backend
        .disconnect_service(service)
        .map_err(not_done(|reason| {
            ryn_text::text!("sync-service-not-disconnected", reason = reason)
        }))?;
    backend.services()
}

pub fn device_connected(backend: &dyn Backend) -> ApiResult<OnDeviceConnect> {
    backend.on_device_connect()
}

pub fn eject_now(backend: &dyn Backend, mount: &Path) -> ApiResult<Vec<DeviceInfo>> {
    backend.eject_device(mount).map_err(not_done(|reason| {
        ryn_text::text!("sync-not-ejected", reason = reason)
    }))?;
    backend.detect_devices()
}

pub fn begin_rename_device(stores: &OpenStores, request: DeviceRename) -> OpenStore<ApiResult<()>> {
    let touched = Touched::device_name(&request.key);
    stores.begin_change(touched, move |backend| {
        backend
            .rename_device(&request.key, Some(&request.name))
            .map_err(not_done(|reason| {
                text!("sync-device-name-not-saved", reason = reason)
            }))
    })
}

pub fn begin_device_option(
    stores: &OpenStores,
    orders: &DeviceOptionOrders,
    request: DeviceOptionsRequest,
) -> OpenStore<ApiResult<DeviceOptions>> {
    let touched = Touched::device_options(request.key.as_deref());
    let turn = orders.of(request.key.as_deref()).next();
    stores.begin_change(touched, move |backend| {
        turn.store(|| toggle_device_option(backend, &request).map_err(setting_not_saved))?;
        Ok(request.options)
    })
}

fn toggle_device_option(backend: &dyn Backend, request: &DeviceOptionsRequest) -> ApiResult<()> {
    match &request.key {
        Some(key) => backend.set_device_options_for(key, request.options),
        None => backend.set_device_options(request.options),
    }
}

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
    backend.detect_devices().map_err(not_done(|reason| {
        ryn_text::text!("sync-not-loaded", reason = reason)
    }))
}

#[cfg(test)]
#[path = "actions_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "actions_options_order_tests.rs"]
mod options_order_tests;
