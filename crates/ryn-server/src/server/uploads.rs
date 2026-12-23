//! The uploads of the paired Macs of [`Server`]: their folders, the space that they take,
//! the copies of their devices, and the files that they put.
//!
//! To add a book or to import from calibre, the client sends the files with `PutFile`. The
//! server keeps them in a folder for each Mac under
//! `~/Library/Caches/readwyn/Server/uploads/macs/`. Each `PutFile` names an upload folder
//! (`dir`) in the folder of the Mac. A `dir` has ASCII letters and digits only, and the
//! `name` of a file is a relative path of plain names.
//!
//! The server removes an upload folder when the call or the job that used it ends:
//! - `AddBooks`, `AddReviewed`, a cover file (`CoverSource::File`), a spine image file
//!   (`SpineSource::File` of `SpineImage` and of the spine of `EditDetails`), and
//!   `ImportCalibre`: when the call returns, also after an error.
//! - `StartImport`: when the import job ends (done, stopped, or failed). If the job does
//!   not start, at once.
//! - `DeviceBooks` and `SyncCounts`: when the call returns.
//! - `SendToDevice`, `RemoveFromDevice`, and `PreviewDeviceSync`: if the call fails, at
//!   once. If the call succeeds, the copy stays: the Mac applies the preview
//!   (`ApplyDeviceSync`) and reads the changed files (`DeviceChanges`, `GetFile`) after the
//!   call, and the server cannot see when the write-back of the Mac ends. The copy goes
//!   when the same Mac makes its next such call with another copy, or when the Mac pairs
//!   again. If a write-back still reads the copy then, its next `DeviceChanges` or `GetFile`
//!   fails with `server-device-copy-unknown`, and it writes nothing to that volume (the
//!   e-reader or its card).
//!
//! When the last signed-in connection of a paired Mac closes, the server removes all the
//! uploads of that Mac, and forgets its device previews and the notes of its device
//! copies. The upload folder of a running import stays until the import ends. A connection
//! of the Mac that signs in after the close finds no upload of the earlier connections, and
//! its own uploads stay.
//!
//! The server remembers the names of the upload folders that the last connection of a Mac
//! removed, and that a new pairing of the Mac ID removed (`MAX_REMOVED_UPLOADS`). A
//! `PutFile` into such a folder, and a call that names a file in one (`AddBooks`,
//! `AddReviewed`, a cover file, a spine image file, `ImportCalibre`, `ScanCalibre`,
//! `StartImport`, and the device calls), get `ErrorKind::Invalid` ([`interrupted_upload`]).
//! So if every connection of a Mac drops in the middle of a folder upload and the client
//! connects again, the later `PutFile` calls do not make the folder again, and no call uses
//! an incomplete folder: the client fails the whole upload with the error, and the window
//! shows it as it shows other errors. A `PutFile` without `dir` makes a new folder, and the
//! client names each folder upload with a new UUID, so a new upload is never refused. A
//! folder that a call used and removed is not on the list.
//!
//! At its start, the server removes `Server/uploads/` with everything in it, except the
//! upload folder of each import that the process before handed over
//! (`Core::handed_imports`, [`Server::with_lock`]): that import goes on in this process and
//! reads its folder, and the folder goes when the import ends, as for `StartImport`. So a
//! paired Mac that started an import keeps it when the user turns Readwyn server on or off
//! on the server.

use super::*;

