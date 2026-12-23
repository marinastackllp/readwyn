//! The copy leaves out a file with a long name. FAT allows 255 UTF-16 units (100 CJK characters are
//! 300 bytes of UTF-8), but this computer and the server allow 255 bytes.
//! A placeholder with such a name fails with `ENAMETOOLONG`, and with it every sync and send of the
//! device.

use ryn_text::text;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};

use ryn_api::fault::Fault;
use ryn_api::{ApiError, ApiResult};
use ryn_formats::palm;
use ryn_hash::sha256_hex;
use sha2::{Digest, Sha256};

use ryn_device::android_tolino::{self, AndroidTolino};
use ryn_device::identity::ID_FOLDER;
use ryn_kobo::files::{
    DATABASE, DATABASE_CHANGES, DATABASE_JOURNAL, DATABASE_JOURNALS, DATABASE_NAME,
};

use crate::wired::Wired;

fn small_files() -> impl Iterator<Item = &'static str> {
    ryn_kobo::files::SYNC_FILES
        .into_iter()
        .chain(ryn_device::calibre::FILES)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BookFiles {
    Placeholders,
    Epubs,
    /// A path on the card starts with `card:`.
    /// With an empty placeholder, the send leaves the old size in the row, and the Kobo adds the
    /// book again as a new book.
    Named(Vec<String>),
    Listing,
    /// The head of each book ([`DeviceCopy::copy_head`]), for an Android Tolino: the sync
    /// finds the book of an entry of `notes.txt` by the title in the package of the EPUB.
    Heads,
}

impl BookFiles {
    fn named(&self, on_card: bool) -> Vec<String> {
        let BookFiles::Named(paths) = self else {
            return Vec::new();
        };
        paths
            .iter()
            .filter_map(|path| match path.strip_prefix("card:") {
                Some(path) => on_card.then(|| path.to_owned()),
                None => (!on_card).then(|| path.clone()),
            })
            .collect()
    }
}

pub struct DeviceCopy {
    mount: PathBuf,
    root: PathBuf,
    card: Option<Box<DeviceCopy>>,
    on_card: bool,
    hashes: BTreeMap<String, String>,
    server: Option<PathBuf>,
    backups: PathBuf,
    backup: Option<PathBuf>,
    kindle: bool,
    empty: BTreeSet<String>,
    /// In bytes of UTF-8.
    name_limit: usize,
    left: LeftOut,
    listing: bool,
}

#[derive(Debug, Default)]
struct LeftOut {
    paths: BTreeSet<String>,
    forms: FatPaths,
    books: Vec<LeftOutBook>,
    stand_ins: BTreeMap<String, usize>,
    /// The keys are paths in `fat_form`: the server lists a book by its path in NFC.
    stand_in_books: HashMap<String, usize>,
    stand_in_forms: FatPaths,
}

#[derive(Debug, Default)]
struct FatPaths {
    files: HashSet<String>,
    folders: HashSet<String>,
}

impl FatPaths {
    fn add(&mut self, relative: &str, folder_parts: Option<usize>) {
        if let Some(parts) = folder_parts {
            let folder: Vec<&str> = relative.split('/').take(parts).collect();
            self.folders
                .insert(ryn_device::files::fat_form(&folder.join("/")));
        }
        self.files.insert(ryn_device::files::fat_form(relative));
    }

    fn names(&self, relative: &str) -> bool {
        if self.files.is_empty() && self.folders.is_empty() {
            return false;
        }
        let form = ryn_device::files::fat_form(relative);
        self.files.contains(&form)
            || self.folders.contains(&form)
            || form
                .match_indices('/')
                .any(|(end, _)| self.folders.contains(&form[..end]))
    }
}

#[derive(Debug, Clone)]
struct LeftOutBook {
    key: String,
    title: String,
    author: Option<String>,
    percent_read: Option<f32>,
    in_database: bool,
}

fn io(path: &Path, error: std::io::Error) -> ApiError {
    match ryn_device::mac_fault(path, &error) {
        Some(fault) => ApiError::new(ryn_api::ErrorKind::Io, fault.message()),
        None => ryn_api::fault::io_error(path, &error),
    }
}

fn copy_folder_name() -> String {
    // Not UI text: the name of a folder.
    format!("{}-{}", std::process::id(), uuid::Uuid::new_v4().simple())
}

/// A second copy of the app can sync an e-reader at the same time: its copy must stay whole.
fn remove_stopped_copies(copies: &Path) {
    for entry in fs::read_dir(copies).into_iter().flatten().flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        if ryn_server::removal::is_moved(&name) {
            let remover = ryn_server::removal::removal_process(&name);
            if !remover.is_some_and(ryn_api::fs_temp::process_runs) {
                let folder = entry.path();
                let _ = std::thread::Builder::new()
                    .name("ryn-remove".into())
                    .spawn(move || {
                        let _ = fs::remove_dir_all(&folder);
                    });
            }
            continue;
        }
        if name.starts_with('.') {
            continue;
        }
        let process = name
            .split_once('-')
            .and_then(|(pid, _)| pid.parse::<u32>().ok());
        if process.is_some_and(ryn_api::fs_temp::process_runs) {
            continue;
        }
        ryn_server::removal::remove_later(&entry.path());
    }
}

fn device_fault_error(mount: &Path, fault: Fault) -> ApiError {
    ryn_device::files::device_fault(mount, fault, &ryn_core::devices::SYNCED_FILES).error()
}

fn device_io(mount: &Path, path: &Path, error: std::io::Error) -> ApiError {
    match Fault::of_device_io(&error) {
        Some(fault) => device_fault_error(mount, fault),
        None => ryn_api::fault::device_io_error(path, &error),
    }
}

fn kindle_error(mount: &Path, error: ryn_kindle::KindleError) -> ApiError {
    match error.fault() {
        Some(fault) => device_fault_error(mount, fault),
        None => ApiError::other(error.to_string()),
    }
}

fn device_read_error(mount: &Path, path: &Path, error: std::io::Error) -> ApiError {
    match fs::symlink_metadata(path) {
        Ok(m) if m.file_type().is_symlink() => ApiError::invalid(text!("client-device-link")),
        Ok(m) if !m.is_file() => ApiError::invalid(text!("client-device-changed")),
        _ if error.kind() == std::io::ErrorKind::InvalidInput => {
            ApiError::invalid(text!("client-device-changed"))
        }
        _ => device_io(mount, path, error),
    }
}

fn device_write_error(mount: &Path, error: ryn_device::DeviceError) -> ApiError {
    match error.fault() {
        Some(fault) => device_fault_error(mount, fault),
        // Not UI text: an error for developers: a fault that is not of the computer.
        None => ApiError::new(ryn_api::ErrorKind::Io, error.to_string()),
    }
}

/// The largest file that the copy reads: the largest file of FAT32.
const MAX_COPIED_FILE: u64 = u32::MAX as u64;

/// The server of another Mac names these paths. None may leave the device, or name a file by a
/// second spelling that skips the checks of the write-back.
fn plain(relative: &str) -> bool {
    !relative.is_empty()
        && !ryn_device::files::has_backslash_or_colon(relative)
        && !relative.starts_with('/')
        && !relative.contains('\0')
        && relative
            .split('/')
            .all(|part| !part.is_empty() && part != "." && part != "..")
}

/// A link on the e-reader can point at any file of this Mac.
fn on_device(mount: &Path, relative: &str) -> Option<PathBuf> {
    if !plain(relative) {
        return None;
    }
    ryn_device::files::inside_root(mount, relative)
}

fn extension_of(relative: &str) -> String {
    relative
        .rsplit('/')
        .next()
        .and_then(|name| name.rsplit_once('.'))
        .map(|(_, extension)| extension.to_ascii_lowercase())
        .unwrap_or_default()
}

// Not UI text: file extensions.
const PALM_EXTENSIONS: [&str; 4] = ["mobi", "azw", "azw3", "prc"];

fn palm_extension(relative: &str) -> bool {
    PALM_EXTENSIONS.contains(&extension_of(relative).as_str())
}

