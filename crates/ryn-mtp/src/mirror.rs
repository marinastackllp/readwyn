//! The mirror of one MTP device: a folder in the app folder whose child is named like the
//! volume of the device (`<slot>/Kindle`), with the files that the sync reads
//! ([`crate::select`]), and a manifest of what each file of the mirror is on the device.
//!
//! - [`Mirror::refresh`] lists the device and downloads only the files whose size or
//!   modification time changed since the last refresh. Any file of the mirror that the
//!   last call changed and did not write back goes back to the state of the device.
//! - [`Mirror::write_back`] writes each changed, new, or deleted file of the mirror to the
//!   device. Before a write, the file on the device must still be as the mirror copied it
//!   (its size and its modification time in a fresh listing, and its SHA-256 if the device
//!   gives no time); a file that changed on the device is not written, and the report names
//!   it with the reason. Each file that a write replaces or deletes goes to a backup in
//!   `kobo-backups/<time>-kindle/` first. A book file is not backed up, and its bytes are
//!   not compared: a sent book can replace a large book of the device. A file that the mirror holds
//!   as a head, a text, or a stand-in never goes back, unless the sync wrote a new file there.
//!   A file of `vocab.db` of a Kindle never goes back: Readwyn never writes it.
//! - Each read of a file of the device is bounded: a whole file takes the size of its
//!   entry, and a device that sends more or fewer bytes gives a fault (`Responder::read`).
//!   A read of a range keeps at most its length (`Responder::read_range`). A book with
//!   highlights is held as the parts that its text needs, not whole ([`Kind::Text`]).
//!   `mtp-rs` takes each listing and each description of an object in one buffer until
//!   the device ends it, and the request drops at the call limit: a bound in time, not a
//!   useful bound in memory (`crate::responder::Limits`).
//!
//! The mirror is `<app folder>/MTP devices/<place>/Kindle`: `<place>` is the place of the
//! device on the USB bus in 16 hexadecimal digits ([`crate::Plugged::location`]), never
//! the serial number. A device that connects at the same place reuses the mirror and its
//! manifest, so its first refresh downloads only the files whose size or time differ. A
//! manifest beside the mirror records, for each file, its size and its modification time on
//! the device, the part that the mirror holds (whole, head, text, or stand-in), and the
//! SHA-256 of the file of the mirror. The modification time that the device gives is taken
//! as UTC.
//!
//! The write-back finds the changes in a scan of the mirror (`scan`): a file of the
//! manifest that the scan does not find is a delete. So a folder or a file of the mirror
//! that does not read (its list, its type, or its size and time) stops the write-back
//! before any change, with the fault of this computer: it is never a delete. A refresh
//! stops the same way. A removal deletes the files of a `.sdr` folder first and then the
//! folder: `mtp-rs` cannot delete a folder that is not empty.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use ryn_hash::sha256_hex;
use serde::{Deserialize, Serialize};

use crate::responder::{Entry, Responder, split};
use crate::select::{self, Kind, Plan};
use crate::{Maker, MtpError, SkipReason, Skipped};

/// What a file of the mirror is on the device, and what the mirror wrote.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct Copied {
    /// The size and the modification time of the file on the device.
    size: u64,
    modified: Option<i64>,
    kind: Kind,
    /// The length and the modification time (nanoseconds since 1970) of the file of the
    /// mirror as the mirror wrote it: a change of either is a change of the sync.
    len: u64,
    local: Option<u64>,
    /// The SHA-256 of the file of the mirror as the mirror wrote it.
    sha256: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
struct Manifest {
    files: BTreeMap<String, Copied>,
    folders: BTreeSet<String>,
    system_shown: bool,
    left_out: Vec<String>,
}

/// What a write-back did.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct WriteReport {
    /// The files that went to the device.
    pub written: Vec<String>,
    /// The files and folders that left the device.
    pub deleted: Vec<String>,
    /// The files that the write-back did not write, with the reason.
    pub skipped: Vec<Skipped>,
    /// The backup of the files that the write-back replaced or deleted.
    pub backup: Option<PathBuf>,
}

/// One change of the mirror for the device.
#[derive(Debug)]
enum Change {
    Write {
        path: String,
        bytes: Vec<u8>,
        new: bool,
    },
    Delete {
        path: String,
    },
    DeleteFolder {
        path: String,
    },
}

fn local_error(path: &Path, error: std::io::Error) -> MtpError {
    MtpError::Local(format!("{}: {error}", path.display()))
}

/// The length and the modification time of a file of the mirror.
type Stamp = (u64, Option<u64>);

/// The length and the modification time of the regular file at `path`.
fn stamp(path: &Path) -> Option<Stamp> {
    stamp_checked(path).ok().flatten()
}

