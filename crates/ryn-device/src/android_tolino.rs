//! An Android Tolino: a Tolino of the Android line, firmware 1.x to 16.x. The device keeps
//! its library and its reading data in a database inside the device, where a computer
//! cannot reach it (the private note `tolino.md`).
//! Through the storage, Readwyn can send a book into `Books/` (a book of a
//! shelf into `Books/<shelf>/`), remove a book, and read the highlights and notes of
//! `notes.txt` ([`notes`]).
//!
//! Line A4 shows its storage over MTP only. `ryn-mtp` keeps a local mirror folder of that
//! storage; this code reads and writes the folder as a volume.
//!
//! A computer tells an Android Tolino by the folder `.tolino/`, or by the file
//! `.adobe-digital-editions/device.xml` whose `deviceClass` or `deviceName` is `tolino`. An
//! Android Tolino has no `.kobo/` folder: a Tolino with `.kobo/` is a Kobo-made Tolino
//! (firmware 5.x), which Readwyn syncs as a Kobo.

use std::path::{Path, PathBuf};

use crate::DeviceError;
use crate::files::FileFinder;

#[path = "android_tolino_notes.rs"]
pub mod notes;

/// The source of a highlight from an Android Tolino in the library.
pub const DEVICE_KIND: &str = "tolino";

/// The key of the Android Tolino with the ID `id` in the log: `tolino:<id>`.
pub fn device_key(id: &str) -> String {
    // Not UI text: the key of a device in the log.
    format!("tolino:{id}")
}

/// The folder of the books that a computer adds.
// Not UI text: the name of a folder of the device.
pub const BOOKS: &str = "Books";

/// The folder of the app of the device, a sign of an Android Tolino.
// Not UI text: the name of a folder of the device.
pub const APP_FOLDER: &str = ".tolino";

/// The Adobe description of the device.
// Not UI text: the path of a file of the device.
const DEVICE_XML: &str = ".adobe-digital-editions/device.xml";

/// The files that the sync reads in full, besides the books and the files of calibre.
pub const SYNC_FILES: [&str; 2] = [DEVICE_XML, notes::NOTES];

/// The extensions of the books that a send writes and that the list of the books reads:
/// the types that the device takes, without the tickets of a shop (`acsm`, `lcpl`).
// Not UI text: the extensions of the files of the device.
pub const BOOK_EXTENSIONS: [&str; 3] = ["epub", "pdf", "txt"];

/// The folders of the storage that the device searches with their subfolders, besides the
/// root, which it searches without them. The folders of the app (`.tolino/`) hold the books
/// of the shop, which are no files of the user.
// Not UI text: the names of folders of the device.
const SEARCHED: [&str; 3] = [BOOKS, "Downloads", "Digital Editions"];

/// The first firmware that makes a collection of a subfolder of `Books/`.
const FIRST_SHELF_FIRMWARE: [u32; 3] = [1, 8, 2];

/// The most bytes that the app reads of `notes.txt`. The file only grows; years of reading
/// give some hundred kilobytes.
const MAX_NOTES: u64 = 32 * 1024 * 1024;

/// The most bytes that the app reads of `device.xml`. The file is a short Adobe device
/// description.
const MAX_DEVICE_XML: u64 = 64 * 1024;

/// An Android Tolino at its mount point.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AndroidTolino {
    pub mount: PathBuf,
    /// The volume name, for example `tolino`.
    pub name: String,
    /// The firmware version of `device.xml`, for example `16.2.2`.
    pub firmware: Option<String>,
}

/// What `device.xml` tells: whether it describes a Tolino, and its firmware version.
struct DeviceXml {
    tolino: bool,
    firmware: Option<String>,
}

/// True if the folder `mount` is the storage of an Android Tolino: it has no `.kobo/`,
/// and it has `.tolino/` or a `device.xml` that describes a Tolino.
pub fn is_android_tolino(mount: &Path) -> bool {
    if mount.join(".kobo").exists() {
        return false;
    }
    mount.join(APP_FOLDER).is_dir() || device_xml(mount).is_some_and(|xml| xml.tolino)
}

/// Every Android Tolino under the folders of `mount_roots`, by mount point.
pub fn detect_in(mount_roots: &[PathBuf]) -> Vec<AndroidTolino> {
    let mut found: Vec<AndroidTolino> = mount_roots
        .iter()
        .filter_map(|root| std::fs::read_dir(root).ok())
        .flat_map(|entries| entries.filter_map(|e| e.ok()).map(|e| e.path()))
        .filter_map(|mount| AndroidTolino::at(&mount))
        .collect();
    found.sort_by(|a, b| a.mount.cmp(&b.mount));
    found
}

impl AndroidTolino {
    /// The Android Tolino at `mount`, if the folder is one ([`is_android_tolino`]).
    pub fn at(mount: &Path) -> Option<AndroidTolino> {
        is_android_tolino(mount).then(|| AndroidTolino {
            name: mount
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                // Not UI text: the volume name of the device.
                .unwrap_or_else(|| "tolino".to_owned()),
            firmware: device_xml(mount)
                .filter(|xml| xml.tolino)
                .and_then(|xml| xml.firmware),
            mount: mount.to_owned(),
        })
    }

