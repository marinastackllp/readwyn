use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use parking_lot::Mutex;

use crate::journal::{FileChange, temp_of};
use crate::{DeviceError, mac_error, read_error, write_error};

pub const KEEP_BACKUPS: usize = 20;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BackupName<'a> {
    pub time: &'a str,
    /// Empty for a Kobo, `-kindle` for a Kindle, `-tolino` for an Android Tolino.
    pub kind: &'a str,
    pub device: Option<&'a str>,
}

const TIME_LEN: usize = ryn_api::BACKUP_TIME_LEN;

const DEVICE_LEN: usize = ryn_api::BACKUP_DEVICE_LEN;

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

pub fn device_suffix(kind: &str, device: Option<&str>) -> String {
    match device.and_then(ryn_api::backup_device) {
        Some(short) => format!("{kind}.{short}"),
        None => kind.to_owned(),
    }
}

static RESTORING: Mutex<Vec<PathBuf>> = Mutex::new(Vec::new());

#[must_use = "the prune can remove the backup when the guard drops"]
pub struct RestoreGuard {
    folder: PathBuf,
}

/// The restore and the write-back to an MTP device each make a backup and prune. Without the guard,
/// a restore of the oldest backup removes it.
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

pub fn prune_backups(backup_root: &Path, suffix: &str, keep: &Path) -> io::Result<()> {
    let Ok(entries) = fs::read_dir(backup_root) else {
        return Ok(());
    };
    let (kind, _) = split_suffix(suffix);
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

pub fn backup_name(backup_root: &Path, at: ryn_api::Timestamp, suffix: &str) -> PathBuf {
    let time = crate::modified_text(at).replace(':', "-");
    backup_root.join(format!("{time}{suffix}"))
}

const BACKUP_NAME_TRIES: i64 = 60;

/// The caller syncs `backup_root`.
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

/// The files go into the staging folder first, so that a stop never leaves a part of a backup under
/// a time name.
pub fn new_staging_folder(backup_root: &Path) -> io::Result<PathBuf> {
    ryn_api::fs_temp::make_folders(backup_root, 1)?;
    let staging = backup_root.join(ryn_api::fs_temp::temporary_name("backup"));
    fs::create_dir(&staging)?;
    Ok(staging)
}

/// The files in `staging` must be durable before the call.
pub fn publish_backup(
    backup_root: &Path,
    staging: &Path,
    at: ryn_api::Timestamp,
    suffix: &str,
) -> io::Result<PathBuf> {
    ryn_api::fs_temp::sync_folder_checked(staging)?;
    for step in 0..BACKUP_NAME_TRIES {
        let folder = backup_name(backup_root, ryn_api::Timestamp(at.0 + step * 1000), suffix);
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

fn holds_a_file(folder: &Path, depth: usize) -> bool {
    if depth > MAX_BACKUP_DEPTH {
        return false;
    }
    let Ok(entries) = fs::read_dir(folder) else {
        return false;
    };
    entries.flatten().any(|entry| match entry.file_type() {
        Ok(t) if t.is_file() => true,
        Ok(t) if t.is_dir() => holds_a_file(&entry.path(), depth + 1),
        _ => false,
    })
}

/// The most folders down in a backup: the folders of a sidecar of a Kindle
/// (`documents/<book>.sdr/`) and some more.
const MAX_BACKUP_DEPTH: usize = 16;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Backup {
    pub folder: PathBuf,
    pub name: String,
    pub kind: String,
    pub device: Option<String>,
    pub time: String,
    pub files: Vec<String>,
}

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
        let kind = entry.file_type()?;
        if kind.is_file() {
            files.push(path);
        } else if kind.is_dir() {
            backup_files(&entry.path(), &path, depth + 1, files)?;
        }
    }
    Ok(())
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Restored {
    pub files: Vec<String>,
    pub backup: Option<PathBuf>,
    pub left_out: Vec<String>,
}

/// The most bytes of one file that a restore puts back. The files of the backup of a Kindle are far
/// smaller.
const MAX_RESTORE_FILE: u64 = 256 << 20;

/// The caller checks that the backup is of this e-reader.
pub fn restore_files(
    backup: &Backup,
    mount: &Path,
    backup_root: &Path,
    at: ryn_api::Timestamp,
    leave_out: impl Fn(&str) -> bool,
) -> Result<Restored, DeviceError> {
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
            Err(e) => return Err(read_error(&target)(e)),
            Ok(meta) if meta.is_file() && meta.len() <= MAX_RESTORE_FILE => Some(
                crate::files::read_device_file_checked(&target, MAX_RESTORE_FILE)
                    .map_err(read_error(&target))?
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
    let missing = missing_folders(mount, &changes);
    let written = make_each(&missing).and_then(|()| {
        let folder = new_backup_folder(backup_root, at, &suffix).map_err(mac_error(backup_root))?;
        write_and_read_back(mount, &folder, &changes)?;
        Ok(folder)
    });
    if written.is_err() {
        for folder in missing.iter().rev() {
            let _ = ryn_api::fs_retry::remove_dir(folder);
        }
    }
    let folder = written?;
    let _ = prune_backups(backup_root, &suffix, &folder);
    // A restore of new files only makes no backup: its folder went with the journal.
    Ok(Restored {
        files: changes.into_iter().map(|c| c.path).collect(),
        backup: folder.is_dir().then_some(folder),
        left_out,
    })
}

fn missing_folders(mount: &Path, changes: &[FileChange]) -> BTreeSet<PathBuf> {
    let mut missing = BTreeSet::new();
    for change in changes {
        let mut path = change.path.as_str();
        while let Some((folder, _)) = path.rsplit_once('/') {
            let dir = mount.join(folder);
            if dir.is_dir() {
                break;
            }
            missing.insert(dir);
            path = folder;
        }
    }
    missing
}

fn make_each(folders: &BTreeSet<PathBuf>) -> Result<(), DeviceError> {
    for folder in folders {
        ryn_api::fs_temp::make_folders(folder, 1).map_err(write_error(folder))?;
    }
    Ok(())
}

fn write_and_read_back(
    mount: &Path,
    folder: &Path,
    changes: &[FileChange],
) -> Result<(), DeviceError> {
    crate::journal::write_files(mount, folder, changes, |_, change: &FileChange| {
        let file = mount.join(&change.path);
        let back = crate::files::read_device_file_checked(&file, MAX_RESTORE_FILE)
            .map_err(read_error(&file))?;
        if back.as_deref() == Some(change.new.as_slice()) {
            Ok(())
        } else {
            Err(DeviceError::Invalid(format!(
                // Not UI text: an error for developers: the e-reader gave other bytes back.
                "{} does not read back",
                change.path
            )))
        }
    })
}

fn not_restorable(path: &str) -> DeviceError {
    DeviceError::Invalid(format!(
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