/// As [`stamp`], but an error of the read is an error, not "no file": only a path with no
/// entry or with an entry of another type is no file.
fn stamp_checked(path: &Path) -> std::io::Result<Option<Stamp>> {
    let meta = match fs::symlink_metadata(path) {
        Ok(meta) => meta,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(e),
    };
    if !meta.is_file() {
        return Ok(None);
    }
    let local = meta
        .modified()
        .ok()
        .and_then(|t| t.duration_since(SystemTime::UNIX_EPOCH).ok())
        .and_then(|d| u64::try_from(d.as_nanos()).ok());
    Ok(Some((meta.len(), local)))
}

fn time_of(modified: Option<i64>) -> Option<SystemTime> {
    let seconds = u64::try_from(modified?).ok()?;
    SystemTime::UNIX_EPOCH.checked_add(Duration::from_secs(seconds))
}

/// True if `name` is the name of a temporary file of a replace (`ryn_api::fs_temp`): a write
/// of the sync in the middle, never a file of the device.
fn temporary(name: &str) -> bool {
    ryn_api::fs_temp::temporary_process(name).is_some()
}

/// The book files: their bytes are neither backed up nor compared, because a sent book can
/// replace a large book of the device.
fn book_file(maker: Maker, path: &str) -> bool {
    match maker {
        Maker::Kindle => {
            let ext = path
                .rsplit_once('.')
                .map(|(_, e)| e.to_ascii_lowercase())
                .unwrap_or_default();
            !path.eq_ignore_ascii_case(ryn_kindle::clippings::CLIPPINGS)
                && ryn_kindle::BOOK_EXTENSIONS.contains(&ext.as_str())
        }
        Maker::Tolino => path.starts_with("Books/"),
    }
}

/// True if the write-back never takes a change of the file `path`: the files of `vocab.db`
/// of a Kindle, which Readwyn reads and never writes. A change of them in the mirror is a
/// change of a read of SQLite, never of the sync, and the next refresh puts the file of the
/// device back.
fn read_only(maker: Maker, path: &str) -> bool {
    maker == Maker::Kindle && ryn_kindle::vocab::is_vocab_file(path)
}

/// The folders above `path`: `a`, `a/b` for `a/b/c`.
fn folders_above(path: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut at = 0;
    while let Some(i) = path[at..].find('/') {
        out.push(path[..at + i].to_owned());
        at += i + 1;
    }
    out
}

pub struct Mirror {
    maker: Maker,
    /// `<slot>`: the folder of the mirror and of its manifest.
    slot: PathBuf,
    /// `<slot>/Kindle`: the volume that the core finds.
    volume: PathBuf,
    manifest: Manifest,
    /// The fault that stopped the last refresh, or the copy of a written file. Until a refresh
    /// ends, a file that differs from the manifest is no change of the sync.
    stale: Option<MtpError>,
    /// The read of a folder of the mirror ([`read_folder`]).
    read_folder: ReadFolder,
    /// The write of a file of the mirror.
    write_file: WriteFile,
}

impl Mirror {
    /// The mirror of a device of `maker` in the folder `slot`, with the manifest that an
    /// earlier connection of a device at the same place left: the refresh downloads only
    /// what changed.
    pub fn open(slot: &Path, maker: Maker) -> Mirror {
        let manifest = fs::read(slot.join("manifest.json"))
            .ok()
            .and_then(|bytes| serde_json::from_slice(&bytes).ok())
            .unwrap_or_default();
        Mirror {
            maker,
            slot: slot.to_owned(),
            volume: slot.join(maker.volume_name()),
            manifest,
            stale: Some(MtpError::Busy),
            read_folder,
            write_file: |path, bytes| fs::write(path, bytes),
        }
    }

    /// The folder that the core finds as the volume of the device.
    pub fn volume(&self) -> &Path {
        &self.volume
    }

    /// True if the root of the device showed `system/` at the last refresh.
    pub fn system_shown(&self) -> bool {
        self.manifest.system_shown
    }

    /// The paths of the device that the mirror left out at the last refresh.
    pub fn left_out(&self) -> &[String] {
        &self.manifest.left_out
    }

    /// True if the mirror holds the file `path` as a head, a text, or a stand-in, not whole.
    pub fn partial(&self, path: &str) -> bool {
        self.manifest
            .files
            .get(path)
            .is_some_and(|c| c.kind != Kind::Full)
    }

    /// The size of the file `path` on the device at the last refresh. The file of the mirror
    /// can hold less ([`Mirror::partial`]).
    pub fn size(&self, path: &str) -> Option<u64> {
        self.manifest.files.get(path).map(|c| c.size)
    }

