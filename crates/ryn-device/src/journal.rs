//! After a stop, each file is as before the write, or every file is as after it. The journal is on
//! the computer, because only the computer that keeps the backups can put the old files back.
//! A removal takes the book file first: from then on it counts as done, and [`recover`] removes the
//! rest. A file beside the book that changed since then stays, because it can belong to a later
//! book of the same name. A replacement counts as done once the new book is in place.

use std::collections::BTreeMap;
use std::fs;
use std::io::{self, Read as _, Write as _};
use std::path::{Path, PathBuf};

use ryn_api::fault::{Access, Fault};
use serde_json::{Value, json};

use crate::{DeviceError, files, identity, mac_error, read_error, write_error};

pub const JOURNAL: &str = "sync-journal.json";

/// The deepest folder that [`tidy`] enters. A backup keeps the path of each file on the e-reader,
/// one or two folders deep.
const MAX_TIDY_DEPTH: usize = 16;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileChange {
    pub path: String,
    pub temp: String,
    /// `None` if the file is new.
    pub old: Option<Vec<u8>>,
    pub new: Vec<u8>,
}

pub fn temp_of(path: &str) -> String {
    match path.rsplit_once('/') {
        Some((folder, name)) => format!("{folder}/.{name}.partial"),
        None => format!(".{path}.partial"),
    }
}

pub fn write_files<E: From<DeviceError>>(
    mount: &Path,
    backup: &Path,
    changes: &[FileChange],
    mut check: impl FnMut(usize, &FileChange) -> Result<(), E>,
) -> Result<(), E> {
    if changes.is_empty() {
        return Ok(());
    }
    // A folder without the whole backup would count as one of the backups that the prune keeps.
    let journal = match start(mount, backup, changes) {
        Ok(journal) => journal,
        Err(error) => {
            let _ = ryn_api::fs_temp::remove_folder(backup);
            return Err(E::from(error));
        }
    };
    for (i, change) in changes.iter().enumerate() {
        let written = write_one(mount, change)
            .map_err(E::from)
            .and_then(|()| check(i, change));
        if let Err(error) = written {
            undo(mount, backup, &journal, &changes[..=i]);
            return Err(error);
        }
    }
    let file = backup.join(JOURNAL);
    if ryn_api::fs_temp::remove(&file).is_ok() {
        remove_if_empty(backup);
    }
    Ok(())
}

pub fn begin(mount: &Path, backup: &Path, changes: &[FileChange]) -> Result<(), DeviceError> {
    start(mount, backup, changes).map(|_| ())
}

