//! The files of a device: the checks of a device path, and the reads and writes that
//! never leave the device. The device controls these files and names them, so the app
//! trusts neither (`docs/security.md`).
//!
//! A folder of an e-reader that does not read is a fault of the e-reader, never a folder
//! without the name (the lookup of a name in any Unicode form and letter case). A folder that
//! is not there, or a file in its place, has no names. A write, a removal, a send, the check
//! whether the path of a send is free, the copy of an e-reader for another Mac, and a checked
//! read of the state of a book stop with the fault: `FileFinder::found`, `found_device_file`,
//! `FileFinder::find_checked`, `FileFinder::stored_checked`, `FatFolders::all_beside_checked`,
//! `FatFolders::beside_checked`, `stored_path_checked`, and `fat_names_checked`. Only a lookup
//! where a miss is safe takes such a folder as empty: the list of the books, the generation
//! of a Kindle, the target of the progress of a Kindle (a miss writes nothing), and the files
//! that the book screen shows (`Core::device_files_of`). A send and a removal through another
//! Mac take `Core::device_files_of_checked`.

use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use unicode_normalization::UnicodeNormalization;

use crate::{DeviceError, io_error, nfc};

/// Reads a regular file of a device, at most `limit` bytes. A symbolic link, a folder, a
/// pipe, a device file, or a larger file gives `None`: the device controls these files,
/// and a pipe would block the read for ever (`docs/security.md`).
pub fn read_device_file(path: &Path, limit: u64) -> Option<Vec<u8>> {
    read_device_file_checked(path, limit).ok().flatten()
}

/// Opens the regular file `path` of a device for a read. The open of a pipe returns at
/// once instead of waiting for a writer, and a link is not followed (`ryn_api::fs_open`);
/// the type is checked again on the open file. Another entry than a regular file (a link,
/// a folder, a pipe, a device file) gives an error of the kind `InvalidInput` on each
/// system: an open that fails on such an entry (a link on Unix, a folder on Windows) is
/// checked with the type of the entry. Another error of the open stays as it is
/// (`docs/security.md`).
pub fn open_device_file(path: &Path) -> io::Result<fs::File> {
    #[cfg(any(test, feature = "test-support"))]
    if let Some(error) = test_faults::fault_of(path) {
        return Err(error);
    }
    let not_a_file = || {
        io::Error::new(
            io::ErrorKind::InvalidInput,
            // Not UI text: an error for developers: the callers skip another entry.
            "not a regular file",
        )
    };
    let mut options = ryn_api::fs_open::no_follow();
    options.read(true);
    let file = match ryn_api::fs_open::open(&options, path) {
        Ok(file) => file,
        Err(_) if fs::symlink_metadata(path).is_ok_and(|m| !m.is_file()) => {
            return Err(not_a_file());
        }
        Err(e) => return Err(e),
    };
    if !file.metadata()?.is_file() {
        return Err(not_a_file());
    }
    Ok(file)
}

/// The whole regular file `path` of a device, as [`open_device_file`] opens it. The copy
/// of an e-reader for another Mac reads its files with it.
pub fn read_whole_device_file(path: &Path) -> io::Result<Vec<u8>> {
    use std::io::Read;
    let mut bytes = Vec::new();
    open_device_file(path)?.read_to_end(&mut bytes)?;
    Ok(bytes)
}

/// As [`read_device_file`], but a fault of the disk is an error, not "no file": the
/// e-reader left, or its disk cannot read the file (`docs/storage.md`, "Faults of the
/// computer"). A missing file, a symbolic link, a folder, a pipe, a device file, and a
/// larger file give `Ok(None)`. A read back after a write uses it: a read that fails must
/// give the message of its fault.
pub fn read_device_file_checked(path: &Path, limit: u64) -> io::Result<Option<Vec<u8>>> {
    Ok(read_device_file_with_time_checked(path, limit)?.map(|(bytes, _)| bytes))
}

/// [`read_device_file_checked`] with the modification time of the file, if the file system
/// gives one. A Kindle takes the time of a reading from the time of a file.
pub fn read_device_file_with_time_checked(
    path: &Path,
    limit: u64,
) -> io::Result<Option<(Vec<u8>, Option<std::time::SystemTime>)>> {
    use std::io::Read;
    let file = match open_device_file(path) {
        Ok(file) => file,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(e) if ryn_api::fault::Fault::of_device_io(&e).is_some() => return Err(e),
        // A link, a folder, a pipe, or a device file in the place of the file: no file.
        Err(_) => return Ok(None),
    };
    let meta = file.metadata()?;
    if meta.len() > limit {
        return Ok(None);
    }
    let mut bytes = Vec::with_capacity(meta.len() as usize);
    file.take(limit + 1).read_to_end(&mut bytes)?;
    Ok((bytes.len() as u64 <= limit).then(|| (bytes, meta.modified().ok())))
}

/// True if `relative` has a backslash or a colon, on every system. Windows reads a
/// backslash as a separator and a colon as a drive (`C:`) or a stream of a file
/// (`a.txt:b`), so `Path::join` leaves the root. FAT allows neither in a name, so no file
/// of a device has one. A device path that another computer names is checked with this
/// rule on every system (`docs/security.md`).
pub fn has_backslash_or_colon(relative: &str) -> bool {
    relative.contains(['\\', ':'])
}

/// True on Windows if `relative` has a part that Windows reads as more than a name
/// ([`has_backslash_or_colon`]). On other systems, false. Each check of a device path
/// refuses such a path: [`stays_inside`], the device keys of `ryn-core`, and the positions
/// of `ryn-kobo`. The plain paths of `ryn-client` (`crates/ryn-client/src/device.rs`)
/// refuse a backslash or a colon on every system.
pub fn has_windows_syntax(relative: &str) -> bool {
    cfg!(windows) && has_backslash_or_colon(relative)
}

/// True if `relative` names a place inside a storage root: it has no empty, `.`, or `..`
/// part, so it neither climbs out of the root nor starts with `/`, and no part that
/// Windows reads as a drive or a separator ([`has_windows_syntax`]).
pub fn stays_inside(relative: &str) -> bool {
    !relative.is_empty()
        && !has_windows_syntax(relative)
        && relative
            .split('/')
            .all(|part| !part.is_empty() && part != "." && part != "..")
}

/// True if `relative` is a device path that the app writes or deletes: a path inside the
/// storage root ([`stays_inside`]) that does not start with `.`, so it never names a
/// hidden file such as the database of a Kobo (`ryn_kobo::files::DATABASE`).
pub fn is_device_path(relative: &str) -> bool {
    stays_inside(relative) && !relative.starts_with('.')
}

/// True if no part of `relative` below `root` is a symbolic link. A part that is not
/// there ends the check: a write makes the rest as real folders.
pub fn no_links_below(root: &Path, relative: &str) -> bool {
    let mut at = root.to_owned();
    for part in relative.split('/') {
        at.push(part);
        match fs::symlink_metadata(&at) {
            Ok(meta) if meta.file_type().is_symlink() => return false,
            Ok(_) => {}
            Err(_) => return true,
        }
    }
    true
}

/// The file at the device path `relative` under the storage root `root`, for a write or
/// a removal. The path must be a device path ([`is_device_path`]), and no part of it on
/// the device may be a symbolic link: a link on a prepared volume can point at any file
/// of the Mac (`docs/security.md`). The device paths come from the device database, from
/// calibre's files, and from the log, so the app never trusts them.
pub fn device_file(root: &Path, relative: &str) -> Result<PathBuf, DeviceError> {
    if !is_device_path(relative) {
        return Err(DeviceError::Invalid(format!(
            // Not UI text: an error for developers: the app writes only safe paths on the device.
            "`{relative}` is not a device path"
        )));
    }
    storage_path(root, relative)
}

/// The file or folder at `relative` under the storage root `root`, also a hidden one such
/// as the database of a Kobo (`ryn_kobo::files::DATABASE`), for a read, a write, or a removal. The path must stay
/// inside the root ([`stays_inside`]), and no part of it on the device may be a symbolic
/// link: a link on a prepared volume can point at any file or folder of the Mac
/// (`docs/security.md`).
pub fn storage_path(root: &Path, relative: &str) -> Result<PathBuf, DeviceError> {
    if !stays_inside(relative) {
        return Err(DeviceError::Invalid(format!(
            // Not UI text: an error for developers: the app reads and writes only safe paths on the device.
            "`{relative}` leaves the device"
        )));
    }
    if !no_links_below(root, relative) {
        return Err(DeviceError::Invalid(format!(
            // Not UI text: an error for developers: the app writes only safe paths on the device.
            "`{relative}` goes through a symbolic link on the device"
        )));
    }
    Ok(root.join(relative))
}

