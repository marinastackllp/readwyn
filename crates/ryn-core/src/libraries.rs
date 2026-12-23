//! The libraries of the server: the first library, renames, and the figures of each
//! library (`docs/features.md` row 9).

use ryn_host::library_file::LIBRARY_FORMAT;
use ryn_text::text;
use std::fs;
use std::path::{Component, Path};

use ryn_api::{ApiError, ApiResult, LibraryId, LibraryInfo, LibraryStats};

use crate::config::Registry;
use crate::{Core, store_error};

/// The name of the first library of the app.
pub fn first_library() -> &'static str {
    text!("core-first-library")
}

impl Core {
    /// Gives a server without a library its first library, "My library", with no books.
    /// The server calls it when it takes the libraries of this Mac. It reads the list of
    /// libraries from disk first, because another process may have changed it. Returns
    /// the new library, or `None` if the server has a library.
    pub fn ensure_a_library(&self) -> ApiResult<Option<LibraryInfo>> {
        self.read_libraries_again()?;
        if !self.registry.lock().libraries.is_empty() {
            return Ok(None);
        }
        use ryn_api::calls::*;
        self.create_library(first_library()).map(Some)
    }

    /// Reads the list of libraries from disk again: the process that held the libraries before
    /// may have changed it since this core read it. If the list does not read, the list in
    /// memory stays as it is.
    pub(crate) fn read_libraries_again(&self) -> ApiResult<()> {
        let mut registry = self.registry.lock();
        *registry = Registry::load(&self.paths)?;
        Ok(())
    }

    pub(crate) fn rename(&self, library: &LibraryId, name: &str) -> ApiResult<LibraryInfo> {
        let name = name.trim();
        if name.is_empty() {
            // Not UI text: an error for developers: the app asks for a name first.
            return Err(ApiError::invalid("a library needs a name"));
        }
        // The list of libraries belongs to the process that holds them.
        self.refuse_if_released()?;
        let mut registry = self.registry.lock();
        check_name_free(&registry, name, Some(library))?;
        let info = registry
            .libraries
            .iter_mut()
            .find(|l| &l.id == library)
            // Not UI text: an error for developers: the app names only a library of the list.
            .ok_or_else(|| ApiError::not_found(format!("no library {library}")))?;
        info.name = name.to_owned();
        let info = info.clone();
        registry.save(&self.paths)?;
        Ok(info)
    }

    /// Deletes `library` for good (`docs/storage.md`, "Deletion of a library"): its entry
    /// of the list first, then its store, its open documents, its data folder, and its
    /// caches. The last library and a library that runs a job stay.
    pub(crate) fn delete(&self, library: &LibraryId) -> ApiResult<()> {
        // The list of libraries belongs to the process that holds them.
        self.refuse_if_released()?;
        let info = {
            let mut registry = self.registry.lock();
            let index = registry
                .libraries
                .iter()
                .position(|l| &l.id == library)
                // Not UI text: an error for developers: the app names only a library of the list.
                .ok_or_else(|| ApiError::not_found(format!("no library {library}")))?;
            if registry.libraries.len() == 1 {
                return Err(ApiError::invalid(text!("core-library-last")));
            }
            if self.jobs.runs_on(library) {
                return Err(ApiError::invalid(text!("core-jobs-busy")));
            }
            let info = registry.libraries.remove(index);
            let compacted = registry.compacted.remove(library);
            if let Err(error) = registry.save(&self.paths) {
                registry.libraries.insert(index, info);
                if let Some(at) = compacted {
                    registry.compacted.insert(library.clone(), at);
                }
                return Err(error);
            }
            info
        };
        // The slot leaves the map in its own statement: the lock of `stores` drops before
        // the close waits for a call that holds the store.
        let slot = self.stores.lock().remove(library);
        if let Some(slot) = slot {
            slot.close();
        }
        self.as_reading().close_library(library);
        let mut folders = vec![
            self.paths.cache_root.join(&library.0),
            self.paths.light_cache().join(&library.0),
        ];
        if names_library(&info.data_folder, library) {
            folders.push(info.data_folder);
        }
        for folder in folders {
            match fs::remove_dir_all(&folder) {
                Ok(()) => {}
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
                Err(e) => {
                    log::warn!("a deleted library: {}: {e}", folder.display());
                    let shown = folder.display().to_string();
                    return Err(ApiError::new(
                        ryn_api::ErrorKind::Io,
                        text!("core-library-folder-stays", folder = shown.as_str()),
                    ));
                }
            }
        }
        Ok(())
    }

