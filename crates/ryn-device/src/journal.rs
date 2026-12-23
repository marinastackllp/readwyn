//! A write of several files of an e-reader as one step. After a stop in the middle (an
//! error, a kill, a power loss, an e-reader that left), each file is as before the write,
//! or every file is as after it (`docs/devices/kindle.md`, "A sync that stops").
//!
//! 1. The old content of each file goes to the backup folder of the write on the Mac,
//!    durably.
//! 2. The journal [`JOURNAL`] goes beside the backups, durably. It names the e-reader, and
//!    for each file: its path, its temporary file, its backup, and the digests of its old
//!    and its new content.
//! 3. Each file goes to the e-reader through its temporary file and a rename
//!    ([`files::write_through`]). The caller then reads it back.
//! 4. The journal goes, durably.
//!
//! If a write or a read back fails, each file that the write changed gets its old content
//! back, and the answer is the error of the write. If the process stops, the journal stays:
//! the next start of the app or the next sync of the e-reader finds it ([`recover`]).
//!
//! The journal is on the Mac, beside the backups that it names, and not on the e-reader:
//! only the Mac that keeps the backups can put the old files back, and the e-reader gets no
//! extra file. A Kobo keeps its database in one SQLite transaction; a write of several
//! files of any e-reader can use this module.
//!
//! A removal of a book and the files beside it is one step too ([`remove_files`]). The
//! journal of a removal names the files, with the digest of each. The book file goes first:
//! it is the point after which the removal counts as done. If the process stops after it,
//! [`recover`] removes the files beside the book that hold the same content as before the
//! removal. A file that is new or changed since then stays: the e-reader can keep the
//! highlights of a later book of the same name in the same folder (`Dune.sdr` for
//! `Dune.mobi` and `Dune.azw3`). If the book is still there, the removal did not begin, and
//! only the journal goes.

use std::collections::BTreeMap;
use std::fs;
use std::io::{self, Read as _, Write as _};
use std::path::{Path, PathBuf};

use ryn_api::fault::Fault;
use serde_json::{Value, json};

use crate::{DeviceError, files, identity, io_error, mac_error};

/// The name of the journal in the backup folder of a write.
pub const JOURNAL: &str = "sync-journal.json";

/// The deepest folder under a backup folder that [`tidy`] enters. A backup keeps the path
/// of each file on the e-reader: `documents/` or `.kobo/`, one or two folders deep.
const MAX_TIDY_DEPTH: usize = 16;

/// One file that a write changes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileChange {
    /// The file, relative to the mount of the e-reader, with `/` between the parts.
    pub path: String,
    /// The temporary file of the write, relative to the mount, beside `path`.
    pub temp: String,
    /// The content before the write; `None` if the file is new.
    pub old: Option<Vec<u8>>,
    pub new: Vec<u8>,
}

/// The temporary file of a write of `path` (relative to the mount): `.<name>.partial` in
/// the folder of the file.
pub fn temp_of(path: &str) -> String {
    match path.rsplit_once('/') {
        Some((folder, name)) => format!("{folder}/.{name}.partial"),
        None => format!(".{path}.partial"),
    }
}

/// Writes `changes` to the e-reader at `mount` as one step. `backup` is the new backup
/// folder of the write (`<backups>/<time>-kindle`); its parent folder is made if it is
/// missing, the folder above that never. If the backup does not start, the folder goes.
/// `check(i, change)` reads back the file of `changes[i]` after its write.
///
/// If a write or a check fails, each file of the changes so far gets its old content back,
/// with its temporary file removed, and the answer is that error. If the old content cannot
/// go back (the e-reader left), the journal stays for [`recover`].
pub fn write_files<E: From<DeviceError>>(
    mount: &Path,
    backup: &Path,
    changes: &[FileChange],
    mut check: impl FnMut(usize, &FileChange) -> Result<(), E>,
) -> Result<(), E> {
    if changes.is_empty() {
        return Ok(());
    }
    // A backup that does not start (a full disk, a sync that fails) wrote nothing to the
    // e-reader: its folder goes, because a folder without the whole backup would count as
    // one of the backups that the prune keeps. The caller gives a new folder
    // (`crate::backups::new_backup_folder`).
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
    // Every file is written and checked. If the journal does not go, the next start finds
    // every file as after the write and only removes the journal.
    let file = backup.join(JOURNAL);
    if ryn_api::fs_temp::remove(&file).is_ok() {
        remove_if_empty(backup);
    }
    Ok(())
}

