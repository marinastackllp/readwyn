//! Kindle device support.

#![cfg_attr(not(test), warn(clippy::unwrap_used))]

use ryn_text::text;
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};

use ryn_api::fault::Access;
use ryn_api::{AnnotationKind, DeviceFeature, Timestamp, UnavailableFeature};
use ryn_device::calibre::{CalibreEntry, CalibreIndex};
use ryn_device::drives::Mount;
use ryn_device::files::{Beside, FatFolders, FileFinder, Owner};
use ryn_device::titles::NamedBook;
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
        access: Access,
    },
    #[error("{0}")]
    Invalid(String),
    #[error("cannot read the Kindle's words: {0}")]
    Database(#[from] rusqlite::Error),
    #[error("{}", .0.message())]
    Computer(ryn_api::fault::Fault),
}

impl KindleError {
    pub fn fault(&self) -> Option<ryn_api::fault::Fault> {
        match self {
            KindleError::Io { source, access, .. } => {
                ryn_api::fault::Fault::of_device_io(source, *access)
            }
            KindleError::Database(rusqlite::Error::SqliteFailure(error, _)) => {
                use rusqlite::ErrorCode;
                use ryn_api::fault::Fault;
                // SQLite opens no link in the path. A link is not a disk that fails: the sync
                // leaves out My Words.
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

    /// For the user: [`std::fmt::Display`] of an `Io` gives the path and the words of the system.
    pub fn message(&self) -> String {
        match self {
            KindleError::Io {
                path,
                source,
                access,
            } => ryn_api::fault::device_io_error(path, source, *access).message,
            _ => self.to_string(),
        }
    }
}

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
            DeviceError::Io {
                path,
                source,
                access,
            } => KindleError::Io {
                path,
                source,
                access,
            },
            DeviceError::Invalid(reason) => KindleError::Invalid(reason),
        }
    }
}

fn read_error(path: &Path) -> impl FnOnce(std::io::Error) -> KindleError + '_ {
    move |source| ryn_device::read_error(path)(source).into()
}