    fn save(&self) -> Result<(), MtpError> {
        let bytes =
            serde_json::to_vec(&self.manifest).map_err(|e| MtpError::Local(e.to_string()))?;
        let file = self.slot.join("manifest.json");
        ryn_api::fs_temp::replace(&file, &bytes).map_err(|e| local_error(&file, e))
    }

    /// True if the mirror needs a refresh before a call can change it: [`Mirror::write_back`]
    /// gives the fault until then.
    pub fn stale(&self) -> bool {
        self.stale.is_some()
    }

    /// The changes of the mirror since the last refresh never go to the device.
    pub(crate) fn drop_changes(&mut self) {
        self.stale.get_or_insert(MtpError::Busy);
    }

    /// Lists the device and brings the mirror to its state. See the module.
    pub fn refresh(&mut self, responder: &mut dyn Responder) -> Result<(), MtpError> {
        let result = self.refresh_files(responder);
        self.stale = result.as_ref().err().cloned();
        result
    }

    fn refresh_files(&mut self, responder: &mut dyn Responder) -> Result<(), MtpError> {
        fs::create_dir_all(&self.volume).map_err(|e| local_error(&self.volume, e))?;
        responder.forget();
        let mut plan = select::plan(self.maker, responder)?;
        self.download(responder, &plan)?;
        self.make_folders(&plan)?;
        if self.maker == Maker::Kindle {
            // The books with highlights: the sync reads their text, and only their text.
            let annotated = select::annotated_books(&self.volume);
            let mut upgraded = false;
            for (path, (_, kind)) in plan.files.iter_mut() {
                if matches!(kind, Kind::Head | Kind::StandIn)
                    && annotated.contains(&ryn_device::nfc(path))
                {
                    *kind = Kind::Text;
                    upgraded = true;
                }
            }
            if upgraded {
                self.download(responder, &plan)?;
            }
        }
        self.tidy(&plan)?;
        self.manifest.folders = plan.folders;
        self.manifest.system_shown = plan.system_shown;
        self.manifest.left_out = plan.left_out;
        self.save()
    }

    /// Downloads each file of `plan` that the mirror does not hold as the device has it.
    fn download(&mut self, responder: &mut dyn Responder, plan: &Plan) -> Result<(), MtpError> {
        for (path, (entry, kind)) in &plan.files {
            let local = self.volume.join(path);
            // A whole copy also serves for each other kind, and the text of a book for its
            // head or its stand-in: the text of a book with highlights stays between two
            // refreshes.
            let serves = |held: Kind| {
                held == *kind
                    || held == Kind::Full
                    || (held == Kind::Text && matches!(kind, Kind::Head | Kind::StandIn))
            };
            let current = self.manifest.files.get(path).is_some_and(|c| {
                c.size == entry.size
                    && c.modified == entry.modified
                    && serves(c.kind)
                    && stamp(&local) == Some((c.len, c.local))
            });
            if current {
                continue;
            }
            let bytes = match kind {
                Kind::Full => responder.read(path, entry.size)?,
                Kind::Head => head(responder, path, entry.size)?,
                Kind::Text => text(responder, path, entry.size)?,
                Kind::StandIn => Vec::new(),
            };
            let copied = self.put(path, &bytes, entry, *kind)?;
            self.manifest.files.insert(path.clone(), copied);
        }
        Ok(())
    }

    /// Writes `bytes` to the file `path` of the mirror with the modification time of
    /// `entry`, and gives its record.
    fn put(&self, path: &str, bytes: &[u8], entry: &Entry, kind: Kind) -> Result<Copied, MtpError> {
        let local = self.volume.join(path);
        if let Some(parent) = local.parent() {
            fs::create_dir_all(parent).map_err(|e| local_error(parent, e))?;
        }
        // A folder of the mirror at the path of a file of the device: the device changed.
        if local.is_dir() {
            fs::remove_dir_all(&local).map_err(|e| local_error(&local, e))?;
        }
        (self.write_file)(&local, bytes).map_err(|e| local_error(&local, e))?;
        // A Kindle takes the time of a reading from the time of its file.
        if let Some(time) = time_of(entry.modified) {
            fs::File::options()
                .write(true)
                .open(&local)
                .and_then(|file| file.set_modified(time))
                .map_err(|e| local_error(&local, e))?;
        }
        let (len, local_time) = stamp(&local).unwrap_or((bytes.len() as u64, None));
        Ok(Copied {
            size: entry.size,
            modified: entry.modified,
            kind,
            len,
            local: local_time,
            sha256: sha256_hex(bytes),
        })
    }