fn kindle_clippings(relative: &str) -> bool {
    relative.eq_ignore_ascii_case(ryn_kindle::clippings::CLIPPINGS)
}

/// A Kindle takes the time of a reading from the time of a file.
fn write_with_time(
    target: &Path,
    bytes: &[u8],
    modified: Option<std::time::SystemTime>,
) -> std::io::Result<()> {
    use std::io::Write;
    let mut file = fs::File::create(target)?;
    file.write_all(bytes)?;
    if let Some(time) = modified {
        let _ = file.set_modified(time);
    }
    Ok(())
}

fn regular_file(path: &Path) -> bool {
    fs::symlink_metadata(path).is_ok_and(|m| m.is_file())
}

fn real_folder(mount: &Path, relative: &str) -> bool {
    plain(relative)
        && ryn_device::files::no_links_below(mount, relative)
        && fs::symlink_metadata(mount.join(relative)).is_ok_and(|m| m.is_dir())
}

/// The copy opens the database itself, and SQLite follows a link and writes into the `-shm` file.
fn check_kobo_database(mount: &Path) -> ApiResult<()> {
    let odd_folder =
        fs::symlink_metadata(mount.join(ryn_kobo::files::FOLDER)).is_ok_and(|m| !m.is_dir());
    let database = fs::symlink_metadata(mount.join(DATABASE)).is_ok();
    if !odd_folder && !database {
        return Ok(());
    }
    kobo_at(mount)
        .checked_database()
        .map(|_| ())
        .map_err(|e| kobo_error(mount, e))
}

fn kobo_at(mount: &Path) -> ryn_kobo::KoboDevice {
    ryn_kobo::KoboDevice {
        mount: mount.to_owned(),
        name: String::new(),
        card: None,
    }
}

fn kobo_error(mount: &Path, error: ryn_kobo::KoboError) -> ApiError {
    match error.fault() {
        Some(fault) => device_fault_error(mount, fault),
        None => ApiError::other(error.to_string()),
    }
}

fn relative_to(mount: &Path, path: &Path) -> Option<String> {
    Some(ryn_parse::path::slash_path(path.strip_prefix(mount).ok()?))
}

impl DeviceCopy {
    pub fn make(mount: &Path, copies: &Path, backups: &Path) -> ApiResult<DeviceCopy> {
        DeviceCopy::make_with(mount, copies, backups, BookFiles::Placeholders)
    }

    pub fn make_with(
        mount: &Path,
        copies: &Path,
        backups: &Path,
        books: BookFiles,
    ) -> ApiResult<DeviceCopy> {
        DeviceCopy::make_limited(
            mount,
            copies,
            backups,
            books,
            ryn_device::files::MAX_NAME_BYTES,
        )
    }

    pub fn make_limited(
        mount: &Path,
        copies: &Path,
        backups: &Path,
        books: BookFiles,
        name_limit: usize,
    ) -> ApiResult<DeviceCopy> {
        if !ryn_kindle::is_kindle(mount) {
            check_kobo_database(mount)?;
        }
        remove_stopped_copies(copies);
        let folder = copies.join(copy_folder_name());
        let mut copy = DeviceCopy::empty(mount, &folder, backups, false, name_limit)?;
        copy.listing = books == BookFiles::Listing;
        if copy.kindle {
            copy.copy_kindle()?;
            copy.still_there()?;
            copy.check_whole()?;
            return Ok(copy);
        }
        for relative in small_files() {
            copy.copy_file(relative)?;
        }
        copy.copy_folder(ID_FOLDER)?;
        let tolino = AndroidTolino::at(mount);
        if tolino.is_some() {
            if real_folder(mount, android_tolino::APP_FOLDER) {
                copy.make_copy_folder(&copy.root.join(android_tolino::APP_FOLDER))?;
            }
            for relative in android_tolino::SYNC_FILES {
                copy.copy_file(relative)?;
            }
        }
        let dict = mount.join(ryn_kobo::files::DICTIONARIES);
        let dictionaries: Vec<String> = if real_folder(mount, ryn_kobo::files::DICTIONARIES) {
            ryn_kobo::words::dictionary_files(mount)
                .into_iter()
                .filter(|name| regular_file(&dict.join(name)))
                .collect()
        } else {
            Vec::new()
        };
        if !dictionaries.is_empty() {
            let dir = copy.root.join(ryn_kobo::files::DICTIONARIES);
            copy.make_copy_folder(&dir)?;
            for name in dictionaries {
                let _ = fs::write(dir.join(name), b"");
            }
        }
        let device = ryn_kobo::detect(mount.parent().unwrap_or(mount))
            .into_iter()
            .find(|d| d.mount == mount);
        let annotations = match device.as_ref().map(ryn_kobo::KoboDevice::read_annotations) {
            Some(Ok(annotations)) => annotations,
            Some(Err(error)) => match error.fault() {
                Some(fault) => return Err(device_fault_error(mount, fault)),
                None => Vec::new(),
            },
            None => Vec::new(),
        };
        let annotated = |on_card: bool| {
            let mut paths: Vec<String> = annotations
                .iter()
                .filter(|a| a.on_card == on_card)
                .map(|a| a.book_path.clone())
                .collect();
            paths.sort();
            paths.dedup();
            paths
        };
        copy.copy_books(&annotated(false))?;
        copy.copy_books(&books.named(false))?;
        let others = if tolino.is_some() {
            &BookFiles::Heads
        } else {
            &books
        };
        copy.placeholders(Path::new(""), others)?;
        if let Some(card) = device.as_ref().and_then(|device| device.card.as_deref()) {
            copy.copy_card(card, &annotated(true), &books)?;
        }
        let leaves_out_books = |copy: &DeviceCopy| {
            copy.left
                .paths
                .iter()
                .any(|relative| ryn_kobo::is_book_file(relative))
        };
        if leaves_out_books(&copy) || copy.card.as_deref().is_some_and(leaves_out_books) {
            let books = match device.as_ref().map(ryn_kobo::KoboDevice::list_books) {
                Some(Ok(books)) => Some(books),
                Some(Err(error)) => match error.fault() {
                    Some(fault) => return Err(device_fault_error(mount, fault)),
                    None => None,
                },
                None => tolino
                    .map(|tolino| ryn_core::devices::Ereader::Tolino(tolino).list_books())
                    .transpose()?,
            };
            copy.settle_left_out(books.as_deref())?;
            if let Some(card) = copy.card.as_mut() {
                card.settle_left_out(books.as_deref())?;
            }
        }
        copy.still_there()?;
        copy.check_whole()?;
        if let Some(card) = copy.card.as_deref() {
            card.still_there()?;
            card.check_whole()?;
        }
        Ok(copy)
    }

    /// Copies the card of a Kobo at `card`, with the book files at `annotated` in full. The
    /// card is a volume of its own beside the device, as on this Mac: the server finds it as
    /// the card of the Kobo by its calibre location code.
    fn copy_card(&mut self, card: &Path, annotated: &[String], books: &BookFiles) -> ApiResult<()> {
        let mut copied =
            DeviceCopy::empty(card, self.folder(), &self.backups, true, self.name_limit)?;
        for relative in ryn_device::calibre::FILES {
            copied.copy_file(relative)?;
        }
        copied.copy_books(annotated)?;
        copied.copy_books(&books.named(true))?;
        copied.placeholders(Path::new(""), books)?;
        self.card = Some(Box::new(copied));
        Ok(())
    }

