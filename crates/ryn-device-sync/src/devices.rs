//! The devices of the Sync screen and of Settings › E-readers: the facts of a connected
//! device, the devices that synced with the libraries, their names and options, the
//! applied syncs, the book file on a device, and eject.

use ryn_text::text;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::Duration;

use ryn_api::{
    ApiError, ApiResult, BookId, DeviceBackup, DeviceConnection, DeviceFile, DeviceFileFormat,
    DeviceInfo, DeviceKind, DeviceOptions, ErrorKind, ErrorMark, KnownDevice, LibraryId,
    OnDeviceConnect, RestoreReport, SyncRecord, Timestamp,
};
use ryn_parse::clean::{clean_text, clean_value};
use ryn_store::{Event, Store};

use crate::ereader::{self, Ereader};
use crate::{DeviceSync, config, store_error};

pub type Ejector = Box<dyn Fn(&Path) -> ApiResult<()> + Send + Sync>;

/// The ejector that the core keeps: an eject takes a copy, so it runs without the lock.
pub(crate) type SharedEjector = std::sync::Arc<dyn Fn(&Path) -> ApiResult<()> + Send + Sync>;

/// How long eject waits for a write to the device to end.
const EJECT_WAIT: Duration = Duration::from_secs(30);

pub use ryn_device::files::SYNCED_FILES;

/// The drawing of a device from its key and its model name, for a device that is not
/// connected.
fn art_of_model(key: &str, model: Option<&str>) -> Option<String> {
    if ryn_api::DeviceKind::of_key(key) == ryn_api::DeviceKind::Kindle {
        return Some("kindle".to_owned());
    }
    ryn_kobo::product_id(model?).map(|id| format!("kobo-{id}"))
}

fn modified(path: &Path) -> Option<Timestamp> {
    let time = std::fs::metadata(path).ok()?.modified().ok()?;
    ryn_host::timestamp(time)
}

/// The name of a registered device: its own name, else its model, else its volume. The
/// name gets the clean text rule (`ryn_parse::clean`): a device and its files give it.
fn device_name(device: &ryn_store::RegisteredDevice) -> String {
    let name = device
        .name
        .clone()
        .or_else(|| device.model.clone())
        .unwrap_or_else(|| device.volume.clone());
    clean_text(&name).trim().to_owned()
}

/// The title of a book on a device, under the clean text rule (`ryn_parse::clean`). A title
/// of only removed characters gives the name of the file at `path`.
pub(crate) fn book_title(title: &str, path: &str) -> String {
    clean_value(title)
        .or_else(|| {
            Path::new(path)
                .file_stem()
                .and_then(|stem| clean_value(&stem.to_string_lossy()))
        })
        .unwrap_or_default()
}