/// The file at `relative` under the storage root `root`, if `relative` stays inside the
/// root ([`stays_inside`]) and no part of it on the device is a symbolic link. Unlike
/// [`device_file`], a hidden name counts: the journal of a write names the temporary
/// files (`.<name>.partial`) and the database of a Kobo (`journal`).
pub fn inside_root(root: &Path, relative: &str) -> Option<PathBuf> {
    (stays_inside(relative) && no_links_below(root, relative)).then(|| root.join(relative))
}

/// The SQLite database of a device at `relative` under `root`, checked before SQLite opens
/// it. `None` if nothing is there, not even a link. No part of the path may be a symbolic
/// link, the database must be a regular file, and its `-wal`, `-shm`, and `-journal`
/// files must be regular files or missing: SQLite follows a link, and it writes and
/// removes these files, so a link on a crafted volume could make it read or change a
/// file of the computer (`docs/security.md`). The FAT volume of a real device has no
/// links.
pub fn database_file(root: &Path, relative: &str) -> Result<Option<PathBuf>, DeviceError> {
    if !stays_inside(relative) {
        return Err(DeviceError::Invalid(format!(
            // Not UI text: an error for developers: the app names only its own paths.
            "`{relative}` is not a device path"
        )));
    }
    let database = root.join(relative);
    match fs::symlink_metadata(&database) {
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(io_error(&database)(e)),
        Ok(_) => {}
    }
    if !no_links_below(root, relative) {
        return Err(DeviceError::Invalid(format!(
            // Not UI text: an error of the device file, for developers.
            "`{relative}` goes through a symbolic link on the device"
        )));
    }
    for (i, suffix) in ["", "-wal", "-shm", "-journal"].into_iter().enumerate() {
        let mut name = database.clone().into_os_string();
        name.push(suffix);
        let path = PathBuf::from(name);
        match fs::symlink_metadata(&path) {
            // A hard link is refused as well ([`has_other_names`]).
            Ok(meta) if meta.is_file() && !has_other_names(&meta) => {}
            // Only the database itself must be there.
            Err(e) if i > 0 && e.kind() == io::ErrorKind::NotFound => {}
            Err(e) => return Err(io_error(&path)(e)),
            Ok(_) => {
                return Err(DeviceError::Invalid(format!(
                    // Not UI text: an error of the device file, for developers.
                    "`{}` is not a regular file with one name",
                    path.display()
                )));
            }
        }
    }
    Ok(Some(database))
}

/// True if the file of `meta` has more than one name: a hard link. SQLite writes into the
/// `-shm` file of a database, and a write into one name changes the file under each other
/// name, for example a book of the device. The FAT volume of a real device has no hard
/// links. A system without link counts gives false.
pub fn has_other_names(meta: &fs::Metadata) -> bool {
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        meta.nlink() > 1
    }
    #[cfg(not(unix))]
    {
        let _ = meta;
        false
    }
}

/// A new temporary file at `path` on the device. A file or a symbolic link that an
/// earlier write left there goes first. The open never follows a link (`create_new`).
pub fn new_temp_file(path: &Path) -> Result<fs::File, DeviceError> {
    match fs::remove_file(path) {
        Ok(()) => {}
        Err(e) if e.kind() == io::ErrorKind::NotFound => {}
        Err(e) => return Err(io_error(path)(e)),
    }
    fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
        .map_err(io_error(path))
}

/// The temporary file of a write of `target` on the device: `.<name>.<pid>-<n>.tmp` beside
/// it (`ryn_api::fs_temp::temporary_name`). The name holds the ID of the process that
/// writes, so that [`sweep_temps`] tells the file of a stopped write from the file of a
/// write that runs (`docs/storage.md`, "Faults of the computer").
pub fn temp_file_of(target: &Path) -> PathBuf {
    let name = target
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default();
    let temp = ryn_api::fs_temp::temporary_name(&name);
    match target.parent() {
        Some(parent) => parent.join(temp),
        None => PathBuf::from(temp),
    }
}

/// The process that wrote the temporary file `name` of a device write ([`temp_file_of`]),
/// if `name` is one. Other names of the device, also other hidden names, give `None`.
fn temp_process(name: &str) -> Option<u32> {
    if !name.ends_with(".tmp") {
        return None;
    }
    ryn_api::fs_temp::temporary_process(name)
}

/// True if the entry `entry` is the temporary file of a device write whose process no
/// longer runs. A symbolic link or a folder with such a name is not one.
fn is_stopped_temp(entry: &fs::DirEntry) -> bool {
    let name = entry.file_name();
    let Some(pid) = temp_process(&name.to_string_lossy()) else {
        return false;
    };
    // `DirEntry::file_type` does not follow a symbolic link.
    entry.file_type().is_ok_and(|t| t.is_file()) && !ryn_api::fs_temp::process_runs(pid)
}

/// Removes the temporary files of device writes ([`temp_file_of`]) in the folder `dir` (not
/// in its subfolders) whose process no longer runs: a write that a kill, a power loss, or
/// a fault of the e-reader stopped. The file of a process that runs stays: the app and its
/// background server write at the same time. Gives the number of files that it removed. A
/// folder that does not read removes nothing.
pub fn sweep_temps(dir: &Path) -> usize {
    let Ok(entries) = fs::read_dir(dir) else {
        return 0;
    };
    let mut removed = 0;
    for entry in entries.flatten() {
        if is_stopped_temp(&entry) && fs::remove_file(entry.path()).is_ok() {
            removed += 1;
        }
    }
    if removed > 0 {
        ryn_api::fs_temp::sync_folder(dir);
    }
    removed
}

/// Sweeps the folder `dir` ([`sweep_temps`]) at the first write to it in this process. A
/// file of a stopped write is there before this process writes; a later sweep of the folder
/// finds nothing new, and a send of many books reads the folder once, not once for each
/// book.
fn sweep_once(dir: &Path) {
    static SWEPT: std::sync::OnceLock<std::sync::Mutex<std::collections::HashSet<PathBuf>>> =
        std::sync::OnceLock::new();
    let swept = SWEPT.get_or_init(Default::default);
    let first = match swept.lock() {
        Ok(mut folders) => folders.insert(dir.to_owned()),
        // A panic of another write poisoned the set: sweep all the same.
        Err(_) => true,
    };
    if first {
        sweep_temps(dir);
    }
}

/// The hidden folders at the root of an e-reader where Readwyn writes: the identity
/// (`.readwyn`) and the database of a Kobo (`.kobo`). [`sweep_device`] sweeps them, but
/// enters no folder in them, and no other hidden folder: those are the e-reader's own.
const SWEPT_HIDDEN_FOLDERS: [&str; 2] = [".readwyn", ".kobo"];

/// The deepest folder under the root of an e-reader that [`sweep_device`] enters. Readwyn
/// writes at most a few folders deep (`documents/<author>/`, a `.sdr` folder); the limit
/// ends a walk of a damaged file system whose folders form a loop (`docs/security.md`).
const MAX_SWEEP_DEPTH: usize = 16;

/// The most folders that [`sweep_device`] visits. A Kindle has about one `.sdr` folder for
/// each book; the limit ends a walk of a damaged or crafted file system in bounded time.
const MAX_SWEEP_FOLDERS: usize = 200_000;