pub fn recover(backup_root: &Path, mount: &Path) -> Result<(), DeviceError> {
    let Ok(entries) = fs::read_dir(backup_root) else {
        return Ok(());
    };
    let mut journals: Vec<PathBuf> = entries
        .flatten()
        .filter(|e| e.file_type().is_ok_and(|t| t.is_dir()))
        .map(|e| e.path().join(JOURNAL))
        .filter(|p| p.is_file())
        .collect();
    if journals.is_empty() {
        return Ok(());
    }
    // The newest write first: a later one changed the files last. Each removal comes before the
    // writes.
    journals.sort();
    journals.reverse();
    let id = identity::read_device_id_checked(mount)?;
    let place = mount.to_string_lossy();
    for file in journals {
        let Some(journal) = fs::read(&file).ok().and_then(|b| Journal::parse(&b)) else {
            continue;
        };
        let ours = match &journal.device {
            Some(device) => id.as_deref() == Some(device.as_str()),
            None => journal.mount == place,
        };
        if !ours || journal.busy(mount) || !journal.is_there(mount)? {
            continue;
        }
        let folder = file.parent().unwrap_or(backup_root);
        journal.finish(mount, folder)?;
    }
    Ok(())
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Removal {
    pub book: String,
    pub beside: Vec<String>,
    /// The deepest first.
    pub folders: Vec<String>,
}

pub fn remove_files(
    mount: &Path,
    backup_root: Option<&Path>,
    removal: &Removal,
) -> Result<(), DeviceError> {
    let book = check_removal(mount, removal)?;
    let folder = match backup_root {
        Some(root) => Some(begin_removal(mount, root, removal)?),
        None => None,
    };
    if let Err(error) = ryn_api::fs_retry::remove_file(&book)
        && !is_missing(&book)
    {
        end_removal(folder.as_deref());
        return Err(write_error(&book)(error));
    }
    // The removal of the book reaches the disk before a file beside it goes.
    if let Some(parent) = book.parent() {
        ryn_api::fs_temp::sync_folder_checked(parent).map_err(write_error(parent))?;
    }
    removal.remove_rest(mount, None)?;
    end_removal(folder.as_deref());
    Ok(())
}

/// Puts another book in the place of `removal.book`, and removes the files beside the old one only
/// after the new one is complete.
pub fn replace_book<E: From<DeviceError>>(
    mount: &Path,
    backup_root: Option<&Path>,
    removal: &Removal,
    new: &[u8],
    write: impl FnOnce() -> Result<bool, E>,
) -> Result<bool, E> {
    check_removal(mount, removal)?;
    let folder = match backup_root {
        Some(root) => Some(begin_replacement(mount, root, removal, new)?),
        None => None,
    };
    // An error can come after the new book is in place, so the journal stays for `recover`.
    let wrote = write()?;
    removal.remove_rest(mount, None)?;
    end_removal(folder.as_deref());
    Ok(wrote)
}

fn check_removal(mount: &Path, removal: &Removal) -> Result<PathBuf, DeviceError> {
    let book = removal_path(mount, &removal.book).ok_or_else(|| outside(&removal.book))?;
    let mut others = removal.beside.iter().chain(&removal.folders);
    match others.find(|path| removal_path(mount, path).is_none()) {
        Some(path) => Err(outside(path)),
        None => Ok(book),
    }
}

fn end_removal(folder: Option<&Path>) {
    if let Some(folder) = folder
        && ryn_api::fs_temp::remove(&folder.join(JOURNAL)).is_ok()
    {
        remove_if_empty(folder);
    }
}

pub fn begin_removal(
    mount: &Path,
    backup_root: &Path,
    removal: &Removal,
) -> Result<PathBuf, DeviceError> {
    note_removal(mount, backup_root, removal, Vec::new())
}

pub fn begin_replacement(
    mount: &Path,
    backup_root: &Path,
    removal: &Removal,
    new: &[u8],
) -> Result<PathBuf, DeviceError> {
    let book = Entry {
        path: removal.book.clone(),
        temp: temp_of(&removal.book),
        backup: None,
        old: None,
        new: digest_of(new),
    };
    note_removal(mount, backup_root, removal, vec![book])
}

fn note_removal(
    mount: &Path,
    backup_root: &Path,
    removal: &Removal,
    files: Vec<Entry>,
) -> Result<PathBuf, DeviceError> {
    let held = removal.held(mount)?;
    let folder = removal_folder(backup_root);
    let journal = Journal {
        process: std::process::id(),
        device: identity::read_device_id(mount),
        mount: mount.to_string_lossy().into_owned(),
        files,
        removal: Some(removal.clone()),
        held,
    };
    let top = backup_root.parent().unwrap_or(backup_root);
    durable_folder(top, &folder)?;
    let file = folder.join(JOURNAL);
    ryn_api::fs_temp::replace(&file, &journal.to_bytes()?).map_err(mac_error(&file))?;
    ryn_api::fs_temp::sync_folder_checked(&folder).map_err(mac_error(&folder))?;
    Ok(folder)
}

fn removal_folder(backup_root: &Path) -> PathBuf {
    use std::sync::atomic::{AtomicU64, Ordering};
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let millis = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_millis());
    loop {
        let n = NEXT.fetch_add(1, Ordering::Relaxed);
        let folder = backup_root.join(format!("removal-{millis}-{}-{n}", std::process::id()));
        if fs::symlink_metadata(&folder).is_err() {
            return folder;
        }
    }
}