    /// The folders that every mirror of a device of this maker has, also when the device
    /// hides them: the core finds no Kindle without `documents/` and `system/`.
    fn always(&self) -> &'static [&'static str] {
        match self.maker {
            Maker::Kindle => &[ryn_kindle::DOCUMENTS, "system"],
            Maker::Tolino => &[],
        }
    }

    /// Makes each folder of `plan` and each folder of [`Mirror::always`].
    fn make_folders(&self, plan: &Plan) -> Result<(), MtpError> {
        let always = self.always();
        for folder in plan
            .folders
            .iter()
            .map(String::as_str)
            .chain(always.iter().copied())
        {
            let dir = self.volume.join(folder);
            if dir.is_file() {
                fs::remove_file(&dir).map_err(|e| local_error(&dir, e))?;
            }
            fs::create_dir_all(&dir).map_err(|e| local_error(&dir, e))?;
        }
        Ok(())
    }

    /// Removes each file and folder of the mirror that `plan` does not hold.
    fn tidy(&mut self, plan: &Plan) -> Result<(), MtpError> {
        let gone: Vec<String> = self
            .manifest
            .files
            .keys()
            .filter(|path| !plan.files.contains_key(*path))
            .cloned()
            .collect();
        for path in gone {
            self.manifest.files.remove(&path);
        }
        let always = self.always();
        let (files, folders) = scan(&self.volume, self.read_folder)?;
        for file in files.keys() {
            if !self.manifest.files.contains_key(file) {
                let path = self.volume.join(file);
                fs::remove_file(&path).map_err(|e| local_error(&path, e))?;
            }
        }
        let mut folders: Vec<&String> = folders
            .iter()
            .filter(|f| !plan.folders.contains(*f) && !always.contains(&f.as_str()))
            .collect();
        // The deepest folders first.
        folders.sort_by_key(|f| std::cmp::Reverse(f.matches('/').count()));
        for folder in folders {
            let path = self.volume.join(folder);
            // A folder that still holds a file of the plan stays.
            if fs::read_dir(&path).is_ok_and(|mut d| d.next().is_none()) {
                fs::remove_dir(&path).map_err(|e| local_error(&path, e))?;
            }
        }
        Ok(())
    }

    /// Writes each change of the mirror to the device. See the module. `backups` is the
    /// folder `kobo-backups` of the app. After a refresh that failed, it writes nothing and
    /// gives the fault of the refresh.
    pub fn write_back(
        &mut self,
        responder: &mut dyn Responder,
        backups: &Path,
    ) -> Result<WriteReport, MtpError> {
        if let Some(fault) = &self.stale {
            return Err(fault.clone());
        }
        let changes = self.changes()?;
        let mut report = WriteReport::default();
        if changes.is_empty() {
            self.save()?;
            return Ok(report);
        }
        responder.forget();
        let mut listings: HashMap<String, Vec<Entry>> = HashMap::new();
        let mut passed = Vec::new();
        for change in changes {
            let path = match &change {
                Change::Write { path, .. } | Change::Delete { path } => path.clone(),
                Change::DeleteFolder { .. } => {
                    passed.push(change);
                    continue;
                }
            };
            let on_device = device_entry(responder, &mut listings, &path)?;
            match self.check(responder, &change, &path, on_device.as_ref())? {
                Ok(()) => passed.push(change),
                Err(Some(reason)) => report.skipped.push(Skipped { path, reason }),
                // A file to delete that the device no longer has: nothing is left to do.
                Err(None) => {
                    self.manifest.files.remove(&path);
                }
            }
        }
        report.backup = self.back_up(responder, &passed, backups)?;
        let result = self.apply(responder, passed, &mut report);
        let saved = self.save();
        result?;
        saved?;
        Ok(report)
    }

    /// The changes of the mirror since the last refresh or write-back.
    fn changes(&mut self) -> Result<Vec<Change>, MtpError> {
        let (files, folders) = scan(&self.volume, self.read_folder)?;
        let mut changes = Vec::new();
        for (path, copied) in &mut self.manifest.files {
            if read_only(self.maker, path) {
                continue;
            }
            match files.get(path) {
                None => changes.push(Change::Delete { path: path.clone() }),
                Some(now) if *now != (copied.len, copied.local) => {
                    let file = self.volume.join(path);
                    let bytes = fs::read(&file).map_err(|e| local_error(&file, e))?;
                    if sha256_hex(&bytes) == copied.sha256 {
                        // The same bytes with another time: no change for the device.
                        copied.len = now.0;
                        copied.local = now.1;
                    } else {
                        changes.push(Change::Write {
                            path: path.clone(),
                            bytes,
                            new: false,
                        });
                    }
                }
                Some(_) => {}
            }
        }
        for path in files.keys() {
            if !self.manifest.files.contains_key(path) && !read_only(self.maker, path) {
                let file = self.volume.join(path);
                let bytes = fs::read(&file).map_err(|e| local_error(&file, e))?;
                changes.push(Change::Write {
                    path: path.clone(),
                    bytes,
                    new: true,
                });
            }
        }
        for folder in &self.manifest.folders {
            if !folders.contains(folder) {
                changes.push(Change::DeleteFolder {
                    path: folder.clone(),
                });
            }
        }
        Ok(changes)
    }

    /// The check of one change against the device: `Ok(Ok(()))` if the file on the device
    /// is as the mirror copied it (or, for a new file, if the device has no file there),
    /// else the reason; `Ok(Err(None))` for a delete of a file that is gone already.
    fn check(
        &self,
        responder: &mut dyn Responder,
        change: &Change,
        path: &str,
        on_device: Option<&Entry>,
    ) -> Result<Result<(), Option<SkipReason>>, MtpError> {
        let new = matches!(change, Change::Write { new: true, .. });
        let deleting = matches!(change, Change::Delete { .. });
        let Some(copied) = self.manifest.files.get(path).filter(|_| !new) else {
            return Ok(match on_device {
                None => Ok(()),
                Some(_) => Err(Some(SkipReason::ChangedOnDevice)),
            });
        };
        let Some(entry) = on_device else {
            return Ok(Err(if deleting {
                None
            } else {
                Some(SkipReason::GoneFromDevice)
            }));
        };
        if entry.folder || entry.size != copied.size || entry.modified != copied.modified {
            return Ok(Err(Some(SkipReason::ChangedOnDevice)));
        }
        // A device that gives no time: the bytes of a whole file decide.
        if entry.modified.is_none() && copied.kind == Kind::Full && !book_file(self.maker, path) {
            let now = responder.read(path, entry.size)?;
            if sha256_hex(&now) != self.device_hash(path) {
                return Ok(Err(Some(SkipReason::ChangedOnDevice)));
            }
        }
        Ok(Ok(()))
    }

    /// The SHA-256 of the file `path` as the device had it at the last refresh: the hash of
    /// the whole file that the mirror holds.
    fn device_hash(&self, path: &str) -> String {
        self.manifest
            .files
            .get(path)
            .map(|c| c.sha256.clone())
            .unwrap_or_default()
    }

    /// Copies each file of the device that `changes` replace or delete into one backup,
    /// except a book file, before any write. `None` if no file needs a backup.
    fn back_up(
        &self,
        responder: &mut dyn Responder,
        changes: &[Change],
        backups: &Path,
    ) -> Result<Option<PathBuf>, MtpError> {
        let mut files = Vec::new();
        for change in changes {
            let path = match change {
                Change::Write {
                    path, new: false, ..
                }
                | Change::Delete { path } => path,
                _ => continue,
            };
            if book_file(self.maker, path) {
                continue;
            }
            let Some(copied) = self.manifest.files.get(path) else {
                continue;
            };
            files.push((path.clone(), responder.read(path, copied.size)?));
        }
        if files.is_empty() {
            return Ok(None);
        }
        let staging = ryn_device::backups::new_staging_folder(backups)
            .map_err(|e| local_error(backups, e))?;
        let written = (|| -> std::io::Result<PathBuf> {
            for (path, bytes) in &files {
                let copy = staging.join(path);
                if let Some(parent) = copy.parent() {
                    fs::create_dir_all(parent)?;
                }
                ryn_api::fs_temp::replace(&copy, bytes)?;
            }
            // The backups of each device stay apart (`ryn_device::backups::device_suffix`):
            // the mirror holds `.readwyn/device-id` whole.
            let id = ryn_device::identity::read_device_id(&self.volume);
            let suffix =
                ryn_device::backups::device_suffix(self.maker.backup_suffix(), id.as_deref());
            let folder = ryn_device::backups::publish_backup(
                backups,
                &staging,
                ryn_api::Timestamp::now(),
                &suffix,
            )?;
            ryn_device::backups::prune_backups(backups, &suffix, &folder)?;
            Ok(folder)
        })();
        match written {
            Ok(folder) => Ok(Some(folder)),
            Err(error) => {
                let _ = ryn_api::fs_temp::remove_folder(&staging);
                Err(local_error(backups, error))
            }
        }
    }

    /// Applies the checked changes: the writes, then the deletes of files, then the deletes
    /// of the folders, the deepest first. The contents of a folder go before the folder:
    /// an MTP device deletes no folder that is not empty.
    fn apply(
        &mut self,
        responder: &mut dyn Responder,
        changes: Vec<Change>,
        report: &mut WriteReport,
    ) -> Result<(), MtpError> {
        let mut writes = Vec::new();
        let mut deletes = Vec::new();
        let mut folders = Vec::new();
        for change in changes {
            match change {
                Change::Write { path, bytes, .. } => writes.push((path, bytes)),
                Change::Delete { path } => deletes.push(path),
                Change::DeleteFolder { path } => folders.push(path),
            }
        }
        let refused =
            |error: &MtpError| matches!(error, MtpError::Refused(_) | MtpError::NotFound(_));
        let mut written = Vec::new();
        for (path, bytes) in writes {
            let local = self.volume.join(&path);
            let modified = fs::symlink_metadata(&local)
                .ok()
                .and_then(|m| m.modified().ok())
                .and_then(|t| t.duration_since(SystemTime::UNIX_EPOCH).ok())
                .and_then(|d| i64::try_from(d.as_secs()).ok());
            match responder.write(&path, bytes.clone(), modified) {
                Ok(()) => {
                    report.written.push(path.clone());
                    written.push((path, bytes));
                }
                Err(error) if refused(&error) => report.skipped.push(Skipped {
                    path,
                    reason: SkipReason::Refused,
                }),
                Err(error) => {
                    self.settle_written(responder, &written);
                    return Err(error);
                }
            }
        }
        self.settle_written(responder, &written);
        deletes.sort_by_key(|p| std::cmp::Reverse(p.matches('/').count()));
        for path in deletes {
            match responder.delete(&path) {
                Ok(()) | Err(MtpError::NotFound(_)) => {
                    self.manifest.files.remove(&path);
                    report.deleted.push(path);
                }
                Err(error) if refused(&error) => report.skipped.push(Skipped {
                    path,
                    reason: SkipReason::Refused,
                }),
                Err(error) => return Err(error),
            }
        }
        folders.sort_by_key(|p| std::cmp::Reverse(p.matches('/').count()));
        for path in folders {
            // A folder that still holds a file that the mirror does not hold stays.
            match responder.list(&path) {
                Ok(entries) if entries.is_empty() => {}
                Ok(_) => {
                    self.manifest.folders.remove(&path);
                    continue;
                }
                Err(MtpError::NotFound(_)) => {
                    self.manifest.folders.remove(&path);
                    continue;
                }
                Err(error) => return Err(error),
            }
            match responder.delete(&path) {
                Ok(()) | Err(MtpError::NotFound(_)) => {
                    self.manifest.folders.remove(&path);
                    report.deleted.push(path);
                }
                Err(error) if refused(&error) => {
                    self.manifest.folders.remove(&path);
                }
                Err(error) => return Err(error),
            }
        }
        Ok(())
    }

    /// Records each written file as the device has it now: its new size and time, from a
    /// fresh listing, and the time of the device on the file of the mirror.
    fn settle_written(&mut self, responder: &mut dyn Responder, written: &[(String, Vec<u8>)]) {
        if written.is_empty() {
            return;
        }
        responder.forget();
        let mut listings = HashMap::new();
        for (path, bytes) in written {
            for folder in folders_above(path) {
                self.manifest.folders.insert(folder);
            }
            let Ok(Some(entry)) = device_entry(responder, &mut listings, path) else {
                // The device does not list the file: the next refresh brings the mirror to
                // the state of the device.
                self.manifest.files.remove(path);
                continue;
            };
            match self.put(path, bytes, &entry, Kind::Full) {
                Ok(copied) => {
                    self.manifest.files.insert(path.clone(), copied);
                }
                Err(fault) => self.stale = Some(fault),
            }
        }
    }
}