/// Removes the temporary files of the device writes under the storage root `root` whose
/// process no longer runs ([`sweep_temps`]): in each folder that is not hidden, and in the
/// hidden folders of [`SWEPT_HIDDEN_FOLDERS`]. The walk does not follow symbolic links. The
/// start of the app calls it for each e-reader that it finds, so that a write that stopped
/// leaves no temporary file on the e-reader (`docs/storage.md`, "Faults of the computer").
/// Gives the number of files that it removed.
pub fn sweep_device(root: &Path) -> usize {
    let mut removed = 0;
    let mut visited = 0usize;
    let mut stack = vec![(root.to_owned(), 0usize)];
    while let Some((dir, depth)) = stack.pop() {
        visited += 1;
        let Ok(entries) = fs::read_dir(&dir) else {
            continue;
        };
        let mut swept = 0;
        for entry in entries.flatten() {
            if is_stopped_temp(&entry) {
                if fs::remove_file(entry.path()).is_ok() {
                    swept += 1;
                }
                continue;
            }
            // `DirEntry::file_type` does not follow a symbolic link: a link is no folder.
            if !entry.file_type().is_ok_and(|t| t.is_dir()) {
                continue;
            }
            let name = entry.file_name();
            let name = name.to_string_lossy();
            if name.starts_with('.') {
                if depth == 0 && SWEPT_HIDDEN_FOLDERS.contains(&name.as_ref()) {
                    removed += sweep_temps(&entry.path());
                }
                continue;
            }
            if depth < MAX_SWEEP_DEPTH && visited + stack.len() < MAX_SWEEP_FOLDERS {
                stack.push((entry.path(), depth + 1));
            }
        }
        if swept > 0 {
            ryn_api::fs_temp::sync_folder(&dir);
        }
        removed += swept;
    }
    removed
}

/// Writes the file `target` on the device through the temporary file `temp`
/// ([`new_temp_file`]): `write` fills it, then [`commit`] puts it in place. If a step
/// fails, the temporary file goes, and `target` stays as it was: a full or failing disk
/// keeps no partial file (`docs/storage.md`, "Faults of the computer"). If the removal
/// fails too (a read-only e-reader), a name of [`temp_file_of`] lets the next write to the
/// folder or the next start of the app remove the file. The write first removes the
/// temporary files of stopped writes in the folder of `temp` ([`sweep_temps`]).
pub fn write_through(
    temp: &Path,
    target: &Path,
    write: impl FnOnce(&mut fs::File) -> io::Result<()>,
) -> Result<(), DeviceError> {
    if let Some(folder) = temp.parent() {
        sweep_once(folder);
    }
    let result = new_temp_file(temp).and_then(|mut file| {
        write(&mut file).map_err(io_error(temp))?;
        drop(file);
        commit(temp, target)
    });
    if result.is_err() {
        let _ = fs::remove_file(temp);
    }
    result
}

/// Puts the written temporary file `temp` in the place of `target` on the device, so that
/// a power loss or a pulled cable after the call keeps the new file whole: a sync of
/// `temp`, the rename, and the sync of the new name ([`sync_renamed`]). A step that records
/// the write (a log event) calls this first (`docs/storage.md`, "Faults of the computer").
/// A rename replaces a link at the target itself; it never writes through it.
pub fn commit(temp: &Path, target: &Path) -> Result<(), DeviceError> {
    // The open of the sync never follows a link (`ryn_api::fs_open`).
    let mut options = ryn_api::fs_open::no_follow();
    options.write(true);
    ryn_api::fs_open::open(&options, temp)
        .and_then(|file| file.sync_all())
        .map_err(io_error(temp))?;
    fs::rename(temp, target).map_err(io_error(target))?;
    sync_renamed(target)
}

/// Puts the new name of the file `target`, which a rename on the device just gave, on the
/// disk: a sync of the file at its new name, then a sync of its folder. Each rename of a
/// whole file on the device calls this after the rename.
///
/// The sync of the file is for FAT, the file system of an e-reader: on Linux, the rename
/// writes the new entry of the folder with no size and no first cluster, and the entry
/// gets them only when the system writes the inode of the file, up to 30 s later. The sync
/// of the folder does not write them. Without the sync of the file, an e-reader that left
/// in that time kept an empty file (the journey `kobo-sync` with the fault E: an empty
/// `.readwyn/device-id`).
pub fn sync_renamed(target: &Path) -> Result<(), DeviceError> {
    // The open of the sync never follows a link (`ryn_api::fs_open`).
    let mut options = ryn_api::fs_open::no_follow();
    options.write(true);
    ryn_api::fs_open::open(&options, target)
        .and_then(|file| file.sync_all())
        .map_err(io_error(target))?;
    if let Some(parent) = target.parent() {
        ryn_api::fs_temp::sync_folder_checked(parent).map_err(io_error(parent))?;
    }
    Ok(())
}

/// The fault of the folder `folder` for a new file: `None` if a new file works there. The
/// probe makes a file of its own (`ryn_api::fs_temp::temporary_name`), writes a byte, syncs
/// it, and removes it: an empty file can work on a full disk. A folder that is not there
/// gives [`Fault::FolderGone`](ryn_api::fault::Fault::FolderGone). If the process stops
/// during the probe, the name lets the next start remove the file ([`sweep_device`],
/// `ryn_api::fs_temp::sweep`).
pub fn probe_folder(folder: &Path) -> Option<ryn_api::fault::Fault> {
    use ryn_api::fault::Fault;
    use std::io::Write as _;
    if !folder.is_dir() {
        return Some(Fault::FolderGone);
    }
    let file = folder.join(ryn_api::fs_temp::temporary_name("probe"));
    match fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&file)
    {
        Ok(mut f) => {
            let written = f.write_all(b"x").and_then(|()| f.sync_all());
            drop(f);
            let _ = fs::remove_file(&file);
            written.err().and_then(|e| Fault::of_io(&file, &e))
        }
        Err(e) => Fault::of_io(&file, &e),
    }
}

/// The fault of the file `file` for a change: `None` if it opens for a write or is not
/// there. Another program that holds the file (Windows) gives `fault-file-in-use`.
pub fn probe_file(file: &Path) -> Option<ryn_api::fault::Fault> {
    match fs::OpenOptions::new().read(true).write(true).open(file) {
        Ok(_) => None,
        Err(e) if e.kind() == io::ErrorKind::NotFound => None,
        Err(e) => ryn_api::fault::Fault::of_io(file, &e),
    }
}

/// The files of an e-reader that a sync changes, relative to its mount: the database of a
/// Kobo (`ryn_kobo::files::DATABASE`) and the collections of a Kindle
/// (`ryn_kindle::collections::FILE`). A probe of a fault of the e-reader tries them
/// ([`device_fault`]). This crate depends on neither e-reader crate, so the paths are
/// literals here: a test of `ryn-kobo` and a test of `ryn-kindle` check that each path is
/// the path of its home.
pub const SYNCED_FILES: [&str; 2] = [".kobo/KoboReader.sqlite", "system/collections.json"];

/// The fault of the e-reader at `mount` behind an error whose fault is `fault`
/// (`ryn_api::fault::Fault::of_device_io`). The words of the system do not tell a read or a
/// write that failed on an e-reader that is still there from an e-reader that left, so a
/// probe of the e-reader finds the fault (`docs/storage.md`, "Faults of the computer"):
///
/// - A mount that is gone, or that gives a disk error for a new file: the e-reader left
///   ([`Fault::DeviceGone`](ryn_api::fault::Fault::DeviceGone)).
/// - A mount that takes no new file and gives no list of its entries: the e-reader left.
///   On Linux, udisks removes the folder of the mount only after the unmount, and until
///   then the folder is the bare folder of the system, which only root can open.
/// - A mount that takes no new file but gives its list: the e-reader is read-only
///   ([`Fault::DeviceReadOnly`](ryn_api::fault::Fault::DeviceReadOnly)).
/// - A mount that takes a new file: the e-reader did not leave. If `fault` says that it
///   left or that it is read-only, a file of `synced_files` that takes no change makes it
///   read-only for the sync; else a read or a write of one file failed
///   ([`Fault::DiskError`](ryn_api::fault::Fault::DiskError)).
///
/// Any other fault (a full disk, low memory) stays as it is. `synced_files` are the files
/// of the e-reader that a sync changes, relative to `mount`: the homes of the e-readers
/// name them (`ryn_kobo::files::DATABASE`, `ryn_kindle::collections::FILE`).
pub fn device_fault(
    mount: &Path,
    fault: ryn_api::fault::Fault,
    synced_files: &[&str],
) -> ryn_api::fault::Fault {
    use ryn_api::fault::Fault;
    if !matches!(
        fault,
        Fault::DeviceGone | Fault::DeviceReadOnly | Fault::DiskError
    ) {
        return fault;
    }
    match probe_folder(mount) {
        Some(Fault::FolderGone | Fault::FileGone | Fault::DiskError) => Fault::DeviceGone,
        Some(Fault::NoAccess | Fault::ReadOnly) if fs::read_dir(mount).is_err() => {
            Fault::DeviceGone
        }
        Some(Fault::NoAccess | Fault::ReadOnly) => Fault::DeviceReadOnly,
        Some(other) => other,
        None if fault == Fault::DiskError => Fault::DiskError,
        None => {
            let held = synced_files
                .iter()
                .find_map(|file| probe_file(&mount.join(file)));
            match held {
                Some(Fault::NoAccess | Fault::ReadOnly) => Fault::DeviceReadOnly,
                Some(other) => other,
                None => Fault::DiskError,
            }
        }
    }
}

