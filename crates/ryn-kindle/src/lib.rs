//! Kindle device support. `docs/devices/kindle.md` gives the rules.
//!
//! A Kindle appears as a mounted folder with `documents/` and `system/`. Its books are
//! files in `documents/`. It has no database: it keeps the reading state of each book in
//! a file beside the book. Kindles of firmware 1 to 4 (the classic models) keep an `.mbp`
//! file ([`mbp`]). Kindles of firmware 5 and later keep KRDS files in a `.sdr` folder
//! ([`krds`]) and My Words in `system/vocabulary/vocab.db` ([`vocab`]).
//!
//! The parts that every e-reader shares (the identity, the marks of writes, the plan of
//! a sync, calibre's files, and the matching of books) come from `ryn-device`.

#![cfg_attr(not(test), warn(clippy::unwrap_used))]

use ryn_text::text;
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};

use ryn_api::{AnnotationKind, DeviceFeature, Timestamp, UnavailableFeature};
use ryn_device::calibre::{CalibreEntry, CalibreIndex};
use ryn_device::files::{Beside, FatFolders, FileFinder, Owner};
use ryn_device::{DeviceAnnotation, DeviceBook, DeviceError, nfc};

pub mod capture;
pub mod clippings;
pub mod collections;
pub mod header;
pub mod krds;
pub mod mbp;
pub mod vocab;
pub mod write;

pub const DEVICE_KIND: &str = "kindle";

/// The key that log records use for the Kindle with this ID: `kindle:<uuid>`, with the ID
/// of `.readwyn/device-id` (`ryn_device::identity`). A Kindle indexes `documents/` only, so
/// the folder `.readwyn` never shows as a book.
pub fn device_key(id: &str) -> String {
    // Not UI text: the key of a device.
    format!("kindle:{id}")
}

#[derive(Debug, thiserror::Error)]
pub enum KindleError {
    #[error("{path}: {source}")]
    Io {
        path: PathBuf,
        source: std::io::Error,
    },
    #[error("{0}")]
    Invalid(String),
    #[error("cannot read the Kindle's words: {0}")]
    Database(#[from] rusqlite::Error),
    /// A fault of this computer in the copy of `vocab.db` on this computer: a full disk, a
    /// disk error (`ryn_device::database::ReadError`). Never a fault of the Kindle.
    #[error("{}", .0.message())]
    Computer(ryn_api::fault::Fault),
}

impl KindleError {
    /// The fault of the computer that gave this error, if one did: the e-reader left, its
    /// disk became read-only or full (`docs/storage.md`, "Faults of the computer"). An error
    /// of SQLite of `vocab.db` is a fault of the e-reader, but a link in its path is not.
    pub fn fault(&self) -> Option<ryn_api::fault::Fault> {
        match self {
            KindleError::Io { source, .. } => ryn_api::fault::Fault::of_device_io(source),
            KindleError::Database(rusqlite::Error::SqliteFailure(error, _)) => {
                use rusqlite::ErrorCode;
                use ryn_api::fault::Fault;
                // A link in the path that came after the check of the links (`read_words` checks
                // the real path of the mount, so a linked folder above the device is no link of
                // the device): SQLite opens no link. It is a link, not a disk that fails, and the
                // sync leaves out My Words.
                if error.extended_code == rusqlite::ffi::SQLITE_CANTOPEN_SYMLINK {
                    return None;
                }
                match error.code {
                    ErrorCode::DiskFull => Some(Fault::DiskFull),
                    ErrorCode::SystemIoFailure | ErrorCode::CannotOpen => Some(Fault::DeviceGone),
                    ErrorCode::ReadOnly | ErrorCode::PermissionDenied => {
                        Some(Fault::DeviceReadOnly)
                    }
                    ErrorCode::OutOfMemory => Some(Fault::LowMemory),
                    _ => None,
                }
            }
            KindleError::Computer(fault) => Some(*fault),
            _ => None,
        }
    }
}

/// The errors of a read of `vocab.db` (`vocab::read_words`). A copied `-journal` file that
/// names a super-journal is a database that does not read: the sync leaves out My Words
/// with a note. An error of the copy on this computer is a fault of this computer
/// ([`KindleError::Computer`]) if it tells one.
impl ryn_device::database::ReadError for KindleError {
    fn refused() -> KindleError {
        KindleError::Invalid(
            // Not UI text: an error of the device file, for developers.
            "the -journal file of vocab.db names a super-journal".to_owned(),
        )
    }

    fn of_copy(error: rusqlite::Error) -> KindleError {
        let fault = match &error {
            rusqlite::Error::SqliteFailure(failure, _) => {
                ryn_api::fault::Fault::of_sqlite(failure.extended_code)
            }
            _ => None,
        };
        fault.map_or(KindleError::Database(error), KindleError::Computer)
    }

    fn of_copy_file(path: &Path, error: std::io::Error) -> KindleError {
        match ryn_device::mac_fault(path, &error) {
            Some(fault) => KindleError::Computer(fault),
            None => KindleError::from(ryn_device::mac_error(path)(error)),
        }
    }
}

impl From<DeviceError> for KindleError {
    fn from(error: DeviceError) -> KindleError {
        match error {
            DeviceError::Io { path, source } => KindleError::Io { path, source },
            DeviceError::Invalid(reason) => KindleError::Invalid(reason),
        }
    }
}

fn io_error(path: &Path) -> impl FnOnce(std::io::Error) -> KindleError + '_ {
    move |source| KindleError::Io {
        path: path.to_owned(),
        source,
    }
}

/// Which files a Kindle keeps its reading state in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Generation {
    /// Firmware 1 to 4: an `.mbp` file beside each book.
    Classic,
    /// Firmware 5 and later: KRDS files in a `.sdr` folder beside each book.
    Modern,
    /// A Kindle without a sign of either: it has opened no book yet.
    Unknown,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KindleDevice {
    pub mount: PathBuf,
    /// The volume name, for example `Kindle`.
    pub name: String,
    pub generation: Generation,
}

pub const DOCUMENTS: &str = "documents";

/// The files of `system/` that the sync reads. A copy of the Kindle for the server of another
/// computer (`ryn-client`) and the mirror of an MTP Kindle (`ryn-mtp`) hold each of them that
/// the device shows.
pub const SYNC_SYSTEM_FILES: [&str; 7] = [
    "system/version.txt",
    "system/userannotlog",
    "system/collections.json",
    "system/vocabulary/vocab.db",
    "system/vocabulary/vocab.db-wal",
    "system/vocabulary/vocab.db-shm",
    // The hot journal of a write that stopped: without it, the database file of the copy
    // holds pages that the Kindle did not commit.
    "system/vocabulary/vocab.db-journal",
];

/// The folder of the reader of the firmware of a classic Kindle: a sign of the firmware.
pub const BOOKLET_READER: &str = "system/com.amazon.ebook.booklet.reader";

/// The folder of the covers that the firmware shows: a sign of a Kindle of firmware 5.
pub const THUMBNAILS: &str = "system/thumbnails";

/// The folder of the active content of a classic Kindle: a sign of the firmware.
pub const ACTIVE_CONTENT: &str = ".active-content-data";

/// The folders that are a sign of the firmware ([`is_kindle`], [`generation`]) and that
/// hold no file that the sync reads. A copy of the Kindle for the server of another
/// computer (`ryn-client`) holds each of them that the device shows as an empty folder.
pub const SIGN_FOLDERS: [&str; 3] = [BOOKLET_READER, ACTIVE_CONTENT, THUMBNAILS];

/// The extensions of the book files: the extensions that the catalogue of firmware 5
/// indexes as books (the private note `kindle-files-and-connection.md`). MOBI 7 (`mobi`,
/// `azw`, `prc`), KF8 (`azw3`), KFX (`kfx`, `azw8`, `yj`), Topaz (`azw1`, `tpz`), PDF, and
/// plain text. A periodical feed (`pobi`) and active content (`azw2`) are not books.
pub const BOOK_EXTENSIONS: [&str; 11] = [
    "mobi", "azw", "azw3", "kfx", "azw8", "yj", "prc", "azw1", "tpz", "pdf", "txt",
];

/// The largest `documents/My Clippings.txt` that Readwyn reads. A real file of years of
/// reading, 4,126 clippings, has 1.6 MB (a private file of the tests). A larger file is not
/// read, so that a crafted file or a link to `/dev/zero` cannot use up the memory
/// (`docs/security.md`).
pub const MAX_CLIPPINGS_FILE: u64 = 64 * 1024 * 1024;

/// The largest `system/version.txt` that Readwyn reads. The real file holds one line.
const MAX_VERSION_FILE: u64 = 64 * 1024;

/// The largest reading-state file beside a book that Readwyn reads: an `.mbp` file or a
/// KRDS file of a `.sdr` folder. Real files have a few kilobytes
/// (`crates/ryn-kindle/tests/real/`); a file of thousands of annotations stays far below
/// this (`docs/security.md`).
pub const MAX_STATE_FILE: u64 = 16 * 1024 * 1024;

