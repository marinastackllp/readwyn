//! The identity file of a library, `library.json` in its data folder: the ID, the format, and
//! the mark of an import that has not ended. The creation and the open of a library read and
//! write it in `ryn-core`, and the import from calibre marks it (`ryn-add`). Also the size of
//! a data folder ([`folder_size`]).

use std::collections::BTreeMap;
use std::fs;
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};

use parking_lot::Mutex;
use ryn_api::{ApiError, ApiResult, LibraryId};
use ryn_text::text;
use serde::{Deserialize, Serialize};

use crate::config::{io_error, try_write_if_changed, write_if_changed};

pub const LIBRARY_FILE: &str = "library.json";

/// The format of a library that this version writes in `library.json`, and the highest
/// format that it opens.
pub const LIBRARY_FORMAT: u32 = 1;

/// The identity file in a library data folder. The app writes it once, when it
/// creates the library.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LibraryFile {
    pub id: LibraryId,
    pub format: u32,
    /// The import from calibre into this new library has not ended. A process that stops in
    /// the middle of the import (a power loss, a kill) leaves the mark, and the next process
    /// that takes the libraries removes the library: the import is undone, and the user can
    /// import again. The homes of the other rules of the mark: `spawn_import` and `import_now`
    /// (`crates/ryn-add/src/import.rs`), and `Slot::at_end` and `not_started`
    /// (`crates/ryn-core/src/jobs.rs`) for its removal at the end of the import;
    /// `Core::stop` and `Jobs::stop` of the same file for its removal when the user stops the
    /// import; [`remove_import_mark`] and `remove_left_mark` for the removal itself, also after
    /// a removal that failed, and [`forget_left_mark`] for a library that is deleted;
    /// `import_stopped` and `import_of_another_process` for a mark of a process that stopped
    /// or that runs; `import_marked` for a `library.json` that does not read; and
    /// `undo_unfinished_imports` and `Core::hold_libraries` for the start.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub importing: bool,
    /// The ID of the process that imports, with the mark. The start of another copy of the
    /// app leaves the import of a process that runs.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub importer: Option<u32>,
}

impl LibraryFile {
    /// The identity file of the bytes of `library.json`, if it parses. A byte order mark of
    /// UTF-8 in front of the text is not part of it. Each reader of the file reads it so.
    pub fn parse(bytes: &[u8]) -> Option<LibraryFile> {
        serde_json::from_slice(ryn_parse::bytes::without_utf8_bom(bytes)).ok()
    }
}

/// The ID in the identity file of `folder`. `None` if the folder has no identity file, or one
/// that does not parse. A file that does not read is an error: the ID is not known then.
pub fn library_id(folder: &Path) -> io::Result<Option<LibraryId>> {
    match fs::read(folder.join(LIBRARY_FILE)) {
        Ok(bytes) => Ok(LibraryFile::parse(&bytes).map(|file| file.id)),
        Err(e) if matches!(e.kind(), ErrorKind::NotFound | ErrorKind::NotADirectory) => Ok(None),
        Err(e) => Err(e),
    }
}

/// True if the `library.json` of `folder` names `library`: the folder is the data folder
/// of that library, and its deletion deletes nothing else.
pub fn names_library(folder: &Path, library: &LibraryId) -> bool {
    library_id(folder).is_ok_and(|id| id.as_ref() == Some(library))
}

/// Refuses the library in `folder` if its `library.json` has a higher format than
/// [`LIBRARY_FORMAT`]: a newer version of the app made it, and this version does not know
/// its records (`docs/storage.md`, "Design: append-only log and SQLite cache"). No identity
/// file, or one without a format that reads, is no refusal: the log tells the rest. A file
/// that does not read is the error with its fault: the format is not known then.
pub fn check_library_format(folder: &Path) -> ApiResult<()> {
    #[derive(Deserialize)]
    struct Format {
        format: u64,
    }
    let path = folder.join(LIBRARY_FILE);
    let bytes = match fs::read(&path) {
        Ok(bytes) => bytes,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(io_error(&path, error)),
    };
    match serde_json::from_slice::<Format>(ryn_parse::bytes::without_utf8_bom(&bytes)) {
        Ok(file) if file.format > u64::from(LIBRARY_FORMAT) => {
            Err(ApiError::other(text!("core-library-newer")))
        }
        _ => Ok(()),
    }
}