/// Every regular file under a storage root, as a sorted list of `/`-separated relative
/// paths in NFC. The walk goes into a folder only if `enter` gives true for its relative
/// path. Symbolic links are skipped: a link can point out of the device or back into it,
/// which would list the files of the Mac or make the walk endless (`docs/security.md`).
/// Each e-reader gives its own rule of the folders that its firmware scans.
pub fn files_below(root: &Path, enter: &dyn Fn(&str) -> bool) -> Vec<String> {
    let relative_of = |path: &Path| -> Option<String> {
        let relative = path.strip_prefix(root).ok()?;
        let parts: Vec<String> = relative
            .components()
            .map(|c| nfc(&c.as_os_str().to_string_lossy()))
            .collect();
        Some(parts.join("/"))
    };
    let mut found = Vec::new();
    let mut stack = vec![root.to_owned()];
    while let Some(dir) = stack.pop() {
        let Ok(entries) = fs::read_dir(&dir) else {
            continue;
        };
        for entry in entries.filter_map(|e| e.ok()) {
            // `DirEntry::file_type` does not follow a symbolic link, so a link is neither a
            // folder nor a file here.
            let Ok(kind) = entry.file_type() else {
                continue;
            };
            let path = entry.path();
            let Some(relative) = relative_of(&path) else {
                continue;
            };
            if kind.is_dir() {
                if enter(&relative) {
                    stack.push(path);
                }
            } else if kind.is_file() {
                found.push(relative);
            }
        }
    }
    found.sort();
    found
}

/// The device database gives `relative`, so it must stay inside `root` ([`stays_inside`]),
/// and no part of it may be a symbolic link: else a `ContentID` with `..`, an absolute
/// path, or a link on the device opens a file of the Mac (`docs/security.md`).
///
/// The file is found as the FAT volume of a device finds it: in any Unicode form and in
/// any letter case ([`fat_form`]). macOS writes a name to a FAT volume in NFD, the device
/// database and the library name the file in NFC, and FAT finds a name in any letter
/// case. ext4 finds a name in neither other form by itself, and NTFS and FAT on Linux find
/// it only in its own Unicode form: the copy of a device on the server of another computer,
/// and a device on Linux or on Windows.
///
/// A lookup of many files reads each folder once through one [`FileFinder`].
pub fn find_file(root: &Path, relative: &str) -> Option<PathBuf> {
    if !stays_inside(relative) {
        return None;
    }
    let direct = root.join(relative);
    if no_links_below(root, relative) && direct.is_file() {
        return Some(direct);
    }
    stored_file(root, relative)
}

/// The file at `relative` under `root` as [`find_file`] finds it, under the names that the
/// volume stores for it ([`stored_path`]). A copy of the device keeps these names, so that
/// a copied file and its file on the device are one file for the server that reads the
/// copy and for the write-back.
///
/// Each call reads the folders of the path: a lookup of many files reads each folder once
/// through one [`FileFinder`] ([`FileFinder::stored`]).
pub fn stored_file(root: &Path, relative: &str) -> Option<PathBuf> {
    let (path, found) = stored_parts(root, relative)?;
    (found && path.is_file()).then_some(path)
}

/// The path `relative` under `root` as the FAT volume of the device names it: each part
/// that is on the device (a folder, or the file or folder at the end) under the name that
/// the volume stores for it ([`stored_entry`]), and the parts after the first part that is
/// not there as `relative` gives them. So a new file goes into the folder that the volume
/// finds (`books/` for `Books/`), and a check whether a path is free reads the folder that
/// a write would use. `None` if `relative` leaves `root` ([`stays_inside`]) or if a part
/// that is there is a symbolic link (`docs/security.md`). A folder that does not read
/// counts as a folder without the name: [`stored_path_checked`] tells it apart.
pub fn stored_path(root: &Path, relative: &str) -> Option<PathBuf> {
    stored_parts(root, relative).map(|(path, _)| path)
}

/// [`stored_path`], and the fault of a folder of the path that does not read: a check
/// whether a path is free, before a write, never takes such a folder as empty
/// (`docs/storage.md`, "Faults of the computer").
pub fn stored_path_checked(root: &Path, relative: &str) -> Result<Option<PathBuf>, DeviceError> {
    Ok(stored_parts_by(root, relative, &mut checked_entry)?.map(|(path, _)| path))
}

/// [`stored_path`], and true if every part of `relative` is on the device.
fn stored_parts(root: &Path, relative: &str) -> Option<(PathBuf, bool)> {
    stored_parts_by(root, relative, &mut |dir, name| Ok(stored_entry(dir, name)))
        .ok()
        .flatten()
}

/// The entry of the folder `dir` at the name `name` ([`stored_entry_checked`]), with the
/// error of a read of the folder that failed.
fn checked_entry(dir: &Path, name: &str) -> Result<Option<PathBuf>, DeviceError> {
    stored_entry_checked(dir, name).map_err(io_error(dir))
}

/// The lookup of the entry of a name in a folder of a device, as [`checked_entry`] gives
/// it.
type EntryOf<'a> = dyn FnMut(&Path, &str) -> Result<Option<PathBuf>, DeviceError> + 'a;

/// [`stored_parts`], with the entry of each part from `entry_of` (a folder and a name), as
/// [`checked_entry`] gives it. The error of a folder that does not read stops the lookup.
fn stored_parts_by(
    root: &Path,
    relative: &str,
    entry_of: &mut EntryOf<'_>,
) -> Result<Option<(PathBuf, bool)>, DeviceError> {
    if !stays_inside(relative) {
        return Ok(None);
    }
    let mut at = root.to_owned();
    let mut parts = relative.split('/');
    while let Some(part) = parts.next() {
        let Some(entry) = entry_of(&at, part)? else {
            at.push(part);
            at.extend(parts);
            return Ok(Some((at, false)));
        };
        match fs::symlink_metadata(&entry) {
            Ok(meta) if meta.file_type().is_symlink() => return Ok(None),
            Ok(_) => {}
            // The entry went after the read of its folder.
            Err(error) if is_no_folder(&error) => return Ok(None),
            Err(error) => return Err(io_error(&entry)(error)),
        }
        at = entry;
    }
    Ok(Some((at, true)))
}

/// The entry of the folder `dir` that the FAT volume of a device finds at the name `name`:
/// the entry with the same [`fat_form`], the closest one first ([`closeness`]): the same
/// name byte for byte, then the same name in another Unicode form, then in another letter
/// case. A file system that compares names byte for byte (the copy of a device on the
/// server of another computer) can hold more than one. The entry can be a file, a folder,
/// or a symbolic link: the caller checks its type. `None` if no entry has the name, or if
/// `dir` is no folder.
pub fn stored_entry(dir: &Path, name: &str) -> Option<PathBuf> {
    stored_entry_checked(dir, name).ok().flatten()
}

/// [`stored_entry`], and the error of a read of `dir` that failed: a fault of the device
/// is never a name that is not there (`docs/storage.md`, "Faults of the computer").
/// `Ok(None)` if no entry has the name, or if `dir` is not there or is no folder.
pub fn stored_entry_checked(dir: &Path, name: &str) -> io::Result<Option<PathBuf>> {
    Ok(FolderNames::read(dir)?.and_then(|names| names.entry(name)))
}

/// Opens the folder `dir` of a device for a read of its names. The walk of a Kindle
/// (`ryn_kindle::walk_checked`) opens its folders with it.
pub fn read_folder(dir: &Path) -> io::Result<fs::ReadDir> {
    #[cfg(any(test, feature = "test-support"))]
    if let Some(error) = test_faults::fault_of(dir) {
        return Err(error);
    }
    fs::read_dir(dir)
}