/// The deepest folder under `documents/` that a walk of the books enters. A Kindle keeps
/// its books one or two folders deep (`documents/` and a `.sdr` folder or a folder of
/// calibre). The limit ends a walk of a damaged file system whose folders form a loop
/// (`docs/security.md`).
pub const MAX_WALK_DEPTH: usize = 64;

/// The most folders that a walk of `documents/` visits. A Kindle has about one `.sdr`
/// folder for each book; the largest library that Readwyn measures has 60,000 books
/// (`docs/engine/performance-targets.md`). The limit ends a walk of a damaged or crafted
/// file system in bounded time and memory (`docs/security.md`).
pub const MAX_WALK_FOLDERS: usize = 200_000;

/// The bytes of the file at `path`, if it is a regular file (not a symbolic link, a
/// folder, a FIFO, or a device) of at most `limit` bytes. A file of the device can be
/// any of these on a crafted volume: a FIFO blocks a read for ever, and `/dev/zero`
/// never ends (`docs/security.md`). The read is `ryn_device::files::read_device_file`: it opens
/// with `O_NOFOLLOW | O_NONBLOCK` and checks the open handle, so a path that changes to
/// a link or a FIFO between a check and the open cannot block or redirect the read.
pub(crate) fn read_limited(path: &Path, limit: u64) -> Option<Vec<u8>> {
    ryn_device::files::read_device_file(path, limit)
}

/// As [`read_limited`], but a fault of the disk is an error, not "no file"
/// (`ryn_device::files::read_device_file_checked`). A sync reads the e-reader with it: a
/// plan from a file that the disk could not read would take the file as empty
/// (`docs/devices/kindle.md`, "A sync that stops").
pub(crate) fn read_checked(path: &Path, limit: u64) -> Result<Option<Vec<u8>>, KindleError> {
    ryn_device::files::read_device_file_checked(path, limit).map_err(io_error(path))
}

/// True if a regular file is at `path`, not a symbolic link or a folder. A state file that
/// [`read_checked`] gives no bytes of, or whose bytes do not parse, is then damaged or too
/// large, not missing.
pub(crate) fn is_regular_file(path: &Path) -> bool {
    fs::symlink_metadata(path).is_ok_and(|m| m.is_file())
}

/// The answer to the error `error` of a read of the e-reader where a file that is not there
/// or not of the right kind counts as no data: a fault of the disk
/// (`ryn_api::fault::Fault::of_device_io`) is the error; a missing file, a file that ends
/// early, and another error are no data.
pub(crate) fn no_data<T>(error: std::io::Error) -> std::io::Result<Option<T>> {
    match error.kind() {
        std::io::ErrorKind::NotFound | std::io::ErrorKind::UnexpectedEof => Ok(None),
        _ if ryn_api::fault::Fault::of_device_io(&error).is_some() => Err(error),
        _ => Ok(None),
    }
}

/// The extensions of the files that a classic Kindle keeps beside a book, and that go
/// with the book when it leaves the device.
pub const SIDECAR_EXTENSIONS: [&str; 10] = [
    "mbp", "tan", "pdr", "ea", "apnx", "phl", "mbp1", "mbs", "han", "sdr",
];

/// True if `mount` is a Kindle: `documents/` and `system/` without `.kobo`, and a sign of
/// Amazon's firmware in `system/` or at the root, or a volume whose name starts with
/// "Kindle" in any case. This holds for every model and firmware that offers USB mass
/// storage: firmware 5 formats the storage as FAT32 with the label `Kindle` and always
/// makes `system/` and `documents/`. A Kindle that connects only over MTP shows no volume
/// (`ryn_mtp` keeps a mirror of its files, which this code reads as a volume).
pub fn is_kindle(mount: &Path) -> bool {
    if !mount.join(DOCUMENTS).is_dir()
        || !mount.join("system").is_dir()
        || mount.join(".kobo").exists()
    {
        return false;
    }
    let named = mount.file_name().is_some_and(|n| {
        n.to_string_lossy()
            .to_ascii_lowercase()
            .starts_with("kindle")
    });
    let signs = [
        "system/userannotlog",
        "system/version.txt",
        "system/vocabulary",
        THUMBNAILS,
        BOOKLET_READER,
        // Not UI text: the path of a folder of the device.
        "system/Search Indexes",
        ACTIVE_CONTENT,
    ];
    named || signs.iter().any(|s| mount.join(s).exists())
}

/// The generation of the Kindle at `mount`. A sign of firmware 5 makes a Kindle of firmware
/// 5, also if it has `.mbp` files. These signs are safe: `system/version.txt` and
/// `system/thumbnails` exist from 5.3.0, `system/vocabulary` from 5.4.2, and `.sdr` folders
/// from 5.0, and no firmware 1 to 4 has them. A Kindle without a sign of either generation
/// has opened no book yet: it lacks what a classic Kindle lacks, and it can be of any
/// firmware, so it also takes no progress and no shelves until it has opened a book
/// ([`KindleDevice::unavailable`]).
pub fn generation(mount: &Path) -> Generation {
    let modern_signs = ["system/version.txt", "system/vocabulary", THUMBNAILS];
    // One walk of `documents/` gives both the folders and the books.
    let (folders, files) = walk(&mount.join(DOCUMENTS));
    let has_sdr = folders
        .iter()
        .any(|d| d.extension().is_some_and(|e| e.eq_ignore_ascii_case("sdr")));
    if has_sdr || modern_signs.iter().any(|s| mount.join(s).exists()) {
        return Generation::Modern;
    }
    let classic_signs = ["system/userannotlog", BOOKLET_READER, ACTIVE_CONTENT];
    // The names of each folder are read once, for the books and for the files beside them.
    let mut finder = FileFinder::new();
    let fat = FatFolders::default();
    let has_mbp = books_in(mount, &files)
        .iter()
        .filter_map(|b| finder.find(mount, b))
        .any(|book| sidecar_in(&book, "mbp", &fat).is_some());
    if has_mbp || classic_signs.iter().any(|s| mount.join(s).exists()) {
        Generation::Classic
    } else {
        Generation::Unknown
    }
}

/// True if the folder `name` is the `.sdr` folder of a book, in any case.
pub fn is_sdr(name: &str) -> bool {
    let bytes = name.as_bytes();
    bytes
        .len()
        .checked_sub(4)
        .and_then(|at| bytes.get(at..))
        .is_some_and(|end| end.eq_ignore_ascii_case(b".sdr"))
}

/// Every folder under `root`, `root` too, and every regular file in them. Names that
/// start with a dot are left out. A `.sdr` folder counts as a folder, but the walk does
/// not enter it: it holds the reading state of a book, not books. The walk does not follow
/// symbolic links: a link on a crafted volume can point out of the volume or form a loop
/// (`docs/security.md`). It goes at most [`MAX_WALK_DEPTH`] folders deep and visits at
/// most [`MAX_WALK_FOLDERS`] folders. A `root` that is a symbolic link gives nothing.
pub fn walk(root: &Path) -> (Vec<PathBuf>, Vec<PathBuf>) {
    walk_in(root, false).unwrap_or_default()
}

/// As [`walk`], but a folder that the disk cannot read is an error, not an empty folder
/// ([`no_data`]): a sync must not take the books of the folder as gone. The copy of a Kindle
/// for the server of another Mac walks the device with it too (`ryn_client::device`).
pub fn walk_checked(root: &Path) -> Result<(Vec<PathBuf>, Vec<PathBuf>), KindleError> {
    walk_in(root, true)
}

/// The walk of [`walk`]. With `checked`, a fault of the disk at a read of a folder is the
/// error; without it, the folder is skipped.
fn walk_in(root: &Path, checked: bool) -> Result<(Vec<PathBuf>, Vec<PathBuf>), KindleError> {
    let mut folders = Vec::new();
    let mut files = Vec::new();
    if !fs::symlink_metadata(root).is_ok_and(|m| m.is_dir()) {
        return Ok((folders, files));
    }
    // A fault of the disk in the folder `dir`: the error with `checked`, else a skip.
    let fault = |dir: &Path, error: std::io::Error| -> Result<(), KindleError> {
        match no_data::<()>(error) {
            Err(error) if checked => Err(io_error(dir)(error)),
            _ => Ok(()),
        }
    };
    let mut stack = vec![(root.to_owned(), 0usize)];
    while let Some((dir, depth)) = stack.pop() {
        let entries = match ryn_device::files::read_folder(&dir) {
            Ok(entries) => entries,
            Err(error) => {
                fault(dir.as_path(), error)?;
                continue;
            }
        };
        let mut read = Vec::new();
        for entry in entries {
            match entry {
                Ok(entry) => read.push(entry),
                Err(error) => fault(dir.as_path(), error)?,
            }
        }
        folders.push(dir);
        for entry in read {
            let name = entry.file_name();
            let name = name.to_string_lossy();
            if name.starts_with('.') {
                continue;
            }
            // The type of the entry itself: a symbolic link is neither a folder nor a file.
            let Ok(kind) = entry.file_type() else {
                continue;
            };
            if kind.is_dir() {
                if folders.len() + stack.len() >= MAX_WALK_FOLDERS {
                    continue;
                }
                // A `.sdr` folder holds the reading state of a book, never a book: the walk
                // counts it and does not enter it, so a device of many such folders costs
                // one read of their parent (`docs/security.md`).
                if is_sdr(&name) {
                    folders.push(entry.path());
                } else if depth < MAX_WALK_DEPTH {
                    stack.push((entry.path(), depth + 1));
                }
            } else if kind.is_file() {
                files.push(entry.path());
            }
        }
    }
    Ok((folders, files))
}