    /// Puts the libraries in the order of `order`: an ID that no library has, and a second
    /// copy of an ID, are left out, and a library that `order` leaves out keeps its place
    /// after the named ones.
    pub(crate) fn set_order(&self, order: &[LibraryId]) -> ApiResult<()> {
        // The list of libraries belongs to the process that holds them.
        self.refuse_if_released()?;
        let mut registry = self.registry.lock();
        let mut rest = std::mem::take(&mut registry.libraries);
        let mut ordered = Vec::with_capacity(rest.len());
        for id in order {
            if let Some(index) = rest.iter().position(|l| &l.id == id) {
                ordered.push(rest.remove(index));
            }
        }
        ordered.append(&mut rest);
        let before = std::mem::replace(&mut registry.libraries, ordered);
        if let Err(error) = registry.save(&self.paths) {
            registry.libraries = before;
            return Err(error);
        }
        Ok(())
    }

    pub(crate) fn stats(&self, library: &LibraryId) -> ApiResult<LibraryStats> {
        let info = self.library(library)?;
        let (books, removed, reclaimable, had_books) = self.with_store(library, |store| {
            let books = store.cache().all_book_ids().map_err(store_error)?.len() as u32;
            // The highest book ID survives compaction, as for the import
            // (`import_target`): a library whose books were all compacted had books.
            let had_books = store.cache().max_book_id().map_err(store_error)? > 0;
            let removed = store.cache().removed_books().map_err(store_error)?.len() as u32;
            let reclaimable = store
                .cache()
                .blobs_of_removed_books()
                .map_err(store_error)?
                .iter()
                .filter_map(|blob| fs::metadata(store.blobs().path(blob)).ok())
                .map(|m| m.len())
                .sum();
            Ok((books, removed, reclaimable, had_books))
        })?;
        let compacted_at = self.registry.lock().compacted.get(library).copied();
        Ok(LibraryStats {
            books,
            size_bytes: folder_size(&info.data_folder),
            reclaimable_bytes: reclaimable,
            removed_books: removed,
            compacted_at,
            volume: volume_of(&info.data_folder),
            had_books,
        })
    }

    /// Removes a new library whose import from calibre did not end, with its folder and its
    /// cache. The list of libraries loses the library first, and the save of the list is
    /// durable; only then the folder goes. A list that names a library without its folder
    /// breaks the next start. If the save fails (a full disk), the folder stays with the mark
    /// of the import (`config::LibraryFile::importing`), and the next start removes the
    /// library and its folder (`undo_unfinished_imports` of `ryn_add::import_marks`).
    ///
    /// A core that gave the libraries to another process removes nothing: the release sets
    /// its flag under the lock of the stores, and the check runs under that lock until the
    /// list is saved. The library keeps its mark: the first start of a core after the process
    /// of the import ends removes it (`ryn_add::import_marks::import_stopped`). Until then,
    /// the list shows the library. The slot of the store of the library closes after both locks drop and
    /// before the folders go: the close waits for a call that holds the store.
    pub(crate) fn remove_unfinished_library(&self, id: &LibraryId) {
        let mut stores = self.stores.lock();
        if self.refuse_if_released().is_err() {
            return;
        }
        let slot = stores.remove(id);
        let mut registry = self.registry.lock();
        let removed = match registry.libraries.iter().position(|l| &l.id == id) {
            Some(index) => {
                let info = registry.libraries.remove(index);
                registry.save(&self.paths).is_ok().then_some(info)
            }
            None => None,
        };
        drop(registry);
        drop(stores);
        if let Some(slot) = slot {
            slot.close();
        }
        if let Some(info) = removed {
            let _ = fs::remove_dir_all(&info.data_folder);
        }
        // The cache is made again from the log if the library stays.
        let _ = fs::remove_dir_all(self.paths.cache_root.join(&id.0));
    }
}

/// Refuses `name` (trimmed, not empty) with `core-library-exists` if another library than
/// `renamed` has it, without regard to case or to the form of an accented letter (NFC, lower
/// case): two libraries never have names that look the same (`docs/features.md` row 9). A
/// rename of a library to its own name in another case is allowed.
pub(crate) fn check_name_free(
    registry: &Registry,
    name: &str,
    renamed: Option<&LibraryId>,
) -> ApiResult<()> {
    let key = |text: &str| -> String {
        use unicode_normalization::UnicodeNormalization as _;
        text.trim().nfc().collect::<String>().to_lowercase()
    };
    let wanted = key(name);
    match registry
        .libraries
        .iter()
        .filter(|l| Some(&l.id) != renamed)
        .find(|l| key(&l.name) == wanted)
    {
        Some(other) => Err(ApiError::invalid(text!(
            "core-library-exists",
            name = other.name.as_str()
        ))),
        None => Ok(()),
    }
}