/// Folders and files of a device whose read fails, for the tests of faults: the tests run as
/// root, and root reads a folder or a file without permission, so none of a test fails to read.
/// Only the tests of this crate and the `dev-dependencies` with the feature `test-support`
/// have it.
#[cfg(any(test, feature = "test-support"))]
pub mod test_faults {
    use std::io;
    use std::path::{Path, PathBuf};

    static FAILING: parking_lot::Mutex<Vec<PathBuf>> = parking_lot::const_mutex(Vec::new());

    /// The path of [`FAILING`] goes back to normal when its value goes.
    #[must_use]
    pub struct FailingPath(PathBuf);

    impl Drop for FailingPath {
        fn drop(&mut self) {
            let mut failing = FAILING.lock();
            if let Some(at) = failing.iter().position(|path| *path == self.0) {
                failing.remove(at);
            }
        }
    }

    /// Makes each read of `path` fail with a disk error (`EIO`), until the value goes: a
    /// folder in [`super::read_folder`], a file in [`super::open_device_file`]. The paths of
    /// the tests are temporary folders of their own, so the tests that run at the same time
    /// do not see the fault.
    pub fn fail_reads_of(path: &Path) -> FailingPath {
        FAILING.lock().push(path.to_owned());
        FailingPath(path.to_owned())
    }

    pub(super) fn fault_of(path: &Path) -> Option<io::Error> {
        FAILING
            .lock()
            .iter()
            .any(|failing| failing == path)
            .then(disk_error)
    }

    /// A disk error of the system.
    fn disk_error() -> io::Error {
        #[cfg(unix)]
        return io::Error::from_raw_os_error(libc::EIO);
        // ERROR_CRC.
        #[cfg(windows)]
        return io::Error::from_raw_os_error(23);
        #[cfg(not(any(unix, windows)))]
        return io::Error::other("disk error");
    }
}

/// True if the error of a read of a folder says that the folder is not there: no entry
/// at the path, or a file in its place. Every other error is a fault.
fn is_no_folder(error: &io::Error) -> bool {
    matches!(
        error.kind(),
        io::ErrorKind::NotFound | io::ErrorKind::NotADirectory
    )
}

/// The names of one folder of a device, by the compare of [`stored_entry`].
#[derive(Debug)]
struct FolderNames {
    /// The entries by their name in [`fat_form`]: for each, the stored names and their
    /// paths, in the order of the names.
    folded: HashMap<String, Vec<(String, PathBuf)>>,
    /// The entries by their name without its last extension ([`stem`]) in [`fat_form`]:
    /// the book files that give one name beside them (`Dune.mobi` and `Dune.PDF` give
    /// `Dune.sdr`).
    stems: HashMap<String, Vec<(String, PathBuf)>>,
}

impl FolderNames {
    /// The names of the folder `dir`. `Ok(None)` if `dir` is not there or is no folder
    /// ([`is_no_folder`]). Another error of the read, also of one entry, is an error: a
    /// fault of the device is never a folder without the name.
    fn read(dir: &Path) -> io::Result<Option<FolderNames>> {
        let mut folded: HashMap<String, Vec<(String, PathBuf)>> = HashMap::new();
        let mut stems: HashMap<String, Vec<(String, PathBuf)>> = HashMap::new();
        let entries = match read_folder(dir) {
            Ok(entries) => entries,
            Err(error) if is_no_folder(&error) => return Ok(None),
            Err(error) => return Err(error),
        };
        for entry in entries {
            let entry = entry?;
            let name = entry.file_name().to_string_lossy().into_owned();
            let path = entry.path();
            stems
                .entry(fat_form(stem(&name)))
                .or_default()
                .push((name.clone(), path.clone()));
            folded
                .entry(fat_form(&name))
                .or_default()
                .push((name, path));
        }
        for same in folded.values_mut().chain(stems.values_mut()) {
            same.sort();
        }
        Ok(Some(FolderNames { folded, stems }))
    }

    /// The entries whose name is `name` in [`fat_form`].
    fn same(&self, name: &str) -> &[(String, PathBuf)] {
        self.folded.get(&fat_form(name)).map_or(&[], Vec::as_slice)
    }

    /// The entries whose name without its last extension is `name` in [`fat_form`].
    fn with_stem(&self, name: &str) -> &[(String, PathBuf)] {
        self.stems.get(&fat_form(name)).map_or(&[], Vec::as_slice)
    }

    fn entry(&self, name: &str) -> Option<PathBuf> {
        let same = self.same(name);
        let best = same
            .iter()
            .map(|(stored, _)| closeness(name, stored))
            .max()?;
        same.iter()
            .find(|(stored, _)| closeness(name, stored) == best)
            .map(|(_, path)| path.clone())
    }

    /// Adds the entry `name` at `path`, which the step made after the read of the folder,
    /// in the order of the names. A name that the folder holds byte for byte stays once.
    fn add(&mut self, name: String, path: PathBuf) {
        let same = self.folded.entry(fat_form(&name)).or_default();
        if same.iter().any(|(stored, _)| *stored == name) {
            return;
        }
        let at = same.partition_point(|(stored, _)| *stored < name);
        same.insert(at, (name.clone(), path.clone()));
        let stems = self.stems.entry(fat_form(stem(&name))).or_default();
        let at = stems.partition_point(|(stored, _)| *stored < name);
        stems.insert(at, (name, path));
    }
}

/// The name `name` without its last extension: `Dune` for `Dune.mobi`, `Dune.mobi` for
/// `Dune.mobi.mbp`. A name without a dot is its own stem.
fn stem(name: &str) -> &str {
    name.rsplit_once('.').map_or(name, |(stem, _)| stem)
}

/// How closely the stored name `stored` matches the name `name` of the same [`fat_form`]:
/// 3 for the same name byte for byte, 2 for the same name in another Unicode form, 1 for
/// the same Unicode form in another letter case, 0 for both.
fn closeness(name: &str, stored: &str) -> u8 {
    if stored == name {
        3
    } else if nfc(stored) == nfc(name) {
        2
    } else if stored.to_lowercase() == name.to_lowercase() {
        1
    } else {
        0
    }
}

/// The book that owns an entry beside a book file ([`FatFolders::all_beside`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Owner {
    /// The book alone: a removal of the book takes the entry.
    Book,
    /// The book and the other book files that it names: a read of the book takes the
    /// entry, and a removal of the book keeps it.
    Shared(Vec<PathBuf>),
    /// Another book file, or no book file of the folder (a book of another kind than the
    /// entry): neither a read nor a removal of the book takes the entry.
    Other,
}

/// An entry beside a book file and its owner ([`FatFolders::all_beside`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Beside {
    pub path: PathBuf,
    pub owner: Owner,
}

/// The folders of a device, each read at most once, for many lookups of a name as the FAT
/// volume finds it ([`stored_entry`]), so that a read of every book stays linear in the
/// number of files (`docs/security.md`, "Rules for every boundary"). A name that is there
/// byte for byte reads no folder. A value does not see a later change of a folder: keep
/// it for one read of the device, not across a write or a removal.
#[derive(Default)]
pub struct FatFolders {
    read: RefCell<HashMap<PathBuf, Option<Rc<FolderNames>>>>,
}

impl FatFolders {
    /// The file, folder, or symbolic link that the FAT volume finds at `path`, under the
    /// name that the folder of `path` stores ([`stored_entry`]); `path` itself if the
    /// file system finds it there.
    pub fn entry(&self, path: &Path) -> Option<PathBuf> {
        if fs::symlink_metadata(path).is_ok() {
            return Some(path.to_owned());
        }
        let (dir, name) = (path.parent()?, path.file_name()?.to_string_lossy());
        self.names(dir).ok().flatten()?.entry(&name)
    }