    /// The ID of `.readwyn/device-id`. The device does not add a file of a folder whose
    /// name starts with a dot, it adds no file without the extension of a book, and
    /// `.readwyn/` is no folder that the device searches (`SEARCHED`), so the file is
    /// never a book of its library.
    pub fn device_id(&self) -> Option<String> {
        crate::identity::read_device_id(&self.mount)
    }

    pub fn write_device_id(&self, id: &str) -> Result<(), DeviceError> {
        crate::identity::write_device_id_at(&self.mount, id)
    }

    pub fn space(&self) -> Option<crate::facts::Space> {
        crate::facts::space(&self.mount)
    }

    /// True if the firmware makes a collection of the folder of a book in `Books/`: from
    /// 1.8.2. `None` if the firmware is not known.
    pub fn takes_shelves(&self) -> Option<bool> {
        let version: Vec<u32> = self
            .firmware
            .as_deref()?
            .split('.')
            .map(|part| part.trim().parse().ok())
            .collect::<Option<_>>()?;
        Some(version.as_slice() >= FIRST_SHELF_FIRMWARE.as_slice())
    }

    /// The books on the storage: each file with the extension of a book
    /// ([`BOOK_EXTENSIONS`]) directly in the root (not `notes.txt`), or in a searched folder
    /// ([`SEARCHED`]) or a subfolder of it. A folder whose name starts with `.` or `$`, a
    /// file whose name starts with `.`, and a symbolic link are skipped, as the device skips
    /// them. The paths are relative to the mount, in NFC, sorted.
    pub fn book_paths(&self) -> Vec<String> {
        let searched = |folder: &str| {
            let top = folder.split('/').next().unwrap_or(folder);
            SEARCHED.iter().any(|s| s.eq_ignore_ascii_case(top))
                && !folder
                    .split('/')
                    .any(|part| part.starts_with('.') || part.starts_with('$'))
        };
        crate::files::files_below(&self.mount, &searched)
            .into_iter()
            .filter(|path| {
                let name = path.rsplit('/').next().unwrap_or(path);
                !name.starts_with('.')
                    && !path.eq_ignore_ascii_case(notes::NOTES)
                    && is_book_name(name)
            })
            .collect()
    }

    /// The entries of `notes.txt`. A missing file gives none. A file over [`MAX_NOTES`] or a
    /// link counts as no file. A read that fails is the error: a sync never takes the
    /// entries as gone.
    pub fn notes_checked(&self) -> Result<notes::Notes, DeviceError> {
        let path = self.mount.join(notes::NOTES);
        let bytes = crate::files::read_device_file_checked(&path, MAX_NOTES)
            .map_err(crate::io_error(&path))?;
        Ok(bytes
            .map(|bytes| notes::parse(&String::from_utf8_lossy(&bytes)))
            .unwrap_or_default())
    }

    /// The file of the device path `key` for a write or a removal, as the FAT volume finds
    /// it ([`FileFinder::found`]). A key that leaves the device, or a `card:` key, gives
    /// `None`. A folder of the path that does not read is the error.
    pub fn file_of_checked_with(
        &self,
        key: &str,
        finder: &mut FileFinder,
    ) -> Result<Option<PathBuf>, DeviceError> {
        if key.starts_with("card:") || !crate::files::is_device_path(key) {
            return Ok(None);
        }
        match finder.found(&self.mount, key) {
            Ok(file) => Ok(Some(file)),
            Err(error @ DeviceError::Io { .. }) => Err(error),
            Err(_) => Ok(None),
        }
    }

    /// The file of the book at `path`, through `finder`.
    pub fn find_book_file(&self, path: &str, finder: &mut FileFinder) -> Option<PathBuf> {
        finder.find(&self.mount, path)
    }

    /// Writes `bytes` as the book at `relative`, a path in `Books/`. `false` if a regular
    /// file with the same bytes is there: the send writes nothing. The write goes to a
    /// temporary name beside the book, then a rename puts it in place
    /// ([`crate::files::write_through`]), so the device never holds a part of a book under
    /// its real name. `finder` learns the file.
    pub fn write_book_with(
        &self,
        bytes: &[u8],
        relative: &str,
        finder: &mut FileFinder,
    ) -> Result<bool, DeviceError> {
        let target = self
            .file_of_checked_with(relative, finder)?
            .filter(|_| is_books_path(relative))
            // Not UI text: an error for developers: the app writes only safe paths on the device.
            .ok_or_else(|| DeviceError::Invalid(format!("`{relative}` is not a book path")))?;
        // The same content: a regular file of the same length and the same bytes.
        if crate::files::read_device_file(&target, bytes.len() as u64).as_deref() == Some(bytes) {
            return Ok(false);
        }
        let _write = crate::facts::begin_write(&self.mount);
        let parent = target
            .parent()
            .expect("a book path has the folder Books above its file");
        std::fs::create_dir_all(parent).map_err(crate::io_error(parent))?;
        // The temporary name holds the ID of the process: a write that stops leaves a file
        // that the next start of the app removes (`crate::files::sweep_device`).
        let temp = crate::files::temp_file_of(&target);
        crate::files::write_through(&temp, &target, |file| {
            std::io::Write::write_all(file, bytes)
        })?;
        finder.learn(&self.mount, &target);
        Ok(true)
    }