    /// An empty copy of the volume at `mount`, in a folder of its name in `folder`. The root
    /// of a drive of Windows (`E:\`) has no file name, and the two volumes of a Kobo can have
    /// the same name: then the folder gets a name that `folder` does not have yet.
    fn empty(
        mount: &Path,
        folder: &Path,
        backups: &Path,
        on_card: bool,
        name_limit: usize,
    ) -> ApiResult<DeviceCopy> {
        let taken = ryn_device::files::fat_names(folder);
        let volume = mount
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .into_iter()
            // Not UI text: the names of folders: the volume name of a Kobo, and of its card.
            .chain(["KOBOeReader", "KOBOCard"].map(str::to_owned))
            .find(|name| !taken.contains(&ryn_device::files::fat_form(name)))
            .unwrap_or_default();
        let root = folder.join(volume);
        // The volume, the copy, `Device copies`, the cache root, and `~/.cache` (a new home on
        // Linux may not have it), but never the home.
        ryn_api::fs_temp::make_folders(&root, 5).map_err(|e| io(&root, e))?;
        Ok(DeviceCopy {
            mount: mount.to_owned(),
            root,
            card: None,
            on_card,
            hashes: BTreeMap::new(),
            server: None,
            backups: backups.to_owned(),
            backup: None,
            // A volume with the signs of both is a Tolino, as for the sync.
            kindle: !on_card
                && ryn_kindle::is_kindle(mount)
                && !android_tolino::is_android_tolino(mount),
            empty: BTreeSet::new(),
            name_limit,
            left: LeftOut::default(),
            listing: false,
        })
    }

    /// Never make the root again: a copy without its files would show the server an e-reader
    /// without its database.
    fn make_copy_folder(&self, dir: &Path) -> ApiResult<()> {
        let levels = dir
            .strip_prefix(&self.root)
            .map_or(0, |rest| rest.components().count());
        ryn_api::fs_temp::make_folders(dir, levels).map_err(|e| self.copy_error(dir, e))
    }

    fn copy_error(&self, path: &Path, error: std::io::Error) -> ApiError {
        if self.root.is_dir() {
            io(path, error)
        } else {
            Fault::FolderGone.error()
        }
    }

    fn check_whole(&self) -> ApiResult<()> {
        if !self.root.is_dir() {
            return Err(Fault::FolderGone.error());
        }
        if self.hashes.keys().any(|relative| {
            !self.empty.contains(relative) && !regular_file(&self.root.join(relative))
        }) {
            return Err(Fault::FileGone.error());
        }
        Ok(())
    }

    /// A folder that does not read stops the copy: without its books, the server would write them
    /// again as new books.
    fn copy_books(&mut self, paths: &[String]) -> ApiResult<()> {
        let mut finder = ryn_device::files::FileFinder::new();
        for path in paths {
            let stored = match finder.stored_checked(&self.mount, path) {
                Ok(stored) => stored,
                Err(ryn_device::DeviceError::Io { path, source }) => {
                    return Err(device_io(&self.mount, &path, source));
                }
                Err(error) => return Err(ApiError::other(error.to_string())),
            };
            let Some(file) = stored else {
                continue;
            };
            let Ok(relative) = file.strip_prefix(&self.mount) else {
                continue;
            };
            let relative = ryn_parse::path::slash_path(relative);
            self.copy_file(&relative)?;
        }
        Ok(())
    }

    pub fn folder(&self) -> &Path {
        self.root.parent().unwrap_or(&self.root)
    }

    pub fn folder_empty_files(&self) -> Vec<String> {
        let mut files = Vec::new();
        for copy in std::iter::once(self).chain(self.card.as_deref()) {
            let Some(volume) = copy.root.file_name() else {
                continue;
            };
            let volume = volume.to_string_lossy();
            files.extend(
                copy.empty
                    .iter()
                    .map(|relative| format!("{volume}/{relative}")),
            );
        }
        files
    }

    pub fn uploaded_to(mut self, server: &Path) -> DeviceCopy {
        let on_server = |copy: &DeviceCopy| {
            copy.root
                .file_name()
                .map(|name| server.join(name))
                .unwrap_or_else(|| server.to_owned())
        };
        self.server = Some(on_server(&self));
        if let Some(card) = self.card.as_mut() {
            card.server = Some(on_server(card));
        }
        self
    }

    pub fn server_path(&self) -> Option<&Path> {
        self.server.as_deref()
    }

    fn copy_kindle(&mut self) -> ApiResult<()> {
        let system = self.root.join("system");
        self.make_copy_folder(&system)?;
        let vocab_passes = matches!(
            ryn_device::files::database_file(&self.mount, ryn_kindle::vocab::VOCAB_DB),
            Ok(Some(_))
        );
        for relative in ryn_kindle::SYNC_SYSTEM_FILES
            .into_iter()
            .chain(ryn_device::calibre::FILES)
        {
            if !vocab_passes && ryn_kindle::vocab::is_vocab_file(relative) {
                continue;
            }
            self.copy_file(relative)?;
        }
        // The server finds no Kindle without `documents/`, also when it holds no book.
        for sign in std::iter::once(ryn_kindle::DOCUMENTS).chain(ryn_kindle::SIGN_FOLDERS) {
            if real_folder(&self.mount, sign) {
                let dir = self.root.join(sign);
                self.make_copy_folder(&dir)?;
            }
        }
        self.copy_folder(ID_FOLDER)?;
        let (folders, files) = ryn_kindle::walk_checked(&self.mount.join(ryn_kindle::DOCUMENTS))
            .map_err(|e| kindle_error(&self.mount, e))?;
        let device = ryn_kindle::KindleDevice::at(&self.mount);
        let annotated: std::collections::HashSet<String> = device
            .as_ref()
            .map(|d| d.sidecar_annotations_in(&folders, &files))
            .transpose()
            .map_err(|e| kindle_error(&self.mount, e))?
            .unwrap_or_default()
            .into_iter()
            .filter(|a| {
                !a.position
                    .starts_with(ryn_kindle::clippings::LOCATION_PREFIX)
            })
            .map(|a| ryn_device::nfc(&a.book_path))
            .collect();
        let of_books: std::collections::HashSet<PathBuf> = files
            .iter()
            .map(|file| file.with_extension("sdr"))
            .collect();
        for folder in folders {
            let sdr = folder
                .file_name()
                .is_some_and(|name| ryn_kindle::is_sdr(&name.to_string_lossy()));
            if !sdr || !of_books.contains(&folder) {
                continue;
            }
            let (_, state_files) =
                ryn_kindle::walk_checked(&folder).map_err(|e| kindle_error(&self.mount, e))?;
            for file in state_files {
                if let Some(relative) = relative_to(&self.mount, &file) {
                    self.copy_file(&relative)?;
                }
            }
        }
        for file in files {
            let Some(relative) = relative_to(&self.mount, &file) else {
                continue;
            };
            let lower = relative.to_ascii_lowercase();
            if lower.ends_with(".mbp") || kindle_clippings(&relative) {
                self.copy_file(&relative)?;
            } else if annotated.contains(&ryn_device::nfc(&relative)) {
                self.copy_text(&relative)?;
            } else if ryn_kindle::BOOK_EXTENSIONS
                .iter()
                .any(|e| lower.ends_with(&format!(".{e}")))
            {
                self.copy_head(&relative)?;
            }
        }
        if self
            .left
            .paths
            .iter()
            .any(|relative| self.book_name(relative))
        {
            let books = match device.as_ref() {
                Some(device) => match device.list_books_checked() {
                    Ok(books) => Some(books),
                    Err(error) => match error.fault() {
                        Some(fault) => return Err(device_fault_error(&self.mount, fault)),
                        None => Some(device.list_books()),
                    },
                },
                None => None,
            };
            self.settle_left_out(books.as_deref())?;
        }
        Ok(())
    }

    fn device_file(&self, relative: &str) -> ApiResult<Option<(fs::File, fs::Metadata)>> {
        let Some(path) = on_device(&self.mount, relative) else {
            return Ok(None);
        };
        let opened = ryn_device::files::open_device_file(&path).and_then(|file| {
            let meta = file.metadata()?;
            Ok((file, meta))
        });
        match opened {
            Ok(opened) => Ok(Some(opened)),
            Err(error) => self.no_file(&error).map(|()| None),
        }
    }

    fn no_file(&self, error: &std::io::Error) -> ApiResult<()> {
        if error.kind() == std::io::ErrorKind::NotFound {
            return self.still_there();
        }
        match Fault::of_device_io(error) {
            Some(fault) => Err(device_fault_error(&self.mount, fault)),
            None => Ok(()),
        }
    }