/// The entry of `path` in a listing of its folder, from `listings` or from the device.
fn device_entry(
    responder: &mut dyn Responder,
    listings: &mut HashMap<String, Vec<Entry>>,
    path: &str,
) -> Result<Option<Entry>, MtpError> {
    let (folder, name) = split(path);
    if !listings.contains_key(folder) {
        let found = match responder.list(folder) {
            Ok(found) => found,
            Err(MtpError::NotFound(_)) => Vec::new(),
            Err(e) => return Err(e),
        };
        listings.insert(folder.to_owned(), found);
    }
    Ok(listings
        .get(folder)
        .and_then(|entries| entries.iter().find(|e| e.name == name))
        .cloned())
}

/// The start of a MOBI book: its Palm header and record 0 (`ryn_formats::palm::record_0_end`).
/// An empty file for a file that is no Palm database.
fn head(responder: &mut dyn Responder, path: &str, size: u64) -> Result<Vec<u8>, MtpError> {
    if select::extension(path) == "epub" {
        return epub_head(responder, path, size);
    }
    let header_length = ryn_formats::palm::HEADER_LENGTH as u32 + 16;
    let header = responder.read_range(path, 0, header_length)?;
    let Some(end) = ryn_formats::palm::record_0_end(&header, size) else {
        return Ok(Vec::new());
    };
    let end = u32::try_from(end).unwrap_or(u32::MAX);
    if end as usize <= header.len() {
        return Ok(header[..end as usize].to_vec());
    }
    responder.read_range(path, 0, end)
}

