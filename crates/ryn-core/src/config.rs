//! The library registry, the device ID, and the owner ID. The app
//! folders and the settings are in `ryn_host::config`; this module re-exports them by name.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use ryn_api::{ApiError, ApiResult, LibraryId, LibraryInfo};
use serde::{Deserialize, Serialize};

// The items of `ryn_host::config` and `ryn_host::library_file` at their old paths: `pub` for
// the items that other crates use through `ryn-core`, `pub(crate)` for the items that only
// `ryn-core` uses.
pub(crate) use ryn_host::config::{
    AppConfig, io_error, make_folder, replace_file, reset_refused, write_if_changed,
};
pub use ryn_host::config::{
    Paths, Settings, damaged_name, reset_unparsed_file, set_aside, unreadable_file_error,
};
pub(crate) use ryn_host::library_file::write_library_file;
pub use ryn_host::library_file::{LIBRARY_FILE, LibraryFile};

/// The ID of this Mac: the ID of its server. The core reads it first at
/// its start, so this call makes the app folder if it is missing: the first start. No later
/// write makes the app folder again (`replace_file`): if the app folder went away, a new
/// app folder under the old name would get the new data, and the folder that comes back
/// would keep the old data.
pub fn device_id(paths: &Paths) -> ApiResult<String> {
    fs::create_dir_all(&paths.app_support).map_err(|e| io_error(&paths.app_support, e))?;
    stored_id(&paths.device_id_file())
}

/// The ID of the owner of the server: the person to whom each change belongs. The server
/// creates it at its first start (a random UUID) and keeps it in `owner-id` of the app
/// folder. Each log record has the field `by` with it: each paired Mac acts for the owner,
/// so every record of a server has the same `by`. The owner has no name and no sign-up, and
/// the app shows nothing about the owner. So a later version can add more people to a
/// server, or a hosted option, without a change to the data that exists.
pub fn owner_id(paths: &Paths) -> ApiResult<String> {
    stored_id(&paths.owner_file())
}

/// The ID in `file`. A file that is not there or that is empty gets a new ID. A file that
/// does not read is an error, and it stays: a new ID would make this Mac another device and
/// another owner (`docs/information/storage.md`, "Never lose data of the user").
fn stored_id(file: &Path) -> ApiResult<String> {
    match fs::read(file) {
        Ok(bytes) => {
            let Ok(text) = String::from_utf8(bytes) else {
                return Err(unreadable_file_error(file));
            };
            let id = text.trim();
            if !id.is_empty() {
                return Ok(id.to_owned());
            }
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
        Err(e) => return Err(io_error(file, e)),
    }
    let id = uuid::Uuid::new_v4().simple().to_string();
    write_if_changed(file, id.as_bytes())?;
    Ok(id)
}

/// Removes the cache folder of each library that `registry` does not name: a folder of the
/// cache root whose name is a library ID (32 hexadecimal digits, `Paths::cache_file`). The
/// cache of such a library is only junk, for example of a library that a start made while
/// the app folder was away. A cache is made again from the log of its library.
/// Other folders and files of the cache root stay.
pub fn sweep_orphan_caches(paths: &Paths, registry: &Registry) {
    let Ok(entries) = fs::read_dir(&paths.cache_root) else {
        return;
    };
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        let is_id = name.len() == 32 && name.bytes().all(|b| b.is_ascii_hexdigit());
        if !is_id
            || !entry.file_type().is_ok_and(|t| t.is_dir())
            || registry.libraries.iter().any(|l| l.id.0 == name)
            || registry
                .unread
                .iter()
                .any(|u| u.id() == Some(name.as_str()))
        {
            continue;
        }
        let _ = fs::remove_dir_all(entry.path());
    }
}