impl Removal {
    fn to_value(&self) -> Value {
        json!({
            "book": self.book,
            "beside": self.beside,
            "folders": self.folders,
        })
    }

    fn parse(value: &Value) -> Option<Removal> {
        let texts = |v: &Value| -> Option<Vec<String>> {
            v.as_array()?
                .iter()
                .map(|t| t.as_str().map(str::to_owned))
                .collect()
        };
        Some(Removal {
            book: value.get("book")?.as_str()?.to_owned(),
            beside: texts(value.get("beside")?)?,
            folders: texts(value.get("folders")?)?,
        })
    }

    fn held(&self, mount: &Path) -> Result<BTreeMap<String, String>, DeviceError> {
        let mut held = BTreeMap::new();
        for path in &self.beside {
            if let Some(side) = removal_path(mount, path) {
                hold(&side, path, &mut held)?;
            }
        }
        Ok(held)
    }

    /// `new` is the digest of the book that takes the place of the removed one.
    fn finish(
        &self,
        mount: &Path,
        held: &BTreeMap<String, String>,
        new: Option<&str>,
    ) -> Result<(), DeviceError> {
        let Some(book) = removal_path(mount, &self.book) else {
            return Ok(());
        };
        match fs::symlink_metadata(&book) {
            Ok(_) => match (new, current(&book)?) {
                (Some(new), Now::Digest(now)) if now == new => self.remove_rest(mount, Some(held)),
                _ => Ok(()),
            },
            Err(e) if e.kind() == io::ErrorKind::NotFound => self.remove_rest(mount, Some(held)),
            Err(e) => Err(read_error(&book)(e)),
        }
    }

    fn remove_rest(
        &self,
        mount: &Path,
        held: Option<&BTreeMap<String, String>>,
    ) -> Result<(), DeviceError> {
        let mut changed: Vec<PathBuf> = Vec::new();
        for path in &self.beside {
            if let Some(side) = removal_path(mount, path) {
                remove_beside(&side, path, held, &mut changed)?;
            }
        }
        for path in &self.folders {
            let Some(dir) = removal_path(mount, path) else {
                break;
            };
            let empty = fs::read_dir(&dir).is_ok_and(|mut e| e.next().is_none());
            if !empty || ryn_api::fs_retry::remove_dir(&dir).is_err() {
                break;
            }
            if let Some(parent) = dir.parent() {
                changed.push(parent.to_owned());
            }
        }
        changed.dedup();
        for folder in changed.iter().filter(|f| f.is_dir()) {
            ryn_api::fs_temp::sync_folder_checked(folder).map_err(write_error(folder))?;
        }
        check_there(mount, [self.book.as_str()])
    }
}

fn hold(side: &Path, path: &str, held: &mut BTreeMap<String, String>) -> Result<(), DeviceError> {
    match fs::symlink_metadata(side) {
        Ok(meta) if meta.is_dir() => {
            for (file, path) in entries_of(side, path)? {
                hold(&file, &path, held)?;
            }
        }
        _ => {
            if let Now::Digest(digest) = current(side)? {
                held.insert(path.to_owned(), digest);
            }
        }
    }
    Ok(())
}

fn entries_of(dir: &Path, path: &str) -> Result<Vec<(PathBuf, String)>, DeviceError> {
    fs::read_dir(dir)
        .map_err(read_error(dir))?
        .map(|entry| {
            let entry = entry.map_err(read_error(dir))?;
            let name = entry.file_name();
            Ok((entry.path(), format!("{path}/{}", name.to_string_lossy())))
        })
        .collect()
}