/// The most bytes of one EPUB book that its package head reads from the device: the
/// central directory and three entries of a real book take some KB to some hundred KB.
const MAX_EPUB_HEAD_READ: u64 = 32 << 20;

/// The package head of the EPUB book `path` of `size` bytes (`ryn_formats::epub_package_head`),
/// read from the device in ranges. An empty file for a file that is no EPUB, or whose head
/// reads more than [`MAX_EPUB_HEAD_READ`]; a fault of the device is the error.
fn epub_head(responder: &mut dyn Responder, path: &str, size: u64) -> Result<Vec<u8>, MtpError> {
    let mut reader = RangeReader::new(responder, path, size, MAX_EPUB_HEAD_READ);
    match ryn_formats::epub_package_head(&mut reader) {
        Ok(head) => Ok(head),
        Err(_) => match reader.fault.take() {
            Some(fault) => Err(fault),
            None => Ok(Vec::new()),
        },
    }
}

/// The most bytes of one book with highlights that its text reads from the device: the
/// text part (`ryn_kindle::capture::MAX_TEXT_PART`), and the Palm header, the list of
/// records, and record 0 that the reader reads before it (at most about 1.5 MiB).
const MAX_TEXT_READ: u64 = ryn_kindle::capture::MAX_TEXT_PART + (4 << 20);

