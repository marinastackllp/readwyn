//! SQLite gives "disk I/O error" or "unable to open database file" for a full disk, a missing
//! permission, a read-only disk, and a folder that is gone alike. So a probe of the folders finds
//! the fault.

use std::path::Path;

use ryn_api::ApiError;
use ryn_api::fault::Fault;

pub(crate) fn probe_folder(folder: &Path) -> Option<Fault> {
    ryn_device::files::probe_folder(folder)
}

/// SQLite gives the same words for a full disk, a missing permission, a read-only disk, and a
/// folder that is gone.
fn unclear(error: &ApiError) -> bool {
    // Not UI text: the words of SQLite and of the system, which the probe compares.
    const SQLITE_WORDS: [&str; 3] = [
        "unable to open database file",
        "disk I/O error",
        "(os error ",
    ];
    error.message == Fault::DiskError.message()
        || error.message == Fault::FileFailed.message()
        || error.message == ryn_text::text!("dict-wordnet-not-saved")
        || SQLITE_WORDS
            .iter()
            .any(|words| error.message.contains(words))
}

pub fn refine(error: ApiError, folders: &[&Path]) -> ApiError {
    if !unclear(&error) {
        return error;
    }
    folders
        .iter()
        .find_map(|folder| probe_folder(folder))
        .map_or(error, |fault| fault.error())
}

pub(crate) fn probe_file(file: &Path) -> Option<Fault> {
    ryn_device::files::probe_file(file)
}

pub fn refine_with_files(error: ApiError, folders: &[&Path], files: &[&Path]) -> ApiError {
    if !unclear(&error) {
        return error;
    }
    folders
        .iter()
        .find_map(|folder| probe_folder(folder))
        .or_else(|| files.iter().find_map(|file| probe_file(file)))
        .map_or(error, |fault| fault.error())
}

pub fn refine_device(error: ApiError, mount: &Path) -> ApiError {
    let fault = if error.message == Fault::DeviceGone.message() {
        Fault::DeviceGone
    } else if error.message == Fault::DeviceReadOnly.message() {
        Fault::DeviceReadOnly
    } else if error.message == Fault::DeviceUnreadable.message() {
        Fault::DeviceUnreadable
    } else if unclear(&error) {
        Fault::DiskError
    } else {
        return error;
    };
    match ryn_device::files::device_fault(mount, fault, &ryn_device::files::SYNCED_FILES) {
        Fault::DiskError if fault == Fault::DiskError => error,
        refined => refined.error(),
    }
}

#[cfg(test)]
#[path = "fault_probe_tests.rs"]
mod tests;
