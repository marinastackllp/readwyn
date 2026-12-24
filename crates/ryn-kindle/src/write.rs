use ryn_text::text;
use std::path::{Path, PathBuf};

use ryn_api::Timestamp;
use ryn_device::Membership;
use ryn_device::journal::{FileChange, temp_of};

use ryn_device::files::{FatFolders, FileFinder};

use crate::{
    KindleDevice, KindleError, MAX_STATE_FILE, header, mbp, read_error, read_limited, sidecar_in,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProgressChange {
    pub path: String,
    pub percent: u8,
    pub last_read: Option<Timestamp>,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct KindleWriteReport {
    pub backup: PathBuf,
    pub progress: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct KindleSyncReport {
    /// A write without a change, or with new files only, leaves no folder: use
    /// [`KindleSyncReport::made_backup`].
    pub backup: PathBuf,
    pub progress: u32,
    pub added: u32,
    pub removed: u32,
}

impl KindleSyncReport {
    pub fn made_backup(&self) -> Option<&Path> {
        let changed = self.progress + self.added + self.removed > 0;
        (changed && self.backup.is_dir()).then_some(self.backup.as_path())
    }
}

#[derive(Clone, Copy, PartialEq)]
struct Place {
    position: u32,
    /// In seconds since 1970.
    read_at: u32,
}

impl Place {
    fn of(mbp: &mbp::Mbp) -> Option<Place> {
        Some(Place {
            position: mbp.last_read?,
            read_at: mbp.modified.unwrap_or(0),
        })
    }
}

enum Expect {
    Position { book: String, place: Place },
    Collections,
}

pub(crate) fn backup_folder(root: &Path, at: Timestamp, suffix: &str) -> PathBuf {
    ryn_device::backups::backup_name(root, at, suffix)
}

impl KindleDevice {
    pub fn backup_suffix(&self) -> String {
        ryn_device::backups::device_suffix("-kindle", self.device_id().as_deref())
    }

    pub fn progress_target(&self, path: &str) -> Result<(PathBuf, u32), String> {
        self.progress_target_with(path, &mut FileFinder::new(), &FatFolders::default())
    }

    pub fn progress_target_with(
        &self,
        path: &str,
        finder: &mut FileFinder,
        folders: &FatFolders,
    ) -> Result<(PathBuf, u32), String> {
        let file = ryn_device::files::device_file(&self.mount, path)
            .ok()
            .filter(|_| !path.starts_with("card:"))
            .and_then(|_| finder.find(&self.mount, path))
            .ok_or_else(|| text!("kindle-book-not-there").to_owned())?;
        let length = header::read_header(&file)
            .map(|h| h.text_length)
            .filter(|&l| l > 0)
            .ok_or_else(|| text!("kindle-no-position").to_owned())?;
        let mbp_file = sidecar_in(&file, "mbp", folders)
            .ok_or_else(|| text!("kindle-not-opened").to_owned())?;
        let data = read_limited(&mbp_file, MAX_STATE_FILE)
            .ok_or_else(|| text!("kindle-file-unreadable").to_owned())?;
        mbp::set_last_read(&data, 0, 0).map_err(|_| text!("kindle-file-form").to_owned())?;
        Ok((mbp_file, length))
    }

    /// Each file gets the last-read date of the library, so that the next Device → Readwyn offers
    /// no change.
    pub fn write_progress(
        &self,
        changes: &[ProgressChange],
        backup_root: &Path,
        now: Timestamp,
    ) -> Result<KindleWriteReport, KindleError> {
        let report = self.write_sync(changes, &[], &[], backup_root, now)?;
        Ok(KindleWriteReport {
            backup: report.backup,
            progress: report.progress,
        })
    }

    pub fn write_sync(
        &self,
        progress: &[ProgressChange],
        adds: &[Membership],
        removes: &[Membership],
        backup_root: &Path,
        now: Timestamp,
    ) -> Result<KindleSyncReport, KindleError> {
        let _write = ryn_device::facts::begin_write(&self.mount);
        let mut report = KindleSyncReport::default();
        let mut changes = Vec::new();
        let mut expects = Vec::new();
        let mut finder = FileFinder::new();
        let folders = FatFolders::default();
        for change in progress {
            if let Some((file, place)) = self.progress_change(change, now, &mut finder, &folders)? {
                changes.push(file);
                expects.push(Expect::Position {
                    book: change.path.clone(),
                    place,
                });
                report.progress += 1;
            }
        }
        if !adds.is_empty() || !removes.is_empty() {
            changes.push(self.collections_change(adds, removes, now)?);
            expects.push(Expect::Collections);
            report.added = adds.len() as u32;
            report.removed = removes.len() as u32;
        }
        let suffix = self.backup_suffix();
        let backup = if changes.is_empty() {
            backup_folder(backup_root, now, &suffix)
        } else {
            ryn_device::backups::new_backup_folder(backup_root, now, &suffix)
                .map_err(ryn_device::mac_error(backup_root))?
        };
        report.backup = backup.clone();
        let check = |i: usize, change: &FileChange| match expects.get(i) {
            Some(Expect::Position { book, place }) => {
                self.check_position(&change.path, book, *place)
            }
            Some(Expect::Collections) => self.check_collections(adds, removes),
            None => Ok(()),
        };
        ryn_device::journal::write_files(&self.mount, &backup, &changes, check)?;
        // A failed prune does not undo the sync: the next write prunes again.
        let _ = ryn_device::backups::prune_backups(backup_root, &suffix, &backup);
        Ok(report)
    }

    fn progress_change(
        &self,
        change: &ProgressChange,
        now: Timestamp,
        finder: &mut FileFinder,
        folders: &FatFolders,
    ) -> Result<Option<(FileChange, Place)>, KindleError> {
        let (file, length) = self
            .progress_target_with(&change.path, finder, folders)
            .map_err(KindleError::Invalid)?;
        let position = (u64::from(change.percent.min(100)) * u64::from(length) / 100)
            .min(u64::from(length.saturating_sub(1))) as u32;
        let old = read_limited(&file, MAX_STATE_FILE).ok_or_else(|| {
            KindleError::Invalid(text!(
                "kindle-position-unreadable",
                path = change.path.as_str()
            ))
        })?;
        let at = change.last_read.unwrap_or(now);
        let read_at = (at.0 / 1000).clamp(0, i64::from(u32::MAX)) as u32;
        let place = Place { position, read_at };
        let found = mbp::read(&old).as_ref().and_then(Place::of);
        if found.is_some_and(|found| {
            found == place || (change.last_read.is_none() && found.position == position)
        }) {
            return Ok(None);
        }
        let new = mbp::set_last_read(&old, position, read_at)
            .map_err(|e| KindleError::Invalid(e.to_string()))?;
        let path = self.relative(&file)?;
        Ok(Some((
            FileChange {
                temp: temp_of(&path),
                path,
                old: Some(old),
                new,
            },
            place,
        )))
    }

    fn check_position(&self, path: &str, book: &str, place: Place) -> Result<(), KindleError> {
        let file = self.mount.join(path);
        let data = ryn_device::files::read_device_file_checked(&file, MAX_STATE_FILE)
            .map_err(read_error(&file))?;
        let found = data.as_deref().and_then(mbp::read);
        if found.as_ref().and_then(Place::of) != Some(place) {
            return Err(KindleError::Invalid(text!(
                "kindle-position-not-back",
                path = book
            )));
        }
        Ok(())
    }

    pub(crate) fn relative(&self, file: &Path) -> Result<String, KindleError> {
        let relative = file.strip_prefix(&self.mount).map_err(|_| {
            KindleError::Invalid(format!(
                // Not UI text: an error for developers: the files of a write are on the Kindle.
                "`{}` is not on the Kindle",
                file.display()
            ))
        })?;
        let parts: Vec<String> = relative
            .components()
            .map(|c| c.as_os_str().to_string_lossy().into_owned())
            .collect();
        Ok(parts.join("/"))
    }
}

#[cfg(test)]
#[path = "write_no_links_and_bounded_reads_tests.rs"]
mod write_no_links_and_bounded_reads_tests;

#[cfg(test)]
#[path = "write_sync_tests.rs"]
mod write_sync_tests;
