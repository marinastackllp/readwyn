//! The fault of the computer behind an error that does not tell it. SQLite says "disk I/O
//! error" or "unable to open database file" for a full disk, a missing permission, a
//! read-only disk, and a folder that is gone alike. If an error has such words, a probe of
//! the folders of the step finds the fault: it makes a file of its own in each folder and
//! removes it again. The probes and the rule of an e-reader have one home:
//! `ryn_device::files`.
//!
//! The words do not tell the fault if the error is the message of `fault-disk-error`, an
//! error of SQLite that `Fault::of_sqlite` gives as `fault-disk-error`, or the raw text of an
//! error of the system ("(os error N)").
//!
//! - The probe makes a file of its own in a folder (a temporary name), writes one byte,
//!   syncs it, and removes it. A missing folder gives `fault-folder-gone`. A failed write
//!   gives its fault. If every folder takes the file, the error stays as it was.
//! - A step of a library probes the data folder, then the cache folder, then the files of the
//!   cache: `index.db`, `index.db-wal`, and `index.db-shm` (`Core::with_store`,
//!   `ryn_store::cache::cache_files`). A cache file that does not open for a write gives its
//!   fault, for example `fault-file-in-use` on Windows. The open of a store makes the cache
//!   folder of the library. If the cache folder of the library is not there yet, the probe
//!   takes the cache root in its place: a cache folder that the open did not make yet is no
//!   folder that is gone, but a cache root that is gone is.
//! - A step of My Words probes the folder of My Words, its cache folder, then the files of
//!   its cache (`words_error`). If the cache folder of My Words is not there yet (My Words
//!   never opened), the probe takes the cache root in its place, as for a library. The build
//!   of a dictionary probes the folder of the download.
//! - A step on an e-reader probes the mount of the e-reader (`ryn_device::files::device_fault`,
//!   the one rule; [`refine_device`] and the client use it): the preview of a sync, the counts
//!   of a sync, the list of the books on the e-reader (the device contents), a send (also the
//!   message of each book that the send skipped), and a removal from the e-reader. A mount that is gone, or that neither takes a new file nor lists its
//!   entries, gives `fault-device-gone`. A mount that takes no new file but lists its entries
//!   gives `fault-device-read-only`. If the mount takes the new file, the e-reader
//!   did not leave: `fault-device-gone` becomes `fault-disk-error`. A read error or a disk
//!   error of a copy or of a write-back of the client follows the same rule: on an e-reader
//!   that is still there, it gives `fault-disk-error`.

use std::path::Path;

use ryn_api::ApiError;
use ryn_api::fault::Fault;

/// The fault of `folder` for a new file: `None` if a new file works there.
pub(crate) fn probe_folder(folder: &Path) -> Option<Fault> {
    ryn_device::files::probe_folder(folder)
}

/// Whether the words of `error` leave the fault open: the message of a disk error, an error
/// of SQLite that names no cause, or the raw text of an error of the system.
fn unclear(error: &ApiError) -> bool {
    // Not UI text: the words of SQLite and of the system, which the probe compares.
    const SQLITE_WORDS: [&str; 3] = [
        "unable to open database file",
        "disk I/O error",
        "(os error ",
    ];
    error.message == Fault::DiskError.message()
        // The message that stands for the words of SQLite or of the system in the build of
        // Open English WordNet (`docs/ui/text.md`, "Messages of failure").
        || error.message == ryn_text::text!("dict-wordnet-not-saved")
        || SQLITE_WORDS
            .iter()
            .any(|words| error.message.contains(words))
}

/// `error`, or the error of the fault that a probe of `folders` finds, in their order.
pub fn refine(error: ApiError, folders: &[&Path]) -> ApiError {
    if !unclear(&error) {
        return error;
    }
    folders
        .iter()
        .find_map(|folder| probe_folder(folder))
        .map_or(error, |fault| fault.error())
}

/// The fault of the file `file` for a change: `None` if it opens for a write or is not
/// there. Another program that holds the file (Windows) gives `fault-file-in-use`.
pub(crate) fn probe_file(file: &Path) -> Option<Fault> {
    ryn_device::files::probe_file(file)
}

/// `error`, or the error of the fault that a probe of `folders`, then of `files`, finds, in
/// their order.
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

/// `error` of an e-reader at `mount`, or the error of the fault that a probe of the
/// e-reader finds (`ryn_device::files::device_fault`): a mount that is gone, or that takes
/// no new file and gives no list, is an e-reader that left; a mount that takes no new file
/// but gives its list is a read-only e-reader; and an e-reader that is still there did not
/// leave.
pub fn refine_device(error: ApiError, mount: &Path) -> ApiError {
    let fault = if error.message == Fault::DeviceGone.message() {
        Fault::DeviceGone
    } else if error.message == Fault::DeviceReadOnly.message() {
        Fault::DeviceReadOnly
    } else if unclear(&error) {
        Fault::DiskError
    } else {
        return error;
    };
    match ryn_device::files::device_fault(mount, fault, &ryn_device::files::SYNCED_FILES) {
        // The e-reader is there and takes a new file: an unclear error keeps its words.
        Fault::DiskError if fault == Fault::DiskError => error,
        refined => refined.error(),
    }
}

#[cfg(test)]
#[path = "fault_probe_tests.rs"]
mod tests;