/// The name of a Kindle of the volume `label`: the label if it starts with "Kindle" (a
/// Kindle names its volume so), else "Kindle". The copy of a Kindle that another Mac
/// uploads lies in a folder of another name.
fn volume_name(label: Option<String>) -> String {
    label
        .filter(|n| n.to_ascii_lowercase().starts_with("kindle"))
        // Not UI text: the name of a device: the name of a product.
        .unwrap_or_else(|| "Kindle".to_owned())
}

/// Finds every mounted Kindle under the folders of `mount_roots`, and on Windows on each
/// removable drive (`ryn_device::drives`).
pub fn detect_in(mount_roots: &[PathBuf]) -> Vec<KindleDevice> {
    let mut devices: Vec<KindleDevice> = ryn_device::drives::mounts(mount_roots)
        .into_iter()
        .filter(|volume| is_kindle(&volume.path))
        .map(|volume| KindleDevice {
            name: volume_name(volume.label),
            generation: generation(&volume.path),
            mount: volume.path,
        })
        .collect();
    devices.sort_by(|a, b| a.mount.cmp(&b.mount));
    devices
}

pub fn detect(mount_root: &Path) -> Vec<KindleDevice> {
    detect_in(&[mount_root.to_owned()])
}

/// The book files of the Kindle at `mount`, relative to it: `documents/...`. The files in
/// a `.sdr` folder are reading state, and `My Clippings.txt` is the Kindle's list of
/// clippings: neither is a book. The walk does not follow symbolic links ([`walk`]).
pub(crate) fn book_paths(mount: &Path) -> Vec<String> {
    books_in(mount, &walk(&mount.join(DOCUMENTS)).1)
}

/// As [`book_paths`], but a folder that the disk cannot read is an error ([`walk_checked`]).
pub(crate) fn book_paths_checked(mount: &Path) -> Result<Vec<String>, KindleError> {
    Ok(books_in(mount, &walk_checked(&mount.join(DOCUMENTS))?.1))
}

/// The book files among `files`, the regular files of a walk of `documents/` of the Kindle
/// at `mount`, as [`book_paths`] gives them.
fn books_in(mount: &Path, files: &[PathBuf]) -> Vec<String> {
    let root = mount.join(DOCUMENTS);
    let mut found: Vec<String> = files
        .iter()
        .filter(|path| {
            path.extension()
                .and_then(|e| e.to_str())
                .is_some_and(|e| BOOK_EXTENSIONS.contains(&e.to_ascii_lowercase().as_str()))
        })
        .filter_map(|path| {
            let relative = path.strip_prefix(&root).ok()?;
            let parts: Vec<String> = relative
                .components()
                .map(|c| nfc(&c.as_os_str().to_string_lossy()))
                .collect();
            Some(parts.join("/"))
        })
        .collect();
    found.sort();
    found
        .into_iter()
        .filter(|p| {
            !p.split('/')
                .any(|part| part.to_ascii_lowercase().ends_with(".sdr"))
        })
        .map(|p| format!("{DOCUMENTS}/{p}"))
        .filter(|p| !p.eq_ignore_ascii_case(clippings::CLIPPINGS))
        .collect()
}

/// The title in the file name of a book: the name without its extension, without the
/// ID that Amazon adds after `_` (`Meditations_B01N3UKC6N.azw`), and without the
/// `-cdeKey` of a personal document (`p20-casestudy-cdeKey_ZP37….azw`).
fn file_title(path: &str) -> String {
    let stem = file_stem(path);
    let title = match stem.rsplit_once('_') {
        Some((title, id))
            if !title.trim().is_empty()
                && id.len() >= 8
                && id
                    .bytes()
                    .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit()) =>
        {
            title.trim().to_owned()
        }
        _ => stem,
    };
    match title.strip_suffix("-cdeKey") {
        Some(base) if !base.trim().is_empty() => base.trim().to_owned(),
        _ => title,
    }
}

/// The file beside `book` with the same base name and the extension `extension`, if it
/// exists: `Dune.mbp` for `Dune.mobi`. Also `Dune.mobi.mbp`. The file is found as the FAT
/// volume finds it, in any Unicode form and letter case, but never the file of another
/// book or of another kind of book ([`beside_checked`]): the `Dune.mbp` of `Dune.mobi` is no file
/// of `Dune.azw3`. `book` is the book file under the name that the volume stores
/// (`ryn_device::files::find_file`).
pub fn sidecar(book: &Path, extension: &str) -> Option<PathBuf> {
    sidecar_in(book, extension, &FatFolders::default())
}

/// [`sidecar`], with the folders that `folders` has read.
fn sidecar_in(book: &Path, extension: &str, folders: &FatFolders) -> Option<PathBuf> {
    sidecar_checked_in(book, extension, folders).ok().flatten()
}

/// [`sidecar_in`], and the fault of the folder of the book if it does not read: a checked
/// read of the state of the book never takes such a folder as one without the file
/// (`docs/devices/kindle.md`, "A sync that stops").
fn sidecar_checked_in(
    book: &Path,
    extension: &str,
    folders: &FatFolders,
) -> Result<Option<PathBuf>, KindleError> {
    if let Some(found) = beside_checked(book, extension, Form::Short, folders)? {
        return Ok(Some(found.path));
    }
    Ok(beside_checked(book, extension, Form::Full, folders)?.map(|found| found.path))
}

/// The two forms of the name of a file beside a book (`docs/devices/kindle.md`, "The files beside
/// a book"). Every book file of one base name gives the same short form, so `Dune.mobi`,
/// `Dune.azw3`, and `Dune.PDF` give one `Dune.sdr`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Form {
    /// The base name of the book file and the extension: `Dune.sdr` for `Dune.mobi`.
    Short,
    /// The whole name of the book file and the extension: `Dune.mobi.mbp`.
    Full,
}

impl Form {
    /// The name of the file of this form with the extension `extension` beside `book`.
    fn name(self, book: &Path, extension: &str) -> PathBuf {
        match self {
            Form::Short => book.with_extension(extension),
            Form::Full => {
                let mut full = book.as_os_str().to_owned();
                full.push(format!(".{extension}"));
                PathBuf::from(full)
            }
        }
    }
}

/// The extensions of the book files of the kind of book that a Kindle keeps a file beside
/// a book with the extension `extension` for
/// (`docs/devices/kindle.md`, "The files beside a book"; the private note
/// `kindle-annotation-files.md`; `docs/clean-room/kindle-mbp.md`). The kind of a book file
/// comes from its extension, in any letter case, and a book file of another kind is never
/// an owner of the file. So `Dune.mbp` is the file of `Dune.mobi`,
/// also when `Dune.azw3` and `Dune.pdf` are in the same folder: the Kindle keeps the state
/// of the KF8 book in `Dune.han` and the state of the PDF in `Dune.pdr`. `None` if the
/// documents give no kind of book for the file (`.sdr`, `.ea`, `.apnx`, `.phl`): then every
/// book file of its name owns it, the safe choice for a removal.
fn kinds_of(extension: &str) -> Option<&'static [&'static str]> {
    match extension.to_ascii_lowercase().as_str() {
        // MOBI and text.
        "mbp" => Some(&["mobi", "azw", "prc", "txt"]),
        // MOBI 7.
        "mbs" | "mbp1" => Some(&["mobi", "azw", "prc"]),
        // KF8, also in a book file with the extension of a MOBI book.
        "han" => Some(&["azw3", "mobi", "azw", "prc"]),
        "pdr" => Some(&["pdf"]),
        // Topaz.
        "tan" => Some(&["azw1", "tpz"]),
        _ => None,
    }
}

/// True for the name of a book file ([`is_book_name`]) of a kind of book that a Kindle
/// keeps a file with the extension `extension` for ([`kinds_of`]): only these book files
/// own such a file (`docs/devices/kindle.md`, "The files beside a book").
pub(crate) fn is_book_for(extension: &str) -> impl Fn(&str) -> bool {
    let kinds = kinds_of(extension);
    move |name: &str| {
        is_book_name(name)
            && kinds.is_none_or(|kinds| {
                Path::new(name)
                    .extension()
                    .and_then(|e| e.to_str())
                    .is_some_and(|e| kinds.contains(&e.to_ascii_lowercase().as_str()))
            })
    }
}