    /// The Palm header and record 0 of a MOBI book, which hold its title and its text
    /// length; the package head of an EPUB; an empty file for another book. The copy never
    /// goes back to the device unless the server wrote a new book there. A path that
    /// [`DeviceCopy::device_file`] refuses gets no file in the copy.
    fn copy_head(&mut self, relative: &str) -> ApiResult<()> {
        if self.leaves_out(relative) {
            return Ok(());
        }
        // No read of the device and no file on this Mac: 100,000 text books took seconds to open
        // and hundreds of MiB of inodes.
        let epub = extension_of(relative) == "epub";
        if !epub && !palm_extension(relative) {
            if !plain(relative) {
                return Ok(());
            }
            self.empty.insert(relative.to_owned());
            self.hashes.insert(relative.to_owned(), sha256_hex(b""));
            return Ok(());
        }
        let Some((head, modified)) = self.head(relative)? else {
            return Ok(());
        };
        let target = self.root.join(relative);
        if let Some(parent) = target.parent() {
            self.make_copy_folder(parent)?;
        }
        write_with_time(&target, &head, modified).map_err(|e| self.copy_error(&target, e))?;
        self.hashes.insert(relative.to_owned(), sha256_hex(&head));
        Ok(())
    }

    fn palm_head(
        &self,
        relative: &str,
    ) -> ApiResult<Option<(Vec<u8>, Option<std::time::SystemTime>)>> {
        use std::io::{Read, Seek, SeekFrom};
        let Some((mut file, meta)) = self.device_file(relative)? else {
            return Ok(None);
        };
        let mut head = || -> std::io::Result<Vec<u8>> {
            let mut header = vec![0u8; palm::HEADER_LENGTH + 16];
            file.read_exact(&mut header)?;
            let end = palm::record_0_end(&header, meta.len());
            let Some(end) = end.and_then(|end| usize::try_from(end).ok()) else {
                return Ok(Vec::new());
            };
            let mut bytes = vec![0u8; end];
            file.seek(SeekFrom::Start(0))?;
            file.read_exact(&mut bytes)?;
            Ok(bytes)
        };
        let head = match head() {
            Ok(head) => head,
            Err(error) => self.no_file(&error).map(|()| Vec::new())?,
        };
        Ok(Some((head, meta.modified().ok())))
    }

    /// The head of the book `relative` ([`DeviceCopy::copy_head`]).
    fn head(&self, relative: &str) -> ApiResult<Option<(Vec<u8>, Option<std::time::SystemTime>)>> {
        if extension_of(relative) == "epub" {
            self.epub_head(relative)
        } else if palm_extension(relative) {
            self.palm_head(relative)
        } else {
            Ok(None)
        }
    }

    /// [`DeviceCopy::palm_head`] for the EPUB `relative`: its package head
    /// (`ryn_formats::epub_package_head`).
    fn epub_head(
        &self,
        relative: &str,
    ) -> ApiResult<Option<(Vec<u8>, Option<std::time::SystemTime>)>> {
        let Some((file, meta)) = self.device_file(relative)? else {
            return Ok(None);
        };
        let head = match ryn_formats::epub_package_head(std::io::BufReader::new(file)) {
            Ok(head) => head,
            Err(ryn_formats::FormatError::Io(error)) => {
                self.no_file(&error).map(|()| Vec::new())?
            }
            Err(_) => Vec::new(),
        };
        Ok(Some((head, meta.modified().ok())))
    }

    /// The server reads only the text. A whole copy of a sparse book of a gigabyte took a gigabyte
    /// of memory and of disk.
    fn copy_text(&mut self, relative: &str) -> ApiResult<()> {
        if self.leaves_out(relative) {
            return Ok(());
        }
        let Some((_, meta)) = self.device_file(relative)? else {
            return Ok(());
        };
        let path = self.mount.join(relative);
        let part = ryn_kindle::capture::text_part_checked(&path)
            .map_err(|e| device_io(&self.mount, &path, e))?
            .unwrap_or_default();
        let target = self.root.join(relative);
        if let Some(parent) = target.parent() {
            self.make_copy_folder(parent)?;
        }
        write_with_time(&target, &part, meta.modified().ok())
            .map_err(|e| self.copy_error(&target, e))?;
        self.hashes.insert(relative.to_owned(), sha256_hex(&part));
        Ok(())
    }

    fn copy_file(&mut self, relative: &str) -> ApiResult<()> {
        use std::io::Read;
        if self.leaves_out(relative) {
            return Ok(());
        }
        let Some(source) = on_device(&self.mount, relative) else {
            return Ok(());
        };
        if fs::symlink_metadata(&source).is_ok_and(|m| !m.is_file()) {
            return Ok(());
        }
        let read = ryn_device::files::open_device_file(&source).and_then(|file| {
            let meta = file.metadata()?;
            if meta.len() > MAX_COPIED_FILE {
                return Ok(None);
            }
            let mut bytes = Vec::new();
            file.take(MAX_COPIED_FILE + 1).read_to_end(&mut bytes)?;
            Ok((bytes.len() as u64 <= MAX_COPIED_FILE).then(|| (bytes, meta.modified().ok())))
        });
        let (bytes, modified) = match read {
            Ok(Some(read)) => read,
            Ok(None) => return Ok(()),
            Err(error) => return self.no_file(&error),
        };
        let target = self.root.join(relative);
        if let Some(parent) = target.parent() {
            self.make_copy_folder(parent)?;
        }
        write_with_time(&target, &bytes, modified).map_err(|e| self.copy_error(&target, e))?;
        self.hashes.insert(relative.to_owned(), sha256_hex(&bytes));
        Ok(())
    }

    fn copy_folder(&mut self, relative: &str) -> ApiResult<()> {
        let Some(folder) = on_device(&self.mount, relative) else {
            return Ok(());
        };
        for (kind, entry) in self.folder_entries(&folder)? {
            if kind.is_file() {
                let name = format!("{relative}/{}", entry.file_name().to_string_lossy());
                self.copy_file(&name)?;
            }
        }
        Ok(())
    }

    fn folder_entries(&self, folder: &Path) -> ApiResult<Vec<(fs::FileType, fs::DirEntry)>> {
        use std::io::ErrorKind::{NotADirectory, NotFound};
        let gone = |error: std::io::Error| match error.kind() {
            NotFound | NotADirectory => self.still_there(),
            _ => Err(device_io(&self.mount, folder, error)),
        };
        let mut read = Vec::new();
        let entries = match ryn_device::files::read_folder(folder) {
            Ok(entries) => entries,
            Err(error) => return gone(error).map(|()| read),
        };
        for entry in entries {
            let entry = match entry {
                Ok(entry) => entry,
                // Windows can give the error of a listing again at each call.
                Err(error) => return gone(error).map(|()| read),
            };
            match entry.file_type() {
                Ok(kind) => read.push((kind, entry)),
                Err(error) => gone(error)?,
            }
        }
        Ok(read)
    }

    /// Do not follow a link: it can lead to a folder of this Mac, whose names would go to the
    /// server, or make the walk loop.
    fn placeholders(&mut self, relative: &Path, books: &BookFiles) -> ApiResult<()> {
        for (kind, entry) in self.folder_entries(&self.mount.join(relative))? {
            let name = entry.file_name();
            let text = name.to_string_lossy();
            // Windows makes this folder on each volume and can refuse to read it.
            // Not UI text: the name of a folder.
            if text.starts_with('.') || text == "System Volume Information" {
                continue;
            }
            let child = relative.join(&name);
            if kind.is_dir() {
                self.placeholders(&child, books)?;
                continue;
            }
            if !kind.is_file() {
                continue;
            }
            let slashed = ryn_parse::path::slash_path(&child);
            if !ryn_kobo::is_book_file(&slashed) {
                continue;
            }
            if self.leaves_out(&slashed) {
                continue;
            }
            let target = self.root.join(&child);
            if *books == BookFiles::Heads {
                if !target.exists() {
                    self.copy_head(&slashed)?;
                }
                continue;
            }
            if *books == BookFiles::Epubs
                && !target.exists()
                && text.to_lowercase().ends_with(".epub")
            {
                self.copy_file(&slashed)?;
            }
            if !target.exists() {
                if let Some(parent) = target.parent() {
                    self.make_copy_folder(parent)?;
                }
                fs::write(&target, b"").map_err(|e| self.copy_error(&target, e))?;
            }
        }
        Ok(())
    }

