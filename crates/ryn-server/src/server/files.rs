//! The files that [`Server`] gives: the files of the libraries and the device copies.

use super::*;

/// The error of a call that names a device copy that the server does not have, or no longer
/// has. It is never "not found": the write-back of the Mac reads that of a file as a removal.
fn unknown_copy() -> ApiError {
    ApiError::invalid(text!("server-device-copy-unknown"))
}

impl Server {
    /// Notes the content of an uploaded copy of a device before the server works on it.
    /// A device on this Mac (not an upload) needs no note. A folder or a file of the copy
    /// that does not read stops the call with its fault, before the core works on the copy:
    /// a copy without a note would lose its write-back. The card of a Kobo is a second folder
    /// beside the copy of the device, and the server notes the files of both.
    pub(super) fn note_device_copy(&self, device: &Path) -> ApiResult<()> {
        if !device.starts_with(&self.uploads) {
            return Ok(());
        }
        // A client sends a copy of a device into its own upload folder (`macs/<Mac>/<upload
        // folder>/<device>`), with the card beside the device (`<upload folder>/<card>`): the
        // card is noted too, for the write-back of its changes. A volume at another place of
        // the uploads is no copy: the server notes nothing, and its write-back fails.
        let Some(folder) = device.parent().filter(|parent| {
            parent
                .strip_prefix(self.uploads.join("macs"))
                .is_ok_and(|rest| rest.components().count() == 2)
        }) else {
            return Ok(());
        };
        let mut volumes = Vec::new();
        let entries = fs::read_dir(folder).map_err(|e| ryn_api::fault::io_error(folder, &e))?;
        for entry in entries {
            let entry = entry.map_err(|e| ryn_api::fault::io_error(folder, &e))?;
            let kind = entry
                .file_type()
                .map_err(|e| ryn_api::fault::io_error(&entry.path(), &e))?;
            if kind.is_dir() {
                volumes.push(entry.path());
            }
        }
        let mut copies = self.device_copies.lock();
        for volume in volumes {
            if let std::collections::hash_map::Entry::Vacant(vacant) = copies.entry(volume) {
                let hashes = hash_tree(vacant.key())
                    .map_err(|(path, e)| ryn_api::fault::io_error(&path, &e))?;
                vacant.insert(hashes);
            }
        }
        Ok(())
    }

    /// The files of an uploaded copy of a device that changed since the server noted it:
    /// changed, new, and removed files, relative to the copy. The read has a check: a folder
    /// or a file of the copy that does not read is an error, never a removed file, and a copy
    /// whose folder is gone gives `server-device-copy-unknown`. So a write-back never removes
    /// a book from the e-reader because a read of the copy failed.
    pub(super) fn device_changes(&self, device: &Path) -> ApiResult<Vec<String>> {
        let before = self
            .device_copies
            .lock()
            .get(device)
            .cloned()
            .ok_or_else(unknown_copy)?;
        // A copy whose folder is gone (a later sync of the Mac replaced it) has no changes
        // to give: each of its files would read as removed.
        if !device.is_dir() {
            return Err(unknown_copy());
        }
        let now = hash_tree(device).map_err(|(path, e)| ryn_api::fault::io_error(&path, &e))?;
        let mut changed: Vec<String> = now
            .iter()
            .filter(|(path, hash)| before.get(*path) != Some(*hash))
            .map(|(path, _)| path.clone())
            .collect();
        changed.extend(before.keys().filter(|p| !now.contains_key(*p)).cloned());
        changed.sort();
        Ok(changed)
    }

    /// The reply of `GetFile`: the length of the file, and the file as the body. The
    /// server copies the file into the frame as it writes it (`write_frame_from`), so a
    /// reply never holds a whole file in memory.
    pub(super) fn get_file(&self, path: &Path, mac: Option<&str>) -> Answer {
        match self.open_file(path, mac) {
            Ok(body) => (ok(serde_json::json!({ "len": body.len })).0, Some(body)),
            Err(error) => (RawReply::Err(error), None),
        }
    }

    /// The bytes of a file that [`Server::open_file`] opens.
    #[cfg(test)]
    pub(super) fn read_file(&self, path: &Path, mac: Option<&str>) -> ApiResult<Vec<u8>> {
        let mut body = self.open_file(path, mac)?;
        let mut bytes = Vec::new();
        body.file
            .read_to_end(&mut bytes)
            .map_err(|e| ApiError::other(e.to_string()))?;
        Ok(bytes)
    }

