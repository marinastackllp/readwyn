//! A folder of an e-reader that does not read is a fault, never a folder without the name. Only a
//! lookup where a miss is safe takes it as empty; a write, a removal, a send, and a sync use the
//! `_checked` functions.

use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use unicode_normalization::UnicodeNormalization;

use crate::{DeviceError, nfc, read_error, write_error};

pub fn read_device_file(path: &Path, limit: u64) -> Option<Vec<u8>> {
    read_device_file_checked(path, limit).ok().flatten()
}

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

pub fn read_whole_device_file(path: &Path) -> io::Result<Vec<u8>> {
    use std::io::Read;
    let mut bytes = Vec::new();
    open_device_file(path)?.read_to_end(&mut bytes)?;
    Ok(bytes)
}

pub fn read_device_file_checked(path: &Path, limit: u64) -> io::Result<Option<Vec<u8>>> {
    Ok(read_device_file_with_time_checked(path, limit)?.map(|(bytes, _)| bytes))
}

pub fn read_device_file_with_time_checked(
    path: &Path,
    limit: u64,
) -> io::Result<Option<(Vec<u8>, Option<std::time::SystemTime>)>> {
    use std::io::Read;
    let file = match open_device_file(path) {
        Ok(file) => file,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(e)
            if ryn_api::fault::Fault::of_device_io(&e, ryn_api::fault::Access::Read).is_some() =>
        {
            return Err(e);
        }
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

/// Windows reads a backslash as a separator, and a colon as a drive (`C:`) or a stream of a file
/// (`a.txt:b`). FAT allows neither in a name.
pub fn has_backslash_or_colon(relative: &str) -> bool {
    relative.contains(['\\', ':'])
}

pub fn has_windows_syntax(relative: &str) -> bool {
    cfg!(windows) && has_backslash_or_colon(relative)
}

pub fn stays_inside(relative: &str) -> bool {
    !relative.is_empty()
        && !has_windows_syntax(relative)
        && relative
            .split('/')
            .all(|part| !part.is_empty() && part != "." && part != "..")
}

pub fn is_device_path(relative: &str) -> bool {
    stays_inside(relative) && !relative.starts_with('.')
}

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

pub fn device_file(root: &Path, relative: &str) -> Result<PathBuf, DeviceError> {
    if !is_device_path(relative) {
        return Err(DeviceError::Invalid(format!(
            // Not UI text: an error for developers: the app writes only safe paths on the device.
            "`{relative}` is not a device path"
        )));
    }
    storage_path(root, relative)
}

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

pub fn inside_root(root: &Path, relative: &str) -> Option<PathBuf> {
    (stays_inside(relative) && no_links_below(root, relative)).then(|| root.join(relative))
}

/// SQLite follows a link, and it writes and removes the `-wal`, `-shm`, and `-journal` files: a
/// link on a crafted volume could make it change a file of the computer.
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
        Err(e) => return Err(read_error(&database)(e)),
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
            Ok(meta) if meta.is_file() && !has_other_names(&meta) => {}
            Err(e) if i > 0 && e.kind() == io::ErrorKind::NotFound => {}
            Err(e) => return Err(read_error(&path)(e)),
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

/// SQLite writes into the `-shm` file, and a write into one name of a hard link changes the file
/// under each other name.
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

pub fn new_temp_file(path: &Path) -> Result<fs::File, DeviceError> {
    #[cfg(any(test, feature = "test-support"))]
    if let Some(error) = path.parent().and_then(test_faults::write_fault_in) {
        return Err(write_error(path)(error));
    }
    match ryn_api::fs_retry::remove_file(path) {
        Ok(()) => {}
        Err(e) if e.kind() == io::ErrorKind::NotFound => {}
        Err(e) => return Err(write_error(path)(e)),
    }
    fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
        .map_err(write_error(path))
}

/// [`sweep_temps`] tells the file of a stopped write from the file of a write that runs by the ID
/// of the process in the name.
pub fn temp_file_of(target: &Path) -> PathBuf {
    let temp = ryn_api::fs_temp::fitting_temporary_name(target.file_name().unwrap_or_default());
    match target.parent() {
        Some(parent) => parent.join(temp),
        None => PathBuf::from(temp),
    }
}

fn temp_process(name: &str) -> Option<u32> {
    if !name.ends_with(".tmp") {
        return None;
    }
    ryn_api::fs_temp::temporary_process(name)
}

fn is_stopped_temp(entry: &fs::DirEntry) -> bool {
    let name = entry.file_name();
    let Some(pid) = temp_process(&name.to_string_lossy()) else {
        return false;
    };
    entry.file_type().is_ok_and(|t| t.is_file()) && !ryn_api::fs_temp::process_runs(pid)
}

pub fn sweep_temps(dir: &Path) -> usize {
    let Ok(entries) = read_folder(dir) else {
        return 0;
    };
    let mut removed = 0;
    for entry in entries.flatten() {
        if is_stopped_temp(&entry) && ryn_api::fs_retry::remove_file(&entry.path()).is_ok() {
            removed += 1;
        }
    }
    if removed > 0 {
        ryn_api::fs_temp::sync_folder(dir);
    }
    removed
}

fn sweep_once(dir: &Path) {
    static SWEPT: std::sync::OnceLock<std::sync::Mutex<std::collections::HashSet<PathBuf>>> =
        std::sync::OnceLock::new();
    let swept = SWEPT.get_or_init(Default::default);
    let first = match swept.lock() {
        Ok(mut folders) => folders.insert(dir.to_owned()),
        Err(_) => true,
    };
    if first {
        sweep_temps(dir);
    }
}

const SWEPT_HIDDEN_FOLDERS: [&str; 2] = [".readwyn", ".kobo"];

/// Readwyn writes at most a few folders deep. The limit ends a walk of a damaged file system whose
/// folders form a loop.
const MAX_SWEEP_DEPTH: usize = 16;

/// A Kindle has about one `.sdr` folder for each book. The limit ends a walk of a damaged file
/// system.
const MAX_SWEEP_FOLDERS: usize = 200_000;

pub fn sweep_device(root: &Path) -> usize {
    let mut removed = 0;
    let mut visited = 0usize;
    let mut stack = vec![(root.to_owned(), 0usize)];
    while let Some((dir, depth)) = stack.pop() {
        visited += 1;
        let Ok(entries) = read_folder(&dir) else {
            continue;
        };
        let mut swept = 0;
        for entry in entries.flatten() {
            if is_stopped_temp(&entry) {
                if ryn_api::fs_retry::remove_file(&entry.path()).is_ok() {
                    swept += 1;
                }
                continue;
            }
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

pub fn write_through(
    temp: &Path,
    target: &Path,
    write: impl FnOnce(&mut fs::File) -> io::Result<()>,
) -> Result<(), DeviceError> {
    if let Some(folder) = temp.parent() {
        sweep_once(folder);
    }
    let result = new_temp_file(temp).and_then(|mut file| {
        write(&mut file).map_err(write_error(temp))?;
        drop(file);
        commit(temp, target)
    });
    if result.is_err() {
        let _ = ryn_api::fs_retry::remove_file(temp);
    }
    result
}

pub fn commit(temp: &Path, target: &Path) -> Result<(), DeviceError> {
    sync_file(temp)?;
    ryn_api::fs_retry::rename(temp, target).map_err(write_error(target))?;
    sync_renamed(target)
}

fn sync_file(path: &Path) -> Result<(), DeviceError> {
    let mut options = ryn_api::fs_open::no_follow();
    options.write(true);
    ryn_api::fs_retry::open(&options, path)
        .and_then(|file| file.sync_all())
        .map_err(write_error(path))
}

/// On FAT, Linux writes the renamed entry with no size and no first cluster until it writes the
/// inode of the file, up to 30 s later. The sync of the folder does not write them, so sync the
/// file at its new name too.
pub fn sync_renamed(target: &Path) -> Result<(), DeviceError> {
    sync_file(target)?;
    if let Some(parent) = target.parent() {
        ryn_api::fs_temp::sync_folder_checked(parent).map_err(write_error(parent))?;
    }
    Ok(())
}

/// The probe writes a byte, because an empty file can work on a full disk.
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
            let _ = ryn_api::fs_retry::remove_file(&file);
            written.err().and_then(|e| Fault::of_io(&file, &e))
        }
        Err(e) => Fault::of_io(&file, &e),
    }
}

pub fn probe_file(file: &Path) -> Option<ryn_api::fault::Fault> {
    match fs::OpenOptions::new().read(true).write(true).open(file) {
        Ok(_) => None,
        Err(e) if e.kind() == io::ErrorKind::NotFound => None,
        Err(e) => ryn_api::fault::Fault::of_io(file, &e),
    }
}

pub const SYNCED_FILES: [&str; 2] = [".kobo/KoboReader.sqlite", "system/collections.json"];

/// The words of the system do not tell a failed read or write from an e-reader that left, so a
/// probe finds the fault.
/// On Linux, udisks removes the folder of the mount only after the unmount. Until then it is the
/// bare folder of the system, which only root can open: no list of its entries means that the
/// e-reader left.
pub fn device_fault(
    mount: &Path,
    fault: ryn_api::fault::Fault,
    synced_files: &[&str],
) -> ryn_api::fault::Fault {
    use ryn_api::fault::Fault;
    if !matches!(
        fault,
        Fault::DeviceGone | Fault::DeviceReadOnly | Fault::DeviceUnreadable | Fault::DiskError
    ) {
        return fault;
    }
    match probe_folder(mount) {
        Some(Fault::FolderGone | Fault::FileGone | Fault::DiskError) => Fault::DeviceGone,
        Some(Fault::NoAccess | Fault::ReadOnly) if fs::read_dir(mount).is_err() => {
            Fault::DeviceGone
        }
        _ if fault == Fault::DeviceUnreadable => Fault::DeviceUnreadable,
        Some(Fault::NoAccess | Fault::ReadOnly) => Fault::DeviceReadOnly,
        Some(other) => other,
        None if fault == Fault::DiskError => Fault::DiskError,
        None => {
            let held = synced_files
                .iter()
                .find_map(|file| probe_file(&mount.join(file)));
            match held {
                Some(Fault::FolderGone) => Fault::DeviceGone,
                Some(Fault::NoAccess | Fault::ReadOnly) => Fault::DeviceReadOnly,
                Some(other) => other,
                None => Fault::DiskError,
            }
        }
    }
}

pub fn files_below(root: &Path, enter: &dyn Fn(&str) -> bool) -> Vec<String> {
    walk_below(root, enter, &|_, _| Ok(())).unwrap_or_default()
}

pub fn files_below_checked(
    root: &Path,
    enter: &dyn Fn(&str) -> bool,
) -> Result<Vec<String>, DeviceError> {
    walk_below(root, enter, &|dir, error| {
        if is_no_folder(&error) {
            Ok(())
        } else {
            Err(read_error(dir)(error))
        }
    })
}

fn walk_below(
    root: &Path,
    enter: &dyn Fn(&str) -> bool,
    fault: &dyn Fn(&Path, io::Error) -> Result<(), DeviceError>,
) -> Result<Vec<String>, DeviceError> {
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
        let entries = match read_folder(&dir) {
            Ok(entries) => entries,
            Err(error) => {
                fault(&dir, error)?;
                continue;
            }
        };
        for entry in entries {
            let (kind, path) = match entry.and_then(|e| Ok((e.file_type()?, e.path()))) {
                Ok(found) => found,
                Err(error) => {
                    fault(&dir, error)?;
                    continue;
                }
            };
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
    Ok(found)
}

/// macOS writes a name to a FAT volume in NFD, the device database and the library use NFC, and FAT
/// finds a name in any letter case. Other file systems do not, so the lookup compares the forms
/// itself.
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

pub fn stored_file(root: &Path, relative: &str) -> Option<PathBuf> {
    let (path, found) = stored_parts(root, relative)?;
    (found && path.is_file()).then_some(path)
}

pub fn stored_path(root: &Path, relative: &str) -> Option<PathBuf> {
    stored_parts(root, relative).map(|(path, _)| path)
}

pub fn stored_path_checked(root: &Path, relative: &str) -> Result<Option<PathBuf>, DeviceError> {
    Ok(stored_parts_by(root, relative, &mut checked_entry)?.map(|(path, _)| path))
}

fn stored_parts(root: &Path, relative: &str) -> Option<(PathBuf, bool)> {
    stored_parts_by(root, relative, &mut |dir, name| Ok(stored_entry(dir, name)))
        .ok()
        .flatten()
}

fn checked_entry(dir: &Path, name: &str) -> Result<Option<PathBuf>, DeviceError> {
    stored_entry_checked(dir, name).map_err(read_error(dir))
}

type EntryOf<'a> = dyn FnMut(&Path, &str) -> Result<Option<PathBuf>, DeviceError> + 'a;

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
            Err(error) if is_no_folder(&error) => return Ok(None),
            Err(error) => return Err(read_error(&entry)(error)),
        }
        at = entry;
    }
    Ok(Some((at, true)))
}