/// `libraries.json`: the libraries that the app knows. Each library has its data folder
/// ([`StoredRegistry`]). An entry that does not read stays in `unread`, and the file keeps
/// it ([`Registry::save`]). A file that does not read as a whole stops the start with
/// `core-file-unreadable`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(from = "StoredRegistry")]
pub struct Registry {
    pub libraries: Vec<LibraryInfo>,
    pub compacted: std::collections::BTreeMap<LibraryId, ryn_api::Timestamp>,
    /// The entries of the file that do not read, in the order of the file: a newer version
    /// of the app wrote them, or they are damaged. The app does not open such a library,
    /// and the user sees which library did not read ([`Registry::unread_messages`]).
    pub unread: Vec<UnreadLibrary>,
}

/// An entry of `libraries.json` that does not read ([`Registry::unread`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnreadLibrary {
    /// The place of the entry in the list of the file. A write puts the entry back in this
    /// place, or at the end of a shorter list.
    place: usize,
    entry: serde_json::Value,
}

impl UnreadLibrary {
    /// The ID of the entry. An entry without one can be the entry of any library.
    pub fn id(&self) -> Option<&str> {
        self.entry.get("id").and_then(serde_json::Value::as_str)
    }

    /// The data folder of the entry, if it has one that is not empty.
    pub fn data_folder(&self) -> Option<PathBuf> {
        self.entry
            .get("data_folder")
            .and_then(serde_json::Value::as_str)
            .filter(|folder| !folder.is_empty())
            .map(PathBuf::from)
    }

    /// The message for the user. It says that the other libraries open.
    fn message(&self) -> String {
        let name = self.entry.get("name").and_then(serde_json::Value::as_str);
        match name.map(str::trim).filter(|name| !name.is_empty()) {
            Some(name) => ryn_text::text!("core-library-unread", name = name),
            None => ryn_text::text!("core-library-unread-nameless").to_owned(),
        }
    }
}

/// `libraries.json` as it reads. Each entry reads on its own: an entry that does not read
/// stops no other library. The wire leaves the data folder out for a Mac below Admin
/// (`LibraryInfo::without_path`), but the file never does: a library without its data
/// folder, or with an empty one, would open in the current folder, so the entry does not
/// read. An entry without a name, or with an empty one, does not read: the user could not
/// choose the library.
#[derive(Deserialize)]
struct StoredRegistry {
    libraries: Vec<serde_json::Value>,
    #[serde(default)]
    compacted: std::collections::BTreeMap<LibraryId, ryn_api::Timestamp>,
}

#[derive(Deserialize)]
struct StoredLibrary {
    id: LibraryId,
    name: String,
    data_folder: PathBuf,
}

impl StoredLibrary {
    fn read(entry: &serde_json::Value) -> Option<LibraryInfo> {
        let stored = StoredLibrary::deserialize(entry).ok()?;
        if stored.data_folder.as_os_str().is_empty() || stored.name.trim().is_empty() {
            return None;
        }
        Some(LibraryInfo {
            id: stored.id,
            name: stored.name,
            data_folder: stored.data_folder,
        })
    }
}

impl From<StoredRegistry> for Registry {
    fn from(stored: StoredRegistry) -> Registry {
        let mut libraries = Vec::new();
        let mut unread = Vec::new();
        for (place, entry) in stored.libraries.into_iter().enumerate() {
            match StoredLibrary::read(&entry) {
                Some(library) => libraries.push(library),
                None => unread.push(UnreadLibrary { place, entry }),
            }
        }
        Registry {
            libraries,
            compacted: stored.compacted,
            unread,
        }
    }
}

