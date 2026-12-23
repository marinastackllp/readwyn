//! The backups of the e-readers under "Backups" of Settings › E-readers
//! (`SettingsDevicesBackups.dc.html`): the backups of each e-reader, the newest first, with
//! "Restore…" for each. The alert of a restore tells what the e-reader loses, and its
//! default button runs the sync Device → Readwyn first (`SettingsDevicesRestore.dc.html`,
//! `docs/process.md`, "The data of the user"). Without an open library, no sync can run
//! first (`SettingsDevicesRestoreNoLibrary.dc.html`). After the restore, a note names the new
//! backup that undoes it (`SettingsDevicesRestored.dc.html`).
//!
//! The backups and the e-reader are on this computer: the client runs the two calls in the
//! core of this computer, also while the window shows the libraries of another Mac
//! (`docs/engine/backend-calls.md`).

use std::collections::HashSet;
use std::path::PathBuf;

use ryn_api::{
    ApiResult, Backend, DeviceBackup, DeviceInfo, DeviceKind, KnownDevice, LibraryId,
    RestoreReport, Timestamp,
};

/// The backups that the list of an e-reader shows before "Show all N backups".
pub const SHOWN_BACKUPS: usize = 3;

/// The names of files that the line of a backup gives before "and N more".
const NAMED_FILES: usize = 3;

/// The state of the backups under "Backups".
#[derive(Debug, Clone, Default, PartialEq)]
pub struct BackupsState {
    /// The backups of the last load, the newest first. Empty before the first load and
    /// after a load that failed.
    list: Vec<DeviceBackup>,
    /// The lists that show all their backups ([`BackupGroup::key`]).
    expanded: HashSet<String>,
    /// The alert of "Restore…".
    asked: Option<RestoreAsk>,
    /// The name of the backup whose restore runs.
    running: Option<String>,
    /// The note after the last restore.
    done: Option<String>,
}

/// The backup of the alert, and the e-reader that it goes back to.
#[derive(Debug, Clone, PartialEq)]
struct RestoreAsk {
    backup: DeviceBackup,
    target: RestoreTarget,
}

/// The connected e-reader that a backup goes back to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RestoreTarget {
    /// The name of the e-reader, as "Your e-readers" shows it.
    pub name: String,
    pub mount: PathBuf,
    /// The key of the e-reader ([`DeviceInfo::key`]): its options for the sync first, and
    /// the check that the restore goes to this e-reader.
    pub key: Option<String>,
}

/// The list of the backups of one e-reader.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BackupGroup {
    /// The kind and the device of the backups: `Kobo.1a2b3c4d`, or `other.Kobo` for the
    /// backups of an e-reader that Readwyn does not know.
    pub key: String,
    /// The name of the e-reader, or "Other Kobo backups".
    pub name: String,
    /// The e-reader is connected: the head shows "Connected" after a green dot.
    pub connected: bool,
    /// The muted line of the head of an e-reader that is not connected.
    pub line: Option<String>,
    pub rows: Vec<BackupRow>,
    /// "Show all 7 backups", while the list shows only the newest backups.
    pub show_all: Option<String>,
}

/// A backup of a list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BackupRow {
    /// The name of the backup ([`DeviceBackup::name`]).
    pub name: String,
    /// The time of the backup: "Today, 14:02", "3 Dec, 20:19".
    pub time: String,
    /// What the backup holds: "The Kobo database", "2 files: Emma.mbp, collections.json".
    pub what: String,
    /// The name of "Restore…" for a screen reader.
    pub spoken: String,
    /// Why "Restore…" is dimmed. `None` if it restores.
    pub blocked: Option<String>,
    /// The restore of this backup runs: the button says "Restoring…".
    pub running: bool,
}

/// The text of the alert of a restore.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RestoreAlert {
    pub title: String,
    pub text: String,
    /// The alert offers "Sync first, then restore": a library is open.
    pub sync_first: bool,
}

/// A restore that a button of the alert gives ([`restore`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RestoreRequest {
    /// The name of the backup.
    pub backup: String,
    /// The time of the backup in a line, for the note after the restore.
    pub time: String,
    pub target: RestoreTarget,
    /// The library of the sync Device → Readwyn that runs first, if any.
    pub sync_first: Option<LibraryId>,
}