    fn still_there(&self) -> ApiResult<()> {
        if self.mount.is_dir() {
            Ok(())
        } else {
            Err(Fault::DeviceGone.error())
        }
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    pub fn empty_files(&self) -> Vec<String> {
        self.empty.iter().cloned().collect()
    }

    pub fn with_server_path(mut self, server: PathBuf) -> DeviceCopy {
        self.server = Some(server);
        self
    }

    pub fn backup(&self) -> Option<PathBuf> {
        self.backup.clone()
    }

    pub fn check_app_folder(&self) -> ApiResult<()> {
        match self.backups.parent() {
            Some(app) if !app.as_os_str().is_empty() && !app.is_dir() => {
                Err(Fault::FolderGone.error())
            }
            _ => Ok(()),
        }
    }

    /// The Kobo adds a book again, without its reading state, if its file has another size than its
    /// row.
    /// So write the database without the new sizes first, then the files, then the database with
    /// the sizes: a stop at any step is safe.
    pub fn write_back(&mut self, wired: &Wired) -> ApiResult<Vec<String>> {
        let Changes { mut files, staging } = self.changes(wired)?;
        let card = match &self.card {
            Some(card) => Some((card.mount.clone(), card.changes(wired)?)),
            None => None,
        };
        let on_card = card
            .as_ref()
            .map(|(mount, changes)| (mount, &changes.files));
        let first = self.database_without_new_sizes(&files, on_card, &staging)?;
        self.check_and_back_up(&files)?;
        let mut last = Vec::new();
        if let Some(first) = first {
            (last, files) = files
                .into_iter()
                .partition(|(relative, _)| relative.starts_with(DATABASE));
            place_files(&self.mount, vec![(DATABASE.to_owned(), Some(first))])?;
        }
        let mut unchanged = place_files(&self.mount, files)?;
        if let Some((mount, changes)) = card {
            unchanged.extend(place_files(&mount, changes.files)?);
        }
        unchanged.extend(place_files(&self.mount, last)?);
        Ok(unchanged)
    }

    fn database_without_new_sizes(
        &self,
        files: &[Change],
        card: Option<(&PathBuf, &Vec<Change>)>,
        staging: &Staging,
    ) -> ApiResult<Option<PathBuf>> {
        let database = files
            .iter()
            .find_map(|(relative, staged)| staged.as_ref().filter(|_| relative == DATABASE));
        let Some(database) = database.filter(|_| !self.kindle) else {
            return Ok(None);
        };
        let volumes = [Some((&self.mount, files)), card.map(|(m, f)| (m, &f[..]))];
        let mut new = Vec::new();
        for (on_card, volume) in [false, true].into_iter().zip(volumes) {
            let Some((mount, files)) = volume else {
                continue;
            };
            for (relative, staged) in files {
                let Some(staged) = staged.as_ref().filter(|_| {
                    ryn_kobo::is_book_file(relative)
                        && on_device(mount, relative).is_some_and(|file| regular_file(&file))
                }) else {
                    continue;
                };
                new.push(ryn_kobo::send::NewFile {
                    on_card,
                    path: relative.clone(),
                    size: fs::metadata(staged).map_err(|e| io(staged, e))?.len(),
                });
            }
        }
        if new.is_empty() {
            return Ok(None);
        }
        let copy = staging.0.join("without-new-sizes");
        fs::copy(database, &copy).map_err(|e| io(&copy, e))?;
        let cleared = ryn_kobo::send::clear_new_sizes(&copy, &new).map_err(|error| {
            let words = error.to_string();
            match error.fault() {
                Some(_) => io(&copy, std::io::Error::other(words)),
                None => ApiError::other(words),
            }
        })?;
        Ok(cleared.then_some(copy))
    }

    fn changes(&self, wired: &Wired) -> ApiResult<Changes> {
        let server = self
            .server
            .clone()
            .ok_or_else(|| ApiError::invalid(text!("client-copy-not-uploaded")))?;
        let staging = Staging::new(&self.backups);
        let budget = ryn_device::facts::space(&self.mount).map_or(0, |space| space.total);
        let files: Vec<Change> = wired
            .device_changes(&server, &staging.0, budget, |relative| {
                self.accepts(relative, true) || self.accepts(relative, false)
            })?
            .into_iter()
            .filter(|(relative, file)| self.accepts(relative, file.is_some()))
            .collect();
        refuse_links(&self.mount, &files)?;
        Ok(Changes { files, staging })
    }

    fn check_and_back_up(&mut self, changes: &[Change]) -> ApiResult<()> {
        if changes.is_empty() {
            return Ok(());
        }
        if self.kindle {
            self.check_and_back_up_kindle(changes)?;
        } else if changes.iter().any(|(path, _)| path.starts_with(DATABASE)) {
            let database = on_device(&self.mount, DATABASE)
                .ok_or_else(|| ApiError::invalid(text!("client-device-link")))?;
            if fs::symlink_metadata(&database).is_ok_and(|m| m.len() > MAX_COPIED_FILE) {
                return Err(ApiError::invalid(text!("client-device-changed")));
            }
            let now = ryn_device::files::read_whole_device_file(&database)
                .map_err(|e| device_read_error(&self.mount, &database, e))?;
            if self.hashes.get(DATABASE) != Some(&sha256_hex(&now)) {
                return Err(ApiError::invalid(text!("client-device-changed")));
            }
            // SQLite can change the `-wal` file on a read, so do not compare it. The backup needs
            // it: the database alone does not match the device.
            let mut files = vec![(DATABASE_NAME.to_owned(), now)];
            for (relative, name) in DATABASE_CHANGES {
                let path = on_device(&self.mount, relative)
                    .ok_or_else(|| ApiError::invalid(text!("client-device-link")))?;
                match ryn_device::files::read_whole_device_file(&path) {
                    Ok(bytes) if bytes.is_empty() => {}
                    Ok(bytes) => files.push((name.to_owned(), bytes)),
                    Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
                    Err(e) => return Err(device_read_error(&self.mount, &path, e)),
                }
            }
            let id = ryn_device::identity::read_device_id(&self.mount);
            let suffix = ryn_device::backups::device_suffix("", id.as_deref());
            let folder = self.write_backup(&suffix, &files)?;
            self.backup = Some(folder.join(DATABASE_NAME));
            // SQLite would put the pages of the old journal files over the new database at the next
            // open.
            kobo_at(&self.mount)
                .fold_journals()
                .map_err(|e| kobo_error(&self.mount, e))?;
        }
        Ok(())
    }
}

fn stand_in_name(name: &str, file: bool, limit: usize) -> String {
    let lower = name.to_ascii_lowercase();
    let extension = if !file {
        ""
    } else if lower.ends_with(".kepub.epub") {
        &name[name.len() - ".kepub.epub".len()..]
    } else {
        name.rfind('.').map_or("", |dot| &name[dot..])
    };
    let extension = if extension.len() > 16 { "" } else { extension };
    let digest = sha256_hex(name.as_bytes());
    let mark = format!("~{}", &digest[..8]);
    let stem = &name[..name.len() - extension.len()];
    let mut end = limit
        .saturating_sub(mark.len() + extension.len())
        .min(stem.len());
    while !stem.is_char_boundary(end) {
        end -= 1;
    }
    format!("{}{mark}{extension}", &stem[..end])
}

fn refuse_links<T>(mount: &Path, changes: &[(String, Option<T>)]) -> ApiResult<()> {
    for (relative, _) in changes {
        let Some((folder, _)) = relative.rsplit_once('/') else {
            continue;
        };
        if plain(relative) && !ryn_device::files::no_links_below(mount, folder) {
            return Err(ApiError::invalid(text!("client-device-link")));
        }
    }
    Ok(())
}

/// The removals of the journal files come first: an old `-wal` file would put old pages over the
/// new database.
fn place_files(mount: &Path, mut changes: Vec<Change>) -> ApiResult<Vec<String>> {
    let journal = format!("{DATABASE}-");
    changes.sort_by_key(|(relative, staged)| !(staged.is_none() && relative.starts_with(&journal)));
    let mut unchanged = Vec::new();
    for (relative, staged) in changes {
        let Some(target) = on_device(mount, &relative) else {
            continue;
        };
        match staged {
            None => match ryn_api::fs_temp::remove(&target) {
                Ok(()) => {}
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
                Err(e) => return Err(device_io(mount, &target, e)),
            },
            Some(staged) => {
                if same_content(&target, &staged) {
                    unchanged.push(relative);
                    continue;
                }
                // Never make the mount: a device that left must not get a folder on this Mac in its
                // place.
                if let Some(parent) = target.parent() {
                    let levels = relative.split('/').count().saturating_sub(1);
                    ryn_api::fs_temp::make_folders(parent, levels)
                        .map_err(|e| device_io(mount, parent, e))?;
                }
                let mut source = fs::File::open(&staged).map_err(|e| io(&staged, e))?;
                let temp = ryn_device::files::temp_file_of(&target);
                let mut read_error = None;
                let written = ryn_device::files::write_through(&temp, &target, |file| {
                    copy_staged(&mut source, file, &mut read_error)
                });
                if let Err(error) = written {
                    return Err(match read_error {
                        Some(read) => io(&staged, read),
                        None => device_write_error(mount, error),
                    });
                }
            }
        }
    }
    Ok(unchanged)
}

/// The path, and the new content, or `None` for a removal.
type Change = (String, Option<PathBuf>);

struct Changes {
    files: Vec<Change>,
    staging: Staging,
}

fn staging_root(backups: &Path) -> PathBuf {
    backups.with_file_name("device-write-back")
}

struct Staging(PathBuf);

impl Staging {
    fn new(backups: &Path) -> Staging {
        Staging(staging_root(backups).join(uuid::Uuid::new_v4().simple().to_string()))
    }
}

impl Drop for Staging {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn copy_staged(
    source: &mut fs::File,
    file: &mut fs::File,
    read_error: &mut Option<std::io::Error>,
) -> std::io::Result<()> {
    use std::io::{Read as _, Write as _};
    let mut buffer = vec![0u8; 64 * 1024];
    loop {
        let read = match source.read(&mut buffer) {
            Ok(0) => return Ok(()),
            Ok(read) => read,
            Err(error) if error.kind() == std::io::ErrorKind::Interrupted => continue,
            Err(error) => {
                let kind = error.kind();
                *read_error = Some(error);
                return Err(std::io::Error::from(kind));
            }
        };
        file.write_all(&buffer[..read])?;
    }
}

fn same_content(target: &Path, staged: &Path) -> bool {
    let size = |path: &Path| {
        fs::symlink_metadata(path)
            .ok()
            .map(|m| (m.is_file(), m.len()))
    };
    match (size(target), size(staged)) {
        (Some((true, a)), Some((true, b))) if a == b => {}
        _ => return false,
    }
    let digest = |path: &Path| -> Option<Vec<u8>> {
        let mut file = ryn_device::files::open_device_file(path).ok()?;
        let mut hasher = Sha256::new();
        std::io::copy(&mut file, &mut hasher).ok()?;
        Some(hasher.finalize().to_vec())
    };
    matches!((digest(target), digest(staged)), (Some(a), Some(b)) if a == b)
}

impl DeviceCopy {
    /// The server of another Mac names the path: take only a change that the sync of the copy can
    /// make. Never a firmware update such as `.kobo/KoboRoot.tgz`, a settings file, or a
    /// dictionary.
    /// Never write the `-journal` file: it can name a file that SQLite deletes at the rollback.
    fn accepts(&self, relative: &str, write: bool) -> bool {
        if !plain(relative)
            || !self.holds(relative)
            || self.left.forms.names(relative)
            || self.left.stand_in_forms.names(relative)
        {
            return false;
        }
        // A read by SQLite on the server can change these files. The sync never does.
        if self.kindle && ryn_kindle::vocab::is_vocab_file(relative) {
            return false;
        }
        let parts: Vec<&str> = relative.split('/').collect();
        let hidden = parts.iter().any(|part| part.starts_with('.'));
        let extension = extension_of(relative);
        let in_documents = parts.len() > 1 && parts[0] == ryn_kindle::DOCUMENTS;
        let book = !hidden && self.book_name(relative);
        let journal = !self.kindle && !self.on_card && DATABASE_JOURNALS.contains(&relative);
        if write {
            let own = !self.on_card
                && parts.len() == 2
                && parts[0] == ID_FOLDER
                && !parts[1].starts_with('.');
            let database = if self.on_card {
                false
            } else if self.kindle {
                relative == ryn_kindle::collections::FILE
            } else {
                small_files().any(|file| file == relative)
            };
            let known = self.hashes.contains_key(relative) || database || own || book;
            return known && relative != DATABASE_JOURNAL;
        }
        if !self.empty.contains(relative) && !regular_file(&self.root.join(relative)) {
            return false;
        }
        let sidecar = self.kindle
            && !hidden
            && in_documents
            && (extension == "mbp"
                || parts[..parts.len() - 1]
                    .iter()
                    .any(|part| part.to_ascii_lowercase().ends_with(".sdr")));
        book || sidecar || journal
    }

