use ryn_text::text;
use std::fs;
use std::io::{self, Read};
use std::path::{Path, PathBuf};

use ryn_api::fault::Fault;
use ryn_api::{AddedFont, ApiError, ApiResult, ErrorKind, FontAdd, StoredFonts};
use ryn_formats::font::{FontFace, MAX_FONT_FILE, read_faces, reserved_family, system_family};
use ryn_host::config::{Paths, make_folder, replace_file};

const EXTENSION: &str = "font";
/// The most face files that the folder keeps.
const MAX_FILES: usize = 500;

fn family_id(family: &str) -> u64 {
    let hash = ryn_hash::sha256_hex(family.to_lowercase().as_bytes());
    u64::from_str_radix(&hash[..16], 16).unwrap_or_default()
}

fn file_error(path: &Path, error: &io::Error, fallback: impl FnOnce() -> ApiError) -> ApiError {
    match Fault::of_io(path, error) {
        Some(fault) => fault.error(),
        None => fallback(),
    }
}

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

fn read_stored_face(path: &Path) -> ApiResult<Option<FontFace>> {
    let Some(bytes) = read_limited(path)? else {
        return Ok(None);
    };
    Ok(read_faces(&bytes)
        .ok()
        .and_then(|faces| faces.into_iter().next()))
}

pub fn list(paths: &Paths) -> ApiResult<StoredFonts> {
    Ok(list_of(&face_files(paths)?))
}

fn list_of(files: &[PathBuf]) -> StoredFonts {
    let mut fonts: Vec<AddedFont> = Vec::new();
    let mut fault = None;
    for file in files {
        let face = match listed_face(file) {
            Ok(Some(face)) => face,
            Ok(None) => continue,
            Err(error) => {
                fault.get_or_insert(error);
                continue;
            }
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
    StoredFonts { fonts, fault }
}

pub fn add(paths: &Paths, file: &Path) -> ApiResult<FontAdd> {
    let bytes = read_limited(file)?
        .ok_or_else(|| ApiError::invalid(ryn_formats::font::FontError::NotAFont.to_string()))?;
    let faces = read_faces(&bytes).map_err(|e| ApiError::invalid(e.to_string()))?;
    let family = faces
        .first()
        .map(|face| face.family.clone())
        .ok_or_else(|| ApiError::invalid(text!("core-font-damaged")))?;
    if let Some(reserved) = faces.iter().find_map(reserved_family) {
        return Err(ApiError::invalid(text!(
            "core-font-exists",
            family = reserved
        )));
    }
    if face_files(paths)?.len() + faces.len() > MAX_FILES {
        return Err(ApiError::invalid(text!("core-font-too-many")));
    }
    make_folder(&paths.fonts_dir())?;
    let mut own = Vec::new();
    let mut new_files = Vec::new();
    for face in &faces {
        let name = format!("{}.{EXTENSION}", ryn_hash::sha256_hex(&face.data));
        let target = paths.fonts_dir().join(name);
        if fs::symlink_metadata(&target).is_err_and(|e| e.kind() == io::ErrorKind::NotFound) {
            new_files.push(target.clone());
        }
        if !ryn_api::fs_temp::holds(&target, &face.data) {
            replace_file(&target, &face.data)?;
        }
        match read_stored_face(&target)? {
            Some(face) => own.push(face.data),
            None => return Err(ApiError::other(text!("core-font-not-kept"))),
        }
    }
    let id = family_id(&family);
    let stored = list(paths)?.fonts.into_iter().find(|font| font.id == id);
    let mut other_faces = stored.map(|font| font.faces).unwrap_or_default();
    other_faces.retain(|face| !own.contains(face));
    Ok(FontAdd {
        font: AddedFont {
            id,
            family,
            faces: own,
        },
        other_faces,
        new_files,
        system_family: faces.iter().find_map(system_family),
    })
}

pub fn remove(paths: &Paths, id: u64, only: Option<&[PathBuf]>) -> ApiResult<()> {
    let mut files = face_files(paths)?;
    files.retain(|file| only.is_none_or(|only| only.contains(file)));
    remove_of(&files, id)
}

/// If another copy of the app removed a face file, sync the folder too: the other copy can be
/// between its unlink and its sync.
fn remove_of(files: &[PathBuf], id: u64) -> ApiResult<()> {
    remove_of_with(
        files,
        id,
        ryn_api::fs_temp::remove,
        ryn_api::fs_temp::sync_folder_checked,
    )
}

fn remove_of_with(
    files: &[PathBuf],
    id: u64,
    unlink: impl Fn(&Path) -> io::Result<()>,
    sync: impl Fn(&Path) -> io::Result<()>,
) -> ApiResult<()> {
    let not_removed = || {
        ApiError::new(ErrorKind::Io, text!("core-font-not-removed"))
            .marked(ryn_api::ErrorMark::SaysWhatFailed)
    };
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
    if let Some(file) = removed_by_another
        && let Some(folder) = file.parent()
    {
        sync(folder).map_err(|e| file_error(file, &e, not_removed))?;
    }
    Ok(())
}

fn gone_already(file: &Path, error: &io::Error) -> bool {
    error.kind() == io::ErrorKind::NotFound && removed_since_the_listing(file)
}

fn listed_face(file: &Path) -> ApiResult<Option<FontFace>> {
    match read_stored_face(file) {
        Err(_) if removed_since_the_listing(file) => Ok(None),
        face => face,
    }
}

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
