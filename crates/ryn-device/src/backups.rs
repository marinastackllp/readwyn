use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use parking_lot::Mutex;

use crate::journal::{FileChange, temp_of};
use crate::{DeviceError, io_error, mac_error};

/// The number of backups of each e-reader that stay in the backup folder: the newest 20 of
/// each kind of e-reader and each device. A backup is only needed if a write went wrong,
/// and a write that goes wrong shows at once. Without a limit, each sync with a device
/// change would take the size of the database on the Mac for good (`docs/security.md`).
/// The limit counts each device on its own, so the syncs of one e-reader never push out
/// the backups of another.
pub const KEEP_BACKUPS: usize = 20;

/// The parts of the name of a backup folder: `2026-10-03T20-19-47Z-kindle.1a2b3c4d`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BackupName<'a> {
    /// The time of the write: `2026-10-03T20-19-47Z`.
    pub time: &'a str,
    /// The kind of e-reader: empty for a Kobo, `-kindle` for a Kindle, `-tolino` for an
    /// Android Tolino.
    pub kind: &'a str,
    /// The first 8 hexadecimal digits of the ID of the device (`.readwyn/device-id`), if
    /// the writer knew it ([`device_suffix`]).
    pub device: Option<&'a str>,
}

/// The length of the time of a backup name: `2026-10-03T20-19-47Z`.
const TIME_LEN: usize = ryn_api::BACKUP_TIME_LEN;

/// The length of the device part of a backup name, without its dot.
const DEVICE_LEN: usize = ryn_api::BACKUP_DEVICE_LEN;

/// The kind and the device of the suffix `suffix` of a backup name: `-kindle.1a2b3c4d` gives
/// `-kindle` and `1a2b3c4d`.
fn split_suffix(suffix: &str) -> (&str, Option<&str>) {
    match suffix.rsplit_once('.') {
        Some((kind, device))
            if device.len() == DEVICE_LEN
                && device
                    .bytes()
                    .all(|c| c.is_ascii_digit() || (b'a'..=b'f').contains(&c)) =>
        {
            (kind, Some(device))
        }
        _ => (suffix, None),
    }
}

/// The parts of `name` if it is the name of a backup folder: the time of the write as
/// `2026-10-03T20-19-47Z`, then the kind of e-reader, then the device if the writer knew
/// it ([`device_suffix`]).
pub fn parse_backup_name(name: &str) -> Option<BackupName<'_>> {
    let time = name.get(..TIME_LEN)?;
    let rest = name.get(TIME_LEN..)?;
    let time_form = time.bytes().enumerate().all(|(i, c)| match i {
        4 | 7 | 13 | 16 => c == b'-',
        10 => c == b'T',
        19 => c == b'Z',
        _ => c.is_ascii_digit(),
    });
    if !time_form {
        return None;
    }
    let (kind, device) = split_suffix(rest);
    Some(BackupName { time, kind, device })
}

/// The suffix of the name of a backup of a device of the kind `kind` (empty for a Kobo,
/// `-kindle` for a Kindle) with the ID `device` (`.readwyn/device-id`): the kind, a dot,
/// and the first 8 hexadecimal digits of the ID in lowercase: `-kindle.1a2b3c4d`. Without
/// an ID, the kind alone: the backup counts with the backups of no known device. The device
/// part is [`ryn_api::backup_device`], which the app uses to find the e-reader of a backup.
/// The Kobo writes of `crates/ryn-kobo` (`KoboDevice::backup_suffix`), the Kindle writes,
/// and the write-back through another Mac (`DeviceCopy::write_backup` of the client) give
/// the device.
pub fn device_suffix(kind: &str, device: Option<&str>) -> String {
    match device.and_then(ryn_api::backup_device) {
        Some(short) => format!("{kind}.{short}"),
        None => kind.to_owned(),
    }
}

/// The backup folders that the restores of this process put back now
/// ([`keep_during_restore`]).
static RESTORING: Mutex<Vec<PathBuf>> = Mutex::new(Vec::new());

/// A restore of a backup: the backup stays until the guard drops ([`keep_during_restore`]).
#[must_use = "the prune can remove the backup when the guard drops"]
pub struct RestoreGuard {
    folder: PathBuf,
}