/// The parts of the MOBI book `path` of `size` bytes that its text needs
/// (`ryn_kindle::capture::text_part_of`), at most [`MAX_TEXT_READ`] bytes. The sync reads
/// only the text of a book with highlights, so the mirror never holds the images of the
/// book. The head of a book whose text part does not read or is too
/// large ([`head`]); a fault of the device is the error.
///
/// A device with a partial read sends the parts in ranges, as the reader asks for them. A
/// device without one sends a file from its start at each read of a range, so the parts
/// in ranges would make it send the start of the book again for each part. There the
/// mirror reads the start of the book once, at most [`MAX_TEXT_READ`] bytes, which holds
/// each part that the text reads.
fn text(responder: &mut dyn Responder, path: &str, size: u64) -> Result<Vec<u8>, MtpError> {
    let part = if responder.reads_parts() {
        let mut reader = RangeReader::new(responder, path, size, MAX_TEXT_READ);
        match ryn_kindle::capture::text_part_of(&mut reader, size) {
            Ok(part) => Some(part),
            Err(_) => match reader.fault.take() {
                Some(fault) => return Err(fault),
                None => None,
            },
        }
    } else {
        let len = u32::try_from(size.min(MAX_TEXT_READ)).unwrap_or(u32::MAX);
        let start = responder.read_range(path, 0, len)?;
        ryn_kindle::capture::text_part_of(std::io::Cursor::new(start), size).ok()
    };
    match part {
        Some(part) => Ok(part),
        None => head(responder, path, size),
    }
}

/// The bytes of one file of the device, read in ranges as a reader asks for them, at most
/// `limit` bytes in all. A small read takes a block of [`RangeReader::BLOCK`] bytes, and
/// the last block stays for the next read: the reader of a ZIP archive reads many small
/// fields in one place. A read of a block or more takes its bytes at once, at most
/// [`RangeReader::LARGE`].
struct RangeReader<'a> {
    responder: &'a mut dyn Responder,
    path: &'a str,
    size: u64,
    pos: u64,
    /// The offset and the bytes of the last block.
    block: Option<(u64, Vec<u8>)>,
    /// The bytes read from the device so far.
    read: u64,
    /// The most bytes that the reader reads from the device.
    limit: u64,
    /// The fault of the device that stopped a read.
    fault: Option<MtpError>,
}

impl<'a> RangeReader<'a> {
    const BLOCK: u64 = 64 << 10;
    const LARGE: u64 = 1 << 20;

    fn new(
        responder: &'a mut dyn Responder,
        path: &'a str,
        size: u64,
        limit: u64,
    ) -> RangeReader<'a> {
        RangeReader {
            responder,
            path,
            size,
            pos: 0,
            block: None,
            read: 0,
            limit,
            fault: None,
        }
    }

    /// At most `len` bytes from `start`, counted against the limit. An empty answer is the
    /// end of the file.
    fn fetch(&mut self, start: u64, len: u64) -> std::io::Result<Vec<u8>> {
        self.read += len;
        if self.read > self.limit {
            // The callers take the error as a file without a head or a text.
            // Not UI text: an error of a reader of the book.
            return Err(std::io::Error::other("the read takes too much of the book"));
        }
        match self.responder.read_range(self.path, start, len as u32) {
            Ok(bytes) => Ok(bytes),
            Err(fault) => {
                let error = std::io::Error::other(fault.to_string());
                self.fault = Some(fault);
                Err(error)
            }
        }
    }
}

