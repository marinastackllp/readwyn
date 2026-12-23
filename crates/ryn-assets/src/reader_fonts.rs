//! The fonts that the reader adds to the Text panel (`docs/reading/reader.md`, "Added fonts").
//! The core keeps the font that `ryn_formats::font::read_faces` makes of each face in `fonts/`
//! of the app folder, as `<sha256 of that font>.font`, not the file: one file for each face, a
//! single TrueType or OpenType font. A font belongs to one Mac, as the reader settings do.
//!
//! The file names are all the record that the app keeps: the list reads the family from
//! each file at each start ([`list`]).
//!
//! A font file is untrusted input: `ryn_formats::font` checks it before the copy, and again
//! at each load, so a changed file of the folder does not reach the text system.
//!
//! A fault of the computer (a disk error, no access, a folder that is gone) gives the
//! message of the fault (`docs/storage.md`, "Faults of the computer").

use ryn_text::text;
use std::fs;
use std::io::{self, Read};
use std::path::{Path, PathBuf};

use ryn_api::fault::Fault;
use ryn_api::{AddedFont, ApiError, ApiResult, ErrorKind};
use ryn_formats::font::{FontFace, MAX_FONT_FILE, read_faces, reserved_family};
use ryn_host::config::{Paths, make_folder, replace_file};

const EXTENSION: &str = "font";
/// The most face files that the folder keeps.
const MAX_FILES: usize = 500;

/// The number of a font: from its family, so all its files share it and it stays the same
/// across restarts.
fn family_id(family: &str) -> u64 {
    // The first 8 bytes of the SHA-256: its first 16 hexadecimal digits.
    let hash = ryn_hash::sha256_hex(family.to_lowercase().as_bytes());
    u64::from_str_radix(&hash[..16], 16).unwrap_or_default()
}

/// The error of a file of fonts at `path`: the message of a fault of the computer, else
/// `fallback`.
fn file_error(path: &Path, error: &io::Error, fallback: impl FnOnce() -> ApiError) -> ApiError {
    match Fault::of_io(path, error) {
        Some(fault) => fault.error(),
        None => fallback(),
    }
}

/// The bytes of the regular file at `path`, up to the limit of a font file and one more.
/// `None` if the path is not a regular file. The open does not wait for the writer of a
/// pipe, and the type check runs on the open file (`docs/security.md`, "Files from
/// outside").
fn read_limited(path: &Path) -> ApiResult<Option<Vec<u8>>> {
    let unreadable = || ApiError::new(ErrorKind::Io, text!("core-font-unreadable"));
    let file =
        ryn_api::fs_open::read_no_wait(path).map_err(|e| file_error(path, &e, unreadable))?;
    let metadata = file
        .metadata()
        .map_err(|e| file_error(path, &e, unreadable))?;
    if !metadata.is_file() {
        return Ok(None);
    }
    let mut bytes = Vec::new();
    file.take(MAX_FONT_FILE + 1)
        .read_to_end(&mut bytes)
        .map_err(|e| file_error(path, &e, unreadable))?;
    Ok(Some(bytes))
}

/// The face files of the folder, sorted by name. Another file or a link does not count. A
/// missing folder in an app folder that is there has no files; a folder that does not read
/// gives the error of its fault.
fn face_files(paths: &Paths) -> ApiResult<Vec<PathBuf>> {
    let dir = paths.fonts_dir();
    let entries = match fs::read_dir(&dir) {
        Ok(entries) => entries,
        Err(e) => {
            return match Fault::of_io(&dir, &e) {
                Some(Fault::FileGone) => Ok(Vec::new()),
                _ => Err(ryn_host::config::io_error(&dir, e)),
            };
        }
    };
    let mut files: Vec<PathBuf> = entries
        .filter_map(Result::ok)
        .filter(|entry| entry.file_type().is_ok_and(|kind| kind.is_file()))
        .map(|entry| entry.path())
        .filter(|path| path.extension().is_some_and(|e| e == EXTENSION))
        .collect();
    files.sort();
    Ok(files)
}

/// The face in `path`: `None` if the file fails the check (it stays in the folder, and the
/// reader never sees it), an error if the file does not read.
fn read_stored_face(path: &Path) -> ApiResult<Option<FontFace>> {
    let Some(bytes) = read_limited(path)? else {
        return Ok(None);
    };
    Ok(read_faces(&bytes)
        .ok()
        .and_then(|faces| faces.into_iter().next()))
}

pub fn list(paths: &Paths) -> ApiResult<Vec<AddedFont>> {
    list_of(&face_files(paths)?)
}

/// The fonts of the face files `files`, a listing of the folder of fonts.
fn list_of(files: &[PathBuf]) -> ApiResult<Vec<AddedFont>> {
    let mut fonts: Vec<AddedFont> = Vec::new();
    // A face file that the disk cannot read (in use, no access) is an error: a font that
    // went missing from the list without a word would look removed.
    for file in files {
        let Some(face) = listed_face(file)? else {
            continue;
        };
        let id = family_id(&face.family);
        match fonts.iter_mut().find(|font| font.id == id) {
            Some(font) => font.faces.push(face.data),
            None => fonts.push(AddedFont {
                id,
                family: face.family,
                faces: vec![face.data],
            }),
        }
    }
    fonts.sort_by_key(|font| font.family.to_lowercase());
    Ok(fonts)
}

