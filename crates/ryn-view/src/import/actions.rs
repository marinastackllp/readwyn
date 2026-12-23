//! The backend calls of the import from calibre, the drop of files, and "Add books".

use std::path::{Path, PathBuf};

use ryn_api::{
    AddProgress, AddReport, ApiResult, Backend, CalibreScan, DeviceImportBooks, DeviceImportLook,
    DeviceImportReport, FileCheck, Job, JobId, LibraryId, LibraryInfo,
};

use super::{
    AddPoll, CompareRequest, DeviceImportRequest, DeviceListRequest, ImportForm, ImportRequest,
    JobsFound, JobsRequest,
};

/// The form of the sheet "Import from calibre" when it opens. It knows whether the app
/// runs in the App Sandbox, and the default location of a calibre library.
pub fn import_form(backend: &dyn Backend) -> ImportForm {
    let sandboxed = backend.sandboxed();
    let default_source = backend.default_calibre_library();
    ImportForm {
        default_source,
        ..ImportForm::new(sandboxed)
    }
}

/// The default location of a calibre library. The folder dialog opens there.
pub fn default_calibre_library(backend: &dyn Backend) -> PathBuf {
    backend.default_calibre_library()
}

/// Scans a calibre library. A failed scan is a reply: the sheet shows the error, not the
/// toast.
pub fn scan_import(
    backend: &dyn Backend,
    source: Option<PathBuf>,
) -> ApiResult<ApiResult<CalibreScan>> {
    Ok(backend.scan_calibre(source))
}

/// The libraries of "Import into" with their numbers of books. A library whose figures do
/// not read counts no book.
pub fn count_libraries(
    backend: &dyn Backend,
    libraries: Vec<LibraryInfo>,
) -> ApiResult<Vec<(LibraryInfo, u32)>> {
    Ok(libraries
        .into_iter()
        .map(|library| {
            let books = backend.library_stats(&library.id).map_or(0, |s| s.books);
            (library, books)
        })
        .collect())
}

/// Compares the books of the scan with the library of the import. A failed comparison is
/// a reply: the sheet shows the error, not the toast.
pub fn compare_books(
    backend: &dyn Backend,
    request: CompareRequest,
) -> ApiResult<ApiResult<Vec<bool>>> {
    Ok(backend.calibre_matches(&request.library, &request.books))
}

/// In the App Sandbox, the app keeps access to the folder that the user selected. The
/// import only reads a calibre library: the access is read-only.
pub fn choose_import_folder(backend: &dyn Backend, folder: &Path) -> ApiResult<()> {
    backend.remember_folder(folder, ryn_api::FolderUse::Read)
}

pub fn start_import(backend: &dyn Backend, request: ImportRequest) -> ApiResult<Job> {
    backend.start_import(Some(request.source), &request.into, &request.skip)
}

/// "Stop import": the import stops after the current book.
pub fn stop_job(backend: &dyn Backend, job: JobId) -> ApiResult<()> {
    backend.stop_job(job)
}

/// One check of the watch of the jobs. A call that fails gives `None`.
pub fn poll_jobs(backend: &dyn Backend, request: JobsRequest) -> JobsFound {
    let JobsRequest {
        remote,
        away,
        requests,
    } = request;
    let jobs = (!away).then(|| backend.jobs().ok()).flatten();
    let pending = remote.then(|| backend.pending_changes().ok()).flatten();
    let macs = (!remote && requests)
        .then(|| backend.connected_macs().ok())
        .flatten();
    JobsFound {
        jobs,
        app_jobs: backend.app_jobs().ok(),
        this_mac: None,
        pending,
        macs,
    }
}

/// How "Add books" reads each of the dragged files.
pub fn check_files(backend: &dyn Backend, files: &[PathBuf]) -> Vec<FileCheck> {
    backend.check_files(files)
}

pub fn add_files_then(
    backend: &dyn Backend,
    library: &LibraryId,
    files: &[PathBuf],
) -> ApiResult<AddReport> {
    backend.add_books(library, files)
}

/// Reads the books of an e-reader that a library does not have. A failed read is a reply:
/// the sheet shows the error, not the toast.
pub fn list_device_books(
    backend: &dyn Backend,
    request: &DeviceListRequest,
) -> ApiResult<ApiResult<DeviceImportBooks>> {
    Ok(backend.device_import_books(&request.library, &request.mount))
}

/// Reads the covers of the books `keys` of an e-reader, and whether each can come in. A
/// failed read is a reply: the rows stay without a cover.
pub fn look_at_device_books(
    backend: &dyn Backend,
    mount: &Path,
    keys: &[String],
) -> ApiResult<ApiResult<Vec<DeviceImportLook>>> {
    Ok(backend.device_import_looks(mount, keys))
}

/// Brings books of an e-reader into a library, and returns at the end of the import. The
/// list of the jobs shows its progress.
pub fn import_device_books(
    backend: &dyn Backend,
    request: &DeviceImportRequest,
) -> ApiResult<DeviceImportReport> {
    backend.import_device_books(&request.library, &request.source.mount, &request.keys)
}

/// One poll of the progress of "Add books". A failed poll gives no progress: the toast keeps
/// its line, and no error shows.
pub fn poll_add_progress(backend: &dyn Backend, asked: &AddPoll) -> ApiResult<Option<AddProgress>> {
    Ok(backend.add_progress(&asked.library).ok().flatten())
}

#[cfg(test)]
#[path = "actions_tests.rs"]
mod tests;