    fn book_name(&self, relative: &str) -> bool {
        if !self.kindle {
            return ryn_kobo::is_book_file(relative);
        }
        relative
            .split_once('/')
            .is_some_and(|(folder, _)| folder == ryn_kindle::DOCUMENTS)
            && !kindle_clippings(relative)
            && ryn_kindle::BOOK_EXTENSIONS.contains(&extension_of(relative).as_str())
    }

    fn holds(&self, relative: &str) -> bool {
        relative
            .split('/')
            .all(|name| name.len() <= self.name_limit)
    }

    fn leaves_out(&mut self, relative: &str) -> bool {
        if self.holds(relative) {
            return false;
        }
        if self.left.paths.insert(relative.to_owned()) {
            let folder = self.long_folder(relative);
            self.left.forms.add(relative, folder);
        }
        true
    }

    /// True for the copy of an Android Tolino, which adds every book file of its folders.
    fn of_tolino(&self) -> bool {
        !self.on_card && android_tolino::is_android_tolino(&self.root)
    }

    fn long_folder(&self, relative: &str) -> Option<usize> {
        let names: Vec<&str> = relative.split('/').collect();
        names[..names.len() - 1]
            .iter()
            .position(|name| name.len() > self.name_limit)
            .map(|i| i + 1)
    }

    fn key_of(&self, relative: &str) -> String {
        if self.on_card {
            // Not UI text: the key of a memory card.
            format!("card:{relative}")
        } else {
            relative.to_owned()
        }
    }

    /// Notes the title of each book file that the copy leaves out, from `books`, the book
    /// list of the device (`None` if it does not read). A book file that a Kobo has not
    /// added yet (its file without a row in the database) gets an empty file under a
    /// stand-in name ([`DeviceCopy::stand_in`]): the server then sees that the Kobo is
    /// still adding books, and writes nothing to the database, as the sync on this
    /// computer does. Without the book list, each such file counts as not added. For the
    /// list of the device books ([`BookFiles::Listing`]), a book file of a Kindle or
    /// an Android Tolino gets a stand-in too, with the head of the book.
    ///
    /// The books of the list are in a map by their path in NFC, made in one pass: a pass
    /// over the whole list for each left-out book made a device of many long names
    /// quadratic in the number of books.
    fn settle_left_out(&mut self, books: Option<&[ryn_device::DeviceBook]>) -> ApiResult<()> {
        let left_out: Vec<String> = self
            .left
            .paths
            .iter()
            .filter(|relative| self.book_name(relative))
            .cloned()
            .collect();
        if left_out.is_empty() {
            return Ok(());
        }
        let mut by_path: HashMap<String, Vec<&ryn_device::DeviceBook>> = HashMap::new();
        for book in books
            .into_iter()
            .flatten()
            .filter(|book| book.on_card == self.on_card)
        {
            by_path
                .entry(ryn_device::nfc(&book.path))
                .or_default()
                .push(book);
        }
        for relative in left_out {
            let listed = by_path
                .get(&ryn_device::nfc(&relative))
                .map_or(&[][..], Vec::as_slice);
            let chosen = listed
                .iter()
                .find(|book| book.in_database)
                .or(listed.first());
            let title = chosen
                .map(|book| book.title.clone())
                .unwrap_or_else(|| relative.rsplit('/').next().unwrap_or(&relative).to_owned());
            self.left.books.push(LeftOutBook {
                key: self.key_of(&relative),
                title,
                author: chosen.and_then(|book| book.attribution.clone()),
                percent_read: chosen.and_then(|book| book.percent_read),
                in_database: chosen.is_some_and(|book| book.in_database),
            });
            let index = self.left.books.len() - 1;
            let added = books.is_some() && !listed.iter().any(|book| !book.in_database);
            let stands_in = if self.kindle || self.of_tolino() {
                self.listing
            } else {
                !added
            };
            if stands_in {
                self.stand_in(&relative, index)?;
            }
        }
        Ok(())
    }

