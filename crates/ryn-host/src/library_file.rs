use std::collections::BTreeMap;
use std::fs;
use std::io::{self, ErrorKind, Read as _};
use std::path::{Path, PathBuf};

use parking_lot::Mutex;
use ryn_api::{ApiError, ApiResult, LibraryId};
use ryn_text::text;
use serde::{Deserialize, Serialize};

use crate::config::{io_error, try_write_if_changed, write_if_changed};
use crate::library_volume::is_top_of_a_disk;

pub const LIBRARY_FILE: &str = "library.json";

pub const LIBRARY_FORMAT: u32 = 1;

/// The bytes after it are not read. The app writes some hundred bytes.
const MAX_LIBRARY_FILE: u64 = 1024 * 1024;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LibraryFile {
    pub id: LibraryId,
    pub format: u32,
    /// The import from calibre into this library has not ended. The next process that takes the
    /// libraries removes a library with this mark.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub importing: bool,
    /// The process that imports: another copy of the app leaves the import of a process that runs.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub importer: Option<u32>,
}

impl LibraryFile {
    pub fn parse(bytes: &[u8]) -> Option<LibraryFile> {
        serde_json::from_slice(ryn_parse::bytes::without_utf8_bom(bytes)).ok()
    }
}

pub fn read_library_file(folder: &Path) -> io::Result<Vec<u8>> {
    let file = ryn_store::blob::open_regular(&folder.join(LIBRARY_FILE))?;
    let mut bytes = Vec::new();
    file.take(MAX_LIBRARY_FILE).read_to_end(&mut bytes)?;
    Ok(bytes)
}

pub fn library_id(folder: &Path) -> io::Result<Option<LibraryId>> {
    match read_library_file(folder) {
        Ok(bytes) => Ok(LibraryFile::parse(&bytes).map(|file| file.id)),
        Err(e) if matches!(e.kind(), ErrorKind::NotFound | ErrorKind::NotADirectory) => Ok(None),
        Err(e) => Err(e),
    }
}

/// A folder that names another library or none stays. The error has the path of a folder of the
/// library that stays.
pub fn delete_library_folder(folder: &Path, library: &LibraryId) -> Result<(), PathBuf> {
    let link = fs::read_link(folder).ok();
    let shown = match &link {
        Some(target) => folder.parent().unwrap_or(folder).join(target),
        None => folder.to_owned(),
    };
    let failed = |e| stays(&shown, &e);
    let real = match &link {
        Some(_) => fs::canonicalize(&shown).map_err(failed)?,
        None => shown.clone(),
    };
    if library_id(&real).map_err(failed)?.as_ref() != Some(library) {
        return Ok(());
    }
    // The user can have moved the library to the top of a disk, beside other files.
    if link.is_some() && is_top_of_a_disk(&real) {
        return Err(shown);
    }
    remove_folder(&real).map_err(|_| shown)?;
    // Of a link, `remove_dir_all` removes only the link.
    remove_folder(folder)
}

pub fn remove_folder(folder: &Path) -> Result<(), PathBuf> {
    match fs::remove_dir_all(folder) {
        Err(e) if e.kind() != ErrorKind::NotFound => Err(stays(folder, &e)),
        _ => Ok(()),
    }
}

fn stays(folder: &Path, error: &io::Error) -> PathBuf {
    log::warn!("a deleted library: {}: {error}", folder.display());
    folder.to_owned()
}

pub fn check_library_format(folder: &Path) -> ApiResult<()> {
    #[derive(Deserialize)]
    struct Format {
        format: u64,
    }
    let bytes = match read_library_file(folder) {
        Ok(bytes) => bytes,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(io_error(&folder.join(LIBRARY_FILE), error)),
    };
    match serde_json::from_slice::<Format>(ryn_parse::bytes::without_utf8_bom(&bytes)) {
        Ok(file) if file.format > u64::from(LIBRARY_FORMAT) => {
            Err(ApiError::other(text!("core-library-newer")))
        }
        _ => Ok(()),
    }
}

pub fn write_library_file(data_folder: &Path, id: &LibraryId, importing: bool) -> ApiResult<()> {
    let identity = identity(id, importing).map_err(|e| ApiError::other(e.to_string()))?;
    write_if_changed(&data_folder.join(LIBRARY_FILE), &identity)?;
    Ok(())
}

fn identity(id: &LibraryId, importing: bool) -> serde_json::Result<Vec<u8>> {
    serde_json::to_vec_pretty(&LibraryFile {
        id: id.clone(),
        format: LIBRARY_FORMAT,
        importing,
        importer: importing.then(std::process::id),
    })
}

/// The imports that ended while the write that removes their mark failed. The user goes on with
/// such a library, and the next start would remove it with each later change.
static LEFT_MARKS: Mutex<BTreeMap<PathBuf, LibraryId>> = Mutex::new(BTreeMap::new());

pub fn remove_import_mark(data_folder: &Path, id: &LibraryId) -> ApiResult<()> {
    LEFT_MARKS.lock().insert(data_folder.to_owned(), id.clone());
    remove_left_mark(data_folder).map_err(|e| io_error(&data_folder.join(LIBRARY_FILE), e))
}

/// While it fails, no change may go into the library.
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

pub fn forget_left_mark(id: &LibraryId) {
    LEFT_MARKS.lock().retain(|_, left| left != id);
}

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

pub fn folder_name(name: &str) -> String {
    let trimmed = name.trim().trim_start_matches('.').trim();
    if trimmed.is_empty() {
        // Not UI text: the name of a folder.
        return "Library".to_owned();
    }
    let mut out = String::new();
    for c in ryn_device::files::sanitize_component(trimmed).chars() {
        if out.len() + c.len_utf8() > 240 {
            break;
        }
        out.push(c);
    }
    out.trim_end_matches(['.', ' ']).to_owned()
}

#[cfg(test)]
#[path = "library_file_folder_name_tests.rs"]
mod folder_name_tests;

#[cfg(test)]
#[path = "library_file_folder_size_tests.rs"]
mod folder_size_tests;

#[cfg(test)]
#[path = "library_file_format_tests.rs"]
mod format_tests;

#[cfg(test)]
#[path = "library_file_left_mark_tests.rs"]
mod left_mark_tests;