/// Saves the backups of `changes` and the journal in `backup`, durably, as the first part
/// of [`write_files`] does. A caller that writes the files itself uses it, and a test uses
/// it to stand for a write that stopped.
pub fn begin(mount: &Path, backup: &Path, changes: &[FileChange]) -> Result<(), DeviceError> {
    start(mount, backup, changes).map(|_| ())
}

/// Finishes each write to the e-reader at `mount` that stopped in the middle: a journal in
/// a folder of `backup_root` that names this e-reader. If every file of the write is as
/// after it, only the journal goes. Else each file that holds the new content gets its old
/// content back from the backup; a file that holds other content (the e-reader or another
/// computer changed it later) stays as it is. The temporary files of the write go, then the
/// journal, durably. A stopped removal ends in the same way ([`remove_files`]): a file beside
/// the book that is new or changed since the removal began stays.
///
/// The journal of a write that runs (in another process, or in this process while it
/// writes to the e-reader) stays. An error leaves the journal for the next try.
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
    // The newest write first: a later write changed the files after an earlier one.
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
        if !ours || journal.busy(mount) {
            continue;
        }
        let folder = file.parent().unwrap_or(backup_root);
        journal.finish(mount, folder)?;
    }
    Ok(())
}

/// One removal of a book from an e-reader. Each path is relative to the mount, with `/`
/// between the parts (`docs/devices/kindle.md`, "Removing a book from the device").
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Removal {
    /// The book file. It goes first: when it is gone, the removal counts as done.
    pub book: String,
    /// The files and the folders beside the book, for example the `.mbp` file and the
    /// `.sdr` folder of a Kindle book. They go after the book.
    pub beside: Vec<String>,
    /// The folders of the book that go after the files if they are empty, the deepest
    /// first.
    pub folders: Vec<String>,
}

/// Removes the book of `removal` and the files beside it from the e-reader at `mount` as
/// one step: after a stop, the e-reader holds every file, or none of them.
///
/// 1. With `backup_root`, the journal of the removal goes to a new folder of
///    `backup_root`, durably. The folder above `backup_root` is never made.
/// 2. The book goes, and its folder is synced. From then on, the removal counts as done.
/// 3. The files beside the book go, then the empty folders of the book. Each folder that
///    changed is synced.
/// 4. The journal goes.
///
/// If a path leaves the e-reader, nothing goes. If the book does not go, the journal
/// goes, and the answer is the error: nothing changed. If a later step fails, the answer
/// is its error, and the journal stays: the next start of the app or the next step on the
/// e-reader removes the rest that did not change since then ([`recover`]).
pub fn remove_files(
    mount: &Path,
    backup_root: Option<&Path>,
    removal: &Removal,
) -> Result<(), DeviceError> {
    let book = removal_path(mount, &removal.book).ok_or_else(|| outside(&removal.book))?;
    if let Some(path) = removal
        .beside
        .iter()
        .chain(&removal.folders)
        .find(|path| removal_path(mount, path).is_none())
    {
        return Err(outside(path));
    }
    let folder = match backup_root {
        Some(root) => Some(begin_removal(mount, root, removal)?),
        None => None,
    };
    let end = |folder: Option<&Path>| {
        if let Some(folder) = folder
            && ryn_api::fs_temp::remove(&folder.join(JOURNAL)).is_ok()
        {
            remove_if_empty(folder);
        }
    };
    if let Err(error) = fs::remove_file(&book)
        && !is_missing(&book)
    {
        // The book is there: nothing changed on the e-reader.
        end(folder.as_deref());
        return Err(io_error(&book)(error));
    }
    // The removal of the book reaches the disk before a file beside it goes. If the sync
    // fails, the journal stays: the next start finds the book there or gone.
    if let Some(parent) = book.parent() {
        ryn_api::fs_temp::sync_folder_checked(parent).map_err(io_error(parent))?;
    }
    removal.remove_rest(mount, None)?;
    end(folder.as_deref());
    Ok(())
}