    fn stand_in(&mut self, relative: &str, book: usize) -> ApiResult<()> {
        let names: Vec<&str> = relative.split('/').collect();
        let last = names.len() - 1;
        let path = names
            .iter()
            .enumerate()
            .map(|(i, name)| {
                if name.len() <= self.name_limit {
                    (*name).to_owned()
                } else {
                    stand_in_name(name, i == last, self.name_limit)
                }
            })
            .collect::<Vec<_>>()
            .join("/");
        let target = self.root.join(&path);
        if fs::symlink_metadata(&target).is_ok() {
            return Ok(());
        }
        if let Some(parent) = target.parent() {
            self.make_copy_folder(parent)?;
        }
        let (head, modified) = if self.kindle || self.of_tolino() {
            self.head(relative)?.unwrap_or_default()
        } else {
            (Vec::new(), None)
        };
        write_with_time(&target, &head, modified).map_err(|e| self.copy_error(&target, e))?;
        let folder = self.long_folder(relative);
        self.left.stand_in_forms.add(&path, folder);
        self.left
            .stand_in_books
            .insert(ryn_device::files::fat_form(&path), book);
        self.left.stand_ins.insert(path, book);
        Ok(())
    }

    pub fn left_out_books(&self) -> Vec<(String, String)> {
        std::iter::once(self)
            .chain(self.card.as_deref())
            .flat_map(|copy| {
                copy.left
                    .books
                    .iter()
                    .map(|book| (book.key.clone(), book.title.clone()))
            })
            .collect()
    }

    pub fn left_out_key_of(&self, key: &str) -> Option<String> {
        let (copy, path) = match key.strip_prefix("card:") {
            Some(path) => (self.card.as_deref(), path),
            None => (Some(self), key),
        };
        let stand_in = copy.and_then(|copy| {
            copy.left
                .stand_in_books
                .get(&ryn_device::files::fat_form(path))
                .and_then(|&i| copy.left.books.get(i))
        });
        match stand_in {
            Some(book) => Some(book.key.clone()),
            None => self.leaves_out_key(key).then(|| key.to_owned()),
        }
    }

    /// For such a book, the server advises to send it first, but a send skips it: replace its rows.
    pub fn name_left_out(&self, rows: &mut Vec<ryn_api::LeftOutRow>) {
        use ryn_api::{BookId, LeftOutKind};
        use ryn_device::files::fat_form;
        let files = self.left_out_books();
        let of_a_book = |row: &ryn_api::LeftOutRow| {
            matches!(row.kind, LeftOutKind::Book | LeftOutKind::Highlight) && row.book.is_some()
        };
        let mut titles: BTreeMap<BookId, String> = BTreeMap::new();
        let mut left_books: BTreeMap<BookId, String> = BTreeMap::new();
        let mut by_key: HashMap<String, BookId> = HashMap::new();
        for row in rows.iter().filter(|row| of_a_book(row)) {
            let Some(book) = row.book else {
                continue;
            };
            titles.entry(book).or_insert_with(|| row.book_title.clone());
            let Some(path) = &row.device_path else {
                continue;
            };
            if let Some(key) = self.left_out_key_of(path) {
                by_key.entry(fat_form(&key)).or_insert(book);
                left_books.entry(book).or_insert(key);
            }
        }
        let row = |book: Option<BookId>, title: String, key: String| ryn_api::LeftOutRow {
            kind: LeftOutKind::Book,
            book,
            book_title: title,
            text: None,
            reason: text!("client-device-name-too-long").to_owned(),
            device_path: Some(key),
        };
        let mut named: BTreeSet<BookId> = BTreeSet::new();
        let mut ours = Vec::new();
        for (key, file_title) in files {
            match by_key.get(&fat_form(&key)).copied() {
                Some(book) if named.insert(book) => {
                    left_books.entry(book).or_insert_with(|| key.clone());
                    let title = titles.get(&book).cloned().unwrap_or(file_title);
                    ours.push(row(Some(book), title, key));
                }
                Some(_) => {}
                None => ours.push(row(None, file_title, key)),
            }
        }
        for (book, key) in &left_books {
            if !named.contains(book) {
                ours.push(row(
                    Some(*book),
                    titles.get(book).cloned().unwrap_or_default(),
                    key.clone(),
                ));
            }
        }
        rows.retain(|row| {
            !(of_a_book(row) && row.book.is_some_and(|b| left_books.contains_key(&b)))
        });
        rows.extend(ours);
    }

    pub fn split_left_out<B: Copy>(&self, books: &[(B, Vec<String>)]) -> (Vec<B>, Vec<B>) {
        let (left_out, go): (Vec<_>, Vec<_>) = books
            .iter()
            .partition(|(_, keys)| keys.iter().any(|key| self.leaves_out_key(key)));
        (
            left_out.iter().map(|(book, _)| *book).collect(),
            go.iter().map(|(book, _)| *book).collect(),
        )
    }

    /// A path that the copy cannot hold, with no file there, is no left-out file: the removal then
    /// removes its record.
    pub fn notes_left_out(&self, key: &str) -> bool {
        let (copy, path) = match key.strip_prefix("card:") {
            Some(path) => match self.card.as_deref() {
                Some(card) => (card, path),
                None => return false,
            },
            None => (self, key),
        };
        copy.left.forms.names(path)
    }

    pub fn leaves_out_key(&self, key: &str) -> bool {
        let (copy, path) = match key.strip_prefix("card:") {
            Some(path) => match self.card.as_deref() {
                Some(card) => (card, path),
                None => return !self.holds(path),
            },
            None => (self, key),
        };
        !copy.holds(path) || copy.left.forms.names(path)
    }

    pub fn as_on_the_device(&self, books: &mut [ryn_api::DeviceBookInfo]) {
        let mut finder = ryn_device::files::FileFinder::new();
        for book in books {
            let Some(copy) = (if book.on_card {
                self.card.as_deref()
            } else {
                Some(self)
            }) else {
                continue;
            };
            let stand_in = copy
                .left
                .stand_in_books
                .get(&ryn_device::files::fat_form(&book.path))
                .and_then(|&i| copy.left.books.get(i));
            if let Some(left_out) = stand_in {
                let path = left_out.key.strip_prefix("card:").unwrap_or(&left_out.key);
                book.path = path.to_owned();
                book.title = ryn_parse::clean::clean_value(&left_out.title)
                    .or_else(|| {
                        Path::new(path)
                            .file_stem()
                            .and_then(|stem| ryn_parse::clean::clean_value(&stem.to_string_lossy()))
                    })
                    .unwrap_or_default();
                book.author = left_out
                    .author
                    .as_deref()
                    .and_then(ryn_parse::clean::clean_value);
                book.percent_read = left_out.percent_read;
                book.in_device_database = left_out.in_database;
            }
            book.size = finder
                .find(&copy.mount, &book.path)
                .and_then(|file| fs::metadata(file).ok())
                .map(|meta| meta.len());
        }
    }

