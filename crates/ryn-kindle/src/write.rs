//! The guarded write of the reading state of a Kindle. `docs/devices/kindle.md` gives the rules.
//!
//! A sync writes all its files as one step (`ryn_device::journal`):
//!
//! 1. Before a write, each old file goes to `<backups>/<time>-kindle.<id>/<path on the device>`
//!    on the Mac, and the journal of the write goes beside it. The device gets no extra
//!    files.
//! 2. Each new file goes to a temporary name beside the old one, and a rename puts it in
//!    place, so a removed device never holds a partial file.
//! 3. Each file is read back and must give the new values.
//!
//! If a write or a read back fails, every file of the sync gets its old content back. If
//! the app stops in the middle, the next start or the next sync of the Kindle puts them
//! back (`docs/devices/kindle.md`, "A sync that stops").

use ryn_text::text;
use std::path::{Path, PathBuf};

use ryn_api::Timestamp;
use ryn_device::Membership;
use ryn_device::journal::{FileChange, temp_of};

use ryn_device::files::{FatFolders, FileFinder};

use crate::{
    KindleDevice, KindleError, MAX_STATE_FILE, header, io_error, mbp, read_limited, sidecar_in,
};

/// The progress of one book, to the device: a whole percent and the time of the last
/// reading. The `.mbp` file of a classic Kindle takes the position of the percent: the
/// percent times the text length, at most the text length minus 1. A Kindle keeps no
/// reading status, no rating, and no time read in a file that Readwyn can reach, so the
/// sync has no rows of them in either direction.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProgressChange {
    /// The book path, as [`ryn_device::DeviceBook::path`].
    pub path: String,
    pub percent: u8,
    /// The library's last-read date of the book. The `.mbp` file takes it as the time of
    /// the last reading; without it, the time of the write.
    pub last_read: Option<Timestamp>,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct KindleWriteReport {
    pub backup: PathBuf,
    pub progress: u32,
}

/// What a sync wrote to a Kindle.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct KindleSyncReport {
    /// The name of the backup folder of the write. A write without a change, or with new
    /// files only, leaves no folder: use [`KindleSyncReport::made_backup`].
    pub backup: PathBuf,
    /// The books whose position went to the device. A book whose file holds the position
    /// already gets no write.
    pub progress: u32,
    /// Books put in a collection and taken out of one.
    pub added: u32,
    pub removed: u32,
}

impl KindleSyncReport {
    /// The backup folder of the write, if the write backed up an old file of the Kindle. A
    /// write without a change makes no backup, and a write of new files only has no old
    /// file to back up: its folder goes after the write.
    pub fn made_backup(&self) -> Option<&Path> {
        let changed = self.progress + self.added + self.removed > 0;
        (changed && self.backup.is_dir()).then_some(self.backup.as_path())
    }
}

/// What the read back of a written file must find.
enum Expect {
    /// The last-read position of the book at the path.
    Position { book: String, position: u32 },
    /// Each book in its new collections and out of the others.
    Collections,
}

/// The name of the backup folder of a write at `at` to the Kindle of the suffix `suffix`
/// ([`KindleDevice::backup_suffix`]): `2026-11-03T09-30-00Z-kindle.1a2b3c4d`.
pub(crate) fn backup_folder(root: &Path, at: Timestamp, suffix: &str) -> PathBuf {
    ryn_device::backups::backup_name(root, at, suffix)
}

impl KindleDevice {
    /// The suffix of the names of the backups of this Kindle: `-kindle` and the start of its
    /// ID (`ryn_device::backups::device_suffix`). The backups of each Kindle stay apart.
    pub fn backup_suffix(&self) -> String {
        ryn_device::backups::device_suffix("-kindle", self.device_id().as_deref())
    }

    /// The `.mbp` file of a book and its text length, if the progress of the book can go
    /// to the device. The reason otherwise, for the review, which leaves the book out and
    /// says that progress stays in Readwyn: the book file is not on the Kindle, the format
    /// keeps no position, the Kindle has not opened the book, or the Kindle's file of the
    /// book cannot be read or has a form that Readwyn does not change.
    pub fn progress_target(&self, path: &str) -> Result<(PathBuf, u32), String> {
        self.progress_target_with(path, &mut FileFinder::new(), &FatFolders::default())
    }

