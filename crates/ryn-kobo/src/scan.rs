//! Readwyn writes nothing to the device database while a book file has no row, so a file that the
//! Kobo never imports must not count: it would block every write.

use std::path::Path;

use ryn_device::DeviceError;
use ryn_device::files::{files_below, files_below_checked};

// Not UI text: the names of the folders of the firmware.
const DATA_FOLDERS: [&str; 17] = [
    "articles",
    "certificates",
    "dict",
    "images",
    "kepub",
    "screensaver",
    "slideshow",
    "webcache",
    "webstorage",
    "sunpinyin",
    "assets",
    "iink",
    "markups",
    "eLabel",
    "cookies",
    "rendering",
    "KoboCloud",
];

// Not UI text: the names of the folders of other systems.
const SYSTEM_FOLDERS: [&str; 7] = [
    ".add",
    ".fseventsd",
    ".Spotlight-V100",
    ".Trash",
    ".Trashes",
    "$RECYCLE.BIN",
    // Windows can refuse to read it, and it holds no book.
    "System Volume Information",
];

/// Only the types that every firmware from 3.19 to 6.0 imports: some firmware leaves out `.prc`,
/// `.azw`, and images of comics.
// Not UI text: the extensions of book files.
const BOOK_ENDINGS: [&str; 11] = [
    ".epub",
    ".pdf",
    ".mobi",
    ".cbz",
    ".cbr",
    ".txt",
    ".html",
    ".htm",
    ".rtf",
    ".fb2",
    ".kepub.epub",
];

// Not UI text: the extensions of book files.
pub(crate) const CONVERTED_ENDINGS: [&str; 5] = [".txt", ".html", ".htm", ".rtf", ".fb2"];

fn scans(relative: &str, on_card: bool) -> bool {
    let data_root = if on_card { "koboExtStorage/" } else { ".kobo/" };
    if let Some(name) = relative.strip_prefix(data_root)
        && DATA_FOLDERS.contains(&name)
    {
        return false;
    }
    if SYSTEM_FOLDERS.contains(&relative) || is_trash_folder(relative) {
        return false;
    }
    if relative.contains(".kobo-images") {
        return false;
    }
    if on_card && relative.starts_with("trash") {
        return false;
    }
    if let Some((parent, _)) = relative.rsplit_once('/')
        // Not UI text: the name of a folder of the firmware.
        && (parent == "Digital Editions" || parent.ends_with("/Digital Editions"))
    {
        return false;
    }
    true
}

fn is_trash_folder(relative: &str) -> bool {
    relative
        .strip_prefix(".Trash-")
        .is_some_and(|rest| !rest.is_empty() && rest.chars().all(|c| c.is_ascii_digit()))
}

pub(crate) fn takes(relative: &str) -> bool {
    let name = relative.rsplit('/').next().unwrap_or(relative);
    if name.starts_with('.') {
        return false;
    }
    let path = format!("/{}", relative.to_lowercase());
    if ["/cover.", "/thumb.", "/folder."]
        .iter()
        .any(|part| path.contains(part))
    {
        return false;
    }
    BOOK_ENDINGS.iter().any(|ending| path.ends_with(ending))
}

pub(crate) fn book_files(root: &Path, on_card: bool) -> Vec<String> {
    let mut files = files_below(root, &|folder| scans(folder, on_card));
    files.retain(|file| takes(file));
    files
}

pub(crate) fn book_files_checked(root: &Path, on_card: bool) -> Result<Vec<String>, DeviceError> {
    let mut files = files_below_checked(root, &|folder| scans(folder, on_card))?;
    files.retain(|file| takes(file));
    Ok(files)
}

pub(crate) fn converted_stem(relative: &str) -> Option<String> {
    let lower = relative.to_lowercase();
    CONVERTED_ENDINGS
        .iter()
        .find(|ending| lower.ends_with(*ending))
        .map(|ending| lower[..lower.len() - ending.len()].to_owned())
}

#[cfg(test)]
#[path = "scan_tests.rs"]
mod tests;