/// Writes the identity file of a library, with or without the mark of an import that has
/// not ended.
pub fn write_library_file(data_folder: &Path, id: &LibraryId, importing: bool) -> ApiResult<()> {
    let identity = identity(id, importing).map_err(|e| ApiError::other(e.to_string()))?;
    write_if_changed(&data_folder.join(LIBRARY_FILE), &identity)?;
    Ok(())
}

/// The bytes of `library.json` of the library `id`. The mark names this process.
fn identity(id: &LibraryId, importing: bool) -> serde_json::Result<Vec<u8>> {
    serde_json::to_vec_pretty(&LibraryFile {
        id: id.clone(),
        format: LIBRARY_FORMAT,
        importing,
        importer: importing.then(std::process::id),
    })
}

/// The libraries whose import ended while the write that removes its mark failed (a full
/// disk, a read-only disk, a folder that went away), by data folder. The user goes on with
/// such a library, and the next start would remove it with each later change. The record is
/// of the process, as the mark is: the mark names the process of the import. It goes with
/// the library ([`forget_left_mark`]).
static LEFT_MARKS: Mutex<BTreeMap<PathBuf, LibraryId>> = Mutex::new(BTreeMap::new());

/// Removes the mark of an import that ended from the library `id` in `data_folder`: the books
/// that arrived stay. If the write fails, the process tries again at each use of the store of
/// the library, before each append to its log, and at its close (`remove_left_mark`).
pub fn remove_import_mark(data_folder: &Path, id: &LibraryId) -> ApiResult<()> {
    LEFT_MARKS.lock().insert(data_folder.to_owned(), id.clone());
    remove_left_mark(data_folder).map_err(|e| io_error(&data_folder.join(LIBRARY_FILE), e))
}

/// Tries again to remove the mark of an import that ended from the library in `data_folder`,
/// if an earlier removal failed ([`remove_import_mark`]). While it fails, no change may go
/// into the library. A folder whose `library.json` names another library has no such mark, and
/// the file stays as it is. If the file does not read, its library is not known: nothing is
/// written, and the removal fails.
pub(crate) fn remove_left_mark(data_folder: &Path) -> io::Result<()> {
    let left = LEFT_MARKS.lock().get(data_folder).cloned();
    let Some(id) = left else {
        return Ok(());
    };
    if library_id(data_folder)?.is_none_or(|found| found == id) {
        try_write_if_changed(&data_folder.join(LIBRARY_FILE), &identity(&id, false)?)?;
    }
    forget_left_mark(&id);
    Ok(())
}

/// Drops the removal that [`remove_import_mark`] could not do for the library `id`: the mark
/// is gone, or the library is. A new library can get the data folder of a deleted one.
pub fn forget_left_mark(id: &LibraryId) {
    LEFT_MARKS.lock().retain(|_, left| left != id);
}

/// The bytes of every file under `folder`. A file that does not read counts nothing.
pub fn folder_size(folder: &Path) -> u64 {
    let mut size: u64 = 0;
    let mut stack = vec![folder.to_owned()];
    while let Some(dir) = stack.pop() {
        let Ok(entries) = fs::read_dir(&dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let Ok(kind) = entry.file_type() else {
                continue;
            };
            if kind.is_dir() {
                stack.push(entry.path());
            } else if let Ok(meta) = entry.metadata() {
                size = size.saturating_add(meta.len());
            }
        }
    }
    size
}

#[cfg(test)]
#[path = "library_file_folder_size_tests.rs"]
mod folder_size_tests;

#[cfg(test)]
#[path = "library_file_format_tests.rs"]
mod format_tests;

#[cfg(test)]
#[path = "library_file_left_mark_tests.rs"]
mod left_mark_tests;