    fn check_and_back_up_kindle<T>(&mut self, changes: &[(String, Option<T>)]) -> ApiResult<()> {
        let mut checked = Vec::new();
        for (relative, change) in changes {
            if !plain(relative) {
                continue;
            }
            // A book file is not read: a sent book can replace a large book of the device.
            let sidecar = kindle_clippings(relative)
                || !ryn_kindle::BOOK_EXTENSIONS.contains(&extension_of(relative).as_str());
            if !sidecar {
                continue;
            }
            let recorded = self.hashes.get(relative);
            let changed = || ApiError::invalid(text!("client-device-changed"));
            let Some(target) = on_device(&self.mount, relative) else {
                return Err(ApiError::invalid(text!("client-device-link")));
            };
            let gone = |error: &std::io::Error| error.kind() == std::io::ErrorKind::NotFound;
            let now = match fs::symlink_metadata(&target) {
                Ok(metadata) if metadata.is_file() && metadata.len() > MAX_COPIED_FILE => {
                    if recorded.is_some() {
                        return Err(changed());
                    }
                    continue;
                }
                Ok(metadata) if metadata.is_file() => {
                    match ryn_device::files::read_whole_device_file(&target) {
                        Ok(now) => Some(now),
                        Err(error) if gone(&error) => None,
                        Err(error) => {
                            let error = device_read_error(&self.mount, &target, error);
                            if recorded.is_some()
                                || error == ApiError::invalid(text!("client-device-link"))
                            {
                                return Err(error);
                            }
                            continue;
                        }
                    }
                }
                Err(error) if gone(&error) => None,
                Err(error) if recorded.is_some() => {
                    return Err(device_io(&self.mount, &target, error));
                }
                Ok(metadata) if metadata.file_type().is_symlink() => {
                    return Err(ApiError::invalid(text!("client-device-link")));
                }
                Ok(_) if recorded.is_some() => return Err(changed()),
                Ok(_) | Err(_) => continue,
            };
            let Some(now) = now else {
                // A write would bring back a file that something else removed. A removal has
                // nothing left to do.
                if recorded.is_some() && change.is_some() {
                    return Err(changed());
                }
                continue;
            };
            if recorded.is_some_and(|h| *h != sha256_hex(&now)) {
                return Err(changed());
            }
            checked.push((relative, now));
        }
        if checked.is_empty() {
            return Ok(());
        }
        let files: Vec<(String, Vec<u8>)> = checked
            .into_iter()
            .map(|(relative, now)| (relative.clone(), now))
            .collect();
        let id = ryn_device::identity::read_device_id(&self.mount);
        let suffix = ryn_device::backups::device_suffix("-kindle", id.as_deref());
        let folder = self.write_backup(&suffix, &files)?;
        self.backup = Some(folder);
        Ok(())
    }

    fn write_backup(&self, suffix: &str, files: &[(String, Vec<u8>)]) -> ApiResult<PathBuf> {
        let staging = ryn_device::backups::new_staging_folder(&self.backups)
            .map_err(|e| io(&self.backups, e))?;
        for (relative, bytes) in files {
            let copy = staging.join(relative);
            let written = copy
                .parent()
                .map_or(Ok(()), |parent| {
                    let levels = relative.split('/').count().saturating_sub(1);
                    ryn_api::fs_temp::make_folders(parent, levels).map_err(|e| io(parent, e))
                })
                .and_then(|()| ryn_api::fs_temp::replace(&copy, bytes).map_err(|e| io(&copy, e)));
            if let Err(error) = written {
                let _ = ryn_api::fs_temp::remove_folder(&staging);
                return Err(error);
            }
        }
        let folder = match ryn_device::backups::publish_backup(
            &self.backups,
            &staging,
            ryn_api::Timestamp::now(),
            suffix,
        ) {
            Ok(folder) => folder,
            Err(error) => {
                let _ = ryn_api::fs_temp::remove_folder(&staging);
                return Err(io(&self.backups, error));
            }
        };
        ryn_device::backups::prune_backups(&self.backups, suffix, &folder)
            .map_err(|e| io(&self.backups, e))?;
        Ok(folder)
    }
}

impl Drop for DeviceCopy {
    fn drop(&mut self) {
        if self.on_card {
            return;
        }
        if let Some(parent) = self.root.parent() {
            ryn_server::removal::remove_later(parent);
        }
    }
}

#[cfg(test)]
#[path = "device_kindle_check_stays_on_the_device_tests.rs"]
mod device_kindle_check_stays_on_the_device_tests;

#[cfg(test)]
#[path = "device_write_back_backups_tests.rs"]
mod device_write_back_backups_tests;

#[cfg(test)]
#[path = "device_paths_through_a_link_tests.rs"]
mod device_paths_through_a_link_tests;

#[cfg(test)]
#[path = "device_kindle_check_sees_a_removed_file_tests.rs"]
mod device_kindle_check_sees_a_removed_file_tests;

#[cfg(test)]
#[path = "device_kindle_backup_stays_on_the_device_tests.rs"]
mod device_kindle_backup_stays_on_the_device_tests;

#[cfg(test)]
#[path = "device_write_back_takes_only_the_sync_files_tests.rs"]
mod device_write_back_takes_only_the_sync_files_tests;

#[cfg(test)]
#[path = "device_write_back_bounds_its_downloads_tests.rs"]
mod device_write_back_bounds_its_downloads_tests;

#[cfg(test)]
#[path = "device_copy_of_a_device_that_left_tests.rs"]
mod device_copy_of_a_device_that_left_tests;

#[cfg(test)]
#[path = "device_write_back_faults_tests.rs"]
mod device_write_back_faults_tests;

#[cfg(test)]
#[path = "device_copy_stays_whole_tests.rs"]
mod device_copy_stays_whole_tests;

#[cfg(all(test, unix))]
#[path = "device_copy_follows_no_link_tests.rs"]
mod device_copy_follows_no_link_tests;

#[cfg(all(test, unix))]
#[path = "device_write_back_follows_no_link_tests.rs"]
mod device_write_back_follows_no_link_tests;

#[cfg(test)]
#[path = "device_write_back_refuses_windows_paths_tests.rs"]
mod device_write_back_refuses_windows_paths_tests;

#[cfg(all(test, unix))]
#[path = "device_write_back_temp_links_tests.rs"]
mod device_write_back_temp_links_tests;

#[cfg(all(test, unix))]
#[path = "device_placeholders_links_tests.rs"]
mod device_placeholders_links_tests;

#[cfg(test)]
#[path = "device_copy_takes_no_link_tests.rs"]
mod device_copy_takes_no_link_tests;

#[cfg(test)]
#[path = "device_copy_text_part_tests.rs"]
mod device_copy_text_part_tests;

#[cfg(all(test, unix))]
#[path = "device_stopped_removals_tests.rs"]
mod device_stopped_removals_tests;

#[cfg(test)]
#[path = "device_copy_reads_each_folder_once_tests.rs"]
mod device_copy_reads_each_folder_once_tests;

#[cfg(test)]
#[path = "device_names_the_copy_cannot_hold_tests.rs"]
mod device_names_the_copy_cannot_hold_tests;

#[cfg(test)]
#[path = "device_left_out_of_many_books_tests.rs"]
mod device_left_out_of_many_books_tests;

#[cfg(test)]
#[path = "device_left_out_rows_tests.rs"]
mod device_left_out_rows_tests;

#[cfg(test)]
#[path = "device_copy_of_a_card_tests.rs"]
mod device_copy_of_a_card_tests;

#[cfg(test)]
#[path = "device_read_faults_tests.rs"]
mod device_read_faults_tests;

#[cfg(test)]
#[path = "device_kindle_copy_read_faults_tests.rs"]
mod device_kindle_copy_read_faults_tests;

#[cfg(test)]
#[path = "device_kindle_signs_in_the_copy_tests.rs"]
mod device_kindle_signs_in_the_copy_tests;

#[cfg(test)]
#[path = "device_write_back_wal_removal_tests.rs"]
mod device_write_back_wal_removal_tests;

#[cfg(test)]
#[path = "device_write_back_rolls_back_the_journal_tests.rs"]
mod device_write_back_rolls_back_the_journal_tests;

#[cfg(test)]
#[path = "device_write_back_keeps_the_row_of_a_resent_book_tests.rs"]
mod device_write_back_keeps_the_row_of_a_resent_book_tests;