impl BackupsState {
    /// The backups of a load of the tab. A load that failed shows no list: the message of
    /// the error goes to the message line of the window, and the rest of the tab shows.
    pub fn apply_list(&mut self, reply: ApiResult<Vec<DeviceBackup>>) -> Option<String> {
        match reply {
            Ok(mut list) => {
                // The newest first, also if the backend gives another order. The name starts
                // with the time, so a name of the same second keeps its place.
                list.sort_by(|a, b| b.time.cmp(&a.time));
                self.list = list;
                None
            }
            Err(error) => {
                self.list.clear();
                Some(error.message)
            }
        }
    }

    /// The lists of the backups: the lists of the connected e-readers first, then the
    /// others, each in the order of its newest backup. `ereaders` are the e-readers of
    /// "Your e-readers", `connected` the devices of the last check.
    pub fn groups(
        &self,
        ereaders: &[KnownDevice],
        connected: &[DeviceInfo],
        now: Timestamp,
        offset: i64,
    ) -> Vec<BackupGroup> {
        let mut groups: Vec<BackupGroup> = Vec::new();
        for backup in &self.list {
            let owner = owner(backup, ereaders, connected);
            let index = match groups.iter().position(|g| g.key == owner.key) {
                Some(index) => index,
                None => {
                    groups.push(BackupGroup {
                        key: owner.key.clone(),
                        name: owner.name.clone(),
                        connected: owner.connected,
                        line: (owner.known && !owner.connected).then(|| {
                            ryn_text::text!("settings-ereaders-backups-not-connected").to_owned()
                        }),
                        rows: Vec::new(),
                        show_all: None,
                    });
                    groups.len() - 1
                }
            };
            let group = &mut groups[index];
            if group.rows.len() >= SHOWN_BACKUPS && !self.expanded.contains(&group.key) {
                // Counted below: the list shows "Show all N backups".
                group.show_all = Some(String::new());
                continue;
            }
            let target = target(backup, ereaders, connected, &owner);
            // The e-reader that the button names: the e-reader that the backup goes back
            // to, else the e-reader of the list, else the kind ("Other Kobo backups").
            let device = match (&target, owner.is_other()) {
                (Ok(target), _) => target.name.clone(),
                (Err(_), false) => owner.name.clone(),
                (Err(_), true) => backup.kind.maker().to_owned(),
            };
            let blocked = if self.running.is_some() {
                // One restore at a time: the row of the restore says "Restoring…".
                Some(ryn_text::text!("settings-ereaders-restoring").to_owned())
            } else {
                target.err()
            };
            group.rows.push(BackupRow {
                name: backup.name.clone(),
                time: time_of(backup, now, offset, false),
                what: what_of(backup),
                spoken: ryn_text::text!(
                    "settings-ereaders-restore-spoken",
                    time = time_of(backup, now, offset, true),
                    device = device.as_str()
                ),
                blocked,
                running: self.running.as_deref() == Some(backup.name.as_str()),
            });
        }
        for group in &mut groups {
            if group.show_all.is_some() {
                let count = self.list_of(&group.key, ereaders, connected);
                group.show_all = Some(ryn_text::text!(
                    "settings-ereaders-backups-show-all",
                    count = count
                ));
            }
        }
        // The lists of the connected e-readers first; `sort_by_key` keeps the order of the
        // newest backup within each part.
        groups.sort_by_key(|g| !g.connected);
        groups
    }

    /// The count of the backups of the list `key`.
    fn list_of(&self, key: &str, ereaders: &[KnownDevice], connected: &[DeviceInfo]) -> usize {
        self.list
            .iter()
            .filter(|b| owner(b, ereaders, connected).key == key)
            .count()
    }

    /// "Show all N backups" of the list `key`.
    pub fn show_all(&mut self, key: &str) {
        self.expanded.insert(key.to_owned());
    }

    /// "Restore…" of the backup `name`: the alert asks first. False if the backup has no
    /// connected e-reader that Readwyn can read, or a restore runs.
    pub fn ask_restore(
        &mut self,
        name: &str,
        ereaders: &[KnownDevice],
        connected: &[DeviceInfo],
    ) -> bool {
        if self.running.is_some() {
            return false;
        }
        let Some(backup) = self.list.iter().find(|b| b.name == name) else {
            return false;
        };
        let owner = owner(backup, ereaders, connected);
        let Ok(target) = target(backup, ereaders, connected, &owner) else {
            return false;
        };
        self.done = None;
        self.asked = Some(RestoreAsk {
            backup: backup.clone(),
            target,
        });
        true
    }