fn write_error(path: &Path) -> impl FnOnce(std::io::Error) -> KindleError + '_ {
    move |source| ryn_device::write_error(path)(source).into()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Generation {
    Classic,
    Modern,
    /// It has opened no book yet, so it can be of any firmware.
    Unknown,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KindleDevice {
    pub mount: PathBuf,
    pub name: String,
    pub generation: Generation,
}

pub const DOCUMENTS: &str = "documents";

/// Each file of `system/` that the sync reads: `ryn-client` and `ryn-mtp` copy only these.
pub const SYNC_SYSTEM_FILES: [&str; 7] = [
    "system/version.txt",
    "system/userannotlog",
    "system/collections.json",
    "system/vocabulary/vocab.db",
    "system/vocabulary/vocab.db-wal",
    "system/vocabulary/vocab.db-shm",
    // The hot journal of a write that stopped: without it, the database file of the copy holds
    // pages that the Kindle did not commit.
    "system/vocabulary/vocab.db-journal",
];

pub const BOOKLET_READER: &str = "system/com.amazon.ebook.booklet.reader";

pub const THUMBNAILS: &str = "system/thumbnails";

pub const ACTIVE_CONTENT: &str = ".active-content-data";

// Not UI text: the path of a folder of the device.
pub const SEARCH_INDEX: &str = "system/Search Indexes";

/// Each folder that `is_kindle` or `generation` takes as a sign and that holds no file of the sync.
/// The copy for another computer (`ryn-client`) holds each one that the Kindle has, as an empty
/// folder.
pub const SIGN_FOLDERS: [&str; 4] = [BOOKLET_READER, ACTIVE_CONTENT, THUMBNAILS, SEARCH_INDEX];

/// A periodical feed (`pobi`) and active content (`azw2`) are not books.
pub const BOOK_EXTENSIONS: [&str; 11] = [
    "mobi", "azw", "azw3", "kfx", "azw8", "yj", "prc", "azw1", "tpz", "pdf", "txt",
];

/// The largest `documents/My Clippings.txt` that is read. A real file of 4,126 clippings has 1.6
/// MB.
pub const MAX_CLIPPINGS_FILE: u64 = 64 * 1024 * 1024;

/// The largest `system/version.txt` that is read. The real file holds one line.
const MAX_VERSION_FILE: u64 = 64 * 1024;

/// The largest `.mbp` or KRDS file that is read. Real files have a few kilobytes.
pub const MAX_STATE_FILE: u64 = 16 * 1024 * 1024;

/// The deepest folder that a walk of the books enters: the folders of a damaged file system can
/// form a loop.
pub const MAX_WALK_DEPTH: usize = 64;

/// The most folders that a walk visits. A Kindle has about one `.sdr` folder for each book; the
/// largest measured library has 60,000 books.
pub const MAX_WALK_FOLDERS: usize = 200_000;

pub(crate) fn read_limited(path: &Path, limit: u64) -> Option<Vec<u8>> {
    ryn_device::files::read_device_file(path, limit)
}

pub(crate) fn read_checked(path: &Path, limit: u64) -> Result<Option<Vec<u8>>, KindleError> {
    ryn_device::files::read_device_file_checked(path, limit).map_err(read_error(path))
}

/// A listing that stopped at an error looks complete: a sync would take the rest as removed.
pub(crate) fn listing_error(dir: &Path, error: std::io::Error) -> Result<(), KindleError> {
    match error.kind() {
        std::io::ErrorKind::NotFound => Ok(()),
        _ => Err(read_error(dir)(error)),
    }
}

pub(crate) fn is_regular_file(path: &Path) -> bool {
    fs::symlink_metadata(path).is_ok_and(|m| m.is_file())
}

pub(crate) fn no_data<T>(error: std::io::Error) -> std::io::Result<Option<T>> {
    match error.kind() {
        std::io::ErrorKind::NotFound | std::io::ErrorKind::UnexpectedEof => Ok(None),
        _ if ryn_api::fault::Fault::of_device_io(&error, Access::Read).is_some() => Err(error),
        _ => Ok(None),
    }
}

pub const SIDECAR_EXTENSIONS: [&str; 10] = [
    "mbp", "tan", "pdr", "ea", "apnx", "phl", "mbp1", "mbs", "han", "sdr",
];

/// Another program puts an `.apnx` file, which holds only page numbers, beside a new book.
fn holds_reading_state(path: &Path) -> bool {
    let has_state = |path: &Path| {
        !path
            .extension()
            .is_some_and(|extension| extension.eq_ignore_ascii_case("apnx"))
    };
    match fs::read_dir(path) {
        Ok(entries) => entries.flatten().any(|entry| has_state(&entry.path())),
        Err(_) => has_state(path),
    }
}

pub fn is_kindle(mount: &Path) -> bool {
    is_kindle_volume(&Mount::at(mount))
}

fn is_kindle_label(label: &str) -> bool {
    label.to_ascii_lowercase().starts_with("kindle")
}

fn is_kindle_volume(volume: &Mount) -> bool {
    let mount = &volume.path;
    if !mount.join(DOCUMENTS).is_dir()
        || !mount.join("system").is_dir()
        || mount.join(".kobo").exists()
    {
        return false;
    }
    let named = volume.label.as_deref().is_some_and(is_kindle_label);
    let signs = [
        "system/userannotlog",
        "system/version.txt",
        "system/vocabulary",
        THUMBNAILS,
        BOOKLET_READER,
        SEARCH_INDEX,
        ACTIVE_CONTENT,
    ];
    named || signs.iter().any(|s| mount.join(s).exists())
}

/// The signs of firmware 5 come first: such a Kindle can have `.mbp` files too, and no firmware 1
/// to 4 has these signs.
pub fn generation(mount: &Path) -> Generation {
    let modern_signs = ["system/version.txt", "system/vocabulary", THUMBNAILS];
    let (folders, files) = walk(&mount.join(DOCUMENTS));
    let has_sdr = folders
        .iter()
        .any(|d| d.extension().is_some_and(|e| e.eq_ignore_ascii_case("sdr")));
    if has_sdr || modern_signs.iter().any(|s| mount.join(s).exists()) {
        return Generation::Modern;
    }
    let classic_signs = ["system/userannotlog", BOOKLET_READER, ACTIVE_CONTENT];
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

pub fn is_sdr(name: &str) -> bool {
    let bytes = name.as_bytes();
    bytes
        .len()
        .checked_sub(4)
        .and_then(|at| bytes.get(at..))
        .is_some_and(|end| end.eq_ignore_ascii_case(b".sdr"))
}

pub fn walk(root: &Path) -> (Vec<PathBuf>, Vec<PathBuf>) {
    walk_in(root, false).unwrap_or_default()
}

pub fn walk_checked(root: &Path) -> Result<(Vec<PathBuf>, Vec<PathBuf>), KindleError> {
    walk_in(root, true)
}

fn walk_in(root: &Path, checked: bool) -> Result<(Vec<PathBuf>, Vec<PathBuf>), KindleError> {
    let mut folders = Vec::new();
    let mut files = Vec::new();
    if !fs::symlink_metadata(root).is_ok_and(|m| m.is_dir()) {
        return Ok((folders, files));
    }
    let fault = |dir: &Path, error: std::io::Error| -> Result<(), KindleError> {
        match no_data::<()>(error) {
            Err(error) if checked => Err(read_error(dir)(error)),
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
                Err(error) if checked => listing_error(&dir, error)?,
                Err(_) => {}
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

fn volume_name(label: Option<String>) -> String {
    label
        .filter(|label| is_kindle_label(label))
        // Not UI text: the name of a device: the name of a product.
        .unwrap_or_else(|| "Kindle".to_owned())
}

pub fn detect_in(mount_roots: &[PathBuf]) -> Vec<KindleDevice> {
    let mut devices: Vec<KindleDevice> = ryn_device::drives::mounts(mount_roots)
        .into_iter()
        .filter_map(KindleDevice::of_volume)
        .collect();
    devices.sort_by(|a, b| a.mount.cmp(&b.mount));
    devices
}

pub fn detect(mount_root: &Path) -> Vec<KindleDevice> {
    detect_in(&[mount_root.to_owned()])
}

pub(crate) fn book_paths(mount: &Path) -> Vec<String> {
    books_in(mount, &walk(&mount.join(DOCUMENTS)).1)
}

pub(crate) fn book_paths_checked(mount: &Path) -> Result<Vec<String>, KindleError> {
    Ok(books_in(mount, &walk_checked(&mount.join(DOCUMENTS))?.1))
}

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

/// Amazon adds an ID after `_` (`Meditations_B01N3UKC6N.azw`), and `-cdeKey` to the name of a
/// personal document.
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

pub fn sidecar(book: &Path, extension: &str) -> Option<PathBuf> {
    sidecar_in(book, extension, &FatFolders::default())
}

fn sidecar_in(book: &Path, extension: &str, folders: &FatFolders) -> Option<PathBuf> {
    sidecar_checked_in(book, extension, folders).ok().flatten()
}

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

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Form {
    Short,
    Full,
}

impl Form {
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

/// `None`: every book file of the name owns the file, the safe choice for a removal.
fn kinds_of(extension: &str) -> Option<&'static [&'static str]> {
    match extension.to_ascii_lowercase().as_str() {
        "mbp" => Some(&["mobi", "azw", "prc", "txt"]),
        "mbs" | "mbp1" => Some(&["mobi", "azw", "prc"]),
        // KF8, also in a book file with the extension of a MOBI book.
        "han" => Some(&["azw3", "mobi", "azw", "prc"]),
        "pdr" => Some(&["pdf"]),
        "tan" => Some(&["azw1", "tpz"]),
        _ => None,
    }
}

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

pub(crate) fn is_book_name(name: &str) -> bool {
    let clippings = clippings::CLIPPINGS.rsplit('/').next();
    clippings.is_none_or(|clippings| !name.eq_ignore_ascii_case(clippings))
        && Path::new(name)
            .extension()
            .and_then(|e| e.to_str())
            .is_some_and(|e| BOOK_EXTENSIONS.contains(&e.to_ascii_lowercase().as_str()))
}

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
    pub last_read: Option<u64>,
    pub at: Option<Timestamp>,
    pub annotations: Vec<DeviceAnnotation>,
    /// The file is there but is damaged, too large, or of a text that Readwyn does not read: an
    /// empty `annotations` then does not say that the Kindle has none.
    pub unread_highlights: bool,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Annotations {
    pub found: Vec<DeviceAnnotation>,
    pub unread: HashSet<String>,
    pub unsure: HashSet<String>,
}

#[derive(Default)]
struct Clipped {
    of_book: HashMap<String, Vec<clippings::Clipping>>,
    unsure: HashSet<String>,
}

impl KindleDevice {
    fn of_volume(volume: Mount) -> Option<KindleDevice> {
        is_kindle_volume(&volume).then(|| KindleDevice {
            name: volume_name(volume.label),
            generation: generation(&volume.path),
            mount: volume.path,
        })
    }

    pub fn at(mount: &Path) -> Option<KindleDevice> {
        KindleDevice::of_volume(Mount::at(mount))
    }

    pub fn device_id(&self) -> Option<String> {
        ryn_device::identity::read_device_id(&self.mount)
    }

    pub fn write_device_id(&self, id: &str) -> Result<(), KindleError> {
        Ok(ryn_device::identity::write_device_id_at(&self.mount, id)?)
    }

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

    fn has_vocabulary_builder(&self) -> bool {
        // Firmware 5.0 to 5.2 writes no version.
        let version = self.firmware().unwrap_or_default();
        let version: Vec<u32> = version.split('.').map_while(|p| p.parse().ok()).collect();
        version.as_slice() >= [5, 4, 2].as_slice() || self.mount.join("system/vocabulary").exists()
    }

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
                if !self.has_vocabulary_builder() {
                    out.push(item(
                        DeviceFeature::MyWords,
                        text!("kindle-lacks-early-words"),
                    ));
                }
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
            for (feature, reason) in [
                (DeviceFeature::Firmware, text!("kindle-mtp-lacks-firmware")),
                (DeviceFeature::MyWords, text!("kindle-mtp-lacks-words")),
            ] {
                let reason = reason.to_owned();
                match out.iter_mut().find(|u| u.feature == feature) {
                    Some(u) => u.reason = reason,
                    None => out.push(UnavailableFeature { feature, reason }),
                }
            }
        }
        out
    }

    pub fn space(&self) -> Option<ryn_device::facts::Space> {
        ryn_device::facts::space(&self.mount)
    }

    pub fn book_count(&self) -> u32 {
        book_paths(&self.mount).len() as u32
    }

    pub fn calibre_books(&self) -> Vec<CalibreEntry> {
        ryn_device::calibre::read_calibre_list(&self.mount, false)
    }

    pub fn calibre_books_checked(&self) -> Result<Vec<CalibreEntry>, KindleError> {
        Ok(ryn_device::calibre::read_calibre_list_checked(
            &self.mount,
            false,
        )?)
    }

    pub fn file_of(&self, key: &str) -> Option<PathBuf> {
        self.device_file_of(key).ok()
    }

    pub fn file_of_with(&self, key: &str, finder: &mut FileFinder) -> Option<PathBuf> {
        self.device_file_with(key, finder).ok()
    }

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

    fn device_file_of(&self, key: &str) -> Result<PathBuf, KindleError> {
        self.device_file_with(key, &mut FileFinder::new())
    }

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

    pub fn find_book_file(&self, book: &DeviceBook, finder: &mut FileFinder) -> Option<PathBuf> {
        finder.find(&self.mount, &book.path)
    }

    pub fn book_state(&self, path: &str) -> BookState {
        self.book_state_checked(path).unwrap_or_default()
    }

    pub fn book_state_checked(&self, path: &str) -> Result<BookState, KindleError> {
        self.book_state_checked_with(path, &mut FileFinder::new(), &FatFolders::default())
    }

    pub(crate) fn header_with(
        &self,
        path: &str,
        finder: &mut FileFinder,
    ) -> Result<Option<header::BookHeader>, KindleError> {
        let Some(file) = finder.find_checked(&self.mount, path)? else {
            return Ok(None);
        };
        header::read_header_checked(&file).map_err(read_error(&file))
    }

    fn book_state_with(
        &self,
        path: &str,
        finder: &mut FileFinder,
        folders: &FatFolders,
    ) -> BookState {
        self.book_state_checked_with(path, finder, folders)
            .unwrap_or_default()
    }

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
            .map_err(read_error(&file))?
            .and_then(|h| h.unique_id);
        let at = mbp
            .modified
            .map(|s| Timestamp(i64::from(s) * 1000))
            .or_else(|| modified(&mbp_file));
        // The annotations before the damage can lack their note or their range.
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

    pub fn clippings(&self) -> HashMap<String, Vec<clippings::Clipping>> {
        let entries = self.calibre_books();
        self.clippings_of(
            &book_paths(&self.mount),
            &CalibreIndex::new(&entries),
            false,
            &mut FileFinder::new(),
            &FatFolders::default(),
        )
        .unwrap_or_default()
        .of_book
    }

    /// If not, the highlights come from `My Clippings.txt`. The order is that of
    /// [`Self::unplaced_book_state_with`]: two sources would give each highlight twice.
    fn highlights_have_text(
        &self,
        path: &str,
        finder: &mut FileFinder,
        folders: &FatFolders,
    ) -> Result<bool, KindleError> {
        let Some(header) = self.header_with(path, finder)? else {
            return Ok(false);
        };
        let Some(file) = finder.find_checked(&self.mount, path)? else {
            return Ok(true);
        };
        // A classic Kindle keeps the state of a KF8 book in a `.han` file, which no code reads.
        if !header.protected && sidecar_checked_in(&file, "han", folders)?.is_none() {
            return Ok(true);
        }
        if krds::sdr_folder_checked_in(&file, folders)?.is_some() {
            return Ok(!header.protected);
        }
        Ok(sidecar_checked_in(&file, "mbp", folders)?.is_some())
    }

    fn clippings_of(
        &self,
        paths: &[String],
        calibre: &CalibreIndex<'_>,
        checked: bool,
        finder: &mut FileFinder,
        folders: &FatFolders,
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
        let mut all = clippings::parse(&String::from_utf8_lossy(&bytes));
        if all.is_empty() {
            return Ok(Clipped::default());
        }
        // Every book takes part, so that the longest title wins: the clipping "Dune Messiah" goes
        // to the MOBI book of that title, not to the KFX book "Dune".
        let mut readable: HashSet<String> = HashSet::new();
        let mut books: Vec<NamedBook> = Vec::new();
        for path in paths {
            let header = match self.header_with(path, finder) {
                Err(error) if checked => return Err(error),
                header => header.ok().flatten(),
            };
            if header.is_some() {
                match self.highlights_have_text(path, finder, folders) {
                    Err(error) if checked => return Err(error),
                    Ok(false) => {}
                    _ => {
                        readable.insert(path.clone());
                    }
                }
            }
            books.push(named_book(calibre, path, header));
        }
        ryn_device::titles::join_titles_with_brackets(
            all.iter_mut().map(|c| (&mut c.title, &mut c.author)),
            &books,
        );
        let by_title = clippings::by_book(&all, &books);
        Ok(Clipped {
            of_book: by_title
                .found
                .into_iter()
                .filter(|(path, _)| !readable.contains(path))
                .map(|(path, clips)| (path, clips.into_iter().cloned().collect()))
                .collect(),
            unsure: by_title
                .shared
                .into_iter()
                .filter(|path| !readable.contains(path))
                .collect(),
        })
    }

    pub fn list_books(&self) -> Vec<DeviceBook> {
        self.books(false).unwrap_or_default()
    }

    pub fn list_books_checked(&self) -> Result<Vec<DeviceBook>, KindleError> {
        self.books(true)
    }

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
        let mut finder = FileFinder::new();
        let folders = FatFolders::default();
        let clipped = self.clippings_of(&paths, &calibre, checked, &mut finder, &folders)?;
        let mut books = Vec::new();
        for path in paths {
            let header = match self.header_with(&path, &mut finder) {
                Err(error) if checked => return Err(error),
                header => header.ok().flatten(),
            };
            let entry = calibre_entry(&calibre, &path);
            let clip = clipped.of_book.get(&path).and_then(|c| c.first());
            let title = entry
                .map(|e| e.title.clone())
                .filter(|t| !t.is_empty())
                .or_else(|| header.as_ref().and_then(|h| h.title.clone()))
                .or_else(|| {
                    // A title with a series after it would not match the title of the library.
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

    pub fn read_annotations(&self) -> Vec<DeviceAnnotation> {
        self.read_annotations_checked().unwrap_or_default().found
    }

    /// A fault of the disk is an error: a sync would take the highlights of the file as removed.
    pub fn read_annotations_checked(&self) -> Result<Annotations, KindleError> {
        let entries = self.calibre_books_checked()?;
        let paths = book_paths_checked(&self.mount)?;
        let mut finder = FileFinder::new();
        let folders = FatFolders::default();
        let calibre = CalibreIndex::new(&entries);
        let clipped = self.clippings_of(&paths, &calibre, true, &mut finder, &folders)?;
        let clippings_file = self.mount.join(clippings::CLIPPINGS);
        let clippings_too_large = fs::symlink_metadata(clippings_file)
            .is_ok_and(|m| m.is_file() && m.len() > MAX_CLIPPINGS_FILE);
        let mut all = Annotations::default();
        for path in &paths {
            let state = self.book_state_checked_with(path, &mut finder, &folders)?;
            all.found.extend(state.annotations);
            let clips: Vec<&clippings::Clipping> =
                clipped.of_book.get(path).into_iter().flatten().collect();
            let from_clippings = clippings::annotations(path, &clips);
            let mut unread = state.unread_highlights;
            if unread && !from_clippings.is_empty() {
                // The `.sdr` files of a protected book give no text, so the clippings are enough.
                unread = self.header_with(path, &mut finder)?.is_none();
            }
            if clippings_too_large {
                unread |= !self.highlights_have_text(path, &mut finder, &folders)?;
            }
            if unread {
                all.unread.insert(path.clone());
            }
            if clipped.unsure.contains(path) {
                all.unsure.insert(path.clone());
            }
            all.found.extend(from_clippings);
        }
        Ok(all)
    }

    pub fn read_sidecar_annotations(&self) -> Result<Vec<DeviceAnnotation>, KindleError> {
        let (folders, files) = walk_checked(&self.mount.join(DOCUMENTS))?;
        self.sidecar_annotations_in(&folders, &files)
    }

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

    /// It reads no text of a book: in the mirror of an MTP Kindle (`ryn-mtp`), only the head of the
    /// file can be there.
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

    pub fn book_version(&self, _book: &DeviceBook) -> Option<String> {
        None
    }

    pub fn write_book(&self, bytes: &[u8], relative: &str) -> Result<bool, KindleError> {
        self.write_book_with(bytes, relative, &mut FileFinder::new())
    }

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
        if read_limited(&target, bytes.len() as u64).as_deref() == Some(bytes) {
            return Ok(false);
        }
        let _write = ryn_device::facts::begin_write(&self.mount);
        let parent = target.parent().expect("a device path is below the mount");
        fs::create_dir_all(parent).map_err(write_error(parent))?;
        let temp = ryn_device::files::temp_file_of(&target);
        ryn_device::files::write_through(&temp, &target, |file| {
            std::io::Write::write_all(file, bytes)
        })?;
        finder.learn(&self.mount, &target);
        Ok(true)
    }

    pub fn remove_book(&self, key: &str) -> Result<bool, KindleError> {
        self.remove_book_noted(key, None)
    }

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

    /// `None` if the book at `key` has the unique ID `uid`, or the Kindle keeps no highlights or
    /// progress for it. These hold places in the old text: they would mark other words of a new book.
    pub fn state_of_another_book(
        &self,
        key: &str,
        uid: u32,
        finder: &mut FileFinder,
    ) -> Result<Option<ryn_device::journal::Removal>, KindleError> {
        let there = self
            .file_of_checked_with(key, finder)?
            .is_some_and(|file| file.is_file());
        let header = self.header_with(key, finder)?;
        if !there || header.is_some_and(|header| header.unique_id == Some(uid)) {
            return Ok(None);
        }
        let mut removal = self.removal_of(key)?;
        removal.folders.clear();
        let mut beside = removal.beside.iter().map(|path| self.mount.join(path));
        Ok(beside
            .any(|path| holds_reading_state(&path))
            .then_some(removal))
    }

    pub fn replace_book(
        &self,
        bytes: &[u8],
        old: &ryn_device::journal::Removal,
        backup_root: Option<&Path>,
        finder: &mut FileFinder,
    ) -> Result<bool, KindleError> {
        let _write = ryn_device::facts::begin_write(&self.mount);
        ryn_device::journal::replace_book(&self.mount, backup_root, old, bytes, || {
            self.write_book_with(bytes, &old.book, finder)
        })
    }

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
                        // The KRDS files of the format of the book go too: else the other book
                        // reads them once it is alone.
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

fn calibre_entry<'a>(calibre: &CalibreIndex<'a>, path: &str) -> Option<&'a CalibreEntry> {
    let lpath = path.strip_prefix(&format!("{DOCUMENTS}/")).unwrap_or(path);
    calibre.first_of(false, &[path, lpath])
}

fn named_book(
    calibre: &CalibreIndex<'_>,
    path: &str,
    header: Option<header::BookHeader>,
) -> NamedBook {
    let entry = calibre_entry(calibre, path);
    let mut names = vec![file_title(path)];
    names.extend(entry.map(|e| e.title.clone()));
    let mut authors: Vec<String> = entry.and_then(|e| e.authors.clone()).into_iter().collect();
    if let Some(header) = header {
        names.extend(header.title);
        authors.extend(header.authors);
    }
    NamedBook {
        path: path.to_owned(),
        names,
        authors,
    }
}

fn file_stem(path: &str) -> String {
    let name = path.rsplit('/').next().unwrap_or(path);
    name.rsplit_once('.')
        .map_or(name, |(stem, _)| stem)
        .to_owned()
}

/// The ID is the same at every read, so Readwyn does not add a highlight twice.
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

fn merge(path: &str, uid: Option<u32>, found: &[mbp::MbpAnnotation]) -> Vec<DeviceAnnotation> {
    let mut out: Vec<DeviceAnnotation> = Vec::new();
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
        headings: None,
    }
}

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

#[cfg(test)]
#[path = "lib_clippings_of_a_title_with_brackets_tests.rs"]
mod clippings_of_a_title_with_brackets_tests;

#[cfg(test)]
#[path = "lib_books_of_names_in_nfd_tests.rs"]
mod books_of_names_in_nfd_tests;

#[cfg(test)]
#[path = "lib_listing_that_fails_after_its_entries_tests.rs"]
mod listing_that_fails_after_its_entries_tests;

#[cfg(test)]
#[path = "lib_highlights_from_the_clippings_tests.rs"]
mod highlights_from_the_clippings_tests;
