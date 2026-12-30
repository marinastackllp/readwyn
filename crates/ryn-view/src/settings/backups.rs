use std::collections::HashSet;
use std::path::PathBuf;

use ryn_api::{
    ApiError, ApiResult, Backend, DeviceBackup, DeviceInfo, DeviceKind, KnownDevice, LibraryId,
    RestoreReport, Timestamp,
};

pub const SHOWN_BACKUPS: usize = 3;

const NAMED_FILES: usize = 3;

#[derive(Debug, Clone, Default, PartialEq)]
pub struct BackupsState {
    list: Vec<DeviceBackup>,
    expanded: HashSet<String>,
    asked: Option<RestoreAsk>,
    running: Option<String>,
    done: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
struct RestoreAsk {
    backup: DeviceBackup,
    target: RestoreTarget,
    maker: &'static str,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RestoreTarget {
    pub name: String,
    pub mount: PathBuf,
    pub key: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BackupGroup {
    pub key: String,
    pub name: String,
    pub connected: bool,
    pub line: Option<String>,
    pub rows: Vec<BackupRow>,
    pub show_all: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BackupRow {
    pub name: String,
    pub time: String,
    pub what: String,
    pub spoken: String,
    pub blocked: Option<String>,
    pub running: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RestoreAlert {
    pub title: String,
    pub text: String,
    pub sync_first: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RestoreRequest {
    pub backup: String,
    pub time: String,
    pub target: RestoreTarget,
    pub sync_first: Option<LibraryId>,
}

impl BackupsState {
    pub fn apply_list(&mut self, reply: ApiResult<Vec<DeviceBackup>>) -> Option<ApiError> {
        match reply {
            Ok(mut list) => {
                list.sort_by(|a, b| b.time.cmp(&a.time));
                self.list = list;
                None
            }
            Err(error) => {
                self.list.clear();
                Some(error)
            }
        }
    }

    pub fn groups(
        &self,
        ereaders: &[KnownDevice],
        connected: &[DeviceInfo],
        now: Timestamp,
        offset_at: fn(i64) -> i64,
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
                group.show_all = Some(String::new());
                continue;
            }
            let target = target(backup, ereaders, connected, &owner);
            let device = match (&target, owner.is_other()) {
                (Ok(target), _) => target.name.clone(),
                (Err(_), false) => owner.name.clone(),
                (Err(_), true) => backup.kind.maker().to_owned(),
            };
            let blocked = if self.running.is_some() {
                Some(ryn_text::text!("settings-ereaders-restoring").to_owned())
            } else {
                target.err()
            };
            group.rows.push(BackupRow {
                name: backup.name.clone(),
                time: time_of(backup, now, offset_at, false),
                what: what_of(backup, owner.maker),
                spoken: ryn_text::text!(
                    "settings-ereaders-restore-spoken",
                    time = time_of(backup, now, offset_at, true),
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
        groups.sort_by_key(|g| !g.connected);
        groups
    }

    fn list_of(&self, key: &str, ereaders: &[KnownDevice], connected: &[DeviceInfo]) -> usize {
        self.list
            .iter()
            .filter(|b| owner(b, ereaders, connected).key == key)
            .count()
    }

    pub fn show_all(&mut self, key: &str) {
        self.expanded.insert(key.to_owned());
    }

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
            maker: owner.maker,
        });
        true
    }

    pub fn restore_alert(
        &self,
        library: Option<&LibraryId>,
        now: Timestamp,
        offset_at: fn(i64) -> i64,
    ) -> Option<RestoreAlert> {
        let RestoreAsk {
            backup,
            target,
            maker,
        } = self.asked.as_ref()?;
        let device = target.name.as_str();
        let title = ryn_text::text!(
            "settings-ereaders-restore-title",
            time = time_of(backup, now, offset_at, true),
            device = device
        );
        let mut text = match backup.kind {
            DeviceKind::Kobo => ryn_text::text!(
                "settings-ereaders-restore-kobo-text",
                device = device,
                maker = *maker
            ),
            _ => ryn_text::text!(
                "settings-ereaders-restore-files-text",
                device = device,
                files = file_names(backup).as_str(),
                maker = *maker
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

    pub fn take_restore(
        &mut self,
        library: Option<LibraryId>,
        sync_first: bool,
        now: Timestamp,
        offset_at: fn(i64) -> i64,
    ) -> Option<RestoreRequest> {
        let RestoreAsk { backup, target, .. } = self.asked.take()?;
        self.running = Some(backup.name.clone());
        Some(RestoreRequest {
            time: time_of(&backup, now, offset_at, true),
            backup: backup.name,
            target,
            sync_first: library.filter(|_| sync_first),
        })
    }

    pub fn asking(&self) -> bool {
        self.asked.is_some()
    }

    pub fn cancel_restore(&mut self) {
        self.asked = None;
    }

    pub fn apply_restore(
        &mut self,
        request: &RestoreRequest,
        reply: ApiResult<RestoreReport>,
        now: Timestamp,
        offset_at: fn(i64) -> i64,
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
                            .map(|at| crate::sync::day_and_time(at, now, offset_at, true))
                            .unwrap_or(new)
                    ),
                    None if !report.files.is_empty() => ryn_text::text!(
                        "settings-ereaders-restored-missing-files",
                        time = time,
                        device = device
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

    pub fn note(&self) -> Option<&str> {
        self.done.as_deref()
    }
}

struct Owner {
    key: String,
    name: String,
    maker: &'static str,
    known: bool,
    connected: bool,
}

impl Owner {
    fn is_other(&self) -> bool {
        self.key.starts_with(OTHER)
    }
}

const OTHER: &str = "other.";

fn id_of_key(key: &str) -> Option<&str> {
    key.split_once(':').map(|(_, id)| id)
}

fn owner(backup: &DeviceBackup, ereaders: &[KnownDevice], connected: &[DeviceInfo]) -> Owner {
    let named = |kind: DeviceKind, id: Option<&str>| id.is_some_and(|id| backup.is_of(kind, id));
    let known = ereaders
        .iter()
        .find(|k| named(DeviceKind::of_key(&k.key), id_of_key(&k.key)));
    let device = connected.iter().find(|d| named(d.kind, d.id.as_deref()));
    let model = device
        .and_then(|d| d.model.as_deref())
        .or_else(|| known.and_then(|k| k.model.as_deref()));
    match (known, device, &backup.device) {
        (Some(_), _, Some(short)) | (_, Some(_), Some(short)) => Owner {
            key: format!("{}.{short}", backup.kind.maker()),
            name: known
                .map(|k| k.name.clone())
                .or_else(|| device.map(|d| d.shown_name(None, None)))
                .unwrap_or_default(),
            maker: backup.kind.maker_of(model),
            known: known.is_some(),
            connected: device.is_some(),
        },
        _ => Owner {
            key: format!("{OTHER}{}", backup.kind.maker()),
            name: ryn_text::text!(
                "settings-ereaders-backups-other",
                maker = backup.kind.maker()
            ),
            maker: backup.kind.maker(),
            known: false,
            connected: false,
        },
    }
}

/// The same rule as `DeviceSync::restore_device_backup_at` of the core.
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

fn time_of(
    backup: &DeviceBackup,
    now: Timestamp,
    offset_at: fn(i64) -> i64,
    in_line: bool,
) -> String {
    match backup.at() {
        Some(at) => crate::sync::day_and_time(at, now, offset_at, in_line),
        None => backup.time.clone(),
    }
}

fn what_of(backup: &DeviceBackup, maker: &str) -> String {
    match backup.kind {
        DeviceKind::Kobo => {
            ryn_text::text!("settings-ereaders-backup-kobo-database", maker = maker)
        }
        _ => ryn_text::text!(
            "settings-ereaders-backup-files",
            count = backup.files.len(),
            names = file_names(backup).as_str()
        ),
    }
}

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
    crate::sync::actions::check_device(backend, &target.mount, target.key.as_deref())
        .and_then(|()| backend.restore_device_backup(&target.mount, &request.backup))
        .map_err(crate::failure::not_done(|reason| {
            ryn_text::text!("settings-ereaders-not-restored", reason = reason)
        }))
}

#[cfg(test)]
#[path = "backups_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "backups_time_zone_tests.rs"]
mod time_zone_tests;