/// `libraries.json` as it writes: each entry that does not read goes back in its place.
impl Serialize for Registry {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        #[derive(Serialize)]
        #[serde(untagged)]
        enum Entry<'a> {
            Read(&'a LibraryInfo),
            Unread(&'a serde_json::Value),
        }
        #[derive(Serialize)]
        struct Written<'a> {
            libraries: Vec<Entry<'a>>,
            #[serde(skip_serializing_if = "no_entries")]
            compacted: &'a std::collections::BTreeMap<LibraryId, ryn_api::Timestamp>,
        }
        fn no_entries(map: &&std::collections::BTreeMap<LibraryId, ryn_api::Timestamp>) -> bool {
            map.is_empty()
        }
        let mut libraries: Vec<Entry> = self.libraries.iter().map(Entry::Read).collect();
        for unread in &self.unread {
            let place = unread.place.min(libraries.len());
            libraries.insert(place, Entry::Unread(&unread.entry));
        }
        Written {
            libraries,
            compacted: &self.compacted,
        }
        .serialize(serializer)
    }
}

impl Registry {
    pub fn load(paths: &Paths) -> ApiResult<Registry> {
        let file = paths.registry_file();
        match fs::read(&file) {
            Ok(bytes) => serde_json::from_slice(ryn_parse::bytes::without_utf8_bom(&bytes))
                .map_err(|e| {
                    // Not UI text: the error of serde for the log. The message of the error
                    // names the file by what it holds.
                    log::warn!("{}: {e}", file.display());
                    unreadable_file_error(&file)
                }),
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(Registry::default()),
            Err(e) => Err(io_error(&file, e)),
        }
    }

    /// Writes `libraries.json`. The keys of a newer version stay, also in the entry of a
    /// library, which its ID names (`crate::kept_json`).
    pub fn save(&self, paths: &Paths) -> ApiResult<()> {
        let file = paths.registry_file();
        let lists = crate::kept_json::Lists { ids: &["id"] };
        let json = crate::kept_json::bytes_over(&file, self, lists, &[])
            .map_err(|e| ApiError::other(e.to_string()))?;
        write_if_changed(&file, &json)?;
        Ok(())
    }

    /// Makes `change` and saves the list. If the save fails, the list in memory stays as it was.
    pub fn change<T>(
        &mut self,
        paths: &Paths,
        change: impl FnOnce(&mut Registry) -> T,
    ) -> ApiResult<T> {
        let mut changed = self.clone();
        let made = change(&mut changed);
        changed.save(paths)?;
        *self = changed;
        Ok(made)
    }

    /// The message for each entry of the file that does not read ([`Registry::unread`]).
    pub fn unread_messages(&self) -> Vec<String> {
        self.unread.iter().map(UnreadLibrary::message).collect()
    }

    /// The library `id`. A library whose entry does not read is not gone
    /// (`ErrorKind::NotFound`): the changes that another computer queued for it must wait.
    pub fn get(&self, id: &LibraryId) -> ApiResult<&LibraryInfo> {
        let library = self.libraries.iter().find(|l| &l.id == id);
        let same = |u: &&UnreadLibrary| u.id().is_none_or(|unread| unread == id.0);
        let unread = self.unread.iter().filter(same);
        library.ok_or_else(|| match unread.max_by_key(|u| u.id().is_some()) {
            Some(unread) => ApiError::other(unread.message()),
            // Not UI text: an error for developers: the app names only a library that it listed.
            None => ApiError::not_found(format!("no library {id}")),
        })
    }
}

/// A folder name for a new library. Unicode letters stay unchanged. The name works on every
/// system: the characters and the reserved names that Windows forbids change as on an
/// e-reader (`ryn_device::files::sanitize_component`), a dot at the start goes (a hidden
/// folder), and the name has at most 240 bytes.
pub(crate) fn folder_name(name: &str) -> String {
    let trimmed = name.trim().trim_start_matches('.').trim();
    if trimmed.is_empty() {
        // Not UI text: the name of a folder.
        return "Library".to_owned();
    }
    let mut out = String::new();
    for c in ryn_device::files::sanitize_component(trimmed).chars() {
        if out.len() + c.len_utf8() > 240 {
            break;
        }
        out.push(c);
    }
    out.trim_end_matches(['.', ' ']).to_owned()
}

#[cfg(test)]
#[path = "config_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "config_orphan_cache_tests.rs"]
mod orphan_cache_tests;