fn remove_beside(
    side: &Path,
    path: &str,
    held: Option<&BTreeMap<String, String>>,
    changed: &mut Vec<PathBuf>,
) -> Result<(), DeviceError> {
    let meta = match fs::symlink_metadata(side) {
        Ok(meta) => meta,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(()),
        Err(e) => return Err(read_error(side)(e)),
    };
    let removed = match held {
        None if meta.is_dir() => ryn_api::fs_retry::remove_dir_all(side),
        Some(_) if meta.is_dir() => {
            for (file, path) in entries_of(side, path)? {
                remove_beside(&file, &path, held, changed)?;
            }
            if !entries_of(side, path)?.is_empty() {
                return Ok(());
            }
            ryn_api::fs_retry::remove_dir(side)
        }
        Some(held) if meta.is_file() => {
            let same = matches!(
                (current(side)?, held.get(path)),
                (Now::Digest(now), Some(then)) if now == *then
            );
            if !same {
                return Ok(());
            }
            ryn_api::fs_retry::remove_file(side)
        }
        _ => ryn_api::fs_retry::remove_file(side),
    };
    if let Err(error) = removed
        && !is_missing(side)
    {
        return Err(write_error(side)(error));
    }
    if let Some(parent) = side.parent() {
        changed.push(parent.to_owned());
    }
    Ok(())
}

/// The last part can be a link: the removal takes the link itself.
fn removal_path(mount: &Path, relative: &str) -> Option<PathBuf> {
    if !files::stays_inside(relative) {
        return None;
    }
    if let Some((folder, _)) = relative.rsplit_once('/') {
        files::inside_root(mount, folder)?;
    }
    Some(mount.join(relative))
}

/// On a volume that left, each path gives "not found", and its mount can stay as an empty folder. No
/// removal takes the first folder of a path.
fn is_there<'a>(
    mount: &Path,
    paths: impl IntoIterator<Item = &'a str>,
) -> Result<bool, DeviceError> {
    for path in paths {
        let top = match path.split_once('/') {
            Some((top, _)) => mount.join(top),
            None => mount.to_owned(),
        };
        match files::read_folder(&top) {
            Ok(_) => return Ok(true),
            Err(e) if files::is_no_folder(&e) => {}
            Err(e) => return Err(read_error(&top)(e)),
        }
    }
    Ok(false)
}

fn check_there<'a>(
    mount: &Path,
    paths: impl IntoIterator<Item = &'a str>,
) -> Result<(), DeviceError> {
    if is_there(mount, paths)? {
        Ok(())
    } else {
        Err(read_error(mount)(io::ErrorKind::NotFound.into()))
    }
}

fn is_missing(path: &Path) -> bool {
    matches!(fs::symlink_metadata(path), Err(e) if e.kind() == io::ErrorKind::NotFound)
}

/// Another copy of the app that starts a backup now has an empty folder for a moment.
const TIDY_AGE: std::time::Duration = std::time::Duration::from_secs(10 * 60);

pub fn tidy(backup_root: &Path) {
    tidy_older_than(backup_root, TIDY_AGE);
}

fn tidy_older_than(backup_root: &Path, age: std::time::Duration) {
    let Ok(entries) = fs::read_dir(backup_root) else {
        return;
    };
    for entry in entries.flatten() {
        if entry.file_type().is_ok_and(|t| t.is_dir()) {
            tidy_folder(&entry.path(), 0, age);
        }
    }
    ryn_api::fs_temp::sweep(backup_root);
}

fn tidy_folder(folder: &Path, depth: usize, age: std::time::Duration) {
    if depth > MAX_TIDY_DEPTH {
        return;
    }
    // Read the age first: a removal in the folder makes it young.
    let old = older_than(folder, age);
    if let Ok(entries) = fs::read_dir(folder) {
        for entry in entries.flatten() {
            if entry.file_type().is_ok_and(|t| t.is_dir()) {
                tidy_folder(&entry.path(), depth + 1, age);
            }
        }
    }
    ryn_api::fs_temp::sweep(folder);
    if old {
        remove_if_empty(folder);
    }
}