/// Keeps the backup folder `folder` from each prune of this process until the guard drops.
/// A restore holds the guard until the e-reader has the files of the backup. The restore
/// makes a new backup of what it replaces, and the write-back to an MTP device makes one
/// more, and each prunes the backups: without the guard, a restore of the oldest backup
/// removes it, and a restore that fails after that loses it for good. After the restore, the
/// device can have more than [`KEEP_BACKUPS`] backups until its next write.
pub fn keep_during_restore(folder: &Path) -> RestoreGuard {
    RESTORING.lock().push(folder.to_owned());
    RestoreGuard {
        folder: folder.to_owned(),
    }
}

impl Drop for RestoreGuard {
    fn drop(&mut self) {
        let mut restoring = RESTORING.lock();
        if let Some(at) = restoring.iter().position(|f| *f == self.folder) {
            restoring.swap_remove(at);
        }
    }
}

/// Removes the oldest backup folders of one kind under `backup_root`, so that the newest
/// [`KEEP_BACKUPS`] of each device stay. A backup folder is named by the time of its write,
/// the kind, and the device ([`parse_backup_name`]); the times have one width, so their
/// order is the order of time. `suffix` gives the kind ([`device_suffix`]): the prune takes
/// the backups of every device of that kind, and the backups of no known device count as
/// one more device. `keep`, the folder of the write that runs, always stays, and so does a
/// backup that a restore reads ([`keep_during_restore`]). Other entries of the folder stay
/// too. A folder that cannot be removed stays; the next write tries again.
///
/// After a removal, `backup_root` is synced, so that a power loss does not bring a removed
/// backup back (`docs/storage.md`, "Faults of the computer"). The answer is the error of
/// that sync.
pub fn prune_backups(backup_root: &Path, suffix: &str, keep: &Path) -> io::Result<()> {
    let Ok(entries) = fs::read_dir(backup_root) else {
        return Ok(());
    };
    let (kind, _) = split_suffix(suffix);
    // The backups of each device, with the times of their names.
    let mut by_device: BTreeMap<Option<String>, Vec<(String, PathBuf)>> = BTreeMap::new();
    for entry in entries.filter_map(|e| e.ok()) {
        if !entry.file_type().is_ok_and(|t| t.is_dir()) {
            continue;
        }
        let name = entry.file_name().to_string_lossy().into_owned();
        let Some(parsed) = parse_backup_name(&name).filter(|p| p.kind == kind) else {
            continue;
        };
        let device = parsed.device.map(str::to_owned);
        let time = parsed.time.to_owned();
        let folder = entry.path();
        // A backup folder without a file (also one with only empty folders) is no backup:
        // it does not count, so it never pushes a whole backup out. The start removes it
        // when it is old (`crate::journal::tidy`).
        if holds_a_file(&folder, 0) {
            by_device.entry(device).or_default().push((time, folder));
        }
    }
    let mut removed = false;
    for mut folders in by_device.into_values() {
        folders.sort();
        let excess = folders.len().saturating_sub(KEEP_BACKUPS);
        for (_, folder) in folders.into_iter().take(excess) {
            if folder != keep && !RESTORING.lock().contains(&folder) {
                let _ = fs::remove_dir_all(&folder);
                removed = true;
            }
        }
    }
    if removed {
        ryn_api::fs_temp::sync_folder_checked(backup_root)?;
    }
    Ok(())
}

/// The folder of a backup at the time `at` under `backup_root`: the time as
/// `2026-10-03T20-19-47Z`, then `suffix` ([`device_suffix`]: empty for a Kobo, `-kindle`
/// for a Kindle, with the device if the writer knows it), the name that
/// [`parse_backup_name`] takes.
pub fn backup_name(backup_root: &Path, at: ryn_api::Timestamp, suffix: &str) -> PathBuf {
    let time = crate::modified_text(at).replace(':', "-");
    backup_root.join(format!("{time}{suffix}"))
}

/// The most seconds after its time that a backup takes for a name of its own.
const BACKUP_NAME_TRIES: i64 = 60;

