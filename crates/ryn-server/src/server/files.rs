use super::*;

/// Never "not found": the write-back of the Mac reads that of a file as a removal.
fn unknown_copy() -> ApiError {
    ApiError::invalid(text!("server-device-copy-unknown"))
}

impl Server {
    /// A folder or a file that does not read stops the call: a copy without a note would lose its
    /// write-back.
    pub(super) fn note_device_copy(&self, device: &Path) -> ApiResult<()> {
        if !device.starts_with(&self.uploads) {
            return Ok(());
        }
        // The copy is `macs/<Mac>/<upload folder>/<device>`. The card of a Kobo is a folder beside
        // it, and its write-back needs a note too.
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

    /// A folder or a file that does not read is an error, never a removed file: the write-back
    /// would remove the book from the e-reader.
    pub(super) fn device_changes(&self, device: &Path) -> ApiResult<Vec<String>> {
        let before = self
            .device_copies
            .lock()
            .get(device)
            .cloned()
            .ok_or_else(unknown_copy)?;
        // A later sync can replace the copy: each of its files would read as removed.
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

    pub(super) fn get_file(&self, path: &Path, mac: Option<(&str, Level)>) -> Answer {
        match self.open_file(path, mac) {
            Ok(body) => (ok(serde_json::json!({ "len": body.len })).0, Some(body)),
            Err(error) => (RawReply::Err(error), None),
        }
    }

    #[cfg(test)]
    pub(super) fn read_file(&self, path: &Path, mac: Option<(&str, Level)>) -> ApiResult<Vec<u8>> {
        let mut body = self.open_file(path, mac)?;
        let mut bytes = Vec::new();
        body.file
            .read_to_end(&mut bytes)
            .map_err(|e| ApiError::other(e.to_string()))?;
        Ok(bytes)
    }

    /// [`Server::remove_upload`] forgets the note before the first file goes. So if a file is
    /// missing and the note is there, the sync removed the file.
    fn in_noted_copy(&self, path: &Path) -> bool {
        self.device_copies
            .lock()
            .keys()
            .any(|copy| path.starts_with(copy))
    }

    /// The SQLite caches, the logs, and the uploads of other Macs hold reading data that the level
    /// of a paired Mac may not show.
    fn open_file(&self, path: &Path, mac: Option<(&str, Level)>) -> ApiResult<FileBody> {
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
            Some((mac, level)) => {
                let cache = &self.core.paths().cache_root;
                let mut roots = vec![self.uploads_of(mac)];
                if level >= Level::Admin {
                    roots.push(ryn_core::better_covers::found_folder(cache));
                }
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
        // A missing path outside the roots gets the answer of a path outside them, so a paired Mac
        // cannot tell which files of this computer exist.
        // The write-back of a device copy reads "not found" as a removal: a fault of the disk, or a
        // copy that the server no longer has, never gives it.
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