/// The bytes of every file under `folder`. A file that does not read counts nothing.
fn folder_size(folder: &Path) -> u64 {
    let mut size: u64 = 0;
    let mut stack = vec![folder.to_owned()];
    while let Some(dir) = stack.pop() {
        let Ok(entries) = fs::read_dir(&dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let Ok(kind) = entry.file_type() else {
                continue;
            };
            if kind.is_dir() {
                stack.push(entry.path());
            } else if let Ok(meta) = entry.metadata() {
                size = size.saturating_add(meta.len());
            }
        }
    }
    size
}

/// The name of the volume that holds `path`, if it is not the start-up disk: macOS
/// mounts every other volume at `/Volumes/<name>`, and a Linux desktop mounts a removable
/// device at `/media/<user>/<name>` or `/run/media/<user>/<name>`. A link such as
/// `/Volumes/Macintosh HD`, which leads to the start-up disk, gives `None`.
/// On Windows: the label of a volume that is not the volume of the system
/// (`ryn_device::drives::volume_of`).
pub(crate) fn volume_of(path: &Path) -> Option<String> {
    #[cfg(windows)]
    {
        ryn_device::drives::volume_of(path)
    }
    #[cfg(not(windows))]
    {
        let real = fs::canonicalize(path).unwrap_or_else(|_| path.to_owned());
        volume_of_real(&real)
    }
}

#[cfg_attr(windows, allow(dead_code))]
fn volume_of_real(path: &Path) -> Option<String> {
    let mut components = path.components();
    if components.next() != Some(Component::RootDir) {
        return None;
    }
    let names: Vec<_> = components
        .take(4)
        .map(|c| match c {
            Component::Normal(name) => Some(name.to_string_lossy().into_owned()),
            _ => None,
        })
        .collect::<Option<_>>()?;
    let names: Vec<&str> = names.iter().map(String::as_str).collect();
    match names.as_slice() {
        // Not UI text: the folder of the volumes of macOS.
        ["Volumes", name, ..] if cfg!(target_os = "macos") => Some((*name).to_owned()),
        ["media", _user, name, ..] | ["run", "media", _user, name, ..]
            if cfg!(target_os = "linux") =>
        {
            Some((*name).to_owned())
        }
        _ => None,
    }
}

#[cfg(test)]
#[path = "libraries_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "libraries_volume_of_a_folder_tests.rs"]
mod libraries_volume_of_a_folder_tests;

#[cfg(test)]
#[path = "libraries_panic_tests.rs"]
mod panic_tests;

#[cfg(test)]
#[path = "libraries_names_tests.rs"]
mod names_tests;

#[cfg(test)]
#[path = "libraries_unfinished_import_tests.rs"]
mod unfinished_import_tests;

#[cfg(test)]
#[path = "libraries_list_of_another_process_tests.rs"]
mod list_of_another_process_tests;

/// True if the `library.json` of `folder` names `library`: the folder is the data folder
/// of that library, and its deletion deletes nothing else.
fn names_library(folder: &Path, library: &LibraryId) -> bool {
    ryn_host::library_file::library_id(folder).is_ok_and(|id| id.as_ref() == Some(library))
}

/// Refuses the library in `folder` if its `library.json` has a higher format than
/// [`LIBRARY_FORMAT`]: a newer version of the app made it, and this version does not know
/// its records (`docs/storage.md`, "Design: append-only log and SQLite cache"). No identity
/// file, or one without a format that reads, is no refusal: the log tells the rest. A file
/// that does not read is the error with its fault: the format is not known then.
pub(crate) fn check_library_format(folder: &Path) -> ApiResult<()> {
    #[derive(serde::Deserialize)]
    struct Format {
        format: u64,
    }
    let path = folder.join(crate::config::LIBRARY_FILE);
    let bytes = match fs::read(&path) {
        Ok(bytes) => bytes,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(crate::config::io_error(&path, error)),
    };
    match serde_json::from_slice::<Format>(ryn_parse::bytes::without_utf8_bom(&bytes)) {
        Ok(file) if file.format > u64::from(LIBRARY_FORMAT) => {
            Err(ApiError::other(text!("core-library-newer")))
        }
        _ => Ok(()),
    }
}