    /// Every file, folder, or symbolic link beside the book file `book` at the name that
    /// `name_of` gives for a book file, as the FAT volume finds it (in any Unicode form and
    /// letter case), with the book that owns it (`docs/devices/kindle.md`, "The files beside a
    /// book"). The closest entry comes first ([`closeness`]): the same name byte for byte,
    /// then in another Unicode form, then in another letter case. More than one entry has
    /// the name only on a file system that compares names byte for byte (the copy of a
    /// device on the server of another computer).
    ///
    /// `name_of` gives a name in the folder of the book file: the name with its last
    /// extension replaced (the short form, `Dune.sdr` for `Dune.mobi`), or with an
    /// extension added (the full form, `Dune.mobi.mbp`). `is_book` tells the names of the
    /// book files that can own the entry: the book files of the device (`Dune.PDF`) of a
    /// kind of book that the device keeps the entry for (an `.mbp` file only for a MOBI
    /// book on a Kindle).
    ///
    /// The owners of an entry: the candidates are `book`, if `is_book` takes its name, and
    /// each other book file of the folder that `is_book` takes and whose name by `name_of`
    /// is the name of the entry in [`fat_form`]. The owners
    /// are the candidates whose name by `name_of` differs from the name of the entry at
    /// most in letter case (the same Unicode form): the FAT volume of the device finds a
    /// name in any letter case, but the device keeps two Unicode forms of a name apart
    /// (`Café.azw` in NFD has its own `Café.sdr` in NFD beside `Café.mobi` in NFC). If no
    /// candidate has the Unicode form of the entry, every candidate is an owner. An entry
    /// that `book` does not own is [`Owner::Other`], also when no book file owns it.
    ///
    /// `book` counts under the name that the volume stores for it ([`find_file`],
    /// [`found_device_file`]). It can be gone already: then it counts under the name that
    /// the caller gives.
    pub fn all_beside(
        &self,
        book: &Path,
        is_book: &dyn Fn(&str) -> bool,
        name_of: &dyn Fn(&Path) -> PathBuf,
    ) -> Vec<Beside> {
        self.all_beside_checked(book, is_book, name_of)
            .unwrap_or_default()
    }

    /// [`FatFolders::all_beside`], and the fault of the folder of `book` if it does not
    /// read. A removal of the book and a checked read of its reading state never take such
    /// a folder as one without the files beside the book (`docs/devices/kindle.md`, "A sync that
    /// stops").
    pub fn all_beside_checked(
        &self,
        book: &Path,
        is_book: &dyn Fn(&str) -> bool,
        name_of: &dyn Fn(&Path) -> PathBuf,
    ) -> Result<Vec<Beside>, DeviceError> {
        let (Some(dir), Some(given)) = (book.parent(), book.file_name()) else {
            return Ok(Vec::new());
        };
        let Some(names) = self.names(dir)? else {
            return Ok(Vec::new());
        };
        Ok(beside_entries(
            &names,
            dir,
            book,
            &given.to_string_lossy(),
            is_book,
            name_of,
        )
        .unwrap_or_default())
    }

    /// The closest entry beside the book file `book` that `book` owns alone or shares
    /// ([`FatFolders::all_beside`]), for a read or a write of the reading state of the
    /// book. Never the file of another book.
    pub fn beside(
        &self,
        book: &Path,
        is_book: &dyn Fn(&str) -> bool,
        name_of: &dyn Fn(&Path) -> PathBuf,
    ) -> Option<Beside> {
        self.beside_checked(book, is_book, name_of).ok().flatten()
    }

    /// [`FatFolders::beside`], and the fault of the folder of `book` if it does not read
    /// ([`FatFolders::all_beside_checked`]).
    pub fn beside_checked(
        &self,
        book: &Path,
        is_book: &dyn Fn(&str) -> bool,
        name_of: &dyn Fn(&Path) -> PathBuf,
    ) -> Result<Option<Beside>, DeviceError> {
        Ok(self
            .all_beside_checked(book, is_book, name_of)?
            .into_iter()
            .find(|found| found.owner != Owner::Other))
    }

    /// The names of the folder `dir`, read at most once. A folder that does not read is
    /// read again at the next call.
    fn names(&self, dir: &Path) -> Result<Option<Rc<FolderNames>>, DeviceError> {
        if let Some(names) = self.read.borrow().get(dir) {
            return Ok(names.clone());
        }
        let names = FolderNames::read(dir).map_err(io_error(dir))?.map(Rc::new);
        self.read.borrow_mut().insert(dir.to_owned(), names.clone());
        Ok(names)
    }
}

/// The entries of [`FatFolders::all_beside`] in the folder `dir` of the book file `book`,
/// whose names are `names`. `given` is the name of `book`.
fn beside_entries(
    names: &FolderNames,
    dir: &Path,
    book: &Path,
    given: &str,
    is_book: &dyn Fn(&str) -> bool,
    name_of: &dyn Fn(&Path) -> PathBuf,
) -> Option<Vec<Beside>> {
    // The stored name of the book: a file system that finds a name in another form or
    // letter case (APFS, FAT on a Mac) finds `book` under a name that is not `given`.
    // A book that is gone keeps the name that the caller gives.
    let own = if names
        .same(given)
        .iter()
        .any(|(stored, _)| *stored == *given)
        || fs::symlink_metadata(book).is_err()
    {
        given.to_owned()
    } else {
        let stored = names.entry(given)?;
        stored.file_name()?.to_string_lossy().into_owned()
    };
    let name_by = |name: &str| -> Option<String> {
        let named = name_of(&dir.join(name));
        Some(named.file_name()?.to_string_lossy().into_owned())
    };
    let wanted = name_by(&own)?;
    let wanted_form = fat_form(&wanted);
    // A book of another kind than the entry is no candidate: it owns no entry.
    let candidate = is_book(&own);
    // The other book files that give the name of the entry: of the same base name
    // (the short form) or of the same full name (the full form).
    let mut others: Vec<(String, PathBuf)> = names
        .with_stem(stem(&wanted))
        .iter()
        .chain(names.same(stem(&wanted)))
        .filter(|(stored, path)| *stored != own && is_book(stored) && path.is_file())
        .filter_map(|(stored, path)| {
            let theirs = name_by(stored)?;
            (fat_form(&theirs) == wanted_form).then(|| (theirs, path.clone()))
        })
        .collect();
    others.sort();
    others.dedup();
    let mut found: Vec<&(String, PathBuf)> = names.same(&wanted).iter().collect();
    found.sort_by_key(|(stored, _)| std::cmp::Reverse(closeness(&wanted, stored)));
    Some(
        found
            .into_iter()
            .map(|(stored, path)| {
                let same_form = |name: &str| name.to_lowercase() == stored.to_lowercase();
                let in_form: Vec<PathBuf> = others
                    .iter()
                    .filter(|(theirs, _)| same_form(theirs))
                    .map(|(_, other)| other.clone())
                    .collect();
                let book_in_form = candidate && same_form(&wanted);
                // The owners: the candidates in the Unicode form of the entry, or every
                // candidate if none is in that form.
                let (book_owns, other_owners) = if book_in_form || !in_form.is_empty() {
                    (book_in_form, in_form)
                } else {
                    let all = others.iter().map(|(_, other)| other.clone()).collect();
                    (candidate, all)
                };
                let owner = match (book_owns, other_owners.is_empty()) {
                    (true, true) => Owner::Book,
                    (true, false) => Owner::Shared(other_owners),
                    (false, _) => Owner::Other,
                };
                Beside {
                    path: path.clone(),
                    owner,
                }
            })
            .collect(),
    )
}

/// Finds the files of device paths as [`find_file`], [`stored_file`], and
/// [`found_device_file`] do, and reads each folder at most once. A file that is not at its
/// joined path (a missing file, or a name in another Unicode form or letter case, as a Mac
/// writes it) is looked up by its [`fat_form`] in the names of each folder of its path,
/// which the finder reads at its first lookup there ([`stored_entry`]). A list of many such
/// books then reads each folder once, not once for each book (`docs/security.md`, "A
/// lookup in a list of the data uses a map or an index"). Every loop over the books of a
/// device that looks up their files takes one finder for the loop: the list of the device
/// books, the copy of a device for another computer, the plan of a sync, the write of
/// progress and of collections to a Kindle, the lookup of the files of the books of a send
/// through another computer, and a send.
///
/// A finder is for one step: it does not see a file that another program adds after its
/// lookup. A step that writes files tells the finder each file that it wrote
/// ([`FileFinder::learn`]), so a later lookup of the step finds it without a new read of
/// its folder.
#[derive(Debug, Default)]
pub struct FileFinder {
    folders: HashMap<PathBuf, Option<FolderNames>>,
}

impl FileFinder {
    pub fn new() -> FileFinder {
        FileFinder::default()
    }