pub fn stored_entry(dir: &Path, name: &str) -> Option<PathBuf> {
    stored_entry_checked(dir, name).ok().flatten()
}

pub fn stored_entry_checked(dir: &Path, name: &str) -> io::Result<Option<PathBuf>> {
    Ok(FolderNames::read(dir)?.and_then(|names| names.entry(name)))
}

/// Windows gives the error of a listing again at each call, without an end.
fn up_to_the_first_error<T>(
    entries: impl Iterator<Item = io::Result<T>>,
) -> impl Iterator<Item = io::Result<T>> {
    let mut entries = Some(entries);
    std::iter::from_fn(move || {
        let next = entries.as_mut()?.next();
        if !matches!(next, Some(Ok(_))) {
            entries = None;
        }
        next
    })
}

pub fn read_folder(
    dir: &Path,
) -> io::Result<impl Iterator<Item = io::Result<fs::DirEntry>> + use<>> {
    #[cfg(any(test, feature = "test-support"))]
    if let Some(error) = test_faults::fault_of(dir) {
        return Err(error);
    }
    let entries = fs::read_dir(dir)?;
    #[cfg(any(test, feature = "test-support"))]
    let entries = entries.chain(test_faults::after_the_entries_of(dir));
    Ok(up_to_the_first_error(entries))
}

