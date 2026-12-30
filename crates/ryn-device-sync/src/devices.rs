use ryn_text::text;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use ryn_api::fault::Fault;
use ryn_api::{
    ApiError, ApiResult, BookId, DeviceBackup, DeviceConnection, DeviceFile, DeviceFileFormat,
    DeviceInfo, DeviceKind, DeviceOptions, ErrorKind, ErrorMark, KnownDevice, LibraryId,
    LibraryInfo, OnDeviceConnect, RestoreReport, SyncRecord, Timestamp,
};
use ryn_parse::clean::{clean_text, clean_value};
use ryn_store::{Event, Store};

use crate::ereader::{self, Ereader};
use crate::{DeviceSync, config, store_error};

/// The volume of the e-reader, and the volume of its SD card.
pub type Ejector = Box<dyn Fn(&Path, Option<&Path>) -> ApiResult<()> + Send + Sync>;

pub(crate) type SharedEjector =
    std::sync::Arc<dyn Fn(&Path, Option<&Path>) -> ApiResult<()> + Send + Sync>;

pub use ryn_device::files::SYNCED_FILES;

type LibraryFailed = fn(library: &str, reason: &str) -> String;

fn failed_in(library: &LibraryInfo, error: ApiError, failed: LibraryFailed) -> ApiError {
    // The client acts on a marked error, for example with a second call.
    if error.mark.is_some() && !error.is_known_fault() {
        return error;
    }
    ApiError::new(error.kind, failed(&library.name, &error.message))
        .marked(ErrorMark::SaysWhatFailed)
}

fn art_of_model(key: &str, model: Option<&str>) -> Option<String> {
    if ryn_api::DeviceKind::of_key(key) == ryn_api::DeviceKind::Kindle {
        return Some("kindle".to_owned());
    }
    ryn_kobo::product_id(model?).map(|id| format!("kobo-{}", ryn_kobo::drawing_product(id)))
}

fn modified(path: &Path) -> Option<Timestamp> {
    let time = std::fs::metadata(path).ok()?.modified().ok()?;
    ryn_host::timestamp(time)
}