    /// The text of the alert, or `None` if it does not show. `library` is the library of the
    /// library window: without one, no sync can run first.
    pub fn restore_alert(
        &self,
        library: Option<&LibraryId>,
        now: Timestamp,
        offset: i64,
    ) -> Option<RestoreAlert> {
        let RestoreAsk { backup, target } = self.asked.as_ref()?;
        let device = target.name.as_str();
        let title = ryn_text::text!(
            "settings-ereaders-restore-title",
            time = time_of(backup, now, offset, true),
            device = device
        );
        let mut text = match backup.kind {
            DeviceKind::Kobo => {
                ryn_text::text!("settings-ereaders-restore-kobo-text", device = device)
            }
            kind => ryn_text::text!(
                "settings-ereaders-restore-files-text",
                device = device,
                files = file_names(backup).as_str(),
                maker = kind.maker()
            ),
        };
        let sync_first = library.is_some();
        if sync_first {
            text.push_str(ryn_text::sentence_separator());
            text.push_str(crate::sync::directions_whole_message(ryn_text::text!(
                "settings-ereaders-restore-sync-text"
            )));
        }
        Some(RestoreAlert {
            title,
            text,
            sync_first,
        })
    }

    /// A button of the alert that restores: the alert closes, and gives the restore, with
    /// the sync Device → Readwyn into `library` first if `sync_first`. A second press gives
    /// nothing. The row of the backup says "Restoring…" until [`Self::apply_restore`].
    pub fn take_restore(
        &mut self,
        library: Option<LibraryId>,
        sync_first: bool,
        now: Timestamp,
        offset: i64,
    ) -> Option<RestoreRequest> {
        let RestoreAsk { backup, target } = self.asked.take()?;
        self.running = Some(backup.name.clone());
        Some(RestoreRequest {
            time: time_of(&backup, now, offset, true),
            backup: backup.name,
            target,
            sync_first: library.filter(|_| sync_first),
        })
    }

    /// True while the alert of a restore shows.
    pub fn asking(&self) -> bool {
        self.asked.is_some()
    }

    /// Cancel or Escape of the alert: the e-reader stays as it is.
    pub fn cancel_restore(&mut self) {
        self.asked = None;
    }

    /// The reply of [`restore`]: the note names the new backup that undoes the restore. An
    /// error gives its message for the message line of the window. The front end loads the
    /// list again in both cases.
    pub fn apply_restore(
        &mut self,
        request: &RestoreRequest,
        reply: ApiResult<RestoreReport>,
        now: Timestamp,
        offset: i64,
    ) -> Option<String> {
        self.running = None;
        let device = request.target.name.as_str();
        let time = request.time.as_str();
        match reply {
            Ok(report) => {
                self.done = Some(match report.backup {
                    Some(new) => ryn_text::text!(
                        "settings-ereaders-restored",
                        time = time,
                        device = device,
                        new = ryn_api::backup_time(&new)
                            .map(|at| crate::sync::day_and_time(at, now, offset, true))
                            .unwrap_or(new)
                    ),
                    None => ryn_text::text!(
                        "settings-ereaders-restored-nothing",
                        time = time,
                        device = device
                    ),
                });
                None
            }
            Err(error) => Some(error.message),
        }
    }

    /// The note after the last restore.
    pub fn note(&self) -> Option<&str> {
        self.done.as_deref()
    }
}

/// The e-reader of a backup, as its list names it.
struct Owner {
    /// [`BackupGroup::key`].
    key: String,
    name: String,
    /// "Your e-readers" lists the e-reader.
    known: bool,
    connected: bool,
}

impl Owner {
    /// The list "Other Kobo backups": no e-reader that Readwyn knows or sees.
    fn is_other(&self) -> bool {
        self.key.starts_with(OTHER)
    }
}

/// The start of the key of a list "Other Kobo backups".
const OTHER: &str = "other.";

/// The ID of the e-reader of the key `key` (`kobo:<id>`).
fn id_of_key(key: &str) -> Option<&str> {
    key.split_once(':').map(|(_, id)| id)
}

/// The e-reader of `backup`: an e-reader of "Your e-readers", or a connected e-reader, whose
/// ID the backup names. Else the list "Other Kobo backups" of its kind.
fn owner(backup: &DeviceBackup, ereaders: &[KnownDevice], connected: &[DeviceInfo]) -> Owner {
    let named = |kind: DeviceKind, id: Option<&str>| id.is_some_and(|id| backup.is_of(kind, id));
    let known = ereaders
        .iter()
        .find(|k| named(DeviceKind::of_key(&k.key), id_of_key(&k.key)));
    let device = connected.iter().find(|d| named(d.kind, d.id.as_deref()));
    match (known, device, &backup.device) {
        (Some(_), _, Some(short)) | (_, Some(_), Some(short)) => Owner {
            key: format!("{}.{short}", backup.kind.maker()),
            name: known
                .map(|k| k.name.clone())
                .or_else(|| device.map(|d| d.shown_name(None, None)))
                .unwrap_or_default(),
            known: known.is_some(),
            connected: device.is_some(),
        },
        _ => Owner {
            key: format!("{OTHER}{}", backup.kind.maker()),
            name: ryn_text::text!(
                "settings-ereaders-backups-other",
                maker = backup.kind.maker()
            ),
            known: false,
            connected: false,
        },
    }
}