/// The tests run as root, and root reads a folder or a file without permission.
#[cfg(any(test, feature = "test-support"))]
pub mod test_faults {
    use std::io;
    use std::path::{Path, PathBuf};

    type Paths = parking_lot::Mutex<Vec<PathBuf>>;

    static FAILING: Paths = parking_lot::const_mutex(Vec::new());

    static FAILING_AFTER_ENTRIES: Paths = parking_lot::const_mutex(Vec::new());

    static FAILING_WRITES: Paths = parking_lot::const_mutex(Vec::new());

    #[must_use]
    pub struct FailingPath(PathBuf, &'static Paths);

    impl Drop for FailingPath {
        fn drop(&mut self) {
            let mut failing = self.1.lock();
            if let Some(at) = failing.iter().position(|path| *path == self.0) {
                failing.remove(at);
            }
        }
    }

    pub fn fail_reads_of(path: &Path) -> FailingPath {
        FAILING.lock().push(path.to_owned());
        FailingPath(path.to_owned(), &FAILING)
    }

    pub fn fail_after_entries_of(path: &Path) -> FailingPath {
        FAILING_AFTER_ENTRIES.lock().push(path.to_owned());
        FailingPath(path.to_owned(), &FAILING_AFTER_ENTRIES)
    }

    pub fn fail_new_files_in(folder: &Path) -> FailingPath {
        FAILING_WRITES.lock().push(folder.to_owned());
        FailingPath(folder.to_owned(), &FAILING_WRITES)
    }

    pub(super) fn after_the_entries_of<T>(
        path: &Path,
    ) -> impl Iterator<Item = io::Result<T>> + use<T> {
        let fails = FAILING_AFTER_ENTRIES.lock().iter().any(|p| p == path);
        (0..).take_while(move |_| fails).map(|call| {
            assert!(call < 1_000, "the listing does not end after its error");
            // ERROR_FILE_CORRUPT.
            Err(io::Error::from_raw_os_error(1392))
        })
    }

    pub(super) fn fault_of(path: &Path) -> Option<io::Error> {
        disk_error_of(&FAILING, path)
    }

    pub(super) fn write_fault_in(folder: &Path) -> Option<io::Error> {
        disk_error_of(&FAILING_WRITES, folder)
    }

    fn disk_error_of(failing: &Paths, path: &Path) -> Option<io::Error> {
        let fails = failing.lock().iter().any(|failing| failing == path);
        fails.then(disk_error)
    }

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

pub(crate) fn is_no_folder(error: &io::Error) -> bool {
    matches!(
        error.kind(),
        io::ErrorKind::NotFound | io::ErrorKind::NotADirectory
    )
}

#[derive(Debug)]
struct FolderNames {
    folded: HashMap<String, Vec<(String, PathBuf)>>,
    stems: HashMap<String, Vec<(String, PathBuf)>>,
}

impl FolderNames {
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

    fn same(&self, name: &str) -> &[(String, PathBuf)] {
        self.folded.get(&fat_form(name)).map_or(&[], Vec::as_slice)
    }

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

fn stem(name: &str) -> &str {
    name.rsplit_once('.').map_or(name, |(stem, _)| stem)
}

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

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Owner {
    Book,
    /// The book and these other book files: a removal of the book keeps the entry.
    Shared(Vec<PathBuf>),
    Other,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Beside {
    pub path: PathBuf,
    pub owner: Owner,
}

/// A value does not see a later change of a folder: keep it for one read of the device, not across
/// a write or a removal.
#[derive(Default)]
pub struct FatFolders {
    read: RefCell<HashMap<PathBuf, Option<Rc<FolderNames>>>>,
}

impl FatFolders {
    pub fn entry(&self, path: &Path) -> Option<PathBuf> {
        if fs::symlink_metadata(path).is_ok() {
            return Some(path.to_owned());
        }
        let (dir, name) = (path.parent()?, path.file_name()?.to_string_lossy());
        self.names(dir).ok().flatten()?.entry(&name)
    }

    /// The FAT volume finds a name in any letter case, but the device keeps two Unicode forms of a
    /// name apart: `Café.azw` in NFD has its own `Café.sdr` beside `Café.mobi` in NFC.
    /// `is_book` takes only the kinds of book that can own the entry: an `.mbp` file belongs only
    /// to a MOBI book.
    pub fn all_beside(
        &self,
        book: &Path,
        is_book: &dyn Fn(&str) -> bool,
        name_of: &dyn Fn(&Path) -> PathBuf,
    ) -> Vec<Beside> {
        self.all_beside_checked(book, is_book, name_of)
            .unwrap_or_default()
    }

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

    pub fn beside(
        &self,
        book: &Path,
        is_book: &dyn Fn(&str) -> bool,
        name_of: &dyn Fn(&Path) -> PathBuf,
    ) -> Option<Beside> {
        self.beside_checked(book, is_book, name_of).ok().flatten()
    }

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

    fn names(&self, dir: &Path) -> Result<Option<Rc<FolderNames>>, DeviceError> {
        if let Some(names) = self.read.borrow().get(dir) {
            return Ok(names.clone());
        }
        let names = FolderNames::read(dir)
            .map_err(read_error(dir))?
            .map(Rc::new);
        self.read.borrow_mut().insert(dir.to_owned(), names.clone());
        Ok(names)
    }
}

fn beside_entries(
    names: &FolderNames,
    dir: &Path,
    book: &Path,
    given: &str,
    is_book: &dyn Fn(&str) -> bool,
    name_of: &dyn Fn(&Path) -> PathBuf,
) -> Option<Vec<Beside>> {
    // APFS and FAT on a Mac find `book` under a name that is not `given`.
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
    let candidate = is_book(&own);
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

/// Take one finder for a loop over many books: it reads each folder once. A finder is for one step:
/// it does not see a later file of another program, and a step tells it each file that it wrote
/// ([`FileFinder::learn`]).
#[derive(Debug, Default)]
pub struct FileFinder {
    folders: HashMap<PathBuf, Option<FolderNames>>,
}

impl FileFinder {
    pub fn new() -> FileFinder {
        FileFinder::default()
    }

    pub fn find(&mut self, root: &Path, relative: &str) -> Option<PathBuf> {
        self.find_checked(root, relative).ok().flatten()
    }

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

    pub fn stored(&mut self, root: &Path, relative: &str) -> Option<PathBuf> {
        self.stored_checked(root, relative).ok().flatten()
    }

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

    pub fn found(&mut self, root: &Path, relative: &str) -> Result<PathBuf, DeviceError> {
        found_by(root, relative, &mut |dir, name| self.entry(dir, name))
    }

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

    fn entry(&mut self, dir: &Path, name: &str) -> Result<Option<PathBuf>, DeviceError> {
        if !self.folders.contains_key(dir) {
            let names = FolderNames::read(dir).map_err(read_error(dir))?;
            self.folders.insert(dir.to_owned(), names);
        }
        Ok(self
            .folders
            .get(dir)
            .and_then(Option::as_ref)
            .and_then(|names| names.entry(name)))
    }
}

/// It finds each file that the FAT volume finds at the path. So a write to a path that is not the
/// recorded path of the book must first check that the path is free in the form of [`fat_form`],
/// else it writes over a file of the user.
pub fn found_device_file(root: &Path, relative: &str) -> Result<PathBuf, DeviceError> {
    found_by(root, relative, &mut checked_entry)
}

pub fn path_key(path: &str) -> String {
    fat_form(path)
}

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

/// The limit of a name on APFS, ext4, and others. FAT allows 255 UTF-16 units, up to 765 bytes, so
/// a name on an e-reader can be longer.
pub const MAX_NAME_BYTES: usize = 255;

/// In bytes of the decomposed form (NFD). The rest is for ` (12).kepub.epub`, or for ` (12).mobi`
/// and the 20 bytes that `ryn_mtp` adds to the name of a copy.
pub const MAX_SENT_NAME_BYTES: usize = MAX_NAME_BYTES - 30;

const REFUSED_IN_A_NAME: [char; 9] = ['<', '>', ':', '"', '/', '\\', '|', '?', '*'];

/// FAT allows 255 UTF-16 units for a name: the 200 leave room for the extension. The bytes count in
/// NFD, because macOS writes a name to a FAT volume in NFD.
/// A reserved name of Windows gets `_` on every system: Windows cannot open such a file on the
/// device.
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
    // The device and the write-back of another Mac skip a name that starts with a dot. A dot or a
    // space at the end is not valid on FAT.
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

/// Windows compares the names by their capitals, and `ς` and `σ` have the capital `Σ`. Other
/// letters that share a capital, for example `ı` and `i`, stay apart, or a lookup could find the
/// file of another book.
pub fn fat_form(path: &str) -> String {
    nfc(path)
        .chars()
        .flat_map(char::to_lowercase)
        .map(|c| if c == 'ς' { 'σ' } else { c })
        .collect()
}

pub fn fat_names(dir: &Path) -> HashSet<String> {
    fat_names_checked(dir).unwrap_or_default()
}

pub fn fat_names_checked(dir: &Path) -> Result<HashSet<String>, DeviceError> {
    let entries = match read_folder(dir) {
        Ok(entries) => entries,
        Err(error) if is_no_folder(&error) => return Ok(HashSet::new()),
        Err(error) => return Err(read_error(dir)(error)),
    };
    let mut names = HashSet::new();
    for entry in entries {
        let entry = entry.map_err(read_error(dir))?;
        names.insert(fat_form(&entry.file_name().to_string_lossy()));
    }
    Ok(names)
}

pub fn windows_holds(name: &str) -> bool {
    !name.is_empty()
        && !name.ends_with(['.', ' '])
        && !name.contains(|c: char| c < ' ' || REFUSED_IN_A_NAME.contains(&c))
        && reserved_base(name).is_none()
}

fn unreserved(name: String) -> String {
    match reserved_base(&name) {
        Some(base) => format!("{base}_{}", &name[base.len()..]),
        None => name,
    }
}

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

#[cfg(test)]
#[path = "files_listing_that_fails_after_its_entries_tests.rs"]
mod files_listing_that_fails_after_its_entries_tests;

#[cfg(test)]
#[path = "files_held_by_another_program_tests.rs"]
mod held_by_another_program_tests;