fn device_name(device: &ryn_store::RegisteredDevice) -> String {
    let name = device
        .name
        .clone()
        .or_else(|| device.model.clone())
        .unwrap_or_else(|| device.volume.clone());
    clean_text(&name).trim().to_owned()
}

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

    pub fn ereaders(&self) -> Vec<Ereader> {
        let mut found = ereader::detect_in(&self.host.paths().mount_roots);
        found.extend(self.mtp_ereaders());
        found
    }

    pub fn first_ereader(&self) -> ApiResult<Ereader> {
        self.ereaders()
            .into_iter()
            .next()
            .ok_or_else(|| ApiError::new(ErrorKind::NotConnected, text!("core-no-device")))
    }

    fn connected_by_key(&self) -> BTreeMap<String, Ereader> {
        self.ereaders()
            .into_iter()
            .filter_map(|d| Some((d.key()?, d)))
            .collect()
    }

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

    fn libraries_to_change(&self, key: &str, failed: LibraryFailed) -> ApiResult<Vec<LibraryInfo>> {
        let mut found = Vec::new();
        for library in self.host.libraries()? {
            let knows = ryn_host::with_store(self.host, &library.id, |store| {
                let device = store.cache().registered_device(key).map_err(store_error)?;
                if device.is_some() {
                    ryn_host::store::check_append(store)?;
                }
                Ok(device.is_some())
            })
            .map_err(|error| failed_in(&library, error, failed))?;
            if knows {
                found.push(library);
            }
        }
        if found.is_empty() {
            return Err(ApiError::not_found(text!("core-device-unknown")));
        }
        Ok(found)
    }

    fn append_to(
        &self,
        libraries: &[LibraryInfo],
        event: &Event,
        failed: LibraryFailed,
    ) -> ApiResult<()> {
        for library in libraries {
            ryn_host::with_store(self.host, &library.id, |store| {
                ryn_host::store::append(store, vec![event.clone()])
            })
            .map_err(|error| failed_in(library, error, failed))?;
        }
        Ok(())
    }

    pub fn rename_device_in_libraries(&self, key: &str, name: Option<&str>) -> ApiResult<()> {
        let name = name.map(str::trim).filter(|n| !n.is_empty());
        let failed: LibraryFailed = |library, reason| {
            text!(
                "core-device-not-renamed",
                library = library,
                reason = reason
            )
        };
        let libraries = self.libraries_to_change(key, failed)?;
        let event = Event::DeviceRenamed {
            key: key.to_owned(),
            name: name.map(str::to_owned),
        };
        self.append_to(&libraries, &event, failed)
    }

    /// The options go first: a `settings.json` that does not take the change fails the step before
    /// a library changes.
    pub fn forget_device_in_libraries(&self, key: &str) -> ApiResult<()> {
        let failed: LibraryFailed = |library, reason| {
            text!(
                "core-device-not-forgotten",
                library = library,
                reason = reason
            )
        };
        let libraries = self.libraries_to_change(key, failed)?;
        let options = config::Settings::update(self.host.paths(), |settings| {
            settings.readable()?;
            Ok(settings.devices.remove(key))
        })?;
        let event = Event::DeviceForgotten {
            key: key.to_owned(),
        };
        let forgotten = self.append_to(&libraries, &event, failed);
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

    /// A folder or a file that does not read counts as no file, so only a list for the user takes
    /// this. A step that decides from the files takes [`DeviceSync::device_files_of_checked`].
    pub fn device_files_of(
        &self,
        book: BookId,
        paths: &[(String, String, String)],
    ) -> Vec<DeviceFile> {
        self.device_files_with(Some(book), paths, false)
            .unwrap_or_default()
    }

    pub fn device_files_of_checked(
        &self,
        paths: &[(String, String, String)],
    ) -> ApiResult<Vec<DeviceFile>> {
        self.device_files_with(None, paths, true)
    }

    fn device_files_with(
        &self,
        book: Option<BookId>,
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
                    return Err(fault(ryn_api::fault::device_io_error(
                        &file,
                        &error,
                        ryn_api::fault::Access::Read,
                    )));
                }
                Err(_) => continue,
            };
            let other_program = match (device, book) {
                (Ereader::Kindle(kindle), Some(book))
                    if crate::kindle_send::is_replaced_by_a_send(device, path) =>
                {
                    let uid = crate::kindle_send::mobi_uid(book);
                    let state = kindle.state_of_another_book(path, uid, &mut finder);
                    state.is_ok_and(|state| state.is_some())
                }
                _ => false,
            };
            out.push(DeviceFile {
                other_program,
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
            remove_file(&device, &key, &path, journal.as_deref())?;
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

    pub(crate) fn recorded_book(
        &self,
        mount: &Path,
        path_of: impl FnOnce(&str) -> ApiResult<Option<String>>,
    ) -> ApiResult<(Ereader, String, String, Option<PathBuf>)> {
        let device = self.ereader_at(mount)?;
        let not_there = || ApiError::not_found(text!("core-device-book-not-there"));
        let key = device.key_checked()?.ok_or_else(not_there)?;
        let path = path_of(&key)?.ok_or_else(not_there)?;
        let journal = self.removal_journal(&device)?;
        Ok((device, key, path, journal))
    }

    pub fn remove_recorded(
        &self,
        mount: &Path,
        path_of: impl FnOnce(&str) -> ApiResult<Option<String>>,
    ) -> ApiResult<()> {
        let removed =
            self.recorded_book(mount, path_of)
                .and_then(|(device, key, path, journal)| {
                    remove_file(&device, &key, &path, journal.as_deref())
                });
        self.on_device(mount, removed)
    }

    pub(crate) fn removal_journal(&self, device: &Ereader) -> ApiResult<Option<PathBuf>> {
        if !matches!(device, Ereader::Kindle(_)) {
            return Ok(None);
        }
        self.finish_stopped_writes(device)?;
        Ok(Some(self.host.paths().app_support.join("kobo-backups")))
    }

    pub fn eject(&self, mount: &Path) -> ApiResult<()> {
        ryn_device::facts::wait_until_idle(mount);
        // An MTP device that Readwyn cannot read now (busy, held by another program) is not in the
        // list of the e-readers, and ejects too.
        if self.holds_mtp_mirror(mount) {
            return self.mtp_eject(mount);
        }
        let card = match self.ereaders().into_iter().find(|d| d.mount() == mount) {
            Some(Ereader::Kobo(kobo)) => kobo.card,
            Some(_) => None,
            None => {
                return Err(ApiError::new(
                    ErrorKind::NotConnected,
                    text!("core-device-not-connected"),
                ));
            }
        };
        // The eject runs without the lock: one that hangs does not stop the eject of another
        // device.
        let ejector = self.host.device_sync_fields().ejector.lock().clone();
        ejector(mount, card.as_deref())
    }

    pub fn set_ejector(&self, ejector: Ejector) {
        *self.host.device_sync_fields().ejector.lock() = std::sync::Arc::from(ejector);
    }

    pub fn backups_folder(&self) -> ApiResult<PathBuf> {
        let folder = self.host.paths().app_support.join("kobo-backups");
        // Only the backup folder: an app folder that is gone is never made again.
        ryn_api::fs_temp::make_folders(&folder, 1).map_err(|e| config::io_error(&folder, e))?;
        Ok(folder)
    }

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

    pub fn restore_device_backup_at(&self, mount: &Path, name: &str) -> ApiResult<RestoreReport> {
        let root = self.backups_folder()?;
        let backup = ryn_device::backups::list_backups(&root)
            .map_err(|e| config::io_error(&root, e))?
            .into_iter()
            .find(|b| b.name == name)
            .ok_or_else(|| ApiError::not_found(text!("core-backup-not-found")))?;
        let _kept = ryn_device::backups::keep_during_restore(&backup.folder);
        let kind = backup_kind(&backup.kind);
        let _turn = self.host.device_sync_fields().device_sync_turn.lock();
        let _mirror = self.mtp_write_turn(mount);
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

/// A volume that left looks like a file that is gone already.
pub(crate) fn remove_file(
    device: &Ereader,
    key: &str,
    path: &str,
    journal: Option<&Path>,
) -> ApiResult<()> {
    if device.remove_book(path, journal)? {
        return Ok(());
    }
    let root = device.split_key(path).and_then(|(root, _)| root);
    if root.is_some_and(|root| std::fs::read_dir(root).is_err())
        || device.key_checked()?.as_deref() != Some(key)
    {
        return Err(Fault::DeviceGone.error());
    }
    Ok(())
}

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

#[cfg(test)]
#[path = "devices_eject_waits_for_the_write_tests.rs"]
mod eject_waits_for_the_write_tests;

#[cfg(test)]
#[path = "devices_drawing_tests.rs"]
mod drawing_tests;

#[cfg(test)]
#[path = "devices_eject_takes_the_card_tests.rs"]
mod eject_takes_the_card_tests;

#[cfg(test)]
#[path = "devices_removal_from_a_device_that_left_tests.rs"]
mod removal_from_a_device_that_left_tests;