    /// The file of `relative` under `root`, as [`find_file`] gives it. A folder that does
    /// not read counts as a folder without the file: [`FileFinder::find_checked`] tells it
    /// apart. Only a lookup where a miss is safe takes this form: a list of the books, and
    /// a read that changes nothing.
    pub fn find(&mut self, root: &Path, relative: &str) -> Option<PathBuf> {
        self.find_checked(root, relative).ok().flatten()
    }

    /// [`FileFinder::find`], and the fault of a folder of the path that does not read: a
    /// checked read of a book never takes the book as gone (`docs/storage.md`, "Faults of
    /// the computer").
    pub fn find_checked(
        &mut self,
        root: &Path,
        relative: &str,
    ) -> Result<Option<PathBuf>, DeviceError> {
        if !stays_inside(relative) {
            return Ok(None);
        }
        let direct = root.join(relative);
        if no_links_below(root, relative) && direct.is_file() {
            return Ok(Some(direct));
        }
        let mut at = root.to_owned();
        for part in relative.split('/') {
            let joined = at.join(part);
            let entry = if fs::symlink_metadata(&joined).is_ok() {
                joined
            } else {
                match self.entry(&at, part)? {
                    Some(entry) => entry,
                    None => return Ok(None),
                }
            };
            match fs::symlink_metadata(&entry) {
                Ok(meta) if !meta.file_type().is_symlink() => {}
                _ => return Ok(None),
            }
            at = entry;
        }
        Ok(at.is_file().then_some(at))
    }

    /// The file of `relative` under `root` under the names that the volume stores for it,
    /// as [`stored_file`] gives it. A folder that does not read counts as a folder without
    /// the file: [`FileFinder::stored_checked`] tells it apart.
    pub fn stored(&mut self, root: &Path, relative: &str) -> Option<PathBuf> {
        self.stored_checked(root, relative).ok().flatten()
    }

    /// [`FileFinder::stored`], and the fault of a folder of the path that does not read: a
    /// copy of the device never leaves out a book whose folder did not read.
    pub fn stored_checked(
        &mut self,
        root: &Path,
        relative: &str,
    ) -> Result<Option<PathBuf>, DeviceError> {
        let Some((path, found)) =
            stored_parts_by(root, relative, &mut |dir, name| self.entry(dir, name))?
        else {
            return Ok(None);
        };
        Ok((found && path.is_file()).then_some(path))
    }

    /// The file of `relative` under `root` for a write or a removal, as
    /// [`found_device_file`] gives it. A folder of the path that does not read stops the
    /// lookup with its fault.
    pub fn found(&mut self, root: &Path, relative: &str) -> Result<PathBuf, DeviceError> {
        found_by(root, relative, &mut |dir, name| self.entry(dir, name))
    }

    /// Takes the file or folder `path` under `root`, which the step wrote, and each folder
    /// of its path into the names that the finder has read: a later lookup of the step finds
    /// them without a new read of their folders. A folder that was not there at its first
    /// lookup is read again at its next lookup. A path outside `root` changes nothing.
    pub fn learn(&mut self, root: &Path, path: &Path) {
        let Ok(relative) = path.strip_prefix(root) else {
            return;
        };
        let mut dir = root.to_owned();
        for part in relative.components() {
            let entry = dir.join(part);
            let name = part.as_os_str().to_string_lossy().into_owned();
            match self.folders.get_mut(&dir) {
                Some(Some(names)) => names.add(name, entry.clone()),
                Some(None) => {
                    self.folders.remove(&dir);
                }
                None => {}
            }
            dir = entry;
        }
    }

    /// The entry of the folder `dir` at the name `name`, as [`stored_entry`] gives it, from
    /// the names of `dir` that the finder read at its first lookup there. A folder that
    /// does not read gives the error, and the next lookup reads it again.
    fn entry(&mut self, dir: &Path, name: &str) -> Result<Option<PathBuf>, DeviceError> {
        if !self.folders.contains_key(dir) {
            let names = FolderNames::read(dir).map_err(io_error(dir))?;
            self.folders.insert(dir.to_owned(), names);
        }
        Ok(self
            .folders
            .get(dir)
            .and_then(Option::as_ref)
            .and_then(|names| names.entry(name)))
    }
}

/// The file at the device path `relative` under the storage root `root`, for a write or a
/// removal, as the FAT volume of the device finds it: [`device_file`], or the file that
/// [`find_file`] finds in another Unicode form or letter case. A path where no file is
/// goes into the folders that the volume finds ([`stored_path`]). So a write replaces the
/// file of the book, as on the FAT volume, and adds no second file or folder beside it on
/// a file system that compares names byte for byte.
///
/// The lookup finds every file that the volume finds at the path. So a write to a path
/// that is not the recorded path of the book must first check that the path is free in
/// the same compare (`fat_form` of the names in the folder of [`stored_path`]): else it
/// writes over a file that the user copied to a folder of another letter case.
///
/// Each call that finds no file at the joined path reads the folders of the path: a lookup
/// of many files reads each folder once through one [`FileFinder`] ([`FileFinder::found`]).
/// A folder of the path that does not read is the error ([`DeviceError::Io`]): a write or
/// a removal never takes such a folder as one without the file (`docs/storage.md`, "Faults
/// of the computer").
pub fn found_device_file(root: &Path, relative: &str) -> Result<PathBuf, DeviceError> {
    found_by(root, relative, &mut checked_entry)
}

/// The key under which two paths of an e-reader look the same: FAT and APFS fold case, and
/// APFS folds the two forms of an accented letter (`docs/storage.md`, "Names of files").
/// It is the [`fat_form`] of the path.
pub fn path_key(path: &str) -> String {
    fat_form(path)
}

/// `path`, or `<stem> (n)<extension>` with the smallest `n` from 2 that `taken` does not
/// hold. The extension is `.kepub.epub`, or the part after the last dot of the file name.
/// Two books whose default paths look the same (titles that differ only in case, or a long
/// title cut at the same place) so get a file each.
pub fn free_path(path: &str, taken: &dyn Fn(&str) -> bool) -> String {
    if !taken(path) {
        return path.to_owned();
    }
    let name_start = path.rfind('/').map_or(0, |i| i + 1);
    let split = if path.to_ascii_lowercase().ends_with(".kepub.epub") {
        path.len() - ".kepub.epub".len()
    } else {
        path[name_start..]
            .rfind('.')
            .map_or(path.len(), |i| name_start + i)
    };
    let (stem, extension) = path.split_at(split);
    (2..)
        .map(|n| format!("{stem} ({n}){extension}"))
        .find(|candidate| !taken(candidate))
        .unwrap_or_else(|| path.to_owned())
}

/// [`found_device_file`], with the entry of each part from `entry_of`, as
/// [`stored_entry`] gives it.
fn found_by(
    root: &Path,
    relative: &str,
    entry_of: &mut EntryOf<'_>,
) -> Result<PathBuf, DeviceError> {
    let file = device_file(root, relative)?;
    if file.is_file() {
        return Ok(file);
    }
    stored_parts_by(root, relative, entry_of)?
        .map(|(path, _)| path)
        .ok_or_else(|| {
            DeviceError::Invalid(format!(
                // Not UI text: an error for developers: the app writes only safe paths on the device.
                "`{relative}` goes through a symbolic link on the device"
            ))
        })
}

/// The longest name of one file or folder, in bytes of UTF-8, that the file systems of the
/// computers hold: APFS, ext4, and others allow 255 bytes. FAT allows 255 UTF-16 units, up
/// to 765 bytes, so a name on an e-reader can be longer than a copy of the device on a
/// computer can hold (`docs/engine/server.md`).
pub const MAX_NAME_BYTES: usize = 255;

/// The longest name that a send gives a book file, before its extension, in bytes of
/// UTF-8 of the decomposed form (NFD) ([`sanitize_component`]). The rest of
/// [`MAX_NAME_BYTES`] holds the extension (`.kepub.epub`) and the number of a numbered
/// path (` (12)`, [`numbered_path`]).
pub const MAX_SENT_NAME_BYTES: usize = MAX_NAME_BYTES - 25;

/// The characters that Windows and the FAT file systems refuse in a name, except the
/// control characters.
const REFUSED_IN_A_NAME: [char; 9] = ['<', '>', ':', '"', '/', '\\', '|', '?', '*'];