/// True if `name` is the name of a book file of a Kindle: its extension is in
/// [`BOOK_EXTENSIONS`], in any letter case. `My Clippings.txt` is no book.
pub(crate) fn is_book_name(name: &str) -> bool {
    let clippings = clippings::CLIPPINGS.rsplit('/').next();
    clippings.is_none_or(|clippings| !name.eq_ignore_ascii_case(clippings))
        && Path::new(name)
            .extension()
            .and_then(|e| e.to_str())
            .is_some_and(|e| BOOK_EXTENSIONS.contains(&e.to_ascii_lowercase().as_str()))
}

/// The file or folder beside the book file `book` with the extension `extension` in the
/// form `form`, that the book owns alone or shares with another book file of the folder,
/// with its owner (`docs/devices/kindle.md`, "The files beside a book";
/// [`FatFolders::beside`]). The reads of a book find the book file in any Unicode form
/// and letter case (`ryn_device::files::find_file`), so they find the files beside it in
/// the same way (`Dune.SDR`), but never the file of another book: beside `Café.mobi` in
/// NFC, the `Café.sdr` in NFD of the book `Café.azw` in NFD is the folder of that other
/// book. A book of another kind than the file ([`is_book_for`]) finds nothing. `None` if
/// nothing is there, also for a symbolic link that points nowhere. A folder that does
/// not read is the error ([`FatFolders::beside_checked`]).
pub(crate) fn beside_checked(
    book: &Path,
    extension: &str,
    form: Form,
    folders: &FatFolders,
) -> Result<Option<Beside>, KindleError> {
    Ok(folders
        .beside_checked(book, &is_book_for(extension), &|book: &Path| {
            form.name(book, extension)
        })?
        .filter(|found| found.path.exists()))
}

/// Every file or folder beside the book file `book` with the extension `extension` in the
/// form `form`, with its owner ([`FatFolders::all_beside_checked`], [`is_book_for`]). A
/// folder that does not read is the error.
fn all_beside(
    book: &Path,
    extension: &str,
    form: Form,
    folders: &FatFolders,
) -> Result<Vec<Beside>, KindleError> {
    Ok(
        folders.all_beside_checked(book, &is_book_for(extension), &|book: &Path| {
            form.name(book, extension)
        })?,
    )
}

fn modified(path: &Path) -> Option<Timestamp> {
    let time = fs::metadata(path).ok()?.modified().ok()?;
    let millis = time.duration_since(std::time::UNIX_EPOCH).ok()?.as_millis();
    Some(Timestamp(millis as i64))
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct BookState {
    /// The last-read position, in the unit of the book's positions.
    pub last_read: Option<u64>,
    /// When the Kindle wrote the state.
    pub at: Option<Timestamp>,
    pub annotations: Vec<DeviceAnnotation>,
    /// True if the file of the highlights and notes is there but does not read: it is
    /// damaged, or larger than [`MAX_STATE_FILE`]. `annotations` is then empty, which does not
    /// say that the Kindle has none.
    pub unread_highlights: bool,
}

/// The highlights and notes of every book of a Kindle.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Annotations {
    pub found: Vec<DeviceAnnotation>,
    /// The paths of the books whose highlights are on the Kindle but do not read
    /// ([`BookState::unread_highlights`]), or whose clippings can be those of another book
    /// of the same title ([`ryn_device::titles::ByTitle::shared`]).
    pub unread: HashSet<String>,
}

/// The clippings of the books that Readwyn cannot read ([`KindleDevice::clippings`]).
#[derive(Default)]
struct Clipped {
    of_book: HashMap<String, Vec<clippings::Clipping>>,
    /// The paths of the books with a clipping that names two books
    /// ([`ryn_device::titles::ByTitle::shared`]).
    shared: HashSet<String>,
}

impl KindleDevice {
    pub fn at(mount: &Path) -> Option<KindleDevice> {
        is_kindle(mount).then(|| KindleDevice {
            mount: mount.to_owned(),
            name: volume_name(mount.file_name().map(|n| n.to_string_lossy().into_owned())),
            generation: generation(mount),
        })
    }

    pub fn device_id(&self) -> Option<String> {
        ryn_device::identity::read_device_id(&self.mount)
    }

    pub fn write_device_id(&self, id: &str) -> Result<(), KindleError> {
        Ok(ryn_device::identity::write_device_id_at(&self.mount, id)?)
    }

    /// The firmware version from `system/version.txt`, which Kindles of firmware 5 and
    /// later keep in the form `Kindle <version> (<build number> <build prefix>)`: the
    /// version, for example `5.16.2.1.1`. The version can have one part more than the name
    /// of its update: 5.4.2 writes `5.4.2.1`. A classic Kindle writes no firmware version to
    /// its storage, and a Kindle of firmware 5 without the file has none either: `None`.
    pub fn firmware(&self) -> Option<String> {
        let bytes = read_limited(&self.mount.join("system/version.txt"), MAX_VERSION_FILE)?;
        let text = String::from_utf8(bytes).ok()?;
        text.split(|c: char| c.is_whitespace() || c == '(' || c == ')')
            .find(|w| {
                w.contains('.')
                    && w.split('.')
                        .all(|p| !p.is_empty() && p.chars().all(|c| c.is_ascii_digit()))
            })
            .map(str::to_owned)
    }

    /// The parts of e-reader support that this Kindle lacks, with the reasons. The model
    /// is never known: a Kindle names its model only in its serial number, which Readwyn
    /// does not read, so the Sync screen shows the volume name ("Kindle", `volume_name`).
    pub fn unavailable(&self) -> Vec<UnavailableFeature> {
        let item = |feature, reason: &str| UnavailableFeature {
            feature,
            reason: reason.to_owned(),
        };
        let mut out = vec![item(DeviceFeature::Model, text!("kindle-lacks-model"))];
        let firmware_1_to_4 = self.generation != Generation::Modern;
        if firmware_1_to_4 || self.firmware().is_none() {
            out.push(item(
                DeviceFeature::Firmware,
                text!("kindle-lacks-firmware"),
            ));
        }
        out.push(item(DeviceFeature::Status, text!("kindle-lacks-status")));
        out.push(item(DeviceFeature::Rating, text!("kindle-lacks-rating")));
        out.push(item(DeviceFeature::TimeSpent, text!("kindle-lacks-time")));
        out.push(item(
            DeviceFeature::HighlightColors,
            if self.generation == Generation::Modern {
                text!("kindle-lacks-modern-colours")
            } else {
                text!("kindle-lacks-colours")
            },
        ));
        match self.generation {
            Generation::Classic | Generation::Unknown => {
                out.push(item(
                    DeviceFeature::HighlightsToDevice,
                    text!("kindle-lacks-classic-highlights"),
                ));
                out.push(item(
                    DeviceFeature::MyWords,
                    text!("kindle-lacks-classic-words"),
                ));
                // A classic Kindle takes collections (experimental, `docs/devices/kindle.md`). A
                // Kindle that opened no book can be of any firmware.
                if self.generation == Generation::Unknown {
                    out.push(item(
                        DeviceFeature::CollectionsToDevice,
                        text!("kindle-lacks-unknown"),
                    ));
                }
            }
            Generation::Modern => {
                out.push(item(
                    DeviceFeature::HighlightsToDevice,
                    text!("kindle-lacks-modern-highlights"),
                ));
                out.push(item(
                    DeviceFeature::MyWordsToDevice,
                    text!("kindle-lacks-modern-words"),
                ));
                out.push(item(
                    DeviceFeature::Collections,
                    text!("kindle-lacks-modern-collections"),
                ));
                out.push(item(
                    DeviceFeature::ProgressToDevice,
                    text!("kindle-lacks-modern-progress"),
                ));
            }
        }
        if self.generation == Generation::Unknown {
            out.push(item(
                DeviceFeature::ProgressToDevice,
                text!("kindle-lacks-unknown"),
            ));
        }
        out
    }