/// Saves the journal of `removal` in a new folder of `backup_root`, durably, as the first
/// step of [`remove_files`] does, and gives the folder. The journal holds the digest of each
/// file beside the book: a file that the disk cannot read is the error, before the journal.
/// A test uses it to stand for a removal that stopped.
pub fn begin_removal(
    mount: &Path,
    backup_root: &Path,
    removal: &Removal,
) -> Result<PathBuf, DeviceError> {
    let held = removal.held(mount)?;
    let folder = removal_folder(backup_root);
    let journal = Journal {
        process: std::process::id(),
        device: identity::read_device_id(mount),
        mount: mount.to_string_lossy().into_owned(),
        files: Vec::new(),
        removal: Some(removal.clone()),
        held,
    };
    // The app folder: the top of the folders that a journal makes. It is never made again.
    let top = backup_root.parent().unwrap_or(backup_root);
    durable_folder(top, &folder)?;
    let file = folder.join(JOURNAL);
    ryn_api::fs_temp::replace(&file, &journal.to_bytes()?).map_err(mac_error(&file))?;
    ryn_api::fs_temp::sync_folder_checked(&folder).map_err(mac_error(&folder))?;
    Ok(folder)
}

/// A new folder name under `backup_root` for the journal of a removal:
/// `removal-<milliseconds>-<process>-<n>`. A name that is there already is not used.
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

    /// The digest of each file beside the book and in the folders beside it, by its path
    /// relative to the mount. A path that is no regular file has none.
    fn held(&self, mount: &Path) -> Result<BTreeMap<String, String>, DeviceError> {
        let mut held = BTreeMap::new();
        for path in &self.beside {
            if let Some(side) = removal_path(mount, path) {
                hold(&side, path, &mut held)?;
            }
        }
        Ok(held)
    }

    /// The part of [`recover`] for a removal: if the book is gone, the rest that is as
    /// `held` gives it goes. If the book is there, the removal did not begin, and nothing
    /// goes.
    fn finish(&self, mount: &Path, held: &BTreeMap<String, String>) -> Result<(), DeviceError> {
        let Some(book) = removal_path(mount, &self.book) else {
            return Ok(());
        };
        match fs::symlink_metadata(&book) {
            Ok(_) => Ok(()),
            Err(e) if e.kind() == io::ErrorKind::NotFound => self.remove_rest(mount, Some(held)),
            Err(e) => Err(io_error(&book)(e)),
        }
    }

    /// Removes the files beside the book, then the folders of the book that are empty,
    /// then syncs each folder that changed. A file that is gone already counts as removed.
    /// A folder beside the book goes with its content; a link goes itself, never what it
    /// points at. With `held` (the digests of [`Removal::held`] when the removal began),
    /// only the files that still have their digest go, and a folder goes only if it is
    /// empty then.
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
            if !empty || fs::remove_dir(&dir).is_err() {
                break;
            }
            if let Some(parent) = dir.parent() {
                changed.push(parent.to_owned());
            }
        }
        changed.dedup();
        for folder in changed.iter().filter(|f| f.is_dir()) {
            ryn_api::fs_temp::sync_folder_checked(folder).map_err(io_error(folder))?;
        }
        Ok(())
    }
}

/// Adds the digest of the file `side` at the path `path` to `held`, and of each file in it
/// if it is a folder. A link is no folder and no file.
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

