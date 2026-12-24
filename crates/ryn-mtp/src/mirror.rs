use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use ryn_api::fault::Fault;
use ryn_hash::sha256_hex;
use serde::{Deserialize, Serialize};

use crate::responder::{Entry, Responder, split};
use crate::select::{self, Kind, Plan};
use crate::{Maker, MtpError, SkipReason, Skipped};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct Copied {
    /// On the device, not in the mirror.
    size: u64,
    modified: Option<i64>,
    kind: Kind,
    /// Of the file of the mirror, as the mirror wrote it. `local` is its modification time in
    /// nanoseconds since 1970.
    len: u64,
    local: Option<u64>,
    sha256: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
struct Manifest {
    files: BTreeMap<String, Copied>,
    folders: BTreeSet<String>,
    system_shown: bool,
    left_out: Vec<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct WriteReport {
    pub written: Vec<String>,
    pub deleted: Vec<String>,
    pub skipped: Vec<Skipped>,
    pub backup: Option<PathBuf>,
}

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
    log::warn!("{}: {error}", path.display());
    let fault = Fault::of_io(path, &error).unwrap_or(Fault::DiskError);
    MtpError::Local(fault.message())
}

type Stamp = (u64, Option<u64>);

fn stamp(path: &Path) -> Option<Stamp> {
    stamp_checked(path).ok().flatten()
}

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

fn temporary(name: &str) -> bool {
    ryn_api::fs_temp::temporary_process(name).is_some()
}

/// Not backed up and not compared: a sent book can replace a large book of the device.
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

/// Readwyn only reads `vocab.db`: a change of its files in the mirror comes from SQLite, never from
/// the sync.
fn read_only(maker: Maker, path: &str) -> bool {
    maker == Maker::Kindle && ryn_kindle::vocab::is_vocab_file(path)
}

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
    slot: PathBuf,
    volume: PathBuf,
    manifest: Manifest,
    stale: Option<MtpError>,
    read_folder: ReadFolder,
    write_file: WriteFile,
}

impl Mirror {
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

    pub fn volume(&self) -> &Path {
        &self.volume
    }

    pub fn system_shown(&self) -> bool {
        self.manifest.system_shown
    }

    pub fn left_out(&self) -> &[String] {
        &self.manifest.left_out
    }

    pub fn partial(&self, path: &str) -> bool {
        self.manifest
            .files
            .get(path)
            .is_some_and(|c| c.kind != Kind::Full)
    }

    pub fn size(&self, path: &str) -> Option<u64> {
        self.manifest.files.get(path).map(|c| c.size)
    }

    fn save(&self) -> Result<(), MtpError> {
        let bytes =
            serde_json::to_vec(&self.manifest).map_err(|e| MtpError::Local(e.to_string()))?;
        let file = self.slot.join("manifest.json");
        ryn_api::fs_temp::replace(&file, &bytes).map_err(|e| local_error(&file, e))
    }

    pub fn stale(&self) -> bool {
        self.stale.is_some()
    }

    pub(crate) fn drop_changes(&mut self) {
        self.stale.get_or_insert(MtpError::Busy);
    }

    pub fn refresh(&mut self, responder: &mut dyn Responder) -> Result<(), MtpError> {
        let result = self.refresh_files(responder);
        self.stale = result.as_ref().err().cloned();
        result
    }