fn older_than(folder: &Path, age: std::time::Duration) -> bool {
    fs::symlink_metadata(folder)
        .and_then(|m| m.modified())
        .ok()
        .and_then(|modified| modified.elapsed().ok())
        .is_none_or(|elapsed| elapsed >= age)
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Entry {
    path: String,
    temp: String,
    backup: Option<String>,
    old: Option<String>,
    new: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Journal {
    process: u32,
    device: Option<String>,
    mount: String,
    files: Vec<Entry>,
    removal: Option<Removal>,
    held: BTreeMap<String, String>,
}

impl Journal {
    fn to_bytes(&self) -> Result<Vec<u8>, DeviceError> {
        let files: Vec<Value> = self
            .files
            .iter()
            .map(|e| {
                json!({
                    "path": e.path,
                    "temp": e.temp,
                    "backup": e.backup,
                    "old": e.old,
                    "new": e.new,
                })
            })
            .collect();
        let value = json!({
            "process": self.process,
            "device": self.device,
            "mount": self.mount,
            "files": files,
            "removal": self.removal.as_ref().map(Removal::to_value),
            "held": self.held,
        });
        serde_json::to_vec_pretty(&value).map_err(|e| DeviceError::Invalid(e.to_string()))
    }

    fn parse(bytes: &[u8]) -> Option<Journal> {
        let value: Value = serde_json::from_slice(bytes).ok()?;
        let text = |v: &Value| v.as_str().map(str::to_owned);
        let files = value
            .get("files")?
            .as_array()?
            .iter()
            .map(|f| {
                Some(Entry {
                    path: text(f.get("path")?)?,
                    temp: text(f.get("temp")?)?,
                    backup: f.get("backup").and_then(text),
                    old: f.get("old").and_then(text),
                    new: text(f.get("new")?)?,
                })
            })
            .collect::<Option<Vec<Entry>>>()?;
        Some(Journal {
            process: u32::try_from(value.get("process")?.as_u64()?).ok()?,
            device: value.get("device").and_then(text),
            mount: text(value.get("mount")?)?,
            files,
            removal: value.get("removal").and_then(Removal::parse),
            held: value
                .get("held")
                .and_then(Value::as_object)
                .into_iter()
                .flatten()
                .filter_map(|(path, digest)| Some((path.clone(), text(digest)?)))
                .collect(),
        })
    }

    fn busy(&self, mount: &Path) -> bool {
        if self.process == std::process::id() {
            crate::facts::is_writing(mount)
        } else {
            ryn_api::fs_temp::process_runs(self.process)
        }
    }

    fn is_there(&self, mount: &Path) -> Result<bool, DeviceError> {
        is_there(mount, self.paths())
    }

    fn paths(&self) -> impl Iterator<Item = &str> {
        let removed = self.removal.iter().map(|removal| removal.book.as_str());
        removed.chain(self.files.iter().map(|entry| entry.path.as_str()))
    }

    fn finish(&self, mount: &Path, folder: &Path) -> Result<(), DeviceError> {
        if let Some(removal) = &self.removal {
            let new = self.files.first().map(|entry| entry.new.as_str());
            removal.finish(mount, &self.held, new)?;
            let file = folder.join(JOURNAL);
            ryn_api::fs_temp::remove(&file).map_err(mac_error(&file))?;
            remove_if_empty(folder);
            return Ok(());
        }
        let mut states = Vec::with_capacity(self.files.len());
        for entry in &self.files {
            states.push(match files::inside_root(mount, &entry.path) {
                Some(file) => current(&file)?,
                None => Now::Other,
            });
        }
        let is_new =
            |state: &Now, entry: &Entry| matches!(state, Now::Digest(d) if *d == entry.new);
        let done = states
            .iter()
            .zip(&self.files)
            .all(|(state, entry)| is_new(state, entry));
        if !done {
            for (state, entry) in states.iter().zip(&self.files).rev() {
                if !is_new(state, entry) {
                    continue;
                }
                let old = match (&entry.old, &entry.backup) {
                    (None, _) => None,
                    (Some(digest), Some(name)) if files::stays_inside(name) => {
                        match backup_bytes(&folder.join(name), digest)? {
                            Some(bytes) => Some(bytes),
                            None => continue,
                        }
                    }
                    (Some(_), _) => continue,
                };
                put_back(mount, &entry.path, &entry.temp, old.as_deref())?;
            }
        }
        remove_temps(mount, &self.files)?;
        check_there(mount, self.paths())?;
        let file = folder.join(JOURNAL);
        ryn_api::fs_temp::remove(&file).map_err(mac_error(&file))?;
        remove_if_empty(folder);
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Now {
    Missing,
    Digest(String),
    Other,
}

fn start(mount: &Path, backup: &Path, changes: &[FileChange]) -> Result<Journal, DeviceError> {
    for change in changes {
        if files::inside_root(mount, &change.path).is_none()
            || temp_path(mount, &change.temp).is_none()
        {
            return Err(outside(&change.path));
        }
    }
    let top = backup.parent().and_then(Path::parent).unwrap_or(backup);
    let mut entries = Vec::with_capacity(changes.len());
    for change in changes {
        let saved = match &change.old {
            Some(old) => {
                let copy = backup.join(&change.path);
                let folder = copy.parent().unwrap_or(backup);
                durable_folder(top, folder)?;
                ryn_api::fs_temp::replace(&copy, old).map_err(mac_error(&copy))?;
                ryn_api::fs_temp::sync_folder_checked(folder).map_err(mac_error(folder))?;
                Some(change.path.clone())
            }
            None => None,
        };
        entries.push(Entry {
            path: change.path.clone(),
            temp: change.temp.clone(),
            backup: saved,
            old: change.old.as_deref().map(digest_of),
            new: digest_of(&change.new),
        });
    }
    let journal = Journal {
        process: std::process::id(),
        device: identity::read_device_id(mount),
        mount: mount.to_string_lossy().into_owned(),
        files: entries,
        removal: None,
        held: BTreeMap::new(),
    };
    durable_folder(top, backup)?;
    let file = backup.join(JOURNAL);
    ryn_api::fs_temp::replace(&file, &journal.to_bytes()?).map_err(mac_error(&file))?;
    ryn_api::fs_temp::sync_folder_checked(backup).map_err(mac_error(backup))?;
    Ok(journal)
}

fn write_one(mount: &Path, change: &FileChange) -> Result<(), DeviceError> {
    let (Some(file), Some(temp)) = (
        files::inside_root(mount, &change.path),
        temp_path(mount, &change.temp),
    ) else {
        return Err(outside(&change.path));
    };
    files::write_through(&temp, &file, |out| out.write_all(&change.new))
}

fn undo(mount: &Path, backup: &Path, journal: &Journal, touched: &[FileChange]) {
    let mut whole = true;
    for (change, entry) in touched.iter().zip(&journal.files).rev() {
        let Some(file) = files::inside_root(mount, &change.path) else {
            whole = false;
            continue;
        };
        let as_before = match (current(&file), &entry.old) {
            (Ok(Now::Digest(digest)), Some(old)) => digest == *old,
            (Ok(Now::Missing), None) => true,
            _ => false,
        };
        if !as_before && put_back(mount, &change.path, &change.temp, change.old.as_deref()).is_err()
        {
            whole = false;
        }
    }
    if remove_temps(mount, &journal.files).is_err() {
        whole = false;
    }
    let whole = whole && check_there(mount, journal.paths()).is_ok();
    if whole && ryn_api::fs_temp::remove(&backup.join(JOURNAL)).is_ok() {
        remove_if_empty(backup);
    }
}

fn put_back(mount: &Path, path: &str, temp: &str, old: Option<&[u8]>) -> Result<(), DeviceError> {
    let (Some(file), Some(temp)) = (files::inside_root(mount, path), temp_path(mount, temp)) else {
        return Err(outside(path));
    };
    match old {
        Some(bytes) => files::write_through(&temp, &file, |out| out.write_all(bytes)),
        None => match ryn_api::fs_temp::remove(&file) {
            Ok(()) => Ok(()),
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(()),
            Err(e) => Err(write_error(&file)(e)),
        },
    }
}

fn remove_temps(mount: &Path, entries: &[Entry]) -> Result<(), DeviceError> {
    for entry in entries {
        let Some(temp) = temp_path(mount, &entry.temp) else {
            continue;
        };
        match fs::symlink_metadata(&temp) {
            Ok(meta) if !meta.is_dir() => {
                ryn_api::fs_temp::remove(&temp).map_err(write_error(&temp))?;
            }
            Ok(_) => {}
            Err(e) if e.kind() == io::ErrorKind::NotFound => {}
            Err(e) => return Err(read_error(&temp)(e)),
        }
    }
    Ok(())
}

/// The file itself can be a link that a crafted volume put there: a write removes it first
/// ([`files::new_temp_file`]).
fn temp_path(mount: &Path, temp: &str) -> Option<PathBuf> {
    if !files::stays_inside(temp) {
        return None;
    }
    if let Some((folder, _)) = temp.rsplit_once('/') {
        files::inside_root(mount, folder)?;
    }
    Some(mount.join(temp))
}

fn current(file: &Path) -> Result<Now, DeviceError> {
    let meta = match fs::symlink_metadata(file) {
        Ok(meta) => meta,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Now::Missing),
        Err(e) => return Err(read_error(file)(e)),
    };
    if !meta.is_file() {
        return Ok(Now::Other);
    }
    let mut handle = match crate::files::open_device_file(file) {
        Ok(handle) => handle,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Now::Missing),
        Err(e) if Fault::of_device_io(&e, Access::Read).is_some() => {
            return Err(read_error(file)(e));
        }
        Err(_) => return Ok(Now::Other),
    };
    let mut digest = Digest::new();
    let mut buffer = vec![0u8; 64 * 1024];
    loop {
        match handle.read(&mut buffer) {
            Ok(0) => break,
            Ok(n) => digest.update(&buffer[..n]),
            Err(e) if e.kind() == io::ErrorKind::Interrupted => {}
            Err(e) => return Err(read_error(file)(e)),
        }
    }
    Ok(Now::Digest(digest.finish()))
}

fn backup_bytes(path: &Path, digest: &str) -> Result<Option<Vec<u8>>, DeviceError> {
    match fs::read(path) {
        Ok(bytes) if digest_of(&bytes) == digest => Ok(Some(bytes)),
        Ok(_) => Ok(None),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(mac_error(path)(e)),
    }
}

/// `top` must exist: a folder that is gone is not made again.
fn durable_folder(top: &Path, dir: &Path) -> Result<(), DeviceError> {
    let levels = dir.strip_prefix(top).map_or(0, |r| r.components().count());
    ryn_api::fs_temp::make_folders(dir, levels).map_err(mac_error(dir))?;
    let mut at = dir;
    loop {
        ryn_api::fs_temp::sync_folder_checked(at).map_err(mac_error(at))?;
        if at == top {
            break;
        }
        match at.parent() {
            Some(parent) => at = parent,
            None => break,
        }
    }
    Ok(())
}

fn remove_if_empty(folder: &Path) {
    if fs::remove_dir(folder).is_ok()
        && let Some(parent) = folder.parent()
    {
        ryn_api::fs_temp::sync_folder(parent);
    }
}

fn outside(path: &str) -> DeviceError {
    DeviceError::Invalid(format!(
        // Not UI text: an error for developers: the app writes only safe paths on the device.
        "`{path}` is not a path inside the e-reader"
    ))
}

fn digest_of(bytes: &[u8]) -> String {
    let mut digest = Digest::new();
    digest.update(bytes);
    digest.finish()
}

/// It needs no protection against a crafted file: a match only puts the backup back, or removes a
/// file beside a book that the user removed.
struct Digest {
    hash: ryn_hash::Fnv1a64,
    length: u64,
}

impl Digest {
    fn new() -> Digest {
        Digest {
            hash: ryn_hash::Fnv1a64::new(),
            length: 0,
        }
    }

    fn update(&mut self, bytes: &[u8]) {
        self.hash.write(bytes);
        self.length += bytes.len() as u64;
    }

    fn finish(&self) -> String {
        format!("{}:{:016x}", self.length, self.hash.finish())
    }
}

#[cfg(test)]
#[path = "journal_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "journal_removal_tests.rs"]
mod removal_tests;

#[cfg(test)]
#[path = "journal_removal_keeps_later_files_tests.rs"]
mod removal_keeps_later_files_tests;