/// A new folder for one backup under `backup_root`: the time `at` as
/// `2026-10-03T20-19-47Z`, then `suffix` ([`parse_backup_name`]). The name holds whole
/// seconds, so a second backup in the same second (a second copy of the app, a second
/// e-reader) takes the next free second: each backup has its own folder, and the names
/// keep the order of time. `backup_root` comes from `ryn_api::fs_temp::make_folders`, so
/// a gone app folder is never made again. The caller syncs `backup_root`.
pub fn new_backup_folder(
    backup_root: &Path,
    at: ryn_api::Timestamp,
    suffix: &str,
) -> io::Result<PathBuf> {
    ryn_api::fs_temp::make_folders(backup_root, 1)?;
    for step in 0..BACKUP_NAME_TRIES {
        let folder = backup_name(backup_root, ryn_api::Timestamp(at.0 + step * 1000), suffix);
        match fs::create_dir(&folder) {
            Ok(()) => return Ok(folder),
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(e),
        }
    }
    Err(io::Error::from(io::ErrorKind::AlreadyExists))
}

/// A new staging folder for the files of one backup under `backup_root`: a temporary name
/// of this process (`ryn_api::fs_temp::temporary_name`), so the prune never counts it, and
/// the start removes it if the process stopped (`ryn_api::fs_temp::sweep_folders`). The
/// files go into it, then [`publish_backup`] gives it its time name in one rename: a stop
/// never leaves a backup with a part of its files under a time name. `backup_root` comes
/// from `ryn_api::fs_temp::make_folders`, so a gone app folder is never made again.
pub fn new_staging_folder(backup_root: &Path) -> io::Result<PathBuf> {
    ryn_api::fs_temp::make_folders(backup_root, 1)?;
    let staging = backup_root.join(ryn_api::fs_temp::temporary_name("backup"));
    fs::create_dir(&staging)?;
    Ok(staging)
}

/// Gives the staging folder `staging` ([`new_staging_folder`]), whose files are durable,
/// the name of a backup at the time `at` with `suffix`, in one rename that never replaces
/// an entry, and syncs `backup_root`. A name that is taken (a second backup in the same
/// second) gives the next free second, as [`new_backup_folder`] does. The answer is the
/// folder of the backup. If the sync after the rename fails, the backup stays under its
/// time name, and the error is the answer.
pub fn publish_backup(
    backup_root: &Path,
    staging: &Path,
    at: ryn_api::Timestamp,
    suffix: &str,
) -> io::Result<PathBuf> {
    ryn_api::fs_temp::sync_folder_checked(staging)?;
    for step in 0..BACKUP_NAME_TRIES {
        let folder = backup_name(backup_root, ryn_api::Timestamp(at.0 + step * 1000), suffix);
        // The rename never replaces an entry, also not an empty folder of another backup
        // (`ryn_api::fs_retry::rename_new`): a taken name takes the next second.
        match ryn_api::fs_retry::rename_new(staging, &folder) {
            Ok(()) => {
                ryn_api::fs_temp::sync_folder_checked(backup_root)?;
                return Ok(folder);
            }
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(e),
        }
    }
    Err(io::Error::from(io::ErrorKind::AlreadyExists))
}

/// True if `folder` holds a regular file, at most [`MAX_BACKUP_DEPTH`] folders down. A
/// backup folder without a file is no backup ([`prune_backups`]).
fn holds_a_file(folder: &Path, depth: usize) -> bool {
    if depth > MAX_BACKUP_DEPTH {
        return false;
    }
    let Ok(entries) = fs::read_dir(folder) else {
        return false;
    };
    entries.flatten().any(|entry| match entry.file_type() {
        // `DirEntry::file_type` does not follow a link.
        Ok(t) if t.is_file() => true,
        Ok(t) if t.is_dir() => holds_a_file(&entry.path(), depth + 1),
        _ => false,
    })
}

/// The most folders down that [`holds_a_file`] looks: the folders of a sidecar of a Kindle
/// (`documents/<book>.sdr/`) and some more.
const MAX_BACKUP_DEPTH: usize = 16;

