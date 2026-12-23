//! A copy of a device for the server of another Mac.
//!
//! A Kobo works with the Mac that it is connected to, and its data goes to the server
//! that this Mac shows. The server's sync works on a mounted device, so this Mac uploads
//! a copy of the files that the sync reads: the device database, the version file, the
//! identity file, the calibre lists, the names of the dictionaries, and the book files of
//! the books with highlights. For Readwyn → Device, the copy also holds every EPUB and
//! KEPUB in full: the sync reads the book on the device to place a library highlight.
//! Every other book file is an empty file of the same name, for each book file that the
//! Kobo imports (`ryn_kobo::is_book_file`). The card of a Kobo is a second folder of the
//! upload, beside the folder of the device, as the card is a second volume.
//! After the server's sync, the files that it changed in the copy come back, and this
//! Mac writes them to the device.
//!
//! A Kindle has no database. Its copy holds the files of `system/` that the sync reads,
//! the identity file, the calibre lists, every `.mbp` file, the `.sdr` folder of each
//! book, the text of each book with annotations, and the Palm header and record 0 of every
//! other MOBI book: the sync reads the title and the text length there.
//! A book that is no Palm database is an empty file of the upload only. The write-back
//! never takes a file of `vocab.db` (`ryn_kindle::vocab::is_vocab_file`): Readwyn never
//! writes the words of a Kindle.
//!
//! Each copied file keeps the modification time of the device file, and the upload gives
//! it to the server: a Kindle takes the time of a reading from the time of a file.
//!
//! The copy reads the device as the sync of this Mac reads it: it refuses a device whose
//! database files fail the check of the local sync, and it copies only regular files of the
//! device, at plain paths without a symbolic link (`docs/information/security.md`,
//! "Files and folders of an e-reader or another program"). So the server never gets a file
//! from behind a link, or a file of this Mac that a path of the device names.
//!
//! The copy finds each annotated book file as the sync finds it, in any Unicode form and in
//! any letter case (the database names a book file in NFC, and macOS writes a name to a FAT
//! volume in NFD), and copies it under its name on the device
//! (`ryn_device::files::FileFinder::stored`). One finder reads each folder of the device
//! once for all the books of the copy: a read of the folder for each book would make the
//! copy of a large Kobo quadratic in the number of books.
//!
//! For "Send to device", the copy also holds the file of each book of the send in full
//! ([`BookFiles::Named`]).
//!
//! Long names. FAT allows a name of 255 UTF-16 units: 100 CJK characters are 300 bytes of
//! UTF-8. APFS, ext4, and the other file systems of the computers allow 255 bytes for one
//! name (`ryn_device::files::MAX_NAME_BYTES`), and the server refuses a longer part of an
//! upload name (`MAX_UPLOAD_NAME_PART`). So the copy leaves out each
//! file of the device whose path has a longer name (`DeviceCopy::holds`): else the write
//! of the placeholder fails with `ENAMETOOLONG`, and with it every sync and every send
//! through another computer of that device.
//! - The sync on the copy reads the row of such a book from the Kobo database, so its
//!   reading state syncs in both directions. Its file stays as it is: the sync gives a Kobo
//!   highlight of the book no place, and puts no library highlight into the book. The
//!   review names the book once under "Left out" ([`DeviceCopy::name_left_out`]).
//! - A book file that the Kobo has not added yet gets an empty file under a stand-in name
//!   (`DeviceCopy::settle_left_out`, `stand_in_name`). A Kindle has no database: its copy
//!   leaves out such a book file and its sidecar files, and the review names the book. A
//!   Kindle gets no stand-in, except in the copy for the list of the device books
//!   ([`BookFiles::Listing`]: "Your e-readers" and the books "not in this library"), where a
//!   stand-in with the head of the book lets the server match it to the library by its
//!   title and its author. A book file whose name the copy cannot hold does not match by its
//!   recorded path or by the calibre list: the client shows each book "not in this library"
//!   as it is on the device ([`DeviceCopy::as_on_the_device`]).
//! - "Send to device" leaves out a book with a recorded path that the copy cannot hold, or
//!   at which the FAT volume finds a file that the copy leaves out, or below a folder that
//!   the copy leaves out ([`DeviceCopy::leaves_out_key`], [`DeviceCopy::split_left_out`]):
//!   the report names it as skipped with the same reason, and the other books go. The send
//!   on the copy would not find the file, and would write a second file of the book; with
//!   no file there, it would write to the recorded path, which the write-back does not take.
//!   A path that the send makes for a book without a recorded path fits a copy
//!   (`ryn_device::files::sanitize_component`).
//! - "Remove from device" of a book whose file the copy leaves out fails with the same
//!   message, and the file stays ([`DeviceCopy::notes_left_out`]).
//! - The write-back refuses every change of a stand-in and of a path that the copy cannot
//!   hold (`DeviceCopy::accepts`).
//! - The checks read no folder of the device: the copy notes each left-out file and each
//!   folder of a long name as it walks the device, in `ryn_device::files::fat_form`, so the
//!   check of a path is one lookup in a set. The review makes no call
//!   for each book (for example `BookDevicePaths`): the number of calls of a review does not
//!   grow with the number of books of its rows, and no lookup of a book can fail the review.
//!
//! The client makes all of these choices. The server gets no map from a stand-in to a name of
//! the device, and gives only the device key of a row of the review (`LeftOutRow::device_path`),
//! which it knows from its own match. A map would need each read and each write of the Kobo
//! code on the server to translate the paths of the copy, and a map from the client would be a
//! new input of the server to check.
//!
//! The write-back: the server runs the sync or the send on the copy and returns the changed
//! files (`DeviceChanges`). The change counts (`SyncCounts`) and "Remove from device"
//! (`RemoveFromDevice`) also work on the copy: a book file that the server removes from the
//! copy is removed from the Kobo. [`DeviceCopy::write_back`] downloads each changed path
//! once, one file at a time, into a new folder of `device-write-back` in the app folder, and
//! removes the folder when the write-back ends. Before it writes the changes to a Kobo, it
//! checks that the database on the Kobo did not change since the copy, and backs up the
//! database to `kobo-backups` in the app folder. It puts the changes of the `-wal` or
//! `-journal` file on the Kobo into the old database and removes these files
//! (`KoboDevice::fold_journals`). Then it writes the changed files (`place_files`), in an order
//! that keeps the row of each resent book at every stop ([`DeviceCopy::write_back`]).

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

/// The files of a Kobo that the sync reads in full, relative to the storage root: the
/// files of the Kobo (`ryn_kobo::files::SYNC_FILES`) and the files of calibre.
fn small_files() -> impl Iterator<Item = &'static str> {
    ryn_kobo::files::SYNC_FILES
        .into_iter()
        .chain(ryn_device::calibre::FILES)
}