    /// [`KindleDevice::progress_target`] with the file of the book found through `finder`
    /// and the `.mbp` file beside it through the folders that `folders` has read: a sync or
    /// a write of the progress of many books reads each folder of the device once
    /// (`docs/security.md`).
    pub fn progress_target_with(
        &self,
        path: &str,
        finder: &mut FileFinder,
        folders: &FatFolders,
    ) -> Result<(PathBuf, u32), String> {
        // A path through a symbolic link of the volume is not on the Kindle: the write
        // must not reach a file of the Mac (`docs/security.md`). The check of the path is
        // the one of `KindleDevice::file_of`: a Kindle has no card, and the path is a
        // device path without a link ([`ryn_device::files::device_file`]). The finder
        // takes no link in a part that it finds in another Unicode form or letter case.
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
        // At most `MAX_STATE_FILE` bytes of a regular file: a FIFO or a link to `/dev/zero`
        // on a crafted volume gives the error (`docs/security.md`).
        let data = read_limited(&mbp_file, MAX_STATE_FILE)
            .ok_or_else(|| text!("kindle-file-unreadable").to_owned())?;
        mbp::set_last_read(&data, 0, 0).map_err(|_| text!("kindle-file-form").to_owned())?;
        Ok((mbp_file, length))
    }

    /// Writes the progress of books to the device: the last-read position of each `.mbp`
    /// file, after a backup of each file. The modification date of each file is the
    /// last-read date of its change (the library's last-read date of the book, so the next
    /// Device → Readwyn finds the same progress and offers no change), else `now` (a book
    /// without a last-read date in the library).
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

    /// Writes what a sync gives the device as one step: the progress of books (`progress`)
    /// and, on a classic Kindle, the books put into collections (`adds`) and taken out
    /// (`removes`). Each file goes after a backup and is read back. If a write or a read
    /// back fails, each file of the sync gets its old content back, and the answer is the
    /// error (`ryn_device::journal::write_files`). `now` is the modification date of the
    /// files and the time of the backup folder.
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
        // One read of each folder for all the books: the write renames each `.mbp` file
        // over itself, so the names of the folders stay as the finders read them.
        let mut finder = FileFinder::new();
        let folders = FatFolders::default();
        for change in progress {
            if let Some((file, position)) =
                self.progress_change(change, now, &mut finder, &folders)?
            {
                changes.push(file);
                expects.push(Expect::Position {
                    book: change.path.clone(),
                    position,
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
        // Each write with a change has its own backup folder: a second write in the same
        // second takes the next free second (`ryn_device::backups::new_backup_folder`).
        let suffix = self.backup_suffix();
        let backup = if changes.is_empty() {
            backup_folder(backup_root, now, &suffix)
        } else {
            ryn_device::backups::new_backup_folder(backup_root, now, &suffix)
                .map_err(ryn_device::mac_error(backup_root))?
        };
        report.backup = backup.clone();
        let check = |i: usize, change: &FileChange| match expects.get(i) {
            Some(Expect::Position { book, position }) => {
                self.check_position(&change.path, book, *position)
            }
            Some(Expect::Collections) => self.check_collections(adds, removes),
            None => Ok(()),
        };
        ryn_device::journal::write_files(&self.mount, &backup, &changes, check)?;
        // Only the newest backups of each Kindle stay; the Kobo backups are pruned by their
        // own writes (`docs/security.md`). The files of the Kindle are written: a failed
        // sync of the prune does not undo the sync, and an old backup that comes back after
        // a power loss does no harm. The next write prunes it again.
        let _ = ryn_device::backups::prune_backups(backup_root, &suffix, &backup);
        Ok(report)
    }

    /// The new `.mbp` file of one change of progress, and the position that it holds.
    /// `None` if the file holds that position already: the book needs no write. The file of
    /// the book and its `.mbp` file are found through `finder` and `folders`
    /// ([`KindleDevice::progress_target_with`]). The time of the last reading is the
    /// last-read date of the change, else `now`.
    fn progress_change(
        &self,
        change: &ProgressChange,
        now: Timestamp,
        finder: &mut FileFinder,
        folders: &FatFolders,
    ) -> Result<Option<(FileChange, u32)>, KindleError> {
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
        if mbp::read(&old).and_then(|m| m.last_read) == Some(position) {
            return Ok(None);
        }
        let at = change.last_read.unwrap_or(now);
        let seconds = (at.0 / 1000).clamp(0, i64::from(u32::MAX)) as u32;
        let new = mbp::set_last_read(&old, position, seconds)
            .map_err(|e| KindleError::Invalid(e.to_string()))?;
        let path = self.relative(&file)?;
        Ok(Some((
            FileChange {
                temp: temp_of(&path),
                path,
                old: Some(old),
                new,
            },
            position,
        )))
    }

    /// Reads back the `.mbp` file `path` (relative to the mount) of the book `book`: it
    /// must hold `position`. A fault of the disk gives its error.
    fn check_position(&self, path: &str, book: &str, position: u32) -> Result<(), KindleError> {
        let file = self.mount.join(path);
        let data = ryn_device::files::read_device_file_checked(&file, MAX_STATE_FILE)
            .map_err(io_error(&file))?;
        let found = data.as_deref().and_then(mbp::read);
        if found.and_then(|m| m.last_read) != Some(position) {
            return Err(KindleError::Invalid(text!(
                "kindle-position-not-back",
                path = book
            )));
        }
        Ok(())
    }

    /// `file` relative to the mount, with `/` between the parts.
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