/// One backup under the backup folder of the app ([`list_backups`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Backup {
    /// The folder of the backup.
    pub folder: PathBuf,
    /// The name of the folder: `2026-10-03T20-19-47Z-kindle.1a2b3c4d`.
    pub name: String,
    /// The kind of e-reader ([`BackupName::kind`]).
    pub kind: String,
    /// The first 8 hexadecimal digits of the ID of the device, if the name gives them.
    pub device: Option<String>,
    /// The time of the write: `2026-10-03T20-19-47Z`.
    pub time: String,
    /// The files of the backup, relative to its folder, with `/` between the parts, in
    /// byte order: the paths of the files on the e-reader, or the database of a Kobo and its
    /// `-wal` file (`ryn_kobo::files::DATABASE_NAME`).
    pub files: Vec<String>,
}

/// The backups under `backup_root`, the newest first. A folder without a file is no
/// backup, and the journal of a write (`crate::journal::JOURNAL`) is no file of a backup.
/// A symbolic link is no file. A backup folder that does not read is an error, not a backup
/// without files. A missing `backup_root` has no backups.
pub fn list_backups(backup_root: &Path) -> io::Result<Vec<Backup>> {
    let entries = match fs::read_dir(backup_root) {
        Ok(entries) => entries,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(e),
    };
    let mut backups = Vec::new();
    for entry in entries {
        let entry = entry?;
        if !entry.file_type()?.is_dir() {
            continue;
        }
        let name = entry.file_name().to_string_lossy().into_owned();
        let Some(parsed) = parse_backup_name(&name) else {
            continue;
        };
        let mut files = Vec::new();
        backup_files(&entry.path(), "", 0, &mut files)?;
        files.retain(|f| f != crate::journal::JOURNAL);
        if files.is_empty() {
            continue;
        }
        files.sort();
        backups.push(Backup {
            folder: entry.path(),
            kind: parsed.kind.to_owned(),
            device: parsed.device.map(str::to_owned),
            time: parsed.time.to_owned(),
            name,
            files,
        });
    }
    backups.sort_by(|a, b| b.time.cmp(&a.time).then_with(|| a.name.cmp(&b.name)));
    Ok(backups)
}

/// Adds the regular files of `folder` and of its folders to `files`, at most
/// [`MAX_BACKUP_DEPTH`] folders down, with the path `prefix` in front.
fn backup_files(
    folder: &Path,
    prefix: &str,
    depth: usize,
    files: &mut Vec<String>,
) -> io::Result<()> {
    if depth > MAX_BACKUP_DEPTH {
        return Ok(());
    }
    for entry in fs::read_dir(folder)? {
        let entry = entry?;
        let name = entry.file_name().to_string_lossy().into_owned();
        let path = if prefix.is_empty() {
            name
        } else {
            format!("{prefix}/{name}")
        };
        // `DirEntry::file_type` does not follow a link.
        let kind = entry.file_type()?;
        if kind.is_file() {
            files.push(path);
        } else if kind.is_dir() {
            backup_files(&entry.path(), &path, depth + 1, files)?;
        }
    }
    Ok(())
}

/// What [`restore_files`] did.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Restored {
    /// The files that the restore wrote, as paths on the e-reader.
    pub files: Vec<String>,
    /// The new backup of the files that the restore replaced.
    pub backup: Option<PathBuf>,
    /// The files of the backup that never go back to the e-reader, as paths on the
    /// e-reader: the restore left them as they are there.
    pub left_out: Vec<String>,
}

/// The most bytes of one file that a restore puts back. The files of the backup of a
/// Kindle are far smaller (`docs/security.md`).
const MAX_RESTORE_FILE: u64 = 256 << 20;