/// The entries of the folder `dir` at the path `path`, each with its path. A folder that
/// does not read is the error.
fn entries_of(dir: &Path, path: &str) -> Result<Vec<(PathBuf, String)>, DeviceError> {
    fs::read_dir(dir)
        .map_err(io_error(dir))?
        .map(|entry| {
            let entry = entry.map_err(io_error(dir))?;
            let name = entry.file_name();
            Ok((entry.path(), format!("{path}/{}", name.to_string_lossy())))
        })
        .collect()
}

/// The part of [`Removal::remove_rest`] for the file or the folder `side` at the path
/// `path`. Each folder that loses an entry goes to `changed`.
fn remove_beside(
    side: &Path,
    path: &str,
    held: Option<&BTreeMap<String, String>>,
    changed: &mut Vec<PathBuf>,
) -> Result<(), DeviceError> {
    let meta = match fs::symlink_metadata(side) {
        Ok(meta) => meta,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(()),
        Err(e) => return Err(io_error(side)(e)),
    };
    let removed = match held {
        None if meta.is_dir() => fs::remove_dir_all(side),
        Some(_) if meta.is_dir() => {
            for (file, path) in entries_of(side, path)? {
                remove_beside(&file, &path, held, changed)?;
            }
            if !entries_of(side, path)?.is_empty() {
                return Ok(());
            }
            fs::remove_dir(side)
        }
        Some(held) if meta.is_file() => {
            let same = matches!(
                (current(side)?, held.get(path)),
                (Now::Digest(now), Some(then)) if now == *then
            );
            if !same {
                return Ok(());
            }
            fs::remove_file(side)
        }
        _ => fs::remove_file(side),
    };
    if let Err(error) = removed
        && !is_missing(side)
    {
        return Err(io_error(side)(error));
    }
    if let Some(parent) = side.parent() {
        changed.push(parent.to_owned());
    }
    Ok(())
}

/// The file or folder `relative` under `mount` for a removal, if `relative` stays inside
/// the mount and no folder above it on the e-reader is a symbolic link. The last part can
/// be a link: the removal takes the link itself.
fn removal_path(mount: &Path, relative: &str) -> Option<PathBuf> {
    if !files::stays_inside(relative) {
        return None;
    }
    if let Some((folder, _)) = relative.rsplit_once('/') {
        files::inside_root(mount, folder)?;
    }
    Some(mount.join(relative))
}

/// True if nothing is at `path`.
fn is_missing(path: &Path) -> bool {
    matches!(fs::symlink_metadata(path), Err(e) if e.kind() == io::ErrorKind::NotFound)
}

/// The age under which the tidy keeps an empty folder: a backup that another copy of the
/// app (or its background server) starts now has an empty folder for a moment.
const TIDY_AGE: std::time::Duration = std::time::Duration::from_secs(10 * 60);

/// Removes what a stopped write left in `backup_root`: the temporary files of a process
/// that no longer runs (`ryn_api::fs_temp::sweep`), and each folder in it that is then
/// empty and older than [`TIDY_AGE`]. A backup folder without a file is no backup.
/// `backup_root` itself stays, also if it is empty: another copy of the app can start a
/// backup in it at this time. The start of the app calls it, after [`recover`].
pub fn tidy(backup_root: &Path) {
    tidy_older_than(backup_root, TIDY_AGE);
}

