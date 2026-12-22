//! The identity file of a library, `library.json` in its data folder: the ID, the format, and
//! the mark of an import that has not ended. The creation and the open of a library read and
//! write it in `ryn-core`, and the import from calibre marks it (`ryn-add`).

use std::fs;
use std::io::{self, ErrorKind};
use std::path::Path;

use ryn_api::{ApiError, ApiResult, LibraryId};
use serde::{Deserialize, Serialize};

use crate::config::write_if_changed;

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
    /// `clear_import_mark` (`crates/ryn-add/src/import_marks.rs`) for the removal itself;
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

/// Writes the identity file of a library, with or without the mark of an import that has
/// not ended.
pub fn write_library_file(data_folder: &Path, id: &LibraryId, importing: bool) -> ApiResult<()> {
    let identity = serde_json::to_vec_pretty(&LibraryFile {
        id: id.clone(),
        format: LIBRARY_FORMAT,
        importing,
        importer: importing.then(std::process::id),
    })
    .map_err(|e| ApiError::other(e.to_string()))?;
    write_if_changed(&data_folder.join(LIBRARY_FILE), &identity)?;
    Ok(())
}

#[cfg(test)]
#[path = "library_file_format_tests.rs"]
mod format_tests;