    /// [`KindleDevice::unavailable`] for a Kindle that connects over MTP, whose files are in
    /// a mirror (`ryn-mtp`).
    /// `model_known`: the MTP device name gave the model. `system_shown`: the device showed
    /// `system/` over MTP. Firmware 5.16.3 and 5.17.1 and later hide it, so the firmware
    /// version and My Words (`system/vocabulary/vocab.db`) are not available, with the
    /// reason.
    pub fn unavailable_over_mtp(
        &self,
        model_known: bool,
        system_shown: bool,
    ) -> Vec<UnavailableFeature> {
        let mut out = self.unavailable();
        if model_known {
            out.retain(|u| u.feature != DeviceFeature::Model);
        }
        if !system_shown {
            for u in &mut out {
                if u.feature == DeviceFeature::Firmware {
                    u.reason = text!("kindle-mtp-lacks-firmware").to_owned();
                }
            }
            if !out.iter().any(|u| u.feature == DeviceFeature::Firmware) {
                out.push(UnavailableFeature {
                    feature: DeviceFeature::Firmware,
                    reason: text!("kindle-mtp-lacks-firmware").to_owned(),
                });
            }
            // My Words goes beside "My Words to the device".
            let at = out
                .iter()
                .position(|u| u.feature == DeviceFeature::MyWordsToDevice)
                .unwrap_or(out.len());
            out.insert(
                at,
                UnavailableFeature {
                    feature: DeviceFeature::MyWords,
                    reason: text!("kindle-mtp-lacks-words").to_owned(),
                },
            );
        }
        out
    }

    pub fn space(&self) -> Option<ryn_device::facts::Space> {
        ryn_device::facts::space(&self.mount)
    }

    /// The number of book files in `documents/` and its folders, in any letter case
    /// ([`BOOK_EXTENSIONS`]), without the files in a `.sdr` folder and without
    /// `documents/My Clippings.txt`.
    pub fn book_count(&self) -> u32 {
        book_paths(&self.mount).len() as u32
    }

    pub fn calibre_books(&self) -> Vec<CalibreEntry> {
        ryn_device::calibre::read_calibre_list(&self.mount, false)
    }

    /// As [`KindleDevice::calibre_books`], but a fault of the disk is an error
    /// (`ryn_device::calibre::read_calibre_list_checked`).
    pub fn calibre_books_checked(&self) -> Result<Vec<CalibreEntry>, KindleError> {
        Ok(ryn_device::calibre::read_calibre_list_checked(
            &self.mount,
            false,
        )?)
    }

    /// The file of the book with key `key` (its path under the mount). A path with `..`,
    /// `.`, an empty part, or a leading dot gives none. A path through a symbolic link under
    /// the mount gives none too: a link on a crafted volume can point to the files of the
    /// Mac, and a write or a removal must stay on the device (`docs/security.md`).
    pub fn file_of(&self, key: &str) -> Option<PathBuf> {
        self.device_file_of(key).ok()
    }

    /// [`KindleDevice::file_of`] through `finder`: a step that looks up the files of many
    /// books reads each folder of the device once (`docs/security.md`).
    pub fn file_of_with(&self, key: &str, finder: &mut FileFinder) -> Option<PathBuf> {
        self.device_file_with(key, finder).ok()
    }

    /// [`KindleDevice::file_of_with`], and the fault of a folder of the path that does not
    /// read: a send and a removal never take such a book as one that is not on the device.
    /// A key that the device refuses gives `None`.
    pub fn file_of_checked_with(
        &self,
        key: &str,
        finder: &mut FileFinder,
    ) -> Result<Option<PathBuf>, KindleError> {
        match self.device_file_with(key, finder) {
            Ok(file) => Ok(Some(file)),
            Err(error @ KindleError::Io { .. }) => Err(error),
            Err(_) => Ok(None),
        }
    }

    /// The file of the book with key `key`, as [`KindleDevice::file_of`], with the reason
    /// for a key that it refuses. A Kindle has no card, so a `card:` key is refused. The
    /// check is the one of every device ([`ryn_device::files::device_file`]). The file is
    /// found as the FAT volume finds it ([`ryn_device::files::found_device_file`]).
    fn device_file_of(&self, key: &str) -> Result<PathBuf, KindleError> {
        self.device_file_with(key, &mut FileFinder::new())
    }

    /// [`KindleDevice::device_file_of`] through `finder`.
    fn device_file_with(&self, key: &str, finder: &mut FileFinder) -> Result<PathBuf, KindleError> {
        if key.starts_with("card:") {
            return Err(KindleError::Invalid(format!(
                // Not UI text: an error for developers: the app writes only safe paths on the device.
                "`{key}` is not a device path"
            )));
        }
        Ok(finder.found(&self.mount, key)?)
    }

    pub fn book_file(&self, book: &DeviceBook) -> Option<PathBuf> {
        self.find_book_file(book, &mut FileFinder::new())
    }

    /// [`KindleDevice::book_file`] through `finder`: a step that looks up the files of
    /// many books reads each folder of the device once (`docs/security.md`).
    pub fn find_book_file(&self, book: &DeviceBook, finder: &mut FileFinder) -> Option<PathBuf> {
        finder.find(&self.mount, &book.path)
    }

    /// The reading state of the book at `path` (relative to the mount), from its `.mbp`
    /// file or its `.sdr` folder. A file that the disk cannot read counts as no state:
    /// [`KindleDevice::book_state_checked`] tells it apart.
    pub fn book_state(&self, path: &str) -> BookState {
        self.book_state_checked(path).unwrap_or_default()
    }

    /// As [`KindleDevice::book_state`], but a fault of the disk is an error, not "no
    /// state": a sync would plan from a book that the Kindle never opened
    /// (`docs/devices/kindle.md`, "A sync that stops").
    pub fn book_state_checked(&self, path: &str) -> Result<BookState, KindleError> {
        self.book_state_checked_with(path, &mut FileFinder::new(), &FatFolders::default())
    }

    /// [`KindleDevice::book_state`] with the file of the book found through `finder`, and
    /// the files beside it through the folders that `folders` has read: a read of the state
    /// of every book reads each folder of the device once, also for a name that is not at
    /// its joined path (`docs/security.md`).
    fn book_state_with(
        &self,
        path: &str,
        finder: &mut FileFinder,
        folders: &FatFolders,
    ) -> BookState {
        self.book_state_checked_with(path, finder, folders)
            .unwrap_or_default()
    }

    /// [`KindleDevice::book_state_checked`] with the file of the book found through
    /// `finder`, and the files beside it through `folders`, as
    /// [`KindleDevice::book_state_with`] finds them.
    fn book_state_checked_with(
        &self,
        path: &str,
        finder: &mut FileFinder,
        folders: &FatFolders,
    ) -> Result<BookState, KindleError> {
        let Some(file) = finder.find_checked(&self.mount, path)? else {
            return Ok(BookState::default());
        };
        let mut state = self.unplaced_book_state_with(&file, path, folders)?;
        place_checked(&file, &mut state.annotations)?;
        Ok(state)
    }

    /// [`KindleDevice::book_state_checked_with`] for the book file `file`, without the text
    /// of the book: the annotations have their byte offsets and no text
    /// ([`KindleDevice::books_with_offset_annotations`]).
    fn unplaced_book_state_with(
        &self,
        file: &Path,
        path: &str,
        folders: &FatFolders,
    ) -> Result<BookState, KindleError> {
        let file = file.to_owned();
        if let Some(state) = krds::unplaced_book_state_in(&file, path, folders)? {
            return Ok(state);
        }
        let Some(mbp_file) = sidecar_checked_in(&file, "mbp", folders)? else {
            return Ok(BookState::default());
        };
        let read = read_checked(&mbp_file, MAX_STATE_FILE)?;
        let Some(mbp) = read.and_then(|d| mbp::read(&d)) else {
            return Ok(BookState {
                unread_highlights: is_regular_file(&mbp_file),
                ..BookState::default()
            });
        };
        let uid = header::read_header_checked(&file)
            .map_err(io_error(&file))?
            .and_then(|h| h.unique_id);
        let at = mbp
            .modified
            .map(|s| Timestamp(i64::from(s) * 1000))
            .or_else(|| modified(&mbp_file));
        // The annotations before the damage can lack their note or their range, so a sync
        // takes none of them.
        let annotations = if mbp.damaged {
            Vec::new()
        } else {
            merge(path, uid, &mbp.annotations)
        };
        Ok(BookState {
            last_read: mbp.last_read.map(u64::from),
            at,
            annotations,
            unread_highlights: mbp.damaged,
        })
    }

    /// The clippings of each book that Readwyn cannot read (a KFX book): the books
    /// without a MOBI header, by the title of their clippings
    /// ([`clippings::by_book`]). A title of a book is the title of its file name
    /// (`file_title`), or calibre's title of the book. Every book of the Kindle takes part,
    /// also a book that Readwyn reads from its own files (a MOBI or AZW3 book, with its
    /// title from its MOBI header too), whose `.mbp` file or KRDS files give exact
    /// positions. A clipping that goes to such a book is not read: that book takes its
    /// highlights from its own files. So the clipping "Dune Messiah" of a MOBI book does not
    /// go to the KFX book "Dune".
    pub fn clippings(&self) -> HashMap<String, Vec<clippings::Clipping>> {
        let entries = self.calibre_books();
        self.clippings_of(
            &book_paths(&self.mount),
            &CalibreIndex::new(&entries),
            false,
        )
        .unwrap_or_default()
        .of_book
    }