/// Puts the files of `backup` back on the e-reader at `mount` as one step of the journal
/// (`crate::journal::write_files`): after a stop, each file is as before the restore, or
/// every file is as in the backup. Each file of the e-reader that the restore replaces
/// goes to a new backup of the device first (the kind of `backup` and the ID of the
/// e-reader, [`device_suffix`]), so the restore can be undone with that backup. A file of
/// the e-reader that holds the bytes of the backup stays as it is; a file of the e-reader
/// that the backup does not hold stays too.
///
/// The answer names the files that the restore wrote, and the new backup folder (`None` if
/// the restore replaced no file of the e-reader: it wrote nothing, or new files only). A
/// path of the backup that leaves the e-reader, or that is a link, a folder, or a file larger
/// than [`MAX_RESTORE_FILE`] on the e-reader, fails the restore before any write. The
/// caller checks that the backup is of this e-reader. A file of the backup for which
/// `leave_out` is true never goes back (the files of `vocab.db` of a Kindle,
/// `ryn_kindle::vocab::is_vocab_file`): the restore does not touch it on the e-reader, and
/// the answer names it in `left_out`.
pub fn restore_files(
    backup: &Backup,
    mount: &Path,
    backup_root: &Path,
    at: ryn_api::Timestamp,
    leave_out: impl Fn(&str) -> bool,
) -> Result<Restored, DeviceError> {
    // The device shows that a write runs: an eject waits for it, and a recovery of a
    // stopped write leaves its journal alone.
    let _write = crate::facts::begin_write(mount);
    let mut changes = Vec::new();
    let mut left_out = Vec::new();
    for path in &backup.files {
        if leave_out(path) {
            left_out.push(path.clone());
            continue;
        }
        let source = backup.folder.join(path);
        let new = crate::files::read_device_file_checked(&source, MAX_RESTORE_FILE)
            .map_err(mac_error(&source))?
            .ok_or_else(|| not_restorable(path))?;
        let target = crate::files::inside_root(mount, path).ok_or_else(|| not_restorable(path))?;
        let old = match fs::symlink_metadata(&target) {
            Err(e) if e.kind() == io::ErrorKind::NotFound => None,
            Err(e) => return Err(io_error(&target)(e)),
            Ok(meta) if meta.is_file() && meta.len() <= MAX_RESTORE_FILE => Some(
                crate::files::read_device_file_checked(&target, MAX_RESTORE_FILE)
                    .map_err(io_error(&target))?
                    .ok_or_else(|| not_restorable(path))?,
            ),
            Ok(_) => return Err(not_restorable(path)),
        };
        if old.as_deref() == Some(new.as_slice()) {
            continue;
        }
        changes.push(FileChange {
            path: path.clone(),
            temp: temp_of(path),
            old,
            new,
        });
    }
    if changes.is_empty() {
        return Ok(Restored {
            left_out,
            ..Restored::default()
        });
    }
    let id = crate::identity::read_device_id(mount);
    let suffix = device_suffix(&backup.kind, id.as_deref());
    let folder = new_backup_folder(backup_root, at, &suffix).map_err(mac_error(backup_root))?;
    crate::journal::write_files(mount, &folder, &changes, |_, change: &FileChange| {
        let file = mount.join(&change.path);
        let back = crate::files::read_device_file_checked(&file, MAX_RESTORE_FILE)
            .map_err(io_error(&file))?;
        if back.as_deref() == Some(change.new.as_slice()) {
            Ok(())
        } else {
            Err(DeviceError::Invalid(format!(
                // Not UI text: an error for developers: the e-reader gave other bytes back.
                "{} does not read back",
                change.path
            )))
        }
    })?;
    // The written files are as in the backup: a failed prune does not undo the restore.
    let _ = prune_backups(backup_root, &suffix, &folder);
    // A restore of new files only makes no backup: its folder went with the journal.
    Ok(Restored {
        files: changes.into_iter().map(|c| c.path).collect(),
        backup: folder.is_dir().then_some(folder),
        left_out,
    })
}

fn not_restorable(path: &str) -> DeviceError {
    DeviceError::Invalid(format!(
        // A backup of the app holds only regular files at the paths of the e-reader.
        // Not UI text: an error for developers.
        "{path} of the backup cannot go back to the e-reader"
    ))
}

#[cfg(test)]
#[path = "backups_durable_prune_tests.rs"]
mod durable_prune_tests;

#[cfg(test)]
#[path = "backups_each_device_tests.rs"]
mod each_device_tests;

#[cfg(test)]
#[path = "backups_restore_tests.rs"]
mod restore_tests;