impl DeviceSync<'_> {
    pub fn device_info(&self, device: Ereader) -> DeviceInfo {
        let needs_access =
            !self.is_mtp_mirror(device.mount()) && !self.host.open_access(device.mount());
        let id = device.device_id();
        let space = device.space();
        let mut info = DeviceInfo {
            // The device gives its model and its name: they get the clean text rule.
            model: device.model().as_deref().and_then(clean_value),
            firmware: device.firmware(),
            art: device.art(),
            key: id.as_deref().map(|id| device.key_of(id)),
            id,
            connection: DeviceConnection::Usb,
            free_bytes: space.map(|s| s.free),
            capacity_bytes: space.map(|s| s.total),
            book_count: (!needs_access).then(|| device.book_count().ok()).flatten(),
            writing: ryn_device::facts::is_writing(device.mount()),
            needs_access,
            kind: device.kind(),
            unavailable: device.unavailable(),
            blocked: None,
            name: clean_text(device.name()).trim().to_owned(),
            mount_point: device.mount().clone(),
        };
        self.mtp_facts(&mut info, Some(&device));
        info
    }

    /// The connected e-readers that Readwyn supports: the volumes, then the mirrors of the
    /// MTP Kindles (`crate::mtp`).
    pub fn ereaders(&self) -> Vec<Ereader> {
        let mut found = ereader::detect_in(&self.host.paths().mount_roots);
        found.extend(self.mtp_ereaders());
        found
    }

    /// The first connected e-reader, for a call that names none.
    pub fn first_ereader(&self) -> ApiResult<Ereader> {
        self.ereaders()
            .into_iter()
            .next()
            .ok_or_else(|| ApiError::new(ErrorKind::NotConnected, text!("core-no-device")))
    }

    /// The connected devices with an ID, by device key.
    fn connected_by_key(&self) -> BTreeMap<String, Ereader> {
        self.ereaders()
            .into_iter()
            .filter_map(|d| Some((d.key()?, d)))
            .collect()
    }

    /// Runs `f` with the store of a library. `None` if the library does not open or read, or
    /// if its folder is gone (a disk that is not connected). A fault of the computer is the
    /// error, and so is a library that another process holds: its records are not known then.
    pub(crate) fn with_store_that_opens<T>(
        &self,
        library: &LibraryId,
        f: impl FnOnce(&mut Store) -> ApiResult<T>,
    ) -> ApiResult<Option<T>> {
        match ryn_host::with_store(self.host, library, f) {
            Ok(out) => Ok(Some(out)),
            Err(error) if error.mark == Some(ErrorMark::LibrariesClosed) => Err(error),
            Err(error)
                if error.kind == ErrorKind::Io
                    && error.message != ryn_api::fault::Fault::FolderGone.message() =>
            {
                Err(self.host.refine_store_error(library, error))
            }
            Err(_) => Ok(None),
        }
    }

    /// Every device of every library that opens, merged by key.
    pub fn known_devices_of_libraries(&self) -> ApiResult<Vec<KnownDevice>> {
        let mut known: Vec<KnownDevice> = Vec::new();
        for library in self.host.libraries()? {
            let found = self.with_store_that_opens(&library.id, |store| {
                let cache = store.cache();
                let mut out = Vec::new();
                for device in cache.registered_devices().map_err(store_error)? {
                    let books = cache.device_book_count(&device.key).map_err(store_error)?;
                    let last = cache.last_sync(&device.key).map_err(store_error)?;
                    out.push((device, books, last));
                }
                Ok(out)
            })?;
            for (device, books, last) in found.into_iter().flatten() {
                match known.iter_mut().find(|k| k.key == device.key) {
                    Some(entry) => {
                        entry.first_synced = entry.first_synced.min(device.first_seen);
                        entry.last_synced = entry.last_synced.max(last);
                        entry.books += books;
                        if entry.custom_name.is_none() && device.name.is_some() {
                            entry.custom_name = device.name.clone();
                            entry.name = device_name(&device);
                        }
                    }
                    None => known.push(KnownDevice {
                        name: device_name(&device),
                        custom_name: device.name.clone(),
                        art: art_of_model(&device.key, device.model.as_deref()),
                        model: device.model,
                        volume: device.volume,
                        first_synced: device.first_seen,
                        last_synced: last,
                        books,
                        connected: None,
                        key: device.key,
                    }),
                }
            }
        }
        known.sort_by(|a, b| a.first_synced.cmp(&b.first_synced).then(a.key.cmp(&b.key)));
        Ok(known)
    }

    pub fn mark_connected(&self, known: &mut [KnownDevice]) {
        let connected = self.connected_by_key();
        for device in known {
            device.connected = connected.get(&device.key).map(|d| d.mount().clone());
        }
    }

    /// Appends `event` to every library that registered the device `key`.
    fn to_libraries_of(&self, key: &str, event: Event) -> ApiResult<()> {
        let mut found = false;
        for library in self.host.libraries()? {
            ryn_host::with_store(self.host, &library.id, |store| {
                if store
                    .cache()
                    .registered_device(key)
                    .map_err(store_error)?
                    .is_some()
                {
                    found = true;
                    ryn_host::store::append(store, vec![event.clone()])?;
                }
                Ok(())
            })?;
        }
        if found {
            Ok(())
        } else {
            Err(ApiError::not_found(text!("core-device-unknown")))
        }
    }

    pub fn rename_device_in_libraries(&self, key: &str, name: Option<&str>) -> ApiResult<()> {
        let name = name.map(str::trim).filter(|n| !n.is_empty());
        self.to_libraries_of(
            key,
            Event::DeviceRenamed {
                key: key.to_owned(),
                name: name.map(str::to_owned),
            },
        )
    }

    /// Forgets the e-reader `key`: its options in `settings.json` first, then its records in
    /// each library that knows it. A `settings.json` that does not read or does not take the
    /// change (another program holds it) fails the step before a library changes. If the
    /// libraries do not take the record, the options come back, so that the step changes
    /// nothing. The books and the reading data that came from the e-reader stay, and its next
    /// sync or send registers it again.
    pub fn forget_device_in_libraries(&self, key: &str) -> ApiResult<()> {
        let options = config::Settings::update(self.host.paths(), |settings| {
            settings.readable()?;
            Ok(settings.devices.remove(key))
        })?;
        let forgotten = self.to_libraries_of(
            key,
            Event::DeviceForgotten {
                key: key.to_owned(),
            },
        );
        if forgotten.is_err()
            && let Some(options) = options
        {
            let _ = self.set_options_for(key, options);
        }
        forgotten
    }

    pub fn options_for(&self, key: &str) -> ApiResult<DeviceOptions> {
        let settings = config::Settings::read(self.host.paths())?;
        Ok(settings
            .devices
            .get(key)
            .copied()
            .unwrap_or(settings.device))
    }

    pub fn set_options_for(&self, key: &str, options: DeviceOptions) -> ApiResult<()> {
        // The key in a JSON pointer (RFC 6901).
        let group = format!("/devices/{}", key.replace('~', "~0").replace('/', "~1"));
        config::Settings::update_set(self.host.paths(), &[group], |settings| {
            settings.devices.insert(key.to_owned(), options);
            Ok(())
        })
    }

    pub fn forget_device_options(&self, key: &str) -> ApiResult<()> {
        config::Settings::update(self.host.paths(), |settings| {
            settings.devices.remove(key);
            Ok(())
        })
    }

    pub fn connect_action(&self) -> ApiResult<OnDeviceConnect> {
        Ok(config::Settings::read(self.host.paths())?.on_device_connect)
    }

    pub fn set_connect_action(&self, action: OnDeviceConnect) -> ApiResult<()> {
        let group = "/on_device_connect".to_owned();
        config::Settings::update_set(self.host.paths(), &[group], |settings| {
            settings.on_device_connect = action;
            Ok(())
        })
    }

    /// The last applied syncs of a library, with the names of their devices and
    /// services.
    pub fn recent_syncs_of(&self, library: &LibraryId, limit: u32) -> ApiResult<Vec<SyncRecord>> {
        let services: BTreeMap<String, String> = self
            .host
            .sync_services()
            .into_iter()
            // Not UI text: the key of a reading service.
            .map(|(id, name)| (format!("service:{id}"), name))
            .collect();
        ryn_host::with_store(self.host, library, |store| {
            let cache = store.cache();
            let mut out = Vec::new();
            for sync in cache.recent_syncs(limit).map_err(store_error)? {
                let name = match services.get(&sync.peer) {
                    Some(name) => name.clone(),
                    None => cache
                        .registered_device(&sync.peer)
                        .map_err(store_error)?
                        .map(|d| device_name(&d))
                        .unwrap_or_else(|| text!("core-device-name").to_owned()),
                };
                out.push(SyncRecord {
                    at: sync.at,
                    peer: sync.peer,
                    name,
                    direction: sync.direction,
                    changes: sync.changes,
                    unticked: sync.unticked,
                    left_out: sync.left_out,
                });
            }
            Ok(out)
        })
    }

    /// The recorded device paths of a book: the device key and the path.
    pub fn book_device_paths(
        &self,
        library: &LibraryId,
        book: BookId,
    ) -> ApiResult<Vec<(String, String, String)>> {
        ryn_host::with_store(self.host, library, |store| {
            let cache = store.cache();
            let mut out = Vec::new();
            for (key, path) in cache.book_device_paths(book).map_err(store_error)? {
                let name = cache
                    .registered_device(&key)
                    .map_err(store_error)?
                    .map(|d| device_name(&d))
                    .unwrap_or_else(|| text!("core-device-name").to_owned());
                out.push((key, path, name));
            }
            Ok(out)
        })
    }

    /// The files of the recorded device paths `paths` (key, path, device name) on the
    /// devices connected to this Mac, on the device and on its card, as the FAT volume finds
    /// them: in any Unicode form and in any letter case. One finder for all the paths: each
    /// folder of a device is read once, also for many paths.
    ///
    /// A folder or a file of a device that does not read counts as no file here: the list
    /// only shows the files. A step that decides from the list (a send, a removal) takes
    /// [`DeviceSync::device_files_of_checked`].
    pub fn device_files_of(&self, paths: &[(String, String, String)]) -> Vec<DeviceFile> {
        self.device_files_with(paths, false).unwrap_or_default()
    }

    /// [`DeviceSync::device_files_of`], and the fault of a folder or a file of a device that
    /// does not read: a send never writes a book again whose file it could not see, and a
    /// removal never drops the record of a file that stays. The copy of a device for another
    /// server takes it too, so the copy never leaves out a book whose folder did not read: the
    /// server would write the book again as a new book.
    pub fn device_files_of_checked(
        &self,
        paths: &[(String, String, String)],
    ) -> ApiResult<Vec<DeviceFile>> {
        self.device_files_with(paths, true)
    }

    /// The files of [`DeviceSync::device_files_of`]. With `checked`, a fault of a device stops
    /// the list with its message ([`crate::fault_probe::refine_device`]); without it, the
    /// file counts as not there.
    fn device_files_with(
        &self,
        paths: &[(String, String, String)],
        checked: bool,
    ) -> ApiResult<Vec<DeviceFile>> {
        let connected = self.connected_by_key();
        let mut finder = ryn_device::files::FileFinder::new();
        let mut out = Vec::new();
        for (key, path, name) in paths {
            let Some(device) = connected.get(key) else {
                continue;
            };
            let mount = device.mount().clone();
            let fault = |error: ApiError| crate::fault_probe::refine_device(error, &mount);
            let found = match device.file_of_checked_with(path, &mut finder) {
                Ok(found) => found,
                Err(error) if checked => return Err(fault(error)),
                Err(_) => None,
            };
            let Some(file) = found else {
                continue;
            };
            let meta = match std::fs::metadata(&file) {
                Ok(meta) => meta,
                Err(error) if checked && error.kind() != std::io::ErrorKind::NotFound => {
                    return Err(fault(ryn_api::fault::device_io_error(&file, &error)));
                }
                Err(_) => continue,
            };
            out.push(DeviceFile {
                key: key.clone(),
                device_name: name.clone(),
                mount: device.mount().clone(),
                path: path.clone(),
                format: DeviceFileFormat::of_path(path),
                size: meta.len(),
                sent: modified(&file),
            });
        }
        Ok(out)
    }

    /// Deletes the file of a book from the device at `mount` (a mounted device, or a
    /// copy that another Mac uploaded), and the record of its path.
    pub fn remove_from_device_at(
        &self,
        library: &LibraryId,
        book: BookId,
        mount: &Path,
    ) -> ApiResult<()> {
        self.on_device(mount, self.remove_from_device_of(library, book, mount))
    }

    fn remove_from_device_of(
        &self,
        library: &LibraryId,
        book: BookId,
        mount: &Path,
    ) -> ApiResult<()> {
        self.remove_from_mtp(mount, |key| {
            ryn_host::with_store(self.host, library, |store| {
                store.cache().device_path(book, key).map_err(store_error)
            })
        })?;
        let device = self.ereader_at(mount)?;
        let key = device
            .key_checked()?
            .ok_or_else(|| ApiError::not_found(text!("core-device-book-not-there")))?;
        let journal = self.removal_journal(&device)?;
        ryn_host::with_store(self.host, library, |store| {
            let path = store
                .cache()
                .device_path(book, &key)
                .map_err(store_error)?
                .ok_or_else(|| ApiError::not_found(text!("core-device-book-not-there")))?;
            // A file that is gone already is the end of a removal that stopped before the
            // record of its path: the record goes now.
            device.remove_book(&path, journal.as_deref())?;
            ryn_host::store::append(
                store,
                vec![Event::DevicePathSet {
                    book,
                    device: key.clone(),
                    path: None,
                }],
            )
        })
    }

    /// The folder of the journal of a removal from `device`: only a Kindle keeps one. A removal
    /// that stopped after its book went finishes first: the files beside the book go.
    pub(crate) fn removal_journal(&self, device: &Ereader) -> ApiResult<Option<PathBuf>> {
        if !matches!(device, Ereader::Kindle(_)) {
            return Ok(None);
        }
        self.finish_stopped_writes(device)?;
        Ok(Some(self.host.paths().app_support.join("kobo-backups")))
    }

    /// Ejects the device at `mount` after a write to it ends. An Android Tolino adds the
    /// books that a send wrote only after the computer lets go of it.
    pub fn eject(&self, mount: &Path) -> ApiResult<()> {
        // An MTP device that Readwyn cannot read now (busy, held by another program) is no
        // e-reader of the list, and ejects too: Readwyn lets it go.
        if self.holds_mtp_mirror(mount) && !self.ereaders().iter().any(|d| d.mount() == mount) {
            return self.mtp_eject(mount);
        }
        if !self.ereaders().iter().any(|d| d.mount() == mount) {
            return Err(ApiError::new(
                ErrorKind::NotConnected,
                text!("core-device-not-connected"),
            ));
        }
        if !ryn_device::facts::wait_until_idle(mount, EJECT_WAIT) {
            return Err(ApiError::other(text!("core-device-still-writing")));
        }
        // An MTP device: "Eject" ends the session; the system has no volume to eject.
        if self.holds_mtp_mirror(mount) {
            return self.mtp_eject(mount);
        }
        // The program runs without the lock: an eject that hangs does not stop the eject
        // of another device.
        let ejector = self.host.device_sync_fields().ejector.lock().clone();
        ejector(mount)
    }

    /// Uses `ejector` in place of the eject of the system (`eject::system_eject`), for tests.
    pub fn set_ejector(&self, ejector: Ejector) {
        *self.host.device_sync_fields().ejector.lock() = std::sync::Arc::from(ejector);
    }

    pub fn backups_folder(&self) -> ApiResult<PathBuf> {
        let folder = self.host.paths().app_support.join("kobo-backups");
        // Only the backup folder: an app folder that is gone is never made again
        // (`docs/information/storage.md`, "Handle a fault").
        ryn_api::fs_temp::make_folders(&folder, 1).map_err(|e| config::io_error(&folder, e))?;
        Ok(folder)
    }

    /// The backups of the e-readers on this Mac, the newest first
    /// (`ryn_device::backups::list_backups`). A folder of a kind that this version does not
    /// know is left out.
    pub fn device_backups_of(&self) -> ApiResult<Vec<DeviceBackup>> {
        let root = self.host.paths().app_support.join("kobo-backups");
        let backups =
            ryn_device::backups::list_backups(&root).map_err(|e| config::io_error(&root, e))?;
        Ok(backups
            .into_iter()
            .filter_map(|b| {
                Some(DeviceBackup {
                    kind: backup_kind(&b.kind)?,
                    name: b.name,
                    device: b.device,
                    time: b.time,
                    files: b.files,
                })
            })
            .collect())
    }

    /// Puts the files of the backup `name` back on the e-reader at `mount`
    /// (`ryn_device::backups::restore_files`). The backup must be of the kind of the
    /// e-reader, and of this e-reader if its name gives a device. The files that the restore
    /// replaces go to a new backup first, so a restore of that backup undoes the restore.
    /// A Kobo backup holds the database of the Kobo: it goes back through a temporary
    /// file, a sync, and a rename (`ryn_kobo::KoboDevice::restore_backup`). A file of
    /// `vocab.db` of a Kindle never goes back: the report names it in `left_out`. On an MTP
    /// device, the restore writes the mirror, and the write-back then writes the device. The
    /// backup stays, also if the restore fails (`ryn_device::backups::keep_during_restore`).
    pub fn restore_device_backup_at(&self, mount: &Path, name: &str) -> ApiResult<RestoreReport> {
        let root = self.backups_folder()?;
        let backup = ryn_device::backups::list_backups(&root)
            .map_err(|e| config::io_error(&root, e))?
            .into_iter()
            .find(|b| b.name == name)
            .ok_or_else(|| ApiError::not_found(text!("core-backup-not-found")))?;
        // Until the write-back to an MTP device is done: a restore that fails keeps its backup.
        let _kept = ryn_device::backups::keep_during_restore(&backup.folder);
        let kind = backup_kind(&backup.kind);
        // One write at a time: a sync does not write while the restore writes.
        let _turn = self.host.device_sync_fields().device_sync_turn.lock();
        self.mtp_refresh(mount)?;
        let device = self.ereader_at(mount)?;
        if kind != Some(device.kind()) {
            return Err(ApiError::invalid(text!("core-backup-other-kind")));
        }
        if let Some(short) = &backup.device {
            let id = self.on_device(mount, device.device_id_checked())?;
            let suffix = ryn_device::backups::device_suffix("", id.as_deref());
            if suffix != format!(".{short}") {
                return Err(ApiError::invalid(text!("core-backup-other-device")));
            }
        }
        // A write that stopped goes back first: the restore reads the files after it.
        self.finish_stopped_writes(&device)?;
        let name_of =
            |folder: PathBuf| folder.file_name().map(|n| n.to_string_lossy().into_owned());
        let restored = match &device {
            ereader::Ereader::Kobo(kobo) => kobo
                .restore_backup(&backup.folder, &root, Timestamp::now())
                .map_err(ereader::device_error)
                .map(|folder| RestoreReport {
                    // Not UI text: the path of the database on the Kobo.
                    files: vec![ryn_kobo::files::DATABASE.to_owned()],
                    backup: name_of(folder),
                    left_out: Vec::new(),
                }),
            _ => {
                // Readwyn never writes a file of `vocab.db` to a Kindle.
                let kindle = matches!(device, ereader::Ereader::Kindle(_));
                let leave_out = |path: &str| kindle && ryn_kindle::vocab::is_vocab_file(path);
                ryn_device::backups::restore_files(
                    &backup,
                    device.mount(),
                    &root,
                    Timestamp::now(),
                    leave_out,
                )
                .map_err(ereader::device_error)
                .map(|r| RestoreReport {
                    files: r.files,
                    backup: r.backup.and_then(name_of),
                    left_out: r.left_out,
                })
            }
        };
        let restored = self.on_device(mount, restored);
        self.after_device_write(mount, restored)
    }
}

/// The kind of e-reader of a backup kind (`ryn_device::backups::BackupName::kind`).
fn backup_kind(kind: &str) -> Option<DeviceKind> {
    match kind {
        "" => Some(DeviceKind::Kobo),
        "-kindle" => Some(DeviceKind::Kindle),
        "-tolino" => Some(DeviceKind::AndroidTolino),
        _ => None,
    }
}

#[cfg(test)]
#[path = "devices_clean_text_tests.rs"]
mod devices_clean_text_tests;

#[cfg(test)]
#[path = "devices_eject_runs_without_the_lock_tests.rs"]
mod eject_runs_without_the_lock_tests;