    /// [`KindleDevice::clippings`] of the books `paths`, with calibre's list `calibre`: a
    /// step that has them already walks the device and reads the list only once. With
    /// `checked`, a fault of the disk at a read of a file is an error; without, such a
    /// file counts as no data.
    fn clippings_of(
        &self,
        paths: &[String],
        calibre: &CalibreIndex<'_>,
        checked: bool,
    ) -> Result<Clipped, KindleError> {
        let file = self.mount.join(clippings::CLIPPINGS);
        let read = if checked {
            read_checked(&file, MAX_CLIPPINGS_FILE)?
        } else {
            read_limited(&file, MAX_CLIPPINGS_FILE)
        };
        let Some(bytes) = read else {
            return Ok(Clipped::default());
        };
        let all = clippings::parse(&String::from_utf8_lossy(&bytes));
        if all.is_empty() {
            return Ok(Clipped::default());
        }
        // Every book takes part, so that the longest title wins among all of them: the
        // clipping "Dune Messiah" goes to the MOBI book "Dune Messiah", not to the KFX
        // book "Dune". Then only the books without a MOBI header keep their clippings.
        let mut readable: HashSet<String> = HashSet::new();
        let mut books: Vec<(String, Vec<String>)> = Vec::new();
        for path in paths {
            let book = self.mount.join(path);
            let header = if checked {
                header::read_header_checked(&book).map_err(io_error(&book))?
            } else {
                header::read_header(&book)
            };
            let mut names = vec![file_title(path)];
            names.extend(calibre_entry(calibre, path).map(|e| e.title.clone()));
            if let Some(header) = header {
                names.extend(header.title);
                readable.insert(path.clone());
            }
            books.push((path.clone(), names));
        }
        let by_title = clippings::by_book(&all, &books);
        Ok(Clipped {
            of_book: by_title
                .found
                .into_iter()
                .filter(|(path, _)| !readable.contains(path))
                .map(|(path, clips)| (path, clips.into_iter().cloned().collect()))
                .collect(),
            shared: by_title
                .shared
                .into_iter()
                .filter(|path| !readable.contains(path))
                .collect(),
        })
    }

    /// Every book on the device, with the reading values that the Kindle keeps: the
    /// progress, the last-read position divided by the text length of the book (offset 4
    /// of record 0 of the MOBI book) as a percent from 0 to 100, not rounded, and the time
    /// of the last reading. A book that the Kindle has not opened has no progress. A book
    /// that Readwyn cannot read takes its author from its clippings
    /// ([`clippings::author_name`]), and its title from its clippings if that title has the
    /// same words as the file name. A file
    /// that the disk cannot read counts as no data: [`KindleDevice::list_books_checked`]
    /// tells it apart.
    pub fn list_books(&self) -> Vec<DeviceBook> {
        // A file that the disk cannot read counts as no data: a book without a header, or
        // without a reading state, as before the checked reads.
        self.books(false).unwrap_or_default()
    }

    /// As [`KindleDevice::list_books`], but a fault of the disk at a read of a file of the
    /// Kindle is an error: a sync would take the book as unread (`docs/devices/kindle.md`,
    /// "A sync that stops").
    pub fn list_books_checked(&self) -> Result<Vec<DeviceBook>, KindleError> {
        self.books(true)
    }

    /// The books of the Kindle. With `checked`, a fault of the disk at a read of a file is an
    /// error; without, such a file counts as no data. The step walks the device and reads
    /// calibre's list once, and finds the files of the books through one [`FileFinder`] and
    /// the files beside them through one [`FatFolders`].
    fn books(&self, checked: bool) -> Result<Vec<DeviceBook>, KindleError> {
        let (entries, paths) = if checked {
            (
                self.calibre_books_checked()?,
                book_paths_checked(&self.mount)?,
            )
        } else {
            (self.calibre_books(), book_paths(&self.mount))
        };
        let calibre = CalibreIndex::new(&entries);
        let clipped = self.clippings_of(&paths, &calibre, checked)?;
        let mut finder = FileFinder::new();
        let folders = FatFolders::default();
        let mut books = Vec::new();
        for path in paths {
            let file = self.mount.join(&path);
            let header = if checked {
                header::read_header_checked(&file).map_err(io_error(&file))?
            } else {
                header::read_header(&file)
            };
            let entry = calibre_entry(&calibre, &path);
            let clip = clipped.of_book.get(&path).and_then(|c| c.first());
            let title = entry
                .map(|e| e.title.clone())
                .filter(|t| !t.is_empty())
                .or_else(|| header.as_ref().and_then(|h| h.title.clone()))
                .or_else(|| {
                    // The title of the clippings, if it is the title of the file name
                    // with its punctuation (`Money: The` for `Money_ The`). A title
                    // with a series after it would not match the library's title.
                    let named = file_title(&path);
                    clip.map(|c| c.title.clone())
                        .filter(|t| clippings::title_key(t) == clippings::title_key(&named))
                })
                .unwrap_or_else(|| file_title(&path));
            let attribution = header
                .as_ref()
                .and_then(|h| h.authors.first().cloned())
                .or_else(|| {
                    clip.and_then(|c| c.author.as_deref())
                        .map(clippings::author_name)
                });
            let state = if checked {
                self.book_state_checked_with(&path, &mut finder, &folders)?
            } else {
                self.book_state_with(&path, &mut finder, &folders)
            };
            let length = header.as_ref().map_or(0, |h| h.text_length);
            let percent_read = match (state.last_read, length) {
                (Some(position), length) if length > 0 => {
                    Some((position as f64 * 100.0 / f64::from(length)).min(100.0) as f32)
                }
                _ => None,
            };
            books.push(DeviceBook {
                content_id: path.clone(),
                path,
                on_card: false,
                title,
                attribution,
                read_status: 0,
                percent_read,
                last_read: percent_read.and(state.at),
                time_spent_seconds: None,
                rest_estimate_seconds: None,
                rating: None,
                in_database: true,
            });
        }
        Ok(books)
    }

    /// The highlights and notes of every book: from the files beside each book, and for a
    /// book that Readwyn cannot read, from its clippings. A file that the disk cannot read
    /// counts as no data: [`KindleDevice::read_annotations_checked`] tells it apart.
    pub fn read_annotations(&self) -> Vec<DeviceAnnotation> {
        self.read_annotations_checked().unwrap_or_default().found
    }

    /// As [`KindleDevice::read_annotations`], but a fault of the disk at a read of a file
    /// of the Kindle is an error: a sync would take the highlights of the file as removed
    /// (`docs/devices/kindle.md`, "A sync that stops"). [`Annotations::unread`] names the books
    /// whose file reads from the disk but is damaged or too large, and the books whose
    /// clippings name two books. The step walks the device and reads calibre's list once, and
    /// finds the files of the books through one [`FileFinder`] and the files beside them
    /// through one [`FatFolders`].
    pub fn read_annotations_checked(&self) -> Result<Annotations, KindleError> {
        let entries = self.calibre_books_checked()?;
        let paths = book_paths_checked(&self.mount)?;
        let clipped = self.clippings_of(&paths, &CalibreIndex::new(&entries), true)?;
        let mut finder = FileFinder::new();
        let folders = FatFolders::default();
        let clippings_file = self.mount.join(clippings::CLIPPINGS);
        let clippings_too_large = fs::symlink_metadata(clippings_file)
            .is_ok_and(|m| m.is_file() && m.len() > MAX_CLIPPINGS_FILE);
        let mut all = Annotations::default();
        for path in &paths {
            let state = self.book_state_checked_with(path, &mut finder, &folders)?;
            all.found.extend(state.annotations);
            let mut unread = state.unread_highlights || clipped.shared.contains(path);
            if clippings_too_large {
                let file = self.mount.join(path);
                let header = header::read_header_checked(&file).map_err(io_error(&file))?;
                unread |= header.is_none();
            }
            if unread {
                all.unread.insert(path.clone());
            }
            if let Some(clips) = clipped.of_book.get(path) {
                let clips: Vec<&clippings::Clipping> = clips.iter().collect();
                all.found.extend(clippings::annotations(path, &clips));
            }
        }
        Ok(all)
    }

    /// The annotations of the files of the books (`.mbp`, a `.sdr` folder), without the list
    /// of calibre and without `My Clippings.txt`: those of [`KindleDevice::read_annotations`]
    /// whose position is no clipping location. The device copy for another Mac needs only
    /// them, and the whole read took 3.7 s for a Kindle of 100,000 books (`docs/security.md`).
    /// A device without a `.sdr` folder and without a `.mbp` file has none, and no book is
    /// looked up. A fault of the disk is an error, as in
    /// [`KindleDevice::read_annotations_checked`].
    pub fn read_sidecar_annotations(&self) -> Result<Vec<DeviceAnnotation>, KindleError> {
        let (folders, files) = walk_checked(&self.mount.join(DOCUMENTS))?;
        self.sidecar_annotations_in(&folders, &files)
    }