/// [`tidy`], which keeps an empty folder younger than `age`.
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
    // The age before the tidy changes the folder: a removal in it makes it young.
    let old = older_than(folder, age);
    if let Ok(entries) = fs::read_dir(folder) {
        for entry in entries.flatten() {
            // `DirEntry::file_type` does not follow a symbolic link.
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

/// True if the folder `folder` changed `age` or more ago. A time that does not read (a
/// clock that jumped back, a file system without times) counts as old.
fn older_than(folder: &Path, age: std::time::Duration) -> bool {
    fs::symlink_metadata(folder)
        .and_then(|m| m.modified())
        .ok()
        .and_then(|modified| modified.elapsed().ok())
        .is_none_or(|elapsed| elapsed >= age)
}

/// The record of one file in the journal.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Entry {
    path: String,
    temp: String,
    /// The backup of the old file, relative to the backup folder; `None` if the file is new.
    backup: Option<String>,
    /// The digest of the old content ([`digest_of`]); `None` if the file is new.
    old: Option<String>,
    new: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Journal {
    /// The process that writes.
    process: u32,
    /// The ID of the e-reader (`.readwyn/device-id`), if it has one.
    device: Option<String>,
    /// The mount of the e-reader at the write: it names an e-reader without an ID.
    mount: String,
    files: Vec<Entry>,
    /// The removal of a book, for the journal of a removal ([`remove_files`]).
    removal: Option<Removal>,
    /// The digest of each file beside the book when the removal began ([`Removal::held`]).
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
            // A file without a digest stays: a journal without this field removes no file.
            held: value
                .get("held")
                .and_then(Value::as_object)
                .into_iter()
                .flatten()
                .filter_map(|(path, digest)| Some((path.clone(), text(digest)?)))
                .collect(),
        })
    }

    /// True if the write of this journal still runs: in another process that runs, or in
    /// this process while it writes to the e-reader at `mount`.
    fn busy(&self, mount: &Path) -> bool {
        if self.process == std::process::id() {
            crate::facts::is_writing(mount)
        } else {
            ryn_api::fs_temp::process_runs(self.process)
        }
    }

    /// The part of [`recover`] for this journal, in the backup folder `folder`.
    fn finish(&self, mount: &Path, folder: &Path) -> Result<(), DeviceError> {
        if let Some(removal) = &self.removal {
            removal.finish(mount, &self.held)?;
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
                            // The backup is gone or damaged: the file cannot go back.
                            None => continue,
                        }
                    }
                    (Some(_), _) => continue,
                };
                put_back(mount, &entry.path, &entry.temp, old.as_deref())?;
            }
        }
        remove_temps(mount, &self.files)?;
        let file = folder.join(JOURNAL);
        ryn_api::fs_temp::remove(&file).map_err(mac_error(&file))?;
        remove_if_empty(folder);
        Ok(())
    }
}

/// What a file of the e-reader holds now.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Now {
    Missing,
    /// A regular file with this digest ([`digest_of`]).
    Digest(String),
    /// A folder, a symbolic link, or another file that is not a regular file.
    Other,
}

/// The first part of [`write_files`]: the backups and the journal, durably.
fn start(mount: &Path, backup: &Path, changes: &[FileChange]) -> Result<Journal, DeviceError> {
    for change in changes {
        if files::inside_root(mount, &change.path).is_none()
            || temp_path(mount, &change.temp).is_none()
        {
            return Err(outside(&change.path));
        }
    }
    // The app folder: the top of the folders that a backup makes. It is never made again.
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

/// Writes the new content of `change` to the e-reader through its temporary file.
fn write_one(mount: &Path, change: &FileChange) -> Result<(), DeviceError> {
    let (Some(file), Some(temp)) = (
        files::inside_root(mount, &change.path),
        temp_path(mount, &change.temp),
    ) else {
        return Err(outside(&change.path));
    };
    files::write_through(&temp, &file, |out| out.write_all(&change.new))
}

/// The part of [`write_files`] after an error: the files of `touched` that do not hold
/// their old content get it back, and the temporary files go. If all of it works, the
/// journal goes; else it stays for [`recover`].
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
    if whole && ryn_api::fs_temp::remove(&backup.join(JOURNAL)).is_ok() {
        remove_if_empty(backup);
    }
}

/// Puts the old content `old` back in the file `path` of the e-reader, through the
/// temporary file `temp`. `None` removes the file: it is new.
fn put_back(mount: &Path, path: &str, temp: &str, old: Option<&[u8]>) -> Result<(), DeviceError> {
    let (Some(file), Some(temp)) = (files::inside_root(mount, path), temp_path(mount, temp)) else {
        return Err(outside(path));
    };
    match old {
        Some(bytes) => files::write_through(&temp, &file, |out| out.write_all(bytes)),
        None => match ryn_api::fs_temp::remove(&file) {
            Ok(()) => Ok(()),
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(()),
            Err(e) => Err(io_error(&file)(e)),
        },
    }
}