    /// Deletes the book file at the device path `key`, and syncs its folder: the removal
    /// reaches the disk before the library records it. The device keeps the reading state
    /// of the book in its database; it comes back if the file comes back at the same path.
    /// The device removes the book from its list when it looks for books after the computer
    /// lets it go. `false` if no file is there. A path through a symbolic link, or out of
    /// the device, deletes nothing.
    pub fn remove_book(&self, key: &str) -> Result<bool, DeviceError> {
        let Some(file) = self.file_of_checked_with(key, &mut FileFinder::new())? else {
            return Ok(false);
        };
        if !file.is_file() {
            return Ok(false);
        }
        let _write = crate::facts::begin_write(&self.mount);
        ryn_api::fs_temp::remove(&file).map_err(crate::io_error(&file))?;
        Ok(true)
    }
}

/// True if the file name `name` has the extension of a book ([`BOOK_EXTENSIONS`]), in any
/// letter case.
pub fn is_book_name(name: &str) -> bool {
    Path::new(name)
        .extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| BOOK_EXTENSIONS.contains(&e.to_ascii_lowercase().as_str()))
}

/// True if `relative` is a path below `Books/`, in any letter case: a send writes only
/// there.
pub fn is_books_path(relative: &str) -> bool {
    relative
        .split_once('/')
        .is_some_and(|(top, rest)| top.eq_ignore_ascii_case(BOOKS) && !rest.is_empty())
}

/// The folder of a shelf in `Books/`: the name of the shelf under the rules of a file name
/// of the device ([`crate::files::sanitize_component`]), without the dots, the `$`, and the
/// spaces at its start: the device skips a folder whose name starts with `.` or `$`. `None`
/// for a name that gives no folder of a collection: an empty name, and `Books` and
/// `Preinstalled`, which make no collection.
pub fn shelf_folder(shelf: &str) -> Option<String> {
    let shelf = shelf.trim_start_matches(['.', '$', ' ']).trim();
    if shelf.is_empty() {
        return None;
    }
    let name = crate::files::sanitize_component(shelf);
    let name = name.trim_start_matches(['.', '$', ' ']).to_owned();
    // Not UI text: the folders of the device that make no collection.
    let plain = [BOOKS, "Preinstalled"];
    (!name.is_empty() && !plain.iter().any(|p| p.eq_ignore_ascii_case(&name))).then_some(name)
}

/// The path of a sent book: `Books/<first author> - <title>.<extension>`, or
/// `Books/<shelf folder>/<first author> - <title>.<extension>` for a book of a shelf. The
/// name follows the rules of a sent file of every device
/// ([`crate::files::sanitize_component`]).
pub fn device_path(
    title: &str,
    authors: &[String],
    extension: &str,
    shelf: Option<&str>,
) -> String {
    // Not UI text: the name of a book without an author.
    let author = authors.first().map(String::as_str).unwrap_or("Unknown");
    let name = crate::files::sanitize_component(&format!("{author} - {title}"));
    match shelf {
        Some(folder) => format!("{BOOKS}/{folder}/{name}.{extension}"),
        None => format!("{BOOKS}/{name}.{extension}"),
    }
}

/// Reads `.adobe-digital-editions/device.xml` of `mount`. `None` if the file is missing,
/// is no plain file, is larger than [`MAX_DEVICE_XML`], or is no XML.
fn device_xml(mount: &Path) -> Option<DeviceXml> {
    let path = mount.join(DEVICE_XML);
    // A link, a pipe, or a larger file is no description (`crate::files::read_device_file`).
    let bytes = crate::files::read_device_file(&path, MAX_DEVICE_XML)?;
    let text = String::from_utf8(bytes).ok()?;
    parse_device_xml(&text)
}

/// The Adobe device description: `deviceClass` or `deviceName` is `tolino` on a Tolino, and
/// the attribute `value` of `version` is the firmware version. The names match without
/// their namespace.
fn parse_device_xml(text: &str) -> Option<DeviceXml> {
    let doc = roxmltree::Document::parse(text).ok()?;
    let element = |name: &str| {
        doc.descendants()
            .find(|node| node.is_element() && node.tag_name().name() == name)
    };
    // Not UI text: the element names and the device class of the Adobe description.
    let tolino = ["deviceClass", "deviceName"].iter().any(|name| {
        element(name)
            .and_then(|node| node.text())
            .is_some_and(|value| value.trim().eq_ignore_ascii_case("tolino"))
    });
    let firmware = element("version")
        .and_then(|node| node.attribute("value"))
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_owned);
    Some(DeviceXml { tolino, firmware })
}

#[cfg(test)]
#[path = "android_tolino_tests.rs"]
mod tests;