    /// [`KindleDevice::read_sidecar_annotations`] with the folders and the files of a walk of
    /// `documents/` that the caller made ([`walk_checked`]): a device of 200,000 folders is
    /// not walked twice.
    pub fn sidecar_annotations_in(
        &self,
        folders: &[PathBuf],
        files: &[PathBuf],
    ) -> Result<Vec<DeviceAnnotation>, KindleError> {
        let named = |path: &Path| path.file_name().map(|n| n.to_string_lossy().into_owned());
        let has_sidecar = folders.iter().filter_map(|f| named(f)).any(|n| is_sdr(&n))
            || files
                .iter()
                .filter_map(|f| named(f))
                .any(|n| n.to_ascii_lowercase().ends_with(".mbp"));
        if !has_sidecar {
            return Ok(Vec::new());
        }
        let mut finder = FileFinder::new();
        let fat = FatFolders::default();
        let mut found = Vec::new();
        for path in books_in(&self.mount, files) {
            found.extend(
                self.book_state_checked_with(&path, &mut finder, &fat)?
                    .annotations,
            );
        }
        Ok(found)
    }

    /// The paths of the books of `files` whose files beside them (`.mbp`, a `.sdr` folder)
    /// hold a highlight or a note with byte offsets: the sync reads the text of these books.
    /// Unlike [`KindleDevice::sidecar_annotations_in`], it reads no text of a book, so a book
    /// file of which only the head is there counts too: the mirror of an MTP Kindle
    /// (`ryn-mtp`) holds the head of each book, and the whole file of these books.
    pub fn books_with_offset_annotations(
        &self,
        folders: &[PathBuf],
        files: &[PathBuf],
    ) -> Vec<String> {
        let named = |path: &Path| path.file_name().map(|n| n.to_string_lossy().into_owned());
        let has_sidecar = folders.iter().filter_map(|f| named(f)).any(|n| is_sdr(&n))
            || files
                .iter()
                .filter_map(|f| named(f))
                .any(|n| n.to_ascii_lowercase().ends_with(".mbp"));
        if !has_sidecar {
            return Vec::new();
        }
        let mut finder = FileFinder::new();
        let fat = FatFolders::default();
        books_in(&self.mount, files)
            .into_iter()
            .filter(|path| {
                let Ok(Some(file)) = finder.find_checked(&self.mount, path) else {
                    return false;
                };
                self.unplaced_book_state_with(&file, path, &fat)
                    .is_ok_and(|state| {
                        state
                            .annotations
                            .iter()
                            .any(|a| !a.position.starts_with(clippings::LOCATION_PREFIX))
                    })
            })
            .collect()
    }

    /// The `version` of a book's EPUB package does not apply: a Kindle book is no EPUB.
    pub fn book_version(&self, _book: &DeviceBook) -> Option<String> {
        None
    }

    /// Writes `bytes` as the book at `relative`: [`KindleDevice::write_book_with`] with a
    /// new finder.
    pub fn write_book(&self, bytes: &[u8], relative: &str) -> Result<bool, KindleError> {
        self.write_book_with(bytes, relative, &mut FileFinder::new())
    }

    /// Writes `bytes` as the book at `relative` through `finder`, which learns the file that
    /// it writes: a send of many books reads each folder of the device once
    /// (`docs/security.md`). The write finds the file at `relative` as the FAT volume finds
    /// it, in any Unicode form and in any letter case, and writes over that file: on Linux,
    /// on Windows, and on the copy of the device on the server of another computer, an exact
    /// path would miss a name that macOS wrote in NFD and add a second file. `false` if the
    /// same content is there. The write goes to a
    /// temporary name first, and a rename puts it in place. A send writes only the book
    /// file: it writes and deletes no file beside a book, and the collections file names a
    /// book by the path of its book file or by its ASIN, not by a file beside it.
    pub fn write_book_with(
        &self,
        bytes: &[u8],
        relative: &str,
        finder: &mut FileFinder,
    ) -> Result<bool, KindleError> {
        let target = self
            .file_of_checked_with(relative, finder)?
            .filter(|_| relative.starts_with(&format!("{DOCUMENTS}/")))
            // Not UI text: an error for developers: the app writes only safe paths on the device.
            .ok_or_else(|| KindleError::Invalid(format!("`{relative}` is not a book path")))?;
        // The same content: a regular file of the same length and the same bytes.
        if read_limited(&target, bytes.len() as u64).as_deref() == Some(bytes) {
            return Ok(false);
        }
        let _write = ryn_device::facts::begin_write(&self.mount);
        let parent = target.parent().expect("a device path is below the mount");
        fs::create_dir_all(parent).map_err(io_error(parent))?;
        // The temporary name holds the ID of the process: a write that stops leaves a file
        // that the next start of the app removes (`ryn_device::files::sweep_device`).
        let temp = ryn_device::files::temp_file_of(&target);
        ryn_device::files::write_through(&temp, &target, |file| {
            std::io::Write::write_all(file, bytes)
        })?;
        finder.learn(&self.mount, &target);
        Ok(true)
    }

    /// Deletes the book with key `key`, and the files beside it that the book owns alone
    /// (`docs/devices/kindle.md`, "The files beside a book"): its `.mbp`, its page file, and its
    /// `.sdr` folder. A file that the book shares with another book file of the folder
    /// (`Dune.sdr` of `Dune.mobi` and `Dune.pdf`) stays, and so does a file of another
    /// book or of another kind of book (the `Dune.mbp` of `Dune.mobi` stays when
    /// `Dune.pdf` goes): a shared file can hold the reading state of the other book. In a
    /// shared `.sdr` folder, the KRDS files of the format of the book go
    /// (`krds::own_format_files`), so that the other book does not read them as its own
    /// once it is alone. The companion files (`.asc`) are in `documents/sidecars/` by ASIN
    /// and stay. The removal decides what goes before it deletes anything. Then the folders
    /// of the book that are empty now go, up to `documents/`, which stays. `false` if the
    /// book file is not there. The removal keeps no journal:
    /// [`KindleDevice::remove_book_noted`] keeps one.
    pub fn remove_book(&self, key: &str) -> Result<bool, KindleError> {
        self.remove_book_noted(key, None)
    }

    /// As [`KindleDevice::remove_book`], as one step: the book goes first, then the files
    /// beside it (`ryn_device::journal::remove_files`). With `backup_root` (the folder
    /// `kobo-backups` of the app), a journal of the removal stays on the Mac until the end.
    /// If the removal stops after the book went, the next start of the app or the next
    /// step on the Kindle removes the files beside it that did not change since then: the
    /// `.sdr` folder can hold the highlights of a later book of the same name
    /// (`docs/devices/kindle.md`, "A sync that stops"). Each folder that
    /// changed is synced before the answer, so a power loss does not bring the files back.
    pub fn remove_book_noted(
        &self,
        key: &str,
        backup_root: Option<&Path>,
    ) -> Result<bool, KindleError> {
        let file = self.device_file_of(key)?;
        if !file.is_file() {
            return Ok(false);
        }
        let removal = self.removal_of(key)?;
        let _write = ryn_device::facts::begin_write(&self.mount);
        ryn_device::journal::remove_files(&self.mount, backup_root, &removal)?;
        Ok(true)
    }

    /// The removal of the book at the device path `key`: the book file as the FAT volume
    /// finds it ([`KindleDevice::device_file_of`]), the files and the `.sdr` folder beside
    /// it that the book owns alone, the KRDS files of its own format in a `.sdr` folder
    /// that it shares (`krds::own_format_files`), and the folders of the book below
    /// `documents/`, the deepest first. The paths are relative to the mount. A book file
    /// that is not there gives the paths of `key`. A folder or a book file that does not
    /// read is the error: the removal decides nothing from a folder that it cannot see
    /// (`docs/devices/kindle.md`, "A sync that stops").
    pub(crate) fn removal_of(
        &self,
        key: &str,
    ) -> Result<ryn_device::journal::Removal, KindleError> {
        let file = match self.device_file_of(key) {
            Ok(file) => file,
            Err(error @ KindleError::Io { .. }) => return Err(error),
            Err(_) => self.mount.join(key),
        };
        let book = self
            .relative(&file)
            .ok()
            .filter(|_| file.is_file())
            .unwrap_or_else(|| key.to_owned());
        let fat = FatFolders::default();
        let mut doomed: Vec<PathBuf> = Vec::new();
        for extension in SIDECAR_EXTENSIONS {
            for form in [Form::Short, Form::Full] {
                for side in all_beside(&file, extension, form, &fat)? {
                    // A link counts too: the removal takes the link, not what it points at.
                    if fs::symlink_metadata(&side.path).is_err() {
                        continue;
                    }
                    match side.owner {
                        Owner::Book => doomed.push(side.path),
                        // In a shared `.sdr` folder, the KRDS files of the book's own format
                        // go with it: else the other book reads them once it is alone.
                        Owner::Shared(others) if extension == "sdr" => {
                            doomed.extend(krds::own_format_files(&file, &side.path, &others)?);
                        }
                        Owner::Shared(_) | Owner::Other => {}
                    }
                }
            }
        }
        let mut beside: Vec<String> = Vec::new();
        for side in doomed {
            if let Ok(relative) = self.relative(&side)
                && !beside.contains(&relative)
            {
                beside.push(relative);
            }
        }
        let mut folders = Vec::new();
        let parts: Vec<&str> = book.split('/').collect();
        if parts.first() == Some(&DOCUMENTS) {
            for end in (2..parts.len()).rev() {
                folders.push(parts[..end].join("/"));
            }
        }
        Ok(ryn_device::journal::Removal {
            book,
            beside,
            folders,
        })
    }
}

