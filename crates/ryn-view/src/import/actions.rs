use std::path::{Path, PathBuf};

use ryn_api::{
    AddProgress, AddReport, ApiResult, Backend, CalibreScan, DeviceImportBooks, DeviceImportLook,
    DeviceImportReport, FileCheck, Job, JobId, LibraryId, LibraryInfo,
};

use super::{
    AddPoll, CompareRequest, DeviceImportRequest, DeviceListRequest, ImportForm, ImportRequest,
    JobsFound, JobsRequest,
};
use crate::library::actions::read_queue;

pub fn import_form(backend: &dyn Backend) -> ImportForm {
    let sandboxed = backend.sandboxed();
    let default_source = backend.default_calibre_library();
    ImportForm {
        default_source,
        ..ImportForm::new(sandboxed)
    }
}

pub fn default_calibre_library(backend: &dyn Backend) -> PathBuf {
    backend.default_calibre_library()
}

/// A failed scan is a reply: the sheet shows the error, not the toast.
pub fn scan_import(
    backend: &dyn Backend,
    source: Option<PathBuf>,
) -> ApiResult<ApiResult<CalibreScan>> {
    Ok(backend.scan_calibre(source))
}

pub fn count_libraries(
    backend: &dyn Backend,
    libraries: Vec<LibraryInfo>,
) -> ApiResult<Vec<(LibraryInfo, Option<u32>)>> {
    Ok(libraries
        .into_iter()
        .map(|library| {
            let books = backend.library_stats(&library.id).ok().map(|s| s.books);
            (library, books)
        })
        .collect())
}

pub fn compare_books(
    backend: &dyn Backend,
    request: CompareRequest,
) -> ApiResult<ApiResult<Vec<bool>>> {
    Ok(backend.calibre_matches(&request.library, &request.books))
}

pub fn choose_import_folder(backend: &dyn Backend, folder: &Path) -> ApiResult<()> {
    backend.remember_folder(folder, ryn_api::FolderUse::Read)
}

pub fn start_import(backend: &dyn Backend, request: ImportRequest) -> ApiResult<Job> {
    let job = backend.start_import(Some(request.source), &request.into, &request.skip)?;
    // The import runs already, so a note that fails must not fail the start.
    let _ = backend.note_import(&job);
    Ok(job)
}

pub fn note_seen_imports(backend: &dyn Backend, jobs: &[Job]) -> ApiResult<()> {
    jobs.iter().try_for_each(|job| backend.note_import(job))
}

pub fn stop_job(backend: &dyn Backend, job: JobId) -> ApiResult<()> {
    backend.stop_job(job)
}

pub fn poll_jobs(backend: &dyn Backend, request: JobsRequest) -> JobsFound {
    let JobsRequest {
        remote,
        away,
        requests,
        unseen_imports,
    } = request;
    let before = backend.connection().ok();
    let jobs = (!away).then(|| backend.jobs().ok()).flatten();
    let jobs_of = backend.connection().ok();
    let same_server = match (&before, &jobs_of) {
        (Some(before), Some(now)) => !now.is_other_server_than(before),
        _ => false,
    };
    let pending = jobs_of
        .as_ref()
        .filter(|_| remote)
        .and_then(|connection| read_queue(backend, connection));
    let macs = (!remote && requests)
        .then(|| backend.connected_macs().ok())
        .flatten();
    JobsFound {
        jobs: jobs.filter(|_| same_server),
        jobs_of,
        app_jobs: backend.app_jobs().ok(),
        this_mac: None,
        pending,
        macs,
        unseen_imports: (unseen_imports.then(|| backend.unseen_imports().ok())).flatten(),
    }
}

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

pub fn add_chosen_files(
    backend: &dyn Backend,
    library: &LibraryId,
    files: &[PathBuf],
) -> ApiResult<(AddReport, usize)> {
    let (files, skipped) = super::drop::addable_and_skipped(&check_files(backend, files));
    let report = if files.is_empty() {
        AddReport::default()
    } else {
        add_files_then(backend, library, &files)?
    };
    Ok((report, skipped))
}

pub fn list_device_books(
    backend: &dyn Backend,
    request: &DeviceListRequest,
) -> ApiResult<ApiResult<DeviceImportBooks>> {
    Ok(backend.device_import_books(&request.library, &request.mount))
}

pub fn look_at_device_books(
    backend: &dyn Backend,
    mount: &Path,
    keys: &[String],
) -> ApiResult<ApiResult<Vec<DeviceImportLook>>> {
    Ok(backend.device_import_looks(mount, keys))
}

pub fn import_device_books(
    backend: &dyn Backend,
    request: &DeviceImportRequest,
) -> ApiResult<DeviceImportReport> {
    backend.import_device_books(&request.library, &request.source.mount, &request.keys)
}

pub fn poll_add_progress(backend: &dyn Backend, asked: &AddPoll) -> ApiResult<Option<AddProgress>> {
    Ok(backend.add_progress(&asked.library).ok().flatten())
}

#[cfg(test)]
#[path = "actions_tests.rs"]
mod tests;