/// Replaces characters that FAT file systems refuse. Unicode letters, for example Tamil,
/// stay unchanged. The dots and the spaces at the start and at the end of the name go, so
/// that the name is no hidden file (`...And Ladies of the Club`). A reserved name of
/// Windows (`CON`, `PRN`, `AUX`, `NUL`, `COM1`–`COM9`, `LPT1`–`LPT9`, also with `¹`, `²`,
/// or `³`, with or without an extension) gets `_` after its base, on every system: Windows
/// cannot open such a file on the device.
///
/// A control character becomes `_`. Then the name gets the clean text rule
/// (`ryn_parse::clean`, `docs/security.md`, "Clean text"): a character that sets the
/// direction of the text, an invisible character, a soft hyphen, and a noncharacter go,
/// so the name on the device shows its real letters in their real order.
///
/// The name has at most 200 UTF-16 units: FAT allows 255 for a name, and the rest holds
/// the extension. It also has at most [`MAX_SENT_NAME_BYTES`] bytes of UTF-8 in decomposed
/// form (NFD), so that a copy of the device on a computer holds it (`docs/engine/server.md`):
/// macOS writes a name to a FAT volume in NFD and reads it back so, and a CJK title of 100
/// characters has 300 bytes. An empty name becomes `Untitled`.
pub fn sanitize_component(text: &str) -> String {
    let replaced: String = text
        .chars()
        .map(|c| match c {
            c if REFUSED_IN_A_NAME.contains(&c) => '_',
            c if c.is_control() => '_',
            c => c,
        })
        .collect();
    let cleaned = ryn_parse::clean::clean_text(&replaced);
    // A name that starts with a dot is a hidden file: the device and the write-back of
    // another Mac skip it. A name that ends with a dot or a space is not valid on FAT.
    let trimmed = cleaned.trim().trim_matches(['.', ' ']).to_owned();
    let mut out = String::new();
    let (mut units, mut bytes) = (0, 0);
    for c in trimmed.chars() {
        let decomposed: usize = std::iter::once(c).nfd().map(char::len_utf8).sum();
        if units + c.len_utf16() > 200 || bytes + decomposed > MAX_SENT_NAME_BYTES {
            break;
        }
        units += c.len_utf16();
        bytes += decomposed;
        out.push(c);
    }
    if out.is_empty() {
        // Not UI text: the name of a file on the device.
        "Untitled".to_owned()
    } else {
        unreserved(out)
    }
}

/// The device path `path` with the number `n` in brackets before the extension of its file
/// name: `Books/Homer - The Odyssey (2).kepub.epub`. The extension is `.kepub.epub`, else
/// the part from the last `.` of the file name. Two library books with the same default
/// path get two files this way.
pub fn numbered_path(path: &str, n: u32) -> String {
    let name_start = path.rfind('/').map_or(0, |i| i + 1);
    let name = &path[name_start..];
    let stem = name
        .strip_suffix(".kepub.epub")
        .or_else(|| {
            name.rfind('.')
                .filter(|dot| *dot > 0)
                .map(|dot| &name[..dot])
        })
        .unwrap_or(name);
    let split = name_start + stem.len();
    format!("{} ({n}){}", &path[..split], &path[split..])
}

/// The form in which the FAT volume of an e-reader compares the device path `path`: in
/// composed form (NFC) and in lowercase. FAT keeps the letter case of a name, but it finds
/// a file by its name in any letter case, so two paths with the same form name one file
/// there. The lowercase of every letter, not only ASCII, can join two names that FAT
/// keeps apart: a send then takes a numbered path that it did not need, and writes over
/// no file.
///
/// The final sigma `ς` becomes `σ`: Windows compares the names by their capitals, and both
/// letters have the capital `Σ`, so `ΦΩΣ` and `Φως` name one file there. The other letters
/// that share a capital in Unicode, for example `ı` and `i`, stay apart: with one form for
/// both, a lookup could find the file of another book.
pub fn fat_form(path: &str) -> String {
    nfc(path)
        .chars()
        .flat_map(char::to_lowercase)
        .map(|c| if c == 'ς' { 'σ' } else { c })
        .collect()
}

/// The names of the entries of the folder `dir`, in the form of [`fat_form`]. A folder
/// that is not there has none, and a folder that does not read has none either:
/// [`fat_names_checked`] tells it apart.
pub fn fat_names(dir: &Path) -> HashSet<String> {
    fat_names_checked(dir).unwrap_or_default()
}

/// [`fat_names`], and the fault of a folder that does not read: a check whether a path is
/// free, before a write, never takes such a folder as empty (`docs/storage.md`, "Faults of
/// the computer"). A folder that is not there, or a file in its place, has no names.
pub fn fat_names_checked(dir: &Path) -> Result<HashSet<String>, DeviceError> {
    let entries = match read_folder(dir) {
        Ok(entries) => entries,
        Err(error) if is_no_folder(&error) => return Ok(HashSet::new()),
        Err(error) => return Err(io_error(dir)(error)),
    };
    let mut names = HashSet::new();
    for entry in entries {
        let entry = entry.map_err(io_error(dir))?;
        names.insert(fat_form(&entry.file_name().to_string_lossy()));
    }
    Ok(names)
}

/// True if a file or a folder of Windows can have exactly the name `name`, one part of a
/// path. Windows drops a dot or a space at the end of each part, opens a device for a
/// reserved name (`NUL`), and refuses a control character and some others
/// ([`REFUSED_IN_A_NAME`]). A file system of another system, for example the ext4 storage
/// of an e-reader that connects over MTP, holds each of these names.
pub fn windows_holds(name: &str) -> bool {
    !name.is_empty()
        && !name.ends_with(['.', ' '])
        && !name.contains(|c: char| c < ' ' || REFUSED_IN_A_NAME.contains(&c))
        && reserved_base(name).is_none()
}

/// `name` with `_` after its base if the base is a reserved name of Windows
/// ([`reserved_base`]).
fn unreserved(name: String) -> String {
    match reserved_base(&name) {
        Some(base) => format!("{base}_{}", &name[base.len()..]),
        None => name,
    }
}

/// The base of `name` if it is a reserved name of Windows. The base is the part before the
/// first `.`, without the spaces at its end.
fn reserved_base(name: &str) -> Option<&str> {
    let dot = name.find('.').unwrap_or(name.len());
    let base = name[..dot].trim_end_matches(' ');
    let upper = base.to_uppercase();
    let reserved = match upper.as_str() {
        "CON" | "PRN" | "AUX" | "NUL" => true,
        _ => {
            let mut chars = upper.chars();
            let last = chars.next_back();
            let stem = chars.as_str();
            (stem == "COM" || stem == "LPT")
                && matches!(last, Some('1'..='9' | '\u{b9}' | '\u{b2}' | '\u{b3}'))
        }
    };
    reserved.then_some(base)
}

#[cfg(test)]
#[path = "files_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "files_reserved_names_tests.rs"]
mod files_reserved_names_tests;

#[cfg(test)]
#[path = "files_names_that_windows_holds_tests.rs"]
mod files_names_that_windows_holds_tests;

#[cfg(test)]
#[path = "files_clean_text_tests.rs"]
mod files_clean_text_tests;

#[cfg(test)]
#[path = "files_database_tests.rs"]
mod files_database_tests;

#[cfg(test)]
#[path = "files_finder_reads_each_folder_once_tests.rs"]
mod files_finder_reads_each_folder_once_tests;

#[cfg(test)]
#[path = "files_windows_syntax_tests.rs"]
mod windows_syntax_tests;

#[cfg(test)]
#[path = "files_free_path_tests.rs"]
mod free_path_tests;

#[cfg(test)]
#[path = "files_sweep_tests.rs"]
mod sweep_tests;

#[cfg(test)]
#[path = "files_device_fault_tests.rs"]
mod device_fault_tests;

#[cfg(test)]
#[path = "files_beside_a_book_tests.rs"]
mod files_beside_a_book_tests;

#[cfg(test)]
#[path = "files_sent_name_fits_a_copy_tests.rs"]
mod files_sent_name_fits_a_copy_tests;

#[cfg(test)]
#[path = "files_folder_read_faults_tests.rs"]
mod files_folder_read_faults_tests;

#[cfg(test)]
#[path = "files_final_sigma_tests.rs"]
mod files_final_sigma_tests;