pub fn add(paths: &Paths, file: &Path) -> ApiResult<AddedFont> {
    let bytes = read_limited(file)?
        .ok_or_else(|| ApiError::invalid(ryn_formats::font::FontError::NotAFont.to_string()))?;
    let faces = read_faces(&bytes).map_err(|e| ApiError::invalid(e.to_string()))?;
    let family = faces
        .first()
        .map(|face| face.family.clone())
        .ok_or_else(|| ApiError::invalid(text!("core-font-damaged")))?;
    // Each family name of each face counts: a record can hide a family of the app, or
    // look like one (`docs/security.md`, "Files from outside").
    if let Some(reserved) = faces.iter().find_map(reserved_family) {
        return Err(ApiError::invalid(text!(
            "core-font-exists",
            family = reserved
        )));
    }
    if face_files(paths)?.len() + faces.len() > MAX_FILES {
        return Err(ApiError::invalid(text!("core-font-too-many")));
    }
    // The fonts folder is made in the app folder; a missing app folder is not made again.
    make_folder(&paths.fonts_dir())?;
    for face in &faces {
        let name = format!("{}.{EXTENSION}", ryn_hash::sha256_hex(&face.data));
        let target = paths.fonts_dir().join(name);
        if !ryn_api::fs_temp::holds(&target, &face.data) {
            replace_file(&target, &face.data)?;
        }
        // The face reads back, or the add fails with the fault of the read.
        if read_stored_face(&target)?.is_none() {
            return Err(ApiError::other(text!("core-font-not-kept")));
        }
    }
    let id = family_id(&family);
    list(paths)?
        .into_iter()
        .find(|font| font.id == id)
        .ok_or_else(|| ApiError::other(text!("core-font-not-kept")))
}

/// Removes each face of the font `id`. A face file that does not read stops the removal
/// with the fault of the read: the step does not say that it worked while a face stays. A
/// face file that another copy of the app removed first is removed already.
pub fn remove(paths: &Paths, id: u64) -> ApiResult<()> {
    remove_of(&face_files(paths)?, id)
}

/// Removes each face of the font `id` of the face files `files`, a listing of the folder of
/// fonts. If another copy of the app removed a listed face file, this removal syncs the
/// folder too before it says that it worked: the other copy can be between its unlink and
/// its sync.
fn remove_of(files: &[PathBuf], id: u64) -> ApiResult<()> {
    remove_of_with(
        files,
        id,
        ryn_api::fs_temp::remove,
        ryn_api::fs_temp::sync_folder_checked,
    )
}

/// [`remove_of`] with the unlink of a face file and the sync of the folder of fonts that
/// `unlink` and `sync` give.
fn remove_of_with(
    files: &[PathBuf],
    id: u64,
    unlink: impl Fn(&Path) -> io::Result<()>,
    sync: impl Fn(&Path) -> io::Result<()>,
) -> ApiResult<()> {
    let not_removed = || ApiError::new(ErrorKind::Io, text!("core-font-not-removed"));
    let mut removed_by_another: Option<&Path> = None;
    for file in files {
        let face = match read_stored_face(file) {
            Err(_) if removed_since_the_listing(file) => {
                removed_by_another = Some(file);
                continue;
            }
            face => face?,
        };
        if !face.is_some_and(|face| family_id(&face.family) == id) {
            continue;
        }
        match unlink(file) {
            Ok(()) => {}
            Err(e) if gone_already(file, &e) => removed_by_another = Some(file),
            Err(e) => return Err(file_error(file, &e, not_removed)),
        }
    }
    // The error of the sync is mapped against the face file: a folder of fonts that went
    // away gives `fault-folder-gone`, as the read does.
    if let Some(file) = removed_by_another
        && let Some(folder) = file.parent()
    {
        sync(folder).map_err(|e| file_error(file, &e, not_removed))?;
    }
    Ok(())
}

/// True if the unlink of the listed face file `file` failed with `error` because another
/// copy of the app removed the file first ([`removed_since_the_listing`]).
fn gone_already(file: &Path, error: &io::Error) -> bool {
    error.kind() == io::ErrorKind::NotFound && removed_since_the_listing(file)
}

/// The face of the listed face file `file` ([`read_stored_face`]). A file that another copy
/// of the app removed after the listing has no face: the font of that file is removed.
fn listed_face(file: &Path) -> ApiResult<Option<FontFace>> {
    match read_stored_face(file) {
        Err(_) if removed_since_the_listing(file) => Ok(None),
        face => face,
    }
}

/// True if the listed file `file` is not there while its folder is: another copy of the app
/// removed it. A folder that went away is a fault of the computer, not a removal.
fn removed_since_the_listing(file: &Path) -> bool {
    fs::symlink_metadata(file).is_err_and(|e| e.kind() == io::ErrorKind::NotFound)
        && file.parent().is_some_and(Path::is_dir)
}

#[cfg(test)]
#[path = "reader_fonts_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "reader_fonts_damaged_face_file_tests.rs"]
mod damaged_face_file_tests;