/// Removes the temporary files of `entries` from the e-reader, durably. A folder in the
/// place of a temporary file is not one: it stays.
fn remove_temps(mount: &Path, entries: &[Entry]) -> Result<(), DeviceError> {
    for entry in entries {
        let Some(temp) = temp_path(mount, &entry.temp) else {
            continue;
        };
        match fs::symlink_metadata(&temp) {
            Ok(meta) if !meta.is_dir() => {
                ryn_api::fs_temp::remove(&temp).map_err(io_error(&temp))?;
            }
            Ok(_) => {}
            Err(e) if e.kind() == io::ErrorKind::NotFound => {}
            Err(e) => return Err(io_error(&temp)(e)),
        }
    }
    Ok(())
}

/// The temporary file `temp` under `mount`, if it stays inside the mount and its folder on
/// the e-reader is no symbolic link. The file itself can be a link that a crafted volume
/// put there: a write removes it first ([`files::new_temp_file`]).
fn temp_path(mount: &Path, temp: &str) -> Option<PathBuf> {
    if !files::stays_inside(temp) {
        return None;
    }
    if let Some((folder, _)) = temp.rsplit_once('/') {
        files::inside_root(mount, folder)?;
    }
    Some(mount.join(temp))
}

/// What the file `file` of the e-reader holds now. A fault of the disk is an error.
fn current(file: &Path) -> Result<Now, DeviceError> {
    let meta = match fs::symlink_metadata(file) {
        Ok(meta) => meta,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Now::Missing),
        Err(e) => return Err(io_error(file)(e)),
    };
    if !meta.is_file() {
        return Ok(Now::Other);
    }
    // The open never follows a link and never waits for the writer of a FIFO, and the type
    // is checked again on the open file (`crate::files::open_device_file`).
    let mut handle = match crate::files::open_device_file(file) {
        Ok(handle) => handle,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Now::Missing),
        Err(e) if Fault::of_device_io(&e).is_some() => return Err(io_error(file)(e)),
        Err(_) => return Ok(Now::Other),
    };
    let mut digest = Digest::new();
    let mut buffer = vec![0u8; 64 * 1024];
    loop {
        match handle.read(&mut buffer) {
            Ok(0) => break,
            Ok(n) => digest.update(&buffer[..n]),
            Err(e) if e.kind() == io::ErrorKind::Interrupted => {}
            Err(e) => return Err(io_error(file)(e)),
        }
    }
    Ok(Now::Digest(digest.finish()))
}

/// The bytes of the backup `path` if they have the digest `digest`; `None` if the backup
/// is gone or other bytes. A fault of the disk of the Mac is an error.
fn backup_bytes(path: &Path, digest: &str) -> Result<Option<Vec<u8>>, DeviceError> {
    match fs::read(path) {
        Ok(bytes) if digest_of(&bytes) == digest => Ok(Some(bytes)),
        Ok(_) => Ok(None),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(mac_error(path)(e)),
    }
}

/// Makes the folder `dir` and the missing folders between it and `top`, then syncs each
/// folder from `dir` up to `top`, so that the new names stay after a power loss. `top`
/// must exist: a folder that is gone is not made again (`ryn_api::fs_temp::make_folders`).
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

/// Removes `folder` if it is empty, and syncs its parent.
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

/// The digest of `bytes` ([`Digest`]).
fn digest_of(bytes: &[u8]) -> String {
    let mut digest = Digest::new();
    digest.update(bytes);
    digest.finish()
}

/// The length and the 64-bit FNV-1a hash of a content, as `<length>:<hash in hex>`. It
/// tells the old content, the new content, and another content of a file apart. It needs
/// no protection against a crafted file: a match only puts the backup back, or removes a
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
