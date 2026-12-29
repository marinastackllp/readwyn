use super::*;

/// The dot keeps it apart from each `dir` of a call: `upload_path` takes only letters and digits.
const PARTS: &str = ".parts";

impl Server {
    pub(super) fn retire_uploads_of(&self, mac: &str) -> Vec<PathBuf> {
        let uploads = self.uploads_of(mac);
        let importing = self.importing.lock().clone();
        self.write_copies.lock().remove(mac);
        self.device_previews
            .lock()
            .retain(|_, (other, _)| other.as_str() != mac);
        self.device_copies
            .lock()
            .retain(|path, _| !path.starts_with(&uploads));
        let trash = self.uploads.join("trash");
        let mut retired = Vec::new();
        let mut names = Vec::new();
        for entry in fs::read_dir(&uploads).into_iter().flatten().flatten() {
            let folder = entry.path();
            if importing.contains(&folder) {
                continue;
            }
            names.push(entry.file_name().to_string_lossy().into_owned());
            let moved = trash.join(keys::random_hex(8));
            let renamed = fs::create_dir_all(&trash).and_then(|()| fs::rename(&folder, &moved));
            match renamed {
                Ok(()) => retired.push(moved),
                Err(_) => {
                    let _ = fs::remove_dir_all(&folder);
                }
            }
        }
        if importing.iter().all(|folder| !folder.starts_with(&uploads)) {
            let _ = fs::remove_dir(&uploads);
        }
        let left = importing
            .iter()
            .filter(|folder| folder.parent() == Some(uploads.as_path()))
            .count();
        self.upload_folders.lock().insert(uploads, left);
        self.note_removed_uploads(mac, names);
        retired
    }

    pub(super) fn note_removed_uploads(&self, mac: &str, names: impl IntoIterator<Item = String>) {
        let mut removed = self.removed_uploads.lock();
        let of_mac = removed.entry(mac.to_owned()).or_default();
        of_mac.extend(names);
        while of_mac.len() > MAX_REMOVED_UPLOADS {
            of_mac.pop_front();
        }
    }

    pub(super) fn was_removed(&self, mac: &str, name: &str) -> bool {
        self.removed_uploads
            .lock()
            .get(mac)
            .is_some_and(|names| names.iter().any(|n| n == name))
    }

    pub(super) fn check_whole_upload(&self, mac: &str, path: &Path) -> ApiResult<()> {
        let removed = self
            .upload_folder_of(mac, path)
            .and_then(|folder| folder.file_name().map(|n| n.to_string_lossy().into_owned()))
            .is_some_and(|name| self.was_removed(mac, &name));
        if removed {
            Err(ApiError::invalid(interrupted_upload()))
        } else {
            Ok(())
        }
    }

    pub(super) fn upload_folder_of(&self, mac: &str, path: &Path) -> Option<PathBuf> {
        if !self.in_uploads_of(mac, path) {
            return None;
        }
        let uploads = self.uploads_of(mac);
        let first = path.strip_prefix(&uploads).ok()?.components().next()?;
        Some(uploads.join(first))
    }

    pub(super) fn take_upload_folder(&self, root: &Path) -> bool {
        let mut folders = self.upload_folders.lock();
        let count = folders.entry(root.to_owned()).or_insert(0);
        if *count >= MAX_UPLOAD_FOLDERS {
            return false;
        }
        *count += 1;
        true
    }

    pub(super) fn give_back_upload_folder(&self, root: &Path) {
        if let Some(count) = self.upload_folders.lock().get_mut(root) {
            *count = count.saturating_sub(1);
        }
    }

    pub(super) fn remove_upload(&self, folder: &Path) {
        self.device_copies
            .lock()
            .retain(|path, _| !path.starts_with(folder));
        if !folder.exists() {
            return;
        }
        crate::removal::remove_later(folder);
        if !folder.exists()
            && let Some(parent) = folder.parent()
            && let Some(count) = self.upload_folders.lock().get_mut(parent)
        {
            *count = count.saturating_sub(1);
        }
    }