/// What a device copy holds of the book files of a Kobo that have no highlight on the
/// device.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BookFiles {
    /// An empty file of the same name, so the sync sees which books are there.
    Placeholders,
    /// Each EPUB and KEPUB in full, an empty file for each other book: Readwyn → Device
    /// reads the book on the device to place a library highlight.
    Epubs,
    /// The file at each of these device paths in full (a path on the card starts with
    /// `card:`), an empty file for each other book: "Send to device" updates the row of a
    /// book that the Kobo has added only if it reads the file on the device. The paths are
    /// the paths that the library records for the books of the send on the device. The send
    /// writes over no other file. Against an empty placeholder, the send would write the new
    /// file without the new size in the row, and the Kobo would add the book again as a new
    /// book.
    Named(Vec<String>),
    /// As [`BookFiles::Placeholders`], for the list of the books on the device,
    /// which changes nothing on the device: a book file of a Kindle that the copy leaves out
    /// gets a stand-in too, with the head of the book, so that the server matches it to the
    /// library by its title ([`DeviceCopy::settle_left_out`]).
    Listing,
    /// The head of each book ([`DeviceCopy::copy_head`]), for an Android Tolino: the sync
    /// finds the book of an entry of `notes.txt` by the title in the package of the EPUB.
    Heads,
}

impl BookFiles {
    /// The paths of [`BookFiles::Named`] on the card (`on_card`), or on the device.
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

/// A copy of a device on this Mac, and its upload on the server.
pub struct DeviceCopy {
    mount: PathBuf,
    /// The folder of the copy, named like the device's volume, in the folder of the
    /// upload.
    root: PathBuf,
    /// The copy of the card of a Kobo, in a folder beside `root`.
    card: Option<Box<DeviceCopy>>,
    /// True for the copy of the card of a Kobo: no database and no `.readwyn/`.
    on_card: bool,
    /// The SHA-256 of each copied file, by relative path.
    hashes: BTreeMap<String, String>,
    /// The path of the copy on the server.
    server: Option<PathBuf>,
    /// The folder of the copies of the device database that this Mac makes before a
    /// write: `kobo-backups` in the app folder.
    backups: PathBuf,
    backup: Option<PathBuf>,
    kindle: bool,
    /// The books that the copy holds as empty files of the upload only, with no file on this
    /// Mac ([`DeviceCopy::copy_head`]).
    empty: BTreeSet<String>,
    /// The largest name, in bytes of UTF-8, that the copy holds
    /// (`ryn_device::files::MAX_NAME_BYTES`).
    name_limit: usize,
    /// The files of the device that the copy leaves out ([`LeftOut`]).
    left: LeftOut,
    /// True for a copy for the list of the device books ([`BookFiles::Listing`]).
    listing: bool,
}

/// What a copy leaves out of a volume of the device: the files whose path has a name that
/// the copy cannot hold ([`DeviceCopy::holds`]), and the stand-ins of the book files among
/// them.
#[derive(Debug, Default)]
struct LeftOut {
    /// The files, by relative path on the device.
    paths: BTreeSet<String>,
    /// `paths` and their folders of a long name, as the FAT volume compares them.
    forms: FatPaths,
    /// The book files among `paths`, as the device lists them
    /// ([`DeviceCopy::settle_left_out`]).
    books: Vec<LeftOutBook>,
    /// The files under a stand-in name ([`DeviceCopy::stand_in`]), by relative path in the
    /// copy, with the index of their book in `books`.
    stand_ins: BTreeMap<String, usize>,
    /// The index of the book of each stand-in in `books`, by the stand-in path in
    /// [`ryn_device::files::fat_form`]: the server lists a book by its path in NFC.
    stand_in_books: HashMap<String, usize>,
    /// The stand-ins and their folders of a stand-in name, as the FAT volume compares them.
    stand_in_forms: FatPaths,
}

/// Paths of a volume of the device, and the folders under which every path is one of them,
/// as the FAT volume compares names ([`ryn_device::files::fat_form`]: in any Unicode form
/// and in any letter case). A lookup reads no folder.
#[derive(Debug, Default)]
struct FatPaths {
    files: HashSet<String>,
    folders: HashSet<String>,
}

impl FatPaths {
    /// Adds the path `relative`, and its folder of the first `folder_parts` parts if any.
    fn add(&mut self, relative: &str, folder_parts: Option<usize>) {
        if let Some(parts) = folder_parts {
            let folder: Vec<&str> = relative.split('/').take(parts).collect();
            self.folders
                .insert(ryn_device::files::fat_form(&folder.join("/")));
        }
        self.files.insert(ryn_device::files::fat_form(relative));
    }