    fn refresh_files(&mut self, responder: &mut dyn Responder) -> Result<(), MtpError> {
        fs::create_dir_all(&self.volume).map_err(|e| local_error(&self.volume, e))?;
        responder.forget();
        let mut plan = select::plan(self.maker, responder)?;
        self.download(responder, plan.files.iter())?;
        self.make_folders(&plan)?;
        if self.maker == Maker::Kindle {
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
                let texts = plan.files.iter().filter(|(_, (_, k))| *k == Kind::Text);
                self.download(responder, texts)?;
            }
        }
        self.tidy(&plan)?;
        self.manifest.folders = plan.folders;
        self.manifest.system_shown = plan.system_shown;
        self.manifest.left_out = plan.left_out;
        self.save()
    }

    fn download<'p>(
        &mut self,
        responder: &mut dyn Responder,
        files: impl Iterator<Item = (&'p String, &'p (Entry, Kind))>,
    ) -> Result<(), MtpError> {
        for (path, (entry, kind)) in files {
            let local = self.volume.join(path);
            // The text also serves for a head or a stand-in, so that the text of a book with
            // highlights stays between two refreshes.
            let serves = |held: Kind| {
                held == *kind
                    || held == Kind::Full
                    || (held == Kind::Text && matches!(kind, Kind::Head | Kind::StandIn))
            };
            let held = self.manifest.files.get(path).filter(|c| {
                c.size == entry.size
                    && c.modified == entry.modified
                    && serves(c.kind)
                    && stamp(&local) == Some((c.len, c.local))
            });
            let compares = entry.modified.is_none() && *kind == Kind::Full;
            if held.is_some() && !compares {
                continue;
            }
            let bytes = match kind {
                Kind::Full => responder.read(path, entry.size)?,
                Kind::Head => head(responder, path, entry.size)?,
                Kind::Text => text(responder, path, entry.size)?,
                Kind::StandIn => Vec::new(),
            };
            // A new write gives the file a new time, which the sync takes as the time of a reading.
            if held.is_some_and(|c| c.sha256 == sha256_hex(&bytes)) {
                continue;
            }
            let copied = self.put(path, &bytes, entry, *kind)?;
            self.manifest.files.insert(path.clone(), copied);
        }
        Ok(())
    }

    fn put(&self, path: &str, bytes: &[u8], entry: &Entry, kind: Kind) -> Result<Copied, MtpError> {
        let local = self.volume.join(path);
        if let Some(parent) = local.parent() {
            fs::create_dir_all(parent).map_err(|e| local_error(parent, e))?;
        }
        if local.is_dir() {
            fs::remove_dir_all(&local).map_err(|e| local_error(&local, e))?;
        }
        (self.write_file)(&local, bytes).map_err(|e| local_error(&local, e))?;
        // The sync of a Kindle takes the time of a reading from the time of its file.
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

    /// Also if the device hides them: the core finds no Kindle without `documents/` and `system/`.
    fn always(&self) -> &'static [&'static str] {
        match self.maker {
            Maker::Kindle => &[ryn_kindle::DOCUMENTS, "system"],
            Maker::Tolino => &[],
        }
    }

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
        folders.sort_by_key(|f| std::cmp::Reverse(f.matches('/').count()));
        for folder in folders {
            let path = self.volume.join(folder);
            if fs::read_dir(&path).is_ok_and(|mut d| d.next().is_none()) {
                fs::remove_dir(&path).map_err(|e| local_error(&path, e))?;
            }
        }
        Ok(())
    }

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
        if entry.modified.is_none() && copied.kind == Kind::Full && !book_file(self.maker, path) {
            let now = responder.read(path, entry.size)?;
            if sha256_hex(&now) != self.device_hash(path) {
                return Ok(Err(Some(SkipReason::ChangedOnDevice)));
            }
        }
        Ok(Ok(()))
    }

    fn device_hash(&self, path: &str) -> String {
        self.manifest
            .files
            .get(path)
            .map(|c| c.sha256.clone())
            .unwrap_or_default()
    }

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

    /// The files go before their folders, the deepest folder first: an MTP device deletes no folder
    /// that is not empty.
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
        // The old book stays, and so do the files that the Kindle keeps for it.
        deletes.retain(|path| !self.is_beside_a_skipped_book(report, path));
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

    fn is_beside_a_skipped_book(&self, report: &WriteReport, path: &str) -> bool {
        let kept = |skipped: &Skipped| {
            book_file(self.maker, &skipped.path)
                && skipped
                    .path
                    .rsplit_once('.')
                    .and_then(|(stem, _)| path.strip_prefix(stem))
                    .is_some_and(|rest| rest.starts_with('.'))
        };
        !book_file(self.maker, path) && report.skipped.iter().any(kept)
    }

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

/// The most bytes that the head of one EPUB reads from the device. A real book takes some KB to
/// some hundred KB.
const MAX_EPUB_HEAD_READ: u64 = 32 << 20;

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

/// The most bytes that the text of one book reads from the device: the text part, and the Palm
/// header, the list of records, and record 0 (at most about 1.5 MiB).
const MAX_TEXT_READ: u64 = ryn_kindle::capture::MAX_TEXT_PART + (4 << 20);

/// A device without a partial read sends the file from its start for each range, so there one read
/// takes the start of the book once.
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

struct RangeReader<'a> {
    responder: &'a mut dyn Responder,
    path: &'a str,
    size: u64,
    pos: u64,
    block: Option<(u64, Vec<u8>)>,
    read: u64,
    limit: u64,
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

    fn fetch(&mut self, start: u64, len: u64) -> std::io::Result<Vec<u8>> {
        self.read += len;
        if self.read > self.limit {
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
        // Not UI text: an error of the reader of the ZIP archive.
        self.pos = pos.ok_or_else(|| std::io::Error::other("a seek before the start"))?;
        Ok(self.pos)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Found {
    Folder,
    File(Stamp),
    Other,
}

type ReadFolder = fn(&Path) -> std::io::Result<Vec<(String, Found)>>;

type WriteFile = fn(&Path, &[u8]) -> std::io::Result<()>;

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

/// A folder or a file that does not read must fail the scan: the write-back takes a missing file as
/// a delete by the sync.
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