    /// The review of a sync shows both directions of one device, so a preview keeps the copy of the
    /// other direction.
    fn keep_write_copy(&self, mac: &str, slot: Option<SyncDirection>, folder: PathBuf) {
        let gone: Vec<PathBuf> = {
            let mut copies = self.write_copies.lock();
            let list = copies.entry(mac.to_owned()).or_default();
            let (gone, kept): (Vec<_>, Vec<_>) =
                std::mem::take(list).into_iter().partition(|(other, path)| {
                    *path != folder && (slot.is_none() || other.is_none() || *other == slot)
                });
            *list = kept;
            list.retain(|(_, path)| *path != folder);
            list.push((slot, folder));
            gone.into_iter().map(|(_, path)| path).collect()
        };
        for earlier in gone {
            self.remove_upload(&earlier);
        }
    }

    pub(super) fn forget_other_copies(&self, mac: &str, applied: SyncDirection) {
        let gone: Vec<PathBuf> = {
            let mut copies = self.write_copies.lock();
            let Some(list) = copies.get_mut(mac) else {
                return;
            };
            let (gone, kept): (Vec<_>, Vec<_>) = std::mem::take(list)
                .into_iter()
                .partition(|(slot, _)| slot.is_some_and(|d| d != applied));
            *list = kept;
            gone.into_iter().map(|(_, path)| path).collect()
        };
        for earlier in gone {
            self.remove_upload(&earlier);
        }
    }

    pub(super) fn device_call_ended(
        &self,
        mac: &str,
        folder: Option<PathBuf>,
        slot: Option<SyncDirection>,
        writes: bool,
        ok: bool,
    ) {
        let Some(folder) = folder else {
            return;
        };
        if writes && ok {
            self.keep_write_copy(mac, slot, folder);
        } else {
            self.remove_upload(&folder);
        }
    }

    pub(super) fn watch_import(self: &Arc<Self>, job: ryn_api::JobId, folder: PathBuf) {
        let server = Arc::downgrade(self);
        let kept = folder.clone();
        let spawned = thread::Builder::new()
            .name("ryn-server-import".into())
            .spawn(move || {
                loop {
                    thread::sleep(std::time::Duration::from_millis(250));
                    let Some(server) = server.upgrade() else {
                        return;
                    };
                    if server.clean_ended_import(job, &folder) {
                        return;
                    }
                }
            });
        if spawned.is_err() {
            // No thread: the folder goes with the last connection of the Mac.
            self.importing.lock().remove(&kept);
        }
    }

    pub(super) fn clean_ended_import(&self, job: ryn_api::JobId, folder: &Path) -> bool {
        let running = self.core.jobs().is_ok_and(|jobs| {
            jobs.iter()
                .any(|j| j.id == job && j.state == ryn_api::JobState::Running)
        });
        if !running {
            self.importing.lock().remove(folder);
            self.remove_upload(folder);
        }
        !running
    }