    /// True if `path` is in a device copy that the server noted and did not remove. A removal
    /// of a copy forgets its note before the first file goes ([`Server::remove_upload`]). So
    /// if a file is missing and the note is there after that, the sync removed the file.
    fn in_noted_copy(&self, path: &Path) -> bool {
        self.device_copies
            .lock()
            .keys()
            .any(|copy| path.starts_with(copy))
    }

    /// Opens a file of the libraries, the caches, or the uploads. Any other path is
    /// refused.
    ///
    /// A paired Mac gets only the files that the answers of the server name: the blobs
    /// of each library (book files and covers), the cover thumbnails, the reader images,
    /// and the comic files of each library cache (`docs/storage.md`), and the files in
    /// its own upload folder (its device copies). The SQLite caches, the logs, and the
    /// uploads of other Macs hold reading data that the level of the Mac may not show,
    /// and no call names them.
    fn open_file(&self, path: &Path, mac: Option<&str>) -> ApiResult<FileBody> {
        // The path is a file of a library data folder: the message names no path, and the
        // log keeps it.
        let not_found = || {
            log::warn!("the file {} does not exist", path.display());
            ApiError::not_found(text!("server-file-does-not-exist"))
        };
        let outside = || {
            log::warn!("the file {} is not a file of the libraries", path.display());
            forbidden(text!("server-not-a-file-of-libraries"))
        };
        let libraries = self.core.libraries()?;
        let roots = match mac {
            None => {
                let mut roots = vec![self.core.paths().cache_root.clone(), self.uploads.clone()];
                roots.extend(libraries.into_iter().map(|l| l.data_folder));
                roots
            }
            Some(mac) => {
                let cache = &self.core.paths().cache_root;
                let mut roots = vec![self.uploads_of(mac)];
                for library in libraries {
                    roots.push(library.data_folder.join("blobs"));
                    for folder in ["covers", "reader", "comics"] {
                        roots.push(cache.join(&library.id.0).join(folder));
                    }
                }
                roots
            }
        };
        let roots: Vec<PathBuf> = roots
            .iter()
            .filter_map(|root| fs::canonicalize(root).ok())
            .collect();
        // A paired Mac gets the answer of a path outside the libraries also for a missing
        // path outside them (`server-not-a-file-of-libraries`), so it cannot tell which files
        // and folders of this Mac exist. A missing file under an allowed root, with plain names
        // below the nearest folder that exists, stays "not found": the write-back of a device
        // copy reads it as a removal. So a missing file of an upload is "not found" only in a
        // copy that the server still has: a later sync of the Mac can replace the copy while
        // the write-back downloads its files.
        // A fault of the computer under an allowed root (a disk error, no access) gives its
        // fault, never "not found": the write-back would remove the file from the e-reader
        // (`docs/storage.md`, "Faults of the computer").
        let real = match fs::canonicalize(path) {
            Ok(real) => real,
            Err(e)
                if !matches!(
                    e.kind(),
                    std::io::ErrorKind::NotFound | std::io::ErrorKind::NotADirectory
                ) && ryn_api::fault::Fault::of_io(path, &e).is_some()
                    && (mac.is_none() || missing_under(path, &roots)) =>
            {
                return Err(ryn_api::fault::io_error(path, &e));
            }
            Err(_) if mac.is_none() || missing_under(path, &roots) => {
                if path.starts_with(&self.uploads) && !self.in_noted_copy(path) {
                    return Err(unknown_copy());
                }
                return Err(not_found());
            }
            Err(_) => return Err(outside()),
        };
        let allowed = roots.iter().any(|root| real.starts_with(root));
        if !allowed || !real.is_file() {
            return Err(outside());
        }
        let opened = File::open(&real).and_then(|file| {
            let meta = file.metadata()?;
            Ok((file, meta))
        });
        match opened {
            Ok((file, meta)) if meta.is_file() => Ok(FileBody {
                file,
                len: meta.len(),
            }),
            Ok(_) => Err(outside()),
            Err(e) => Err(ryn_api::fault::io_error(&real, &e)),
        }
    }
}