/// The calibre entry of the book at `path`: the first entry of its path under the mount or
/// under `documents/`.
fn calibre_entry<'a>(calibre: &CalibreIndex<'a>, path: &str) -> Option<&'a CalibreEntry> {
    let lpath = path.strip_prefix(&format!("{DOCUMENTS}/")).unwrap_or(path);
    calibre.first_of(false, &[path, lpath])
}

fn file_stem(path: &str) -> String {
    let name = path.rsplit('/').next().unwrap_or(path);
    name.rsplit_once('.')
        .map_or(name, |(stem, _)| stem)
        .to_owned()
}

/// The ID of a Kindle annotation: `kindle-<book>-<start>-<end>`, or `kindle-<book>-<start>`
/// without an end. `<book>` is the unique ID of the MOBI header in 8 hexadecimal digits,
/// else the first 4 bytes of the SHA-1 of the book path in hexadecimal. The ID is the same
/// at every read, so Readwyn does not add a highlight twice. A highlight and a note of the
/// same range are one annotation.
pub fn annotation_id(path: &str, uid: Option<u32>, start: u64, end: Option<u64>) -> String {
    let book = match uid {
        Some(uid) => format!("{uid:08x}"),
        None => {
            use sha1::{Digest, Sha1};
            let digest = Sha1::digest(nfc(path).as_bytes());
            hex::encode(&digest[..4])
        }
    };
    match end {
        Some(end) => format!("kindle-{book}-{start}-{end}"),
        None => format!("kindle-{book}-{start}"),
    }
}

/// The annotations of one book: a highlight and a note of the same range become one
/// highlight with a note. A note without a highlight of its range gets the text of its
/// range from the book ([`place_checked`]).
fn merge(path: &str, uid: Option<u32>, found: &[mbp::MbpAnnotation]) -> Vec<DeviceAnnotation> {
    let mut out: Vec<DeviceAnnotation> = Vec::new();
    // The place of each ID in `out`, so that a file of many annotations costs no quadratic
    // work (`docs/security.md`).
    let mut places: HashMap<String, usize> = HashMap::new();
    for annotation in found {
        let start = u64::from(annotation.start);
        let end = annotation.end.map(u64::from);
        let id = annotation_id(path, uid, start, end);
        let position = match end {
            Some(end) => format!("{start}-{end}"),
            None => start.to_string(),
        };
        let existing = places.get(&id).and_then(|&i| out.get_mut(i));
        match (annotation.kind, existing) {
            (mbp::MbpKind::Highlight, Some(a)) => a.text = annotation.text.clone(),
            (mbp::MbpKind::Note, Some(a)) => {
                a.note = Some(annotation.text.clone());
                a.kind = AnnotationKind::Note;
            }
            (kind, None) => {
                places.insert(id.clone(), out.len());
                out.push(merged(path, id, position, kind, annotation));
            }
        }
    }
    out
}

/// A new annotation of [`merge`]: a highlight, or a note without a highlight of its range.
fn merged(
    path: &str,
    id: String,
    position: String,
    kind: mbp::MbpKind,
    annotation: &mbp::MbpAnnotation,
) -> DeviceAnnotation {
    DeviceAnnotation {
        id,
        book_path: path.to_owned(),
        on_card: false,
        kind: match kind {
            mbp::MbpKind::Highlight => AnnotationKind::Highlight,
            mbp::MbpKind::Note => AnnotationKind::Note,
        },
        text: match kind {
            mbp::MbpKind::Highlight => annotation.text.clone(),
            mbp::MbpKind::Note => String::new(),
        },
        note: (kind == mbp::MbpKind::Note).then(|| annotation.text.clone()),
        chapter_title: None,
        chapter_index: None,
        chapter_progress: 0.0,
        position,
        created: None,
        modified: None,
        chapter_entry: None,
        start: None,
        end: None,
        color: None,
        points: None,
    }
}

/// Gives each annotation its section and its place in the section, and a note without a
/// highlight the text of its range. A note whose range has no text is dropped: the
/// library keeps no annotation without text. A fault of the disk at the read of the book
/// is an error, and the annotations stay as they are (`docs/devices/kindle.md`, "A sync that stops").
pub(crate) fn place_checked(
    file: &Path,
    annotations: &mut Vec<DeviceAnnotation>,
) -> Result<(), KindleError> {
    if annotations.is_empty() {
        return Ok(());
    }
    let Some(book) = capture::KindleText::open_checked(file)? else {
        annotations.retain(|a| !a.text.is_empty());
        return Ok(());
    };
    for annotation in annotations.iter_mut() {
        let Some((start, end)) = capture::range_of(annotation) else {
            continue;
        };
        if annotation.text.is_empty()
            && let Some(text) = book.text_at(start, end)
        {
            annotation.text = text;
        }
        if let Some(index) = book.section_of(start) {
            annotation.chapter_index = Some(index as u32);
            if let Some((_, range)) = book.section(index) {
                let share = (start as f64 - range.start as f64) / range.len().max(1) as f64;
                annotation.chapter_progress = share.clamp(0.0, 1.0) as f32;
            }
        }
    }
    annotations.retain(|a| !a.text.is_empty());
    Ok(())
}

/// The path on a Kindle for a book: `documents/<title> - <first author>.mobi`, or
/// `documents/<title>.mobi` for a book without an author. The name keeps letters of every
/// script; characters that FAT refuses become `_`. The dots and the spaces at the start of
/// the name go ([`ryn_device::files::sanitize_component`]): a name that starts with a dot
/// is a hidden file, which the book list of Readwyn skips and the write-back of another Mac
/// does not take (`documents/And Ladies of the Club - Helen Hooven Santmyer.mobi` for
/// "...And Ladies of the Club"). If the path is taken, the send takes the first free
/// numbered path: `documents/The Odyssey - Homer (2).mobi`.
pub fn device_path(title: &str, authors: &[String]) -> String {
    let name = match authors.first() {
        Some(author) => format!("{title} - {author}"),
        None => title.to_owned(),
    };
    format!(
        "{DOCUMENTS}/{}.mobi",
        ryn_device::files::sanitize_component(&name)
    )
}

#[cfg(test)]
#[path = "lib_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "lib_place_parses_a_section_once_tests.rs"]
mod place_parses_a_section_once_tests;

// The fault of these tests is a file without read permission: Unix only.
#[cfg(all(test, unix))]
#[path = "lib_read_faults_tests.rs"]
mod read_faults_tests;

#[cfg(test)]
#[path = "lib_remove_book_one_step_tests.rs"]
mod remove_book_one_step_tests;

#[cfg(test)]
#[path = "lib_remove_keeps_the_files_of_another_book_tests.rs"]
mod remove_keeps_the_files_of_another_book_tests;

#[cfg(test)]
#[path = "lib_files_beside_a_book_of_each_kind_tests.rs"]
mod files_beside_a_book_of_each_kind_tests;

#[cfg(test)]
#[path = "lib_clippings_compete_with_every_book_tests.rs"]
mod clippings_compete_with_every_book_tests;

#[cfg(test)]
#[path = "lib_merge_many_annotations_tests.rs"]
mod merge_many_annotations_tests;

#[cfg(test)]
#[path = "lib_walk_and_lookups_tests.rs"]
mod lib_walk_and_lookups_tests;

// Its one test runs on Linux only (the comment of the test gives the reason).
#[cfg(all(test, target_os = "linux"))]
#[path = "lib_book_files_by_one_read_of_each_folder_tests.rs"]
mod lib_book_files_by_one_read_of_each_folder_tests;

#[cfg(test)]
#[path = "lib_sidecar_annotations_tests.rs"]
mod sidecar_annotations_tests;

#[cfg(test)]
#[path = "lib_folder_read_faults_tests.rs"]
mod folder_read_faults_tests;

#[cfg(test)]
#[path = "lib_database_link_fault_tests.rs"]
mod database_link_fault_tests;

#[cfg(test)]
#[path = "lib_unread_highlights_tests.rs"]
mod unread_highlights_tests;