    /// The check and the reservation happen under one lock: uploads at once cannot fill the reserve
    /// together.
    pub(super) fn reserve_space(&self, len: u64) -> ApiResult<UploadSpace<'_>> {
        let cache_root = &self.core.paths().cache_root;
        let mut in_flight = self.uploads_in_flight.lock();
        let space = (self.volume_space.lock())(cache_root)
            .map_err(|e| ryn_api::fault::io_error(cache_root, &e))?;
        let free = space.free.saturating_sub(*in_flight);
        let left = u128::from(free.saturating_sub(len));
        let reserve = u128::from(space.total) * u128::from(UPLOAD_RESERVE_PERCENT);
        if len > free || left * 100 < reserve {
            return Err(ApiError::new(
                ErrorKind::Io,
                text!("server-almost-out-of-space", name = self.name.as_str()),
            )
            .marked(ryn_api::ErrorMark::AlmostOutOfSpace));
        }
        *in_flight = in_flight.saturating_add(len);
        Ok(UploadSpace {
            in_flight: &self.uploads_in_flight,
            len,
        })
    }

    #[doc(hidden)]
    pub fn set_volume_space(
        &self,
        source: impl Fn(&Path) -> std::io::Result<VolumeSpace> + Send + Sync + 'static,
    ) {
        *self.volume_space.lock() = Box::new(source);
    }

    pub(super) fn uploads_of(&self, mac: &str) -> PathBuf {
        let hash = ryn_hash::sha256_hex(mac.as_bytes());
        self.uploads.join("macs").join(&hash[..16])
    }

    fn in_uploads_of(&self, mac: &str, path: &Path) -> bool {
        path.strip_prefix(self.uploads_of(mac)).is_ok_and(|rest| {
            rest.components().next().is_some()
                && rest
                    .components()
                    .all(|c| matches!(c, std::path::Component::Normal(_)))
        })
    }

    fn resolves_in_uploads_of(&self, mac: &str, path: &Path) -> bool {
        match fs::canonicalize(path) {
            Ok(real) => fs::canonicalize(self.uploads_of(mac))
                .is_ok_and(|root| real.starts_with(&root) && real != root),
            // A link that leads nowhere is refused too.
            Err(_) => fs::symlink_metadata(path).is_err(),
        }
    }

    /// `None` is a file that the server would choose itself, for example its default calibre
    /// library.
    pub(super) fn check_sent(&self, mac: &str, path: Option<&Path>) -> ApiResult<()> {
        if path.is_some_and(|path| {
            self.in_uploads_of(mac, path) && self.resolves_in_uploads_of(mac, path)
        }) {
            Ok(())
        } else {
            Err(forbidden(text!(
                "server-only-files-it-sends",
                name = self.name.as_str()
            )))
        }
    }

    pub(super) fn check_device(&self, mac: &str, device: &Path) -> ApiResult<()> {
        let inside = self.in_uploads_of(mac, device) && self.resolves_in_uploads_of(mac, device);
        if inside {
            Ok(())
        } else {
            Err(forbidden(text!(
                "server-device-of-another-mac",
                name = self.name.as_str()
            )))
        }
    }

    /// `modified` is in milliseconds since 1970: a device sync reads it (the reading time of a
    /// Kindle book). The sync also looks for folders without files (`documents/` of a Kindle).
    pub(super) fn put_upload(
        &self,
        root: &Path,
        name: &str,
        dir: Option<&str>,
        (modified, folder): (Option<i64>, bool),
        body: &mut dyn Read,
    ) -> ApiResult<PathBuf> {
        if !folder {
            let modified = modified.and_then(|ms| {
                std::time::UNIX_EPOCH
                    .checked_add(std::time::Duration::from_millis(ms.try_into().ok()?))
            });
            return self.put_file(root, name, dir, modified, body);
        }
        let mut rest = [0u8; 1];
        if body
            .read(&mut rest)
            .map_err(|e| ApiError::other(e.to_string()))?
            != 0
        {
            return Err(ApiError::invalid(text!("server-upload-folder-not-valid")));
        }
        let path = upload_path(root, name, dir)?;
        fs::create_dir_all(&path).map_err(|e| ryn_api::fault::io_error(&path, &e))?;
        Ok(path)
    }

    /// After a broken connection, the client sends the file again, and the old call can end after the
    /// repeat. A part never goes into `parent`: an import or a sync reads each file there.
    pub(super) fn put_file(
        &self,
        root: &Path,
        name: &str,
        dir: Option<&str>,
        modified: Option<std::time::SystemTime>,
        body: &mut dyn Read,
    ) -> ApiResult<PathBuf> {
        let path = upload_path(root, name, dir)?;
        let parent = path
            .parent()
            .expect("`path` ends with a plain name under the folder `dir`");
        let parts = self.uploads.join(PARTS);
        for folder in [parent, &parts] {
            fs::create_dir_all(folder).map_err(|e| ryn_api::fault::io_error(folder, &e))?;
        }
        let part = parts.join(keys::random_hex(8));
        let written = File::create_new(&part).and_then(|mut file| {
            std::io::copy(body, &mut file)?;
            if let Some(modified) = modified {
                let _ = file.set_modified(modified);
            }
            drop(file);
            ryn_api::fs_retry::rename(&part, &path)
        });
        if let Err(error) = written {
            let _ = ryn_api::fs_retry::remove_file(&part);
            return Err(ryn_api::fault::io_error(&path, &error));
        }
        Ok(path)
    }
}