impl Server {
    /// Moves the upload folders of paired Mac `mac` out of its uploads, except the
    /// folders that a running import reads, and forgets its device copies and previews.
    /// Returns the moved folders, for the caller to remove.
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
        // Only the folders that a running import reads stay.
        let left = importing
            .iter()
            .filter(|folder| folder.parent() == Some(uploads.as_path()))
            .count();
        self.upload_folders.lock().insert(uploads, left);
        self.note_removed_uploads(mac, names);
        retired
    }

    /// Remembers `names`, upload folders of paired Mac `mac` that its last connection or
    /// a new pairing removed: an upload into one of them is no longer whole. Keeps the
    /// newest [`MAX_REMOVED_UPLOADS`] of each Mac.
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

    /// Refuses a file of paired Mac `mac` in an upload folder that its last connection
    /// or a new pairing removed ([`interrupted_upload`]).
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

    /// The upload folder of paired Mac `mac` that holds `path`: the folder of one
    /// `PutFile` `dir`. `None` for a path outside the uploads of the Mac.
    pub(super) fn upload_folder_of(&self, mac: &str, path: &Path) -> Option<PathBuf> {
        if !self.in_uploads_of(mac, path) {
            return None;
        }
        let uploads = self.uploads_of(mac);
        let first = path.strip_prefix(&uploads).ok()?.components().next()?;
        Some(uploads.join(first))
    }

    /// Counts one more upload folder in `root`, the upload folder of a paired Mac, or
    /// returns false if `root` has [`MAX_UPLOAD_FOLDERS`] folders already.
    pub(super) fn take_upload_folder(&self, root: &Path) -> bool {
        let mut folders = self.upload_folders.lock();
        let count = folders.entry(root.to_owned()).or_insert(0);
        if *count >= MAX_UPLOAD_FOLDERS {
            return false;
        }
        *count += 1;
        true
    }

    /// Gives back a place of [`Server::take_upload_folder`] whose upload made no folder.
    pub(super) fn give_back_upload_folder(&self, root: &Path) {
        if let Some(count) = self.upload_folders.lock().get_mut(root) {
            *count = count.saturating_sub(1);
        }
    }

    /// Removes an upload folder and the notes of the device copies in it.
    pub(super) fn remove_upload(&self, folder: &Path) {
        self.device_copies
            .lock()
            .retain(|path, _| !path.starts_with(folder));
        if !folder.exists() {
            return;
        }
        // The folder leaves its path at once; its files go on a thread of their own.
        crate::removal::remove_later(folder);
        if !folder.exists()
            && let Some(parent) = folder.parent()
            && let Some(count) = self.upload_folders.lock().get_mut(parent)
        {
            *count = count.saturating_sub(1);
        }
    }

    /// Keeps `folder`, the device copy of a sync of paired Mac `mac` that wrote or will
    /// write, for the write-back of the Mac. The copy of a preview (`slot` is its
    /// direction) replaces the earlier copy of the same direction, and the copy of another
    /// call: the review of a sync shows both directions of one device. The copy of another
    /// call (`slot` is `None`) replaces every earlier copy of the Mac.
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

    /// After an apply of a preview of direction `applied` of paired Mac `mac`, the copies
    /// of the other direction go: the apply changed the device, so their previews are out
    /// of date.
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

    /// The end of a device call of paired Mac `mac` on the copy in `folder`. A call that
    /// only reads, or a call that failed, needs the copy no more. A sync that wrote keeps
    /// it for the write-back of the Mac ([`Server::keep_write_copy`]).
    /// `slot` is the direction of a preview, `None` for another call.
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

    /// Removes the upload folder of an import job when the job ends.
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
                    let running = server.core.jobs().is_ok_and(|jobs| {
                        jobs.iter()
                            .any(|j| j.id == job && j.state == ryn_api::JobState::Running)
                    });
                    if !running {
                        server.importing.lock().remove(&folder);
                        server.remove_upload(&folder);
                        return;
                    }
                }
            });
        if spawned.is_err() {
            // No thread: the folder goes with the last connection of the Mac.
            self.importing.lock().remove(&kept);
        }
    }

    /// Reserves the space of an upload of `len` bytes of a paired Mac, or refuses it if it
    /// leaves less than [`UPLOAD_RESERVE_PERCENT`] of the volume of the caches free. The
    /// uploads in flight count as written: uploads at once cannot fill the reserve
    /// together. The space stays reserved until the value drops, when the write ended or
    /// failed.
    pub(super) fn reserve_space(&self, len: u64) -> ApiResult<UploadSpace<'_>> {
        let cache_root = &self.core.paths().cache_root;
        // The check and the reservation happen under one lock.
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
            ));
        }
        *in_flight = in_flight.saturating_add(len);
        Ok(UploadSpace {
            in_flight: &self.uploads_in_flight,
            len,
        })
    }

    /// Sets where the server reads the free space of the volume of the caches. Tests use
    /// it to fill the volume without a write.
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

    /// True if `path` is in the upload folder of paired Mac `mac`: under it, with plain
    /// names only (no `..`). Symbolic links are not resolved: see
    /// [`Server::resolves_in_uploads_of`].
    fn in_uploads_of(&self, mac: &str, path: &Path) -> bool {
        path.strip_prefix(self.uploads_of(mac)).is_ok_and(|rest| {
            rest.components().next().is_some()
                && rest
                    .components()
                    .all(|c| matches!(c, std::path::Component::Normal(_)))
        })
    }

    /// True if `path`, with its symbolic links resolved, is in the upload folder of
    /// paired Mac `mac`. `PutFile` writes plain files only, but a link in the folder
    /// must never lead the server to another file of its Mac. A path where nothing is
    /// passes: the call then finds no file.
    fn resolves_in_uploads_of(&self, mac: &str, path: &Path) -> bool {
        match fs::canonicalize(path) {
            Ok(real) => fs::canonicalize(self.uploads_of(mac))
                .is_ok_and(|root| real.starts_with(&root) && real != root),
            // A link that leads nowhere is refused too.
            Err(_) => fs::symlink_metadata(path).is_err(),
        }
    }

    /// Refuses a file of paired Mac `mac` (a book to add, a cover, a calibre library)
    /// that is not in its upload folder. `None` is a file that the server would choose
    /// itself, for example its default calibre library: refused too.
    ///
    /// For a paired Mac, the files of `AddBooks` and `AddReviewed`, a cover file
    /// (`CoverSource::File`), a spine image file (`SpineSource::File`), and the source of
    /// `ImportCalibre`, `ScanCalibre`, and `StartImport` must be in its upload folder (the
    /// wire name `uploads/<path>` that `PutFile` gives), with plain path parts only. With
    /// its symbolic links resolved, each path must still be in that folder: a link in the
    /// folder that leads out of it is refused. A failed check gives `ErrorKind::Forbidden`
    /// with `server-only-files-it-sends`. A source of `None` and `DefaultCalibreLibrary` get
    /// `ErrorKind::Forbidden` too, because they name a file that the server chooses. The app
    /// of this Mac keeps its rights: it names any file.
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

    /// Refuses a device path of paired Mac `mac` that is not in its upload folder.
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

    /// The upload of `PutFile`: a file with its modification time (milliseconds since
    /// 1970), or with `folder` a folder without files. A device sync reads the time of a
    /// file of a device copy (the reading time of a Kindle book), and a folder without
    /// files can be a part of a device that the sync looks for (`documents/` of a Kindle).
    /// A folder takes no body.
    pub(super) fn put_upload(
        &self,
        root: &Path,
        name: &str,
        dir: Option<&str>,
        (modified, folder): (Option<i64>, bool),
        body: &mut dyn Read,
    ) -> ApiResult<PathBuf> {
        if !folder {
            let path = self.put_file(root, name, dir, body)?;
            if let Some(time) = modified.and_then(|ms| {
                std::time::UNIX_EPOCH
                    .checked_add(std::time::Duration::from_millis(ms.try_into().ok()?))
            }) {
                // The time is a note of the device copy: a file without it is still stored.
                let _ = File::options()
                    .write(true)
                    .open(&path)
                    .and_then(|file| file.set_modified(time));
            }
            return Ok(path);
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

    /// Stores an uploaded file under `root` and returns its path on this Mac. Each
    /// component of `name` must be a plain name: no `..`, no root. The bytes come from
    /// `body` straight into the file, so the server never keeps a whole file in memory.
    /// If the body ends early, no file stays.
    pub(super) fn put_file(
        &self,
        root: &Path,
        name: &str,
        dir: Option<&str>,
        body: &mut dyn Read,
    ) -> ApiResult<PathBuf> {
        let path = upload_path(root, name, dir)?;
        let parent = path
            .parent()
            .expect("`path` ends with a plain name under the folder `dir`");
        fs::create_dir_all(parent).map_err(|e| ryn_api::fault::io_error(parent, &e))?;
        let written = File::create(&path).and_then(|mut file| {
            std::io::copy(body, &mut file)?;
            file.flush()
        });
        if let Err(error) = written {
            let _ = fs::remove_file(&path);
            return Err(ryn_api::fault::io_error(&path, &error));
        }
        Ok(path)
    }
}