    /// True if the FAT volume finds one of the paths at `relative`, or `relative` is one of
    /// the folders or below one of them.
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

/// A book file that a copy leaves out, as the device lists it.
#[derive(Debug, Clone)]
struct LeftOutBook {
    /// The device key: the relative path, `card:<path>` on the card.
    key: String,
    /// The title of the row of the device database, else of the file.
    title: String,
    author: Option<String>,
    percent_read: Option<f32>,
    /// False for a file that a Kobo has not added yet.
    in_database: bool,
}

/// The error of a file or a folder of this Mac (the copy in the cache, a backup, a staged
/// file): the message of its fault of the computer, with the probe of its folder
/// (`ryn_device::mac_fault`), never a fault of the e-reader. Else the path and the error
/// (`ryn_api::fault::io_error`).
fn io(path: &Path, error: std::io::Error) -> ApiError {
    match ryn_device::mac_fault(path, &error) {
        Some(fault) => ApiError::new(ryn_api::ErrorKind::Io, fault.message()),
        None => ryn_api::fault::io_error(path, &error),
    }
}

/// The name of a new folder of a copy of an e-reader under `Device copies`: the ID of the
/// process, then a unique part (`<pid>-<uuid>`).
fn copy_folder_name() -> String {
    // Not UI text: the name of a folder.
    format!("{}-{}", std::process::id(), uuid::Uuid::new_v4().simple())
}

/// Removes the copies of e-readers under `copies` whose process no longer runs, and each
/// folder whose name holds no process. The copy of a process that runs
/// stays: a second copy of the app can sync an e-reader through the other Mac at the same
/// time, and its copy must stay whole (`ryn_api::fs_temp::process_runs`). The copies go
/// without a wait (`ryn_server::removal`). A folder that a removal moved already
/// (`ryn_server::removal::removal_name`) stays while the process of the removal runs: a
/// thread of that process removes it. If that process no longer runs, a stop interrupted
/// the removal (a power loss, a kill), and the folder goes on a thread of its own. A moved
/// folder whose name holds no process: its remover is not known, and it goes too (a
/// second removal of a folder at the same time removes only its files). Another name that
/// starts with `.` stays.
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

/// The error of the e-reader at `mount` whose fault is `fault`: the fault that a probe of
/// the e-reader finds (`ryn_device::files::device_fault`). An e-reader that is still there
/// did not leave: a read or a write of one file failed (`fault-disk-error`), or the
/// e-reader is read-only (`fault-device-read-only`).
fn device_fault_error(mount: &Path, fault: Fault) -> ApiError {
    ryn_device::files::device_fault(mount, fault, &ryn_core::devices::SYNCED_FILES).error()
}

/// The error of the file `path` of the e-reader at `mount`: the message of its fault
/// ([`device_fault_error`]), else the path and the error
/// (`ryn_api::fault::device_io_error`).
fn device_io(mount: &Path, path: &Path, error: std::io::Error) -> ApiError {
    match Fault::of_device_io(&error) {
        Some(fault) => device_fault_error(mount, fault),
        None => ryn_api::fault::device_io_error(path, &error),
    }
}

/// The error of a checked read of the Kindle at `mount`: the message of its fault, never the
/// path and the error.
fn kindle_error(mount: &Path, error: ryn_kindle::KindleError) -> ApiError {
    match error.fault() {
        Some(fault) => device_fault_error(mount, fault),
        None => ApiError::other(error.to_string()),
    }
}

/// The error of a read of the file `path` of the e-reader at `mount`: a link that took the
/// place of the file names the link (`client-device-link`); another entry than a regular
/// file (a folder, a pipe) is a change of the e-reader (`client-device-changed`); another
/// error is as [`device_io`] gives it.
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

/// The error of a write to the e-reader at `mount` (`ryn_device::files::write_through`), as
/// [`device_io`] gives it.
fn device_write_error(mount: &Path, error: ryn_device::DeviceError) -> ApiError {
    match error.fault() {
        Some(fault) => device_fault_error(mount, fault),
        // Not UI text: an error for developers: a fault that is not of the computer.
        None => ApiError::new(ryn_api::ErrorKind::Io, error.to_string()),
    }
}

/// The largest file that the copy reads from a device: the largest file of FAT32.
const MAX_COPIED_FILE: u64 = u32::MAX as u64;

/// True if `relative` is a plain path under the storage root of a device: not empty, not
/// absolute, and without an empty, `.`, or `..` part, a backslash, or a colon, on every
/// system. The server of another Mac names the changed files; any other path could leave
/// the device (on Windows, `C:/x` and `\\host\share\x` are absolute), or name a file of
/// the device under a second spelling that skips the checks of the write-back.
fn plain(relative: &str) -> bool {
    !relative.is_empty()
        && !ryn_device::files::has_backslash_or_colon(relative)
        && !relative.starts_with('/')
        && !relative.contains('\0')
        && relative
            .split('/')
            .all(|part| !part.is_empty() && part != "." && part != "..")
}

/// The path of `relative` on the e-reader at `mount`, if `relative` is a plain path
/// ([`plain`]) and no part of it on the e-reader is a symbolic link: a link on the
/// e-reader can point at any file of this Mac.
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

/// The extensions of the Kindle books that can be a Palm database, whose head the copy
/// holds ([`DeviceCopy::copy_head`]).
// Not UI text: file extensions.
const PALM_EXTENSIONS: [&str; 4] = ["mobi", "azw", "azw3", "prc"];

/// True if `relative` has an extension of [`PALM_EXTENSIONS`].
fn palm_extension(relative: &str) -> bool {
    PALM_EXTENSIONS.contains(&extension_of(relative).as_str())
}

/// True if `relative` is `documents/My Clippings.txt` of a Kindle, which is no book.
fn kindle_clippings(relative: &str) -> bool {
    relative.eq_ignore_ascii_case(ryn_kindle::clippings::CLIPPINGS)
}

/// Writes `bytes` to the new file `target` of a copy, with the modification time of the
/// device file: a Kindle takes the time of a reading from the time of a file. A copy
/// whose time cannot be set keeps the time of the write. The caller gives the error of the
/// copy for a failed write ([`DeviceCopy::copy_error`]).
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

/// True if a regular file (not a link, a folder, a device, or a pipe) is at `path`.
fn regular_file(path: &Path) -> bool {
    fs::symlink_metadata(path).is_ok_and(|m| m.is_file())
}

/// True if `relative` is a real folder of the device at `mount`: a plain path, no part of
/// it a symbolic link. A link on a prepared volume can lead to a folder of this Mac.
fn real_folder(mount: &Path, relative: &str) -> bool {
    plain(relative)
        && ryn_device::files::no_links_below(mount, relative)
        && fs::symlink_metadata(mount.join(relative)).is_ok_and(|m| m.is_dir())
}

/// The check of the database files of the Kobo at `mount` that the local sync makes before
/// SQLite opens the database (`KoboDevice::checked_database`), with its message. The copy
/// opens the database itself to find the books with highlights, and SQLite follows a
/// link and writes into the `-shm` file: a device that the local sync refuses is refused
/// before the copy reads a file of it, else the server would sync a clean copy of it. A
/// device without a `.kobo` entry and without a database has nothing to check.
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

/// The Kobo at `mount`, for the calls that need only its files.
fn kobo_at(mount: &Path) -> ryn_kobo::KoboDevice {
    ryn_kobo::KoboDevice {
        mount: mount.to_owned(),
        name: String::new(),
        card: None,
    }
}

/// The error of a call of the Kobo at `mount`: a fault of the disk gives its message, never
/// the path and the error.
fn kobo_error(mount: &Path, error: ryn_kobo::KoboError) -> ApiError {
    match error.fault() {
        Some(fault) => device_fault_error(mount, fault),
        None => ApiError::other(error.to_string()),
    }
}

/// The relative path of `path` under `mount`, with `/` between its parts.
fn relative_to(mount: &Path, path: &Path) -> Option<String> {
    Some(ryn_parse::path::slash_path(path.strip_prefix(mount).ok()?))
}

impl DeviceCopy {
    /// Copies the files of the device at `mount` that the sync reads, under `copies`, with
    /// a placeholder for each book file of a Kobo without highlights.
    pub fn make(mount: &Path, copies: &Path, backups: &Path) -> ApiResult<DeviceCopy> {
        DeviceCopy::make_with(mount, copies, backups, BookFiles::Placeholders)
    }

    /// [`DeviceCopy::make`]; `books` tells what the copy of a Kobo holds of a book without
    /// highlights.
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