impl std::io::Read for RangeReader<'_> {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        if self.pos >= self.size || buf.is_empty() {
            return Ok(0);
        }
        let cached = self
            .block
            .as_ref()
            .is_some_and(|(at, bytes)| *at <= self.pos && self.pos < at + bytes.len() as u64);
        if !cached && buf.len() as u64 >= Self::BLOCK {
            let len = (buf.len() as u64)
                .min(Self::LARGE)
                .min(self.size - self.pos);
            let bytes = self.fetch(self.pos, len)?;
            let n = bytes.len().min(buf.len());
            buf[..n].copy_from_slice(&bytes[..n]);
            self.pos += n as u64;
            return Ok(n);
        }
        let start = self.pos - self.pos % Self::BLOCK;
        if !cached {
            let len = Self::BLOCK.min(self.size - start);
            let bytes = self.fetch(start, len)?;
            if bytes.is_empty() {
                return Ok(0);
            }
            self.block = Some((start, bytes));
        }
        let Some((at, bytes)) = &self.block else {
            return Ok(0);
        };
        let from = (self.pos - at) as usize;
        if from >= bytes.len() {
            return Ok(0);
        }
        let n = buf.len().min(bytes.len() - from);
        buf[..n].copy_from_slice(&bytes[from..from + n]);
        self.pos += n as u64;
        Ok(n)
    }
}

impl std::io::Seek for RangeReader<'_> {
    fn seek(&mut self, to: std::io::SeekFrom) -> std::io::Result<u64> {
        let pos = match to {
            std::io::SeekFrom::Start(n) => Some(n),
            std::io::SeekFrom::End(n) => self.size.checked_add_signed(n),
            std::io::SeekFrom::Current(n) => self.pos.checked_add_signed(n),
        };
        // `epub_head` turns the error into an empty head.
        // Not UI text: an error of the reader of the ZIP archive.
        self.pos = pos.ok_or_else(|| std::io::Error::other("a seek before the start"))?;
        Ok(self.pos)
    }
}

/// One entry of a folder of the mirror.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Found {
    Folder,
    /// A regular file, with its stamp.
    File(Stamp),
    /// A symbolic link or another entry that is no file of the device.
    Other,
}

/// The read of one folder of the mirror: [`read_folder`], or a folder that does not read in
/// the tests.
type ReadFolder = fn(&Path) -> std::io::Result<Vec<(String, Found)>>;

/// The write of one file of the mirror: `fs::write`, or a write on a full disk in the tests.
type WriteFile = fn(&Path, &[u8]) -> std::io::Result<()>;

/// The entries of the folder `dir` of the mirror. An entry whose type or stamp does not
/// read fails the read. A file that went between the list and its stamp is no entry.
fn read_folder(dir: &Path) -> std::io::Result<Vec<(String, Found)>> {
    let mut found = Vec::new();
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let name = entry.file_name().to_string_lossy().into_owned();
        let kind = entry.file_type()?;
        let what = if kind.is_dir() {
            Found::Folder
        } else if kind.is_file() {
            match stamp_checked(&entry.path())? {
                Some(stamp) => Found::File(stamp),
                None => continue,
            }
        } else {
            Found::Other
        };
        found.push((name, what));
    }
    Ok(found)
}

/// The regular files of the mirror at `volume` with their stamps, and its folders, by their
/// paths, through `read`. A symbolic link and a temporary file of a write are no file of
/// the device. A folder or a file that does not read fails the scan: a write-back never
/// takes it for a file that the sync deleted.
fn scan(
    volume: &Path,
    read: ReadFolder,
) -> Result<(BTreeMap<String, Stamp>, BTreeSet<String>), MtpError> {
    let mut files = BTreeMap::new();
    let mut folders = BTreeSet::new();
    let mut stack = vec![(volume.to_owned(), String::new())];
    while let Some((dir, prefix)) = stack.pop() {
        let entries = read(&dir).map_err(|e| local_error(&dir, e))?;
        for (name, what) in entries {
            let path = if prefix.is_empty() {
                name.clone()
            } else {
                format!("{prefix}/{name}")
            };
            match what {
                Found::Folder => {
                    folders.insert(path.clone());
                    stack.push((dir.join(&name), path));
                }
                Found::File(stamp) if !temporary(&name) => {
                    files.insert(path, stamp);
                }
                Found::File(_) | Found::Other => {}
            }
        }
    }
    Ok((files, folders))
}

#[cfg(test)]
#[path = "mirror_tests.rs"]
mod tests;