/// The connected e-reader that `backup` goes back to, or why it cannot go back. A backup
/// that names a device goes back to that e-reader only. A backup that names none goes back
/// to the one connected e-reader of its kind, as the core allows
/// (`DeviceSync::restore_device_backup_at`).
fn target(
    backup: &DeviceBackup,
    ereaders: &[KnownDevice],
    connected: &[DeviceInfo],
    owner: &Owner,
) -> Result<RestoreTarget, String> {
    let maker = backup.kind.maker();
    let candidates: Vec<&DeviceInfo> = connected
        .iter()
        .filter(|d| d.kind == backup.kind)
        .filter(|d| match backup.device {
            Some(_) => d.id.as_deref().is_some_and(|id| backup.is_of(d.kind, id)),
            None => true,
        })
        .collect();
    let device = match candidates.as_slice() {
        [device] => *device,
        [] if owner.is_other() => {
            return Err(ryn_text::text!(
                "settings-ereaders-restore-connect-other",
                maker = maker
            ));
        }
        [] => {
            return Err(ryn_text::text!(
                "settings-ereaders-restore-connect",
                device = owner.name.as_str()
            ));
        }
        _ => {
            return Err(ryn_text::text!(
                "settings-ereaders-restore-connect-one",
                maker = maker
            ));
        }
    };
    let known = ereaders
        .iter()
        .find(|k| device.key.as_deref() == Some(k.key.as_str()));
    let name = device.shown_name(None, known);
    if !device.readable() {
        return Err(ryn_text::text!(
            "settings-ereaders-restore-unreadable",
            device = name.as_str()
        ));
    }
    Ok(RestoreTarget {
        name,
        mount: device.mount_point.clone(),
        key: device.key.clone(),
    })
}

/// The time of a backup ([`crate::sync::day_and_time`]): its name if it gives none.
fn time_of(backup: &DeviceBackup, now: Timestamp, offset: i64, in_line: bool) -> String {
    match backup.at() {
        Some(at) => crate::sync::day_and_time(at, now, offset, in_line),
        None => backup.time.clone(),
    }
}

/// What a backup holds: "The Kobo database", or its files.
fn what_of(backup: &DeviceBackup) -> String {
    match backup.kind {
        DeviceKind::Kobo => ryn_text::text!("settings-ereaders-backup-kobo-database").to_owned(),
        _ => ryn_text::text!(
            "settings-ereaders-backup-files",
            count = backup.files.len(),
            names = file_names(backup).as_str()
        ),
    }
}

/// The names of the files of a backup, without their folders: at most [`NAMED_FILES`], and
/// the count of the others.
fn file_names(backup: &DeviceBackup) -> String {
    let names: Vec<&str> = backup
        .files
        .iter()
        .take(NAMED_FILES)
        .map(|path| path.rsplit('/').next().unwrap_or(path))
        .collect();
    let names = ryn_text::join_list(names);
    match backup.files.len().saturating_sub(NAMED_FILES) {
        0 => names,
        more => ryn_text::text!(
            "settings-ereaders-backup-names-more",
            names = names.as_str(),
            more = more
        ),
    }
}

/// The restore of a backup: the sync Device → Readwyn of every book of the e-reader first
/// if the request says so (`crate::sync::actions::sync_from_device`), then the restore. An
/// error of the sync stops the restore, and says that the e-reader did not change. The
/// restore writes only to the e-reader that the alert named
/// (`crate::sync::actions::check_device`).
pub fn restore(backend: &dyn Backend, request: &RestoreRequest) -> ApiResult<RestoreReport> {
    let target = &request.target;
    if let Some(library) = &request.sync_first {
        crate::sync::actions::sync_from_device(
            backend,
            library,
            None,
            &target.mount,
            target.key.as_deref(),
        )
        .map_err(|e| crate::book::sync_first::sync_first_failed(e, &target.name))?;
    }
    crate::sync::actions::check_device(backend, &target.mount, target.key.as_deref())?;
    backend.restore_device_backup(&target.mount, &request.backup)
}

#[cfg(test)]
#[path = "backups_tests.rs"]
mod tests;