    /// [`DeviceCopy::make_with`] for a copy that holds a name of at most `name_limit` bytes
    /// of UTF-8. A file of the device whose path has a longer name stays out of the copy
    /// ([`DeviceCopy::holds`]): FAT allows a name of 255 UTF-16 units, and the file systems
    /// of the computers (APFS, ext4) only 255 bytes, so the write of such a file failed, and
    /// with it the whole call (the module doc, "Long names").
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
        // The copies of stopped processes go without a wait (`ryn_server::removal`).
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
        // The sync lists the dictionaries by name only: the copy holds an empty file of each
        // name that the sync takes as a dictionary, and no other name of the folder
        // (`ryn_kobo::words::dictionary_files`). A folder that is a
        // link gives no name, and a link in it is no dictionary.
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
        // The books with highlights on the device: the sync reads their text. A fault of the
        // disk gives its message; a database that does not read for another reason gives none.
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
        // The book files that the copy leaves out get their titles, and a stand-in if the
        // Kobo has not added them yet. The book list of the Kobo is read only then.
        let leaves_out_books = |copy: &DeviceCopy| {
            copy.left
                .paths
                .iter()
                .any(|relative| ryn_kobo::is_book_file(relative))
        };
        if leaves_out_books(&copy) || copy.card.as_deref().is_some_and(leaves_out_books) {
            // A fault of the disk at the read of the database gives its message; a database
            // that does not read for another reason gives no book list.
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
        // The folder of the volume, the folder of the copy, `Device copies`, the cache root
        // (a cache), and the folder of the caches of the user (`~/.cache`, which a new home
        // on Linux may not have yet), but never the home.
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

    /// Makes the folder `dir` of the copy: only the folders under the root of the copy, never
    /// the root or a folder above it (`ryn_api::fs_temp::make_folders`). If the root is gone
    /// (the cache folder went away), the copy fails with `fault-folder-gone`: a copy without
    /// its files would show the server an e-reader without its database.
    fn make_copy_folder(&self, dir: &Path) -> ApiResult<()> {
        let levels = dir
            .strip_prefix(&self.root)
            .map_or(0, |rest| rest.components().count());
        ryn_api::fs_temp::make_folders(dir, levels).map_err(|e| self.copy_error(dir, e))
    }

    /// The error of the file or the folder `path` of the copy, a path of this Mac: if the root
    /// of the copy is gone, `fault-folder-gone`, else the fault of the Mac ([`io`]). Never a
    /// fault of the e-reader.
    fn copy_error(&self, path: &Path, error: std::io::Error) -> ApiError {
        if self.root.is_dir() {
            io(path, error)
        } else {
            Fault::FolderGone.error()
        }
    }

    /// Fails if the copy is not whole: its root is gone (`fault-folder-gone`), or a file that
    /// it copied is gone (`fault-file-gone`). The cache folder can go away while this Mac
    /// copies: the server must never sync a copy without its files. An empty file of the
    /// upload only ([`DeviceCopy::empty_files`]) has no file on this Mac.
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

    /// Copies each book file at the device paths `paths` (from the device database, or
    /// recorded by the library) in full, under its name on the device. The database names
    /// a file in NFC, and a recorded path keeps the title as the library has it; macOS
    /// writes a name to a FAT volume in NFD, and FAT finds a name in any letter case. So
    /// the file is found as the FAT volume finds it, under the names that the device
    /// stores (`ryn_device::files::stored_file`): the server finds it in the copy at the
    /// path, and the placeholder walk and the write-back name the same file. One finder
    /// reads each folder of the device once for all the paths: a read of the folder for
    /// each book made the copy of a large Kobo quadratic in the number of books.
    /// A folder of the device that does not read stops the copy with the fault of the
    /// e-reader: the copy never leaves out a book whose folder did not read, or the server
    /// would write the book again as a new book.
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

    /// The folder of the upload: the copy of the device, and of its card if any.
    pub fn folder(&self) -> &Path {
        self.root.parent().unwrap_or(&self.root)
    }

    /// The books that the copy of the device and of its card hold as empty files of the
    /// upload only ([`DeviceCopy::empty_files`]), by their paths under
    /// [`DeviceCopy::folder`]: the upload of the folder sends them with its files
    /// (`crate::files::upload_folder_with_empty`).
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

    /// The copy after the upload of [`DeviceCopy::folder`] to `server`, the upload folder
    /// on the server. Each volume of the copy is in it under its name.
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

    /// The path of the copy of the device on the server, after the upload.
    pub fn server_path(&self) -> Option<&Path> {
        self.server.as_deref()
    }

    fn copy_kindle(&mut self) -> ApiResult<()> {
        let system = self.root.join("system");
        self.make_copy_folder(&system)?;
        // The files of `vocab.db` go only if the database passes the check of the local
        // sync (`ryn_device::files::database_file`): the sync of this Mac reads no word of
        // it then, and the server reads none either.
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
        // The signs of the firmware that the copy has no file for, and `documents/`: the
        // server finds no Kindle without it, also when it holds no book. The upload sends
        // a folder without files too.
        for sign in std::iter::once(ryn_kindle::DOCUMENTS).chain(ryn_kindle::SIGN_FOLDERS) {
            if real_folder(&self.mount, sign) {
                let dir = self.root.join(sign);
                self.make_copy_folder(&dir)?;
            }
        }
        self.copy_folder(ID_FOLDER)?;
        // The walk of the local sync (`ryn_kindle::walk_checked`): it follows no symbolic
        // link, and it has the limits of depth and of folders of that walk. The copy walks
        // the device once: a Kindle of 200,000 folders took seconds for each walk. A folder
        // or a book that does not read stops the copy with the fault: without them, the
        // server would take the books or their highlights as gone.
        let (folders, files) = ryn_kindle::walk_checked(&self.mount.join(ryn_kindle::DOCUMENTS))
            .map_err(|e| kindle_error(&self.mount, e))?;
        let device = ryn_kindle::KindleDevice::at(&self.mount);
        // The books whose highlights have byte offsets: the sync reads their text. A
        // highlight from `My Clippings.txt` needs only that file. Only the files of the
        // books are read for them, not the list of calibre or `My Clippings.txt`
        // (`KindleDevice::sidecar_annotations_in`).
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
        // The `.sdr` folder of each book file (`Dune.sdr` beside `Dune.mobi`,
        // `ryn_kindle::krds::sdr_folder`): the sync reads no other one, and a Kindle of
        // 199,990 empty `.sdr` folders took more than 10 s to copy.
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
            // A fault of the disk at the read of a file of the Kindle gives its message
            // (`KindleDevice::list_books_checked`); a file that reads but is damaged counts
            // as no data, as in the sync.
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

    /// The regular file of the device at `relative`, open for reading, as the sync of this
    /// Mac opens a file of a device: `relative` is a plain path, no part of it is a
    /// symbolic link ([`on_device`]), and the file is a regular file
    /// (`ryn_device::files::open_device_file`). A path of the device database that leaves
    /// the device, a file behind a link, a pipe, and a missing file give `None`: the copy
    /// leaves them out. A fault is an error ([`DeviceCopy::no_file`]).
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

    /// The meaning of the error of a read of a file of the device: no file in the copy, or
    /// the fault. The device left while this Mac read it, or its disk could not read the
    /// file: the server must not sync a copy without the file.
    fn no_file(&self, error: &std::io::Error) -> ApiResult<()> {
        // A file that the device does not have: the copy has none either.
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
        // A book of another format gets its empty file without a read of the device, and
        // as a file of the upload only: a Kindle of 100,000 text books took seconds to open
        // each of them, and the inodes of 100,000 files on this Mac took hundreds of MiB.
        let epub = extension_of(relative) == "epub";
        if !epub && !palm_extension(relative) {
            if !plain(relative) {
                return Ok(());
            }
            self.empty.insert(relative.to_owned());
            self.hashes.insert(relative.to_owned(), sha256_hex(b""));
            return Ok(());
        }
        // A book through a link, or another entry than a file (a named pipe), is no book of
        // the device: one open of a regular file (`ryn_device::files::open_device_file`).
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

    /// The Palm header and record 0 of the MOBI book `relative` of the device, and the
    /// modification time of its file ([`DeviceCopy::copy_head`]); no bytes for a file that
    /// is no Palm database. `None` for a path that [`DeviceCopy::device_file`] refuses. A
    /// fault at the read is an error.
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

    /// The parts of the Kindle book `relative` that its text needs
    /// (`ryn_kindle::capture::text_part`): the record 0, the text records, and the tables of
    /// their compression, never the images. The server reads a book with highlights only for
    /// its text, and a whole copy of a sparse book of a gigabyte took a gigabyte of memory
    /// and of disk. A file that is not a MOBI book gets an empty file. A
    /// path that [`DeviceCopy::device_file`] refuses gets no file in the copy. A fault at
    /// the read is an error: the server would drop the highlights of a book without text.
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

    /// Copies the regular file `relative` of the device in full, up to
    /// [`MAX_COPIED_FILE`]. A path that [`DeviceCopy::device_file`] refuses gets no file in
    /// the copy: a path that leaves the device, a symbolic link in any part of the path, a
    /// pipe, or a device file. A link on a prepared volume can lead to any file of this
    /// Mac, and the copy goes to the server of another Mac.
    fn copy_file(&mut self, relative: &str) -> ApiResult<()> {
        use std::io::Read;
        if self.leaves_out(relative) {
            return Ok(());
        }
        // A file through a link, or another entry than a file, is no file of the device.
        let Some(source) = on_device(&self.mount, relative) else {
            return Ok(());
        };
        if fs::symlink_metadata(&source).is_ok_and(|m| !m.is_file()) {
            return Ok(());
        }
        // One open of a regular file (`ryn_device::files::open_device_file`), and a read of
        // at most [`MAX_COPIED_FILE`] bytes: a larger file gets no file in the copy.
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

    /// Copies the regular files directly in the folder `relative` of the device. A folder
    /// that is a link, or a link in it, is left out.
    fn copy_folder(&mut self, relative: &str) -> ApiResult<()> {
        let Some(folder) = on_device(&self.mount, relative) else {
            return Ok(());
        };
        let entries = match fs::read_dir(folder) {
            Ok(entries) => entries,
            // A folder that the device does not have: the copy has none either.
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                return self.still_there();
            }
            // A folder that the disk could not read: a copy without its files (the identity
            // of the device) would make the server sync another device.
            Err(error) => match Fault::of_device_io(&error) {
                Some(fault) => return Err(device_fault_error(&self.mount, fault)),
                None => return self.still_there(),
            },
        };
        for entry in entries.flatten() {
            // The type of the entry itself: a link is not followed.
            if entry.file_type().is_ok_and(|kind| kind.is_file()) {
                let name = format!("{relative}/{}", entry.file_name().to_string_lossy());
                self.copy_file(&name)?;
            }
        }
        Ok(())
    }

    /// An empty file for each other book file that the Kobo imports, so the sync sees
    /// which books are there; with [`BookFiles::Epubs`], each EPUB and KEPUB in full; with
    /// [`BookFiles::Heads`], the head of each book.
    /// The walk skips each symbolic link: a link on a prepared volume can lead to a folder
    /// of this Mac, and the names of its files would go to the server of another Mac, and
    /// a folder that is a link (for example to its parent) would make the walk loop.
    fn placeholders(&mut self, relative: &Path, books: &BookFiles) -> ApiResult<()> {
        let Ok(entries) = fs::read_dir(self.mount.join(relative)) else {
            return Ok(());
        };
        for entry in entries.flatten() {
            let name = entry.file_name();
            let text = name.to_string_lossy();
            if text.starts_with('.') {
                continue;
            }
            // The type of the entry itself: a link is neither a folder nor a file here.
            let Ok(kind) = entry.file_type() else {
                continue;
            };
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

    /// Fails with `fault-device-gone` if the device left: its folder is gone. A copy of a
    /// device that left would show the server a device without its files.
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

    /// The books that the copy holds as empty files of the upload only, by their paths
    /// under [`DeviceCopy::root`]: the upload sends them with the files of the copy
    /// (`crate::files::upload_folder_with_empty`).
    pub fn empty_files(&self) -> Vec<String> {
        self.empty.iter().cloned().collect()
    }

    pub fn with_server_path(mut self, server: PathBuf) -> DeviceCopy {
        self.server = Some(server);
        self
    }

    /// The backup that this Mac made before it wrote to the device: the backup file of the
    /// Kobo database, or the backup folder of a Kindle.
    pub fn backup(&self) -> Option<PathBuf> {
        self.backup.clone()
    }

    /// Fails with `fault-folder-gone` if the app folder is gone: the folder of the backups
    /// and of the staged files of the write-back. The server must not change its copy and
    /// its library for a write-back that cannot run. The app folder is never made again
    /// (`docs/information/storage.md`, "Handle a fault").
    pub fn check_app_folder(&self) -> ApiResult<()> {
        match self.backups.parent() {
            Some(app) if !app.as_os_str().is_empty() && !app.is_dir() => {
                Err(Fault::FolderGone.error())
            }
            _ => Ok(()),
        }
    }

    /// Writes the files that the server changed in its copy to the device. The device
    /// database must still be the one that this Mac copied. It returns the files that the
    /// device had already, byte for byte. The changes of the card of a Kobo go to the
    /// card.
    ///
    /// The database of the server has the size of each resent book, and the Kobo adds a book
    /// again, without its reading state, if its file has another size than its row
    /// (`ryn_kobo::send`). The database and the files cannot change in one step. So the
    /// database goes to the Kobo without the new sizes first
    /// ([`DeviceCopy::database_without_new_sizes`]), then the files of the Kobo and of its
    /// card, and the database with the sizes last: a stop at any step leaves each row with
    /// the size of its file, or with no size.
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

    /// A copy in `staging` of the new database of the changes `files`, in which each row with
    /// the size of a new book file has no size (`ryn_kobo::send::clear_new_sizes`). `None` if
    /// the changes have no new database, or no such row. `card` is the mount of the card
    /// with its changes. Only a new file in place of a file of the device counts: a new book
    /// has no row.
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
        // The copy is a file of this Mac: a fault of its disk is no fault of the e-reader.
        let cleared = ryn_kobo::send::clear_new_sizes(&copy, &new).map_err(|error| {
            let words = error.to_string();
            match error.fault() {
                Some(_) => io(&copy, std::io::Error::other(words)),
                None => ApiError::other(words),
            }
        })?;
        Ok(cleared.then_some(copy))
    }

    /// The changes of the server for one volume: the device, or its card. The write-back
    /// writes nothing to a volume before it has the changes of each.
    fn changes(&self, wired: &Wired) -> ApiResult<Changes> {
        let server = self
            .server
            .clone()
            .ok_or_else(|| ApiError::invalid(text!("client-copy-not-uploaded")))?;
        // Only the files that the sync of the copy can change go back to the device; the
        // server names the others, and they stay as they are.
        // The server names the paths first: a path that the write-back refuses in any
        // case is not downloaded at all.
        // The new contents wait in files of the app folder until each is downloaded, so a
        // failed download writes nothing to the device. Together they have at most the
        // size of the device: the write-back cannot need more.
        let staging = Staging::new(&self.backups);
        let budget = ryn_device::facts::space(&self.mount).map_or(0, |space| space.total);
        let files: Vec<Change> = wired
            .device_changes(&server, &staging.0, budget, |relative| {
                self.accepts(relative, true) || self.accepts(relative, false)
            })?
            .into_iter()
            .filter(|(relative, file)| self.accepts(relative, file.is_some()))
            .collect();
        // A change whose path goes through a folder link on the e-reader is never
        // written, and the write-back writes nothing. The message names the
        // link: it is true whether the link was there when this Mac copied the e-reader or
        // came later, and a new sync gives it again until the link goes.
        refuse_links(&self.mount, &files)?;
        Ok(Changes { files, staging })
    }

    /// Checks that the device did not change since the copy, and backs up what the changes
    /// `changes` replace. The old database of a Kobo takes the changes of its journal files.
    fn check_and_back_up(&mut self, changes: &[Change]) -> ApiResult<()> {
        if changes.is_empty() {
            return Ok(());
        }
        if self.kindle {
            self.check_and_back_up_kindle(changes)?;
        } else if changes.iter().any(|(path, _)| path.starts_with(DATABASE)) {
            // The database must still be a regular file of the device, read through no
            // symbolic link. A database through a link is never read or
            // written: the message names the link, as the check of a Kindle does. The
            // changes can name only a journal file of the database, so the check above does
            // not cover it. A database larger than [`MAX_COPIED_FILE`] is not the one that
            // this Mac copied.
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
            // The backup of the database ([`DeviceCopy::write_backup`]), and of its `-wal` and
            // `-journal` files as they are now, if they are not empty: a backup of the
            // database without them does not match the device (`KoboDevice::backup` of a sync
            // on this Mac does the same). SQLite can change the `-wal` file on a read, so the
            // copy does not compare them.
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
            // The backups of each Kobo stay apart (`ryn_device::backups::device_suffix`).
            let id = ryn_device::identity::read_device_id(&self.mount);
            let suffix = ryn_device::backups::device_suffix("", id.as_deref());
            let folder = self.write_backup(&suffix, &files)?;
            self.backup = Some(folder.join(DATABASE_NAME));
            // The old database takes its changes, and the files go: SQLite would put their
            // pages over the new database at the next open. The server cannot name a file
            // that came after the copy, and a stop before the new database comes must leave
            // the committed state of the old one.
            kobo_at(&self.mount)
                .fold_journals()
                .map_err(|e| kobo_error(&self.mount, e))?;
        }
        Ok(())
    }
}

/// A name of at most `limit` bytes of UTF-8 for the name `name` of the device, which is
/// longer: the start of the name, `~`, the first 8 hexadecimal digits of the SHA-256 of the
/// whole name, and for a file its extension (`.kepub.epub`, else from the last `.`). So
/// two long names of one folder that share their start get two names, and the stand-in of
/// a book file is a book file of the same kind.
fn stand_in_name(name: &str, file: bool, limit: usize) -> String {
    let lower = name.to_ascii_lowercase();
    let extension = if !file {
        ""
    } else if lower.ends_with(".kepub.epub") {
        &name[name.len() - ".kepub.epub".len()..]
    } else {
        name.rfind('.').map_or("", |dot| &name[dot..])
    };
    // An extension of many bytes is no book extension.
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

/// Refuses the changes `changes` of the device at `mount` if the path of one of them goes
/// through a folder of the device that is a symbolic link: the copy holds a real folder
/// where the device has the link, so the server writes there, and no safe form of the
/// write exists on the device. The refusal comes before a backup or a write, so the
/// write-back changes nothing, and the user reads why. A file that is itself a link is no
/// such case: [`place_files`] leaves it out, and the device keeps the link (for example a
/// link at `.readwyn/device-id`).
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

/// Puts the staged files `changes` onto the device at `mount`, and removes each `None`. It
/// gives the paths whose content was there already. A path that is not plain, or that goes
/// through a symbolic link of the device in any part ([`on_device`]), is never written or
/// removed: it is left out, as a link on a prepared volume can lead to a folder of this Mac.
/// Each new content goes through a new temporary file beside its
/// target (`ryn_device::files::write_through`, `create_new`), so no write follows a link
/// that an earlier write or a crafted volume left at the temporary name.
///
/// The removals of the `-wal`, `-shm`, and `-journal` files of the Kobo database come
/// first: an old `-wal` file beside the new database would put old pages over it at the
/// next open. A removal that fails stops the write-back with the fault of the e-reader,
/// before the new database comes. A file that is gone already is removed.
fn place_files(mount: &Path, mut changes: Vec<Change>) -> ApiResult<Vec<String>> {
    let journal = format!("{DATABASE}-");
    // A stable sort: the other changes keep their order.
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
                // The folders of the file on the device, but never the mount: a device
                // that left gets no new folder on this Mac in its place.
                if let Some(parent) = target.parent() {
                    let levels = relative.split('/').count().saturating_sub(1);
                    ryn_api::fs_temp::make_folders(parent, levels)
                        .map_err(|e| device_io(mount, parent, e))?;
                }
                let mut source = fs::File::open(&staged).map_err(|e| io(&staged, e))?;
                // The new file is whole and durable on the device before its rename, and
                // the rename with its folder. On an error the temporary file goes, and the
                // device keeps its file. If the removal fails too (a read-only e-reader),
                // the name holds the ID of this process, and the next start of the app
                // removes the file (`ryn_device::files::sweep_device`).
                let temp = ryn_device::files::temp_file_of(&target);
                // A read error of the staged file is a fault of this Mac, not of the
                // e-reader.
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

/// A change of the server for one file: the relative path, and the staged new content, or
/// `None` for a removal.
type Change = (String, Option<PathBuf>);

/// The changes of the server for one volume ([`DeviceCopy::changes`]). Their staged contents
/// go with `staging`.
struct Changes {
    files: Vec<Change>,
    staging: Staging,
}

/// The folder of the staged contents of write-backs: `device-write-back` beside the
/// folder of the backups, in the app folder.
fn staging_root(backups: &Path) -> PathBuf {
    backups.with_file_name("device-write-back")
}

/// The staged contents of one write-back: a new folder under [`staging_root`], removed
/// with its files when the write-back ends. A folder that a stop of the app left can be
/// deleted when the app does not run.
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

/// Copies the staged file `source`, a file of this Mac, to `file` on the e-reader. A read
/// error of `source` goes to `read_error` too: the caller gives the fault of the Mac for it
/// ([`io`]), and the fault of the e-reader only for an error of the write.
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

/// True if the regular file `target` holds the same bytes as `staged`. It compares the
/// sizes first, then the SHA-256 of each file in pieces.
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
    // An open of a regular file (`ryn_device::files::open_device_file`).
    let digest = |path: &Path| -> Option<Vec<u8>> {
        let mut file = ryn_device::files::open_device_file(path).ok()?;
        let mut hasher = Sha256::new();
        std::io::copy(&mut file, &mut hasher).ok()?;
        Some(hasher.finalize().to_vec())
    };
    matches!((digest(target), digest(staged)), (Some(a), Some(b)) if a == b)
}

impl DeviceCopy {
    /// True if the write-back takes the change of the server to the device file
    /// `relative`: a new content if `write`, else a removal. The server of another Mac
    /// names the changed files of its copy, so a change goes to the device only if the
    /// sync of the copy can make it:
    ///
    /// - a write of a file that the copy holds in full, of the device database and its
    ///   `-wal` and `-shm` files (a Kobo; never of its `-journal` file: a write that ended
    ///   leaves none, and that file can name a file that SQLite deletes at the rollback), of
    ///   the collections file (a classic Kindle, `system/collections.json`, also a new one), of
    ///   a file in `.readwyn/`, or of a book file that the sync sends (a book file that the
    ///   Kobo imports, `ryn_kobo::is_book_file`, or a book extension of a Kindle under
    ///   `documents/`; no hidden folder);
    /// - a removal of a book file that the copy holds, of a sidecar of a Kindle book that
    ///   the copy holds (`.mbp`, a file of a `.sdr` folder), or of a journal file of the
    ///   Kobo database that the copy holds.
    ///
    /// The card of a Kobo takes only these writes and removals of its files and its books:
    /// it has no database and no `.readwyn/`.
    ///
    /// Any other path is refused: a firmware update such as `.kobo/KoboRoot.tgz`, a
    /// settings file of the device, a dictionary, or a path outside the device. A path
    /// that the copy cannot hold ([`DeviceCopy::holds`]) and the path of a stand-in
    /// ([`DeviceCopy::stand_in`]) are refused too: the copy has no file of the device
    /// there, and a write would add a file to the device under the stand-in name. They are
    /// refused under every name that the FAT volume finds for them, in any Unicode form and
    /// in any letter case (a name in NFC of a long name in NFD has fewer bytes, and on a Mac
    /// the FAT volume finds the long file under it), and so is every path below a left-out
    /// folder or a folder of a stand-in name: a write there would add a stray folder.
    fn accepts(&self, relative: &str, write: bool) -> bool {
        if !plain(relative)
            || !self.holds(relative)
            || self.left.forms.names(relative)
            || self.left.stand_in_forms.names(relative)
        {
            return false;
        }
        // Readwyn never writes `vocab.db` of a Kindle: a change of the copy of its files is a
        // change of a read of SQLite on the server, never of the sync, and it never goes to
        // the Kindle.
        if self.kindle && ryn_kindle::vocab::is_vocab_file(relative) {
            return false;
        }
        let parts: Vec<&str> = relative.split('/').collect();
        let hidden = parts.iter().any(|part| part.starts_with('.'));
        let extension = extension_of(relative);
        let in_documents = parts.len() > 1 && parts[0] == ryn_kindle::DOCUMENTS;
        let book = !hidden && self.book_name(relative);
        // The journal files of the Kobo database: SQLite makes and removes them.
        let journal = !self.kindle && !self.on_card && DATABASE_JOURNALS.contains(&relative);
        if write {
            // The card of a Kobo has no database and no folder of Readwyn.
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

    /// True if `relative` has the name of a book file: a file that the Kobo imports
    /// (`ryn_kobo::is_book_file`), or a book extension of a Kindle under `documents/`
    /// that is not `My Clippings.txt`.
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

    /// True if the copy holds a file at the device path `relative`: each name of the path
    /// has at most `name_limit` bytes of UTF-8. FAT allows a name of 255 UTF-16 units (100
    /// CJK characters are 300 bytes), and the file systems of the computers (APFS, ext4)
    /// only 255 bytes (`ryn_device::files::MAX_NAME_BYTES`).
    fn holds(&self, relative: &str) -> bool {
        relative
            .split('/')
            .all(|name| name.len() <= self.name_limit)
    }

    /// True if the copy leaves out the file of the device at `relative`, because the copy
    /// cannot hold its path ([`DeviceCopy::holds`]). The copy notes the path, and its folder
    /// of a long name if any.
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

    /// The number of parts of the first folder of `relative` whose name the copy cannot hold
    /// ([`DeviceCopy::holds`]): `Some(2)` for `Books/<long name>/Dune.epub`.
    fn long_folder(&self, relative: &str) -> Option<usize> {
        let names: Vec<&str> = relative.split('/').collect();
        names[..names.len() - 1]
            .iter()
            .position(|name| name.len() > self.name_limit)
            .map(|i| i + 1)
    }

    /// The device key of the path `relative` of this volume: `card:<path>` on the card.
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
            // The row of the database, else the file.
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

    /// A file at the path `relative` with each name that the copy cannot hold replaced by a
    /// stand-in name ([`stand_in_name`]): empty, or the head of a MOBI book of a Kindle
    /// ([`DeviceCopy::palm_head`]). The write-back takes no change of it, under any name that
    /// the FAT volume finds for it, and no change below a folder of a stand-in name
    /// ([`DeviceCopy::accepts`]).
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

    /// The book files of the device and of its card that the copy leaves out
    /// ([`DeviceCopy::holds`]), by device key (`card:<path>` on the card), with the title
    /// of each. The client names them, as a sync on the copy does not see them.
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

    /// The device key of the left-out book file that the device key `key` of the copy
    /// names: a stand-in names the file whose place it holds ([`DeviceCopy::stand_in`]),
    /// and a key that the copy leaves out ([`DeviceCopy::leaves_out_key`]) names itself.
    /// `None` for a file that the copy holds. The check reads no folder.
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

    /// The rows of "Left out" of a review on this copy, with each book whose file the copy
    /// leaves out named once, with the reason of the client (`client-device-name-too-long`).
    /// The sync on the copy does not see such a file, and leaves it as it is. For a library
    /// book of it, the server gives the rows of a book
    /// that is not on the device: "Send it from its book page first", and a highlight that
    /// has no place in the book. These rows go: the advice would lead to a send that skips
    /// the book again.
    ///
    /// The library book of a left-out file is the book of a row of a book or of a highlight
    /// whose device key ([`ryn_api::LeftOutRow::device_path`]) names the file
    /// ([`DeviceCopy::left_out_key_of`]). The client adds a row without a book for each
    /// file that has no book. A book whose device key the copy cannot hold and whose file is
    /// gone gets the row of the client too: a send skips it.
    pub fn name_left_out(&self, rows: &mut Vec<ryn_api::LeftOutRow>) {
        use ryn_api::{BookId, LeftOutKind};
        use ryn_device::files::fat_form;
        let files = self.left_out_books();
        let of_a_book = |row: &ryn_api::LeftOutRow| {
            matches!(row.kind, LeftOutKind::Book | LeftOutKind::Highlight) && row.book.is_some()
        };
        // The library books of these rows, with their titles in the library, and the
        // left-out books with the key of their left-out file.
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
                // A second left-out file of a book that has its row.
                Some(_) => {}
                None => ours.push(row(None, file_title, key)),
            }
        }
        // A library book whose device key the copy cannot hold, without a left-out file
        // there (the file is gone): a send skips it too.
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

    /// The books of a send, each with the device keys of its recorded paths on this device,
    /// in two lists, each in the order of `books`: the books that the copy leaves out (a key
    /// of it that [`DeviceCopy::leaves_out_key`] takes), and the others.
    pub fn split_left_out<B: Copy>(&self, books: &[(B, Vec<String>)]) -> (Vec<B>, Vec<B>) {
        let (left_out, go): (Vec<_>, Vec<_>) = books
            .iter()
            .partition(|(_, keys)| keys.iter().any(|key| self.leaves_out_key(key)));
        (
            left_out.iter().map(|(book, _)| *book).collect(),
            go.iter().map(|(book, _)| *book).collect(),
        )
    }

    /// True if the copy noted a left-out file at the device key `key` (a path, or
    /// `card:<path>` on the card): the FAT volume finds a left-out file at the path, in any
    /// Unicode form and in any letter case, or the path is below a left-out folder of a long
    /// name ([`DeviceCopy::holds`]). A removal on the copy would not find that file, so the
    /// client refuses it. A path that the copy cannot hold, with no file there, is no
    /// left-out file: the removal on the copy finds no file and removes the record. The check
    /// reads no folder of the device: the copy noted the left-out files as it walked them.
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

    /// True if the copy cannot hold the device key `key` (a path, or `card:<path>` on the
    /// card), or leaves out the file there ([`DeviceCopy::notes_left_out`]). A send on the
    /// copy would not find that file, or would write to a path that the write-back does not
    /// take, so the client leaves the book out. The check reads no folder of the device.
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

    /// The books of the device and of its card as the server lists them on the copy
    /// (`Backend::device_books`), as they are on the device: a stand-in under the name, the
    /// title, and the state of its book on the device ([`DeviceCopy::settle_left_out`]), and
    /// each book with the size of its file on the device. The copy holds an empty file or
    /// the head of most books. The size comes from the metadata of the file, through one
    /// finder for the whole list: no file is read.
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
                // The title and the author under the clean text rule, as the server gives
                // them.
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

    /// Before the write-back to a Kindle: each changed file that the copy holds in full
    /// must be as this Mac copied it. When every file passed, each goes to a backup under
    /// `<time>-kindle/` ([`DeviceCopy::write_backup`]).
    fn check_and_back_up_kindle<T>(&mut self, changes: &[(String, Option<T>)]) -> ApiResult<()> {
        let mut checked = Vec::new();
        for (relative, change) in changes {
            // A path that leaves the device, or names a file of it by a second spelling,
            // is never read or backed up.
            if !plain(relative) {
                continue;
            }
            // Only a sidecar is checked and backed up. A book file is not read: a sent
            // book can replace a large book of the device. `My Clippings.txt` is no book:
            // it is checked and backed up as a sidecar.
            let sidecar = kindle_clippings(relative)
                || !ryn_kindle::BOOK_EXTENSIONS.contains(&extension_of(relative).as_str());
            if !sidecar {
                continue;
            }
            let recorded = self.hashes.get(relative);
            let changed = || ApiError::invalid(text!("client-device-changed"));
            // A path through a link on the e-reader is never read or backed up.
            // `refuse_links` refuses a folder link before the check; a
            // file that is a link refuses here, before the first write, with the same
            // message.
            let Some(target) = on_device(&self.mount, relative) else {
                return Err(ApiError::invalid(text!("client-device-link")));
            };
            let gone = |error: &std::io::Error| error.kind() == std::io::ErrorKind::NotFound;
            // A file that this Mac copied and that does not read now cannot be compared or
            // backed up: the write-back stops before it writes.
            let now = match fs::symlink_metadata(&target) {
                // A file larger than [`MAX_COPIED_FILE`] is never read: the copy never held
                // it, so a file that this Mac copied changed.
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
                        // A link that came after the check names the link.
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
                // A link that came after the check names the link, as `on_device` does.
                Ok(metadata) if metadata.file_type().is_symlink() => {
                    return Err(ApiError::invalid(text!("client-device-link")));
                }
                // Another entry than a regular file (a folder, a pipe) is at the path of a
                // file that this Mac copied: the e-reader changed.
                Ok(_) if recorded.is_some() => return Err(changed()),
                Ok(_) | Err(_) => continue,
            };
            let Some(now) = now else {
                // A file that this Mac copied went away (another copy of the app, the
                // user, or the e-reader removed it). A write would bring it back. A
                // removal has nothing left to do.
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
        // Each file passed its check: only now does a backup start, so that a refused
        // write-back leaves no backup.
        if checked.is_empty() {
            return Ok(());
        }
        let files: Vec<(String, Vec<u8>)> = checked
            .into_iter()
            .map(|(relative, now)| (relative.clone(), now))
            .collect();
        // The backups of each Kindle stay apart (`ryn_device::backups::device_suffix`).
        let id = ryn_device::identity::read_device_id(&self.mount);
        let suffix = ryn_device::backups::device_suffix("-kindle", id.as_deref());
        let folder = self.write_backup(&suffix, &files)?;
        self.backup = Some(folder);
        Ok(())
    }

    /// Writes one backup of `files` (each a path relative to the backup, and its bytes)
    /// under the backups of the app folder, then prunes the backups of its kind. The name is
    /// the name of a backup of a sync on this Mac, `<time>/` or `<time>-kindle/` with
    /// `suffix`, so the prune keeps only the newest of them. The files go into a staging
    /// folder, which takes its time name in one rename when they are durable
    /// (`ryn_device::backups::publish_backup`): a stop never leaves a part of a backup
    /// under a time name. A backup that fails removes its staging folder. The app folder
    /// is not made again: if it is gone, the write-back fails with `fault-folder-gone`
    /// before it writes to the device. The backup is durable before the device changes.
    fn write_backup(&self, suffix: &str, files: &[(String, Vec<u8>)]) -> ApiResult<PathBuf> {
        let staging = ryn_device::backups::new_staging_folder(&self.backups)
            .map_err(|e| io(&self.backups, e))?;
        for (relative, bytes) in files {
            let copy = staging.join(relative);
            // The folders of the file in the staging folder, but never a folder above it.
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
        // The copy of a card is in the folder of the copy of its device, which goes with
        // that copy.
        if self.on_card {
            return;
        }
        // A copy of many books goes without a wait: the call of the other Mac that
        // used it has its answer (`ryn_server::removal`).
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
#[path = "device_write_back_wal_removal_tests.rs"]
mod device_write_back_wal_removal_tests;

#[cfg(test)]
#[path = "device_write_back_rolls_back_the_journal_tests.rs"]
mod device_write_back_rolls_back_the_journal_tests;

#[cfg(test)]
#[path = "device_write_back_keeps_the_row_of_a_resent_book_tests.rs"]
mod device_write_back_keeps_the_row_of_a_resent_book_tests;
