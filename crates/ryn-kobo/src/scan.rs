//! The files that the Kobo imports as books when it leaves USB mode (the private note
//! `kobo-import-and-files.md`). Readwyn writes nothing to the device database while a book
//! file has no row ([`crate::write`]), so a file that the Kobo never imports must not
//! count: it would block every write.
//!
//! - The scan goes into every folder, also a folder whose name starts with a dot, and
//!   follows no symbolic link. It skips these folders: the data folders under `.kobo/` (on
//!   the card `koboExtStorage/`), `.add` and the folders of other systems at the root,
//!   every path with `.kobo-images`, on the card every path that starts with `trash`, and
//!   the subfolders of a folder `Digital Editions`.
//! - It skips a file whose name starts with a dot, and a file whose path has `/cover.`,
//!   `/thumb.`, or `/folder.`.
//! - Readwyn counts only the book types that every firmware from 3.19 to 6.0 imports. A
//!   type that some firmware leaves out (`.prc`, `.azw`, images of comics) does not
//!   count.

use std::path::Path;

use ryn_device::files::files_below;

/// The data folders of the firmware under `.kobo/` on the internal storage and under
/// `koboExtStorage/` on the card. The firmware scans none of them.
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

/// The folders of other systems at the root of a storage.
// Not UI text: the names of the folders of other systems.
const SYSTEM_FOLDERS: [&str; 6] = [
    ".add",
    ".fseventsd",
    ".Spotlight-V100",
    ".Trash",
    ".Trashes",
    "$RECYCLE.BIN",
];

/// The endings of the book files that every firmware from 3.19 to 6.0 imports, in lower
/// case. `.kepub.epub` ends in `.epub`.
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

/// The types whose row can belong to a converted file: the device compares the path
/// without the extension.
// Not UI text: the extensions of book files.
pub(crate) const CONVERTED_ENDINGS: [&str; 5] = [".txt", ".html", ".htm", ".rtf", ".fb2"];

/// True if the firmware scans the folder at `relative` (a `/`-separated path from the
/// root of the storage).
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
    // The files of a folder `Digital Editions` count, its subfolders not.
    if let Some((parent, _)) = relative.rsplit_once('/')
        // Not UI text: the name of a folder of the firmware.
        && (parent == "Digital Editions" || parent.ends_with("/Digital Editions"))
    {
        return false;
    }
    true
}

/// `.Trash-` and digits: the trash of a Linux desktop.
fn is_trash_folder(relative: &str) -> bool {
    relative
        .strip_prefix(".Trash-")
        .is_some_and(|rest| !rest.is_empty() && rest.chars().all(|c| c.is_ascii_digit()))
}

/// True if the firmware imports the file at `relative` as a book.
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

/// The book files that the Kobo imports from the storage at `root`: the internal storage,
/// or the card if `on_card`. Each is a `/`-separated path from the root, in NFC.
pub(crate) fn book_files(root: &Path, on_card: bool) -> Vec<String> {
    files_below(root, &|folder| scans(folder, on_card))
        .into_iter()
        .filter(|file| takes(file))
        .collect()
}

/// The path without its last extension, in lower case, for a file of the types of
/// [`CONVERTED_ENDINGS`]; `None` for another file.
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
