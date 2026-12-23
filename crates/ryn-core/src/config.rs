use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use ryn_api::{ApiError, ApiResult, LibraryId, LibraryInfo};
use serde::{Deserialize, Serialize};

pub(crate) use ryn_host::config::{
    AppConfig, io_error, make_folder, replace_file, reset_refused, write_if_changed,
};
pub use ryn_host::config::{
    Paths, Settings, damaged_name, reset_unparsed_file, set_aside, unreadable_file_error,
};
pub(crate) use ryn_host::library_file::write_library_file;
pub use ryn_host::library_file::{LIBRARY_FILE, LibraryFile};

/// Makes the app folder at the first start. A later write must not make it again: if the folder
/// went away, a new one would get the new data, and the folder that comes back would keep the old
/// data.
pub fn device_id(paths: &Paths) -> ApiResult<String> {
    fs::create_dir_all(&paths.app_support).map_err(|e| io_error(&paths.app_support, e))?;
    stored_id(&paths.device_id_file())
}

pub fn owner_id(paths: &Paths) -> ApiResult<String> {
    stored_id(&paths.owner_file())
}

/// A file that does not read is an error: a new ID would make this Mac another device and another
/// owner.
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

#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(from = "StoredRegistry")]
pub struct Registry {
    pub libraries: Vec<LibraryInfo>,
    pub compacted: std::collections::BTreeMap<LibraryId, ryn_api::Timestamp>,
    pub unread: Vec<UnreadLibrary>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnreadLibrary {
    place: usize,
    entry: serde_json::Value,
}

impl UnreadLibrary {
    pub fn id(&self) -> Option<&str> {
        self.entry.get("id").and_then(serde_json::Value::as_str)
    }

    pub fn data_folder(&self) -> Option<PathBuf> {
        self.entry
            .get("data_folder")
            .and_then(serde_json::Value::as_str)
            .filter(|folder| !folder.is_empty())
            .map(PathBuf::from)
    }

    fn message(&self) -> String {
        let name = self.entry.get("name").and_then(serde_json::Value::as_str);
        match name.map(str::trim).filter(|name| !name.is_empty()) {
            Some(name) => ryn_text::text!("core-library-unread", name = name),
            None => ryn_text::text!("core-library-unread-nameless").to_owned(),
        }
    }
}

/// Each entry reads on its own: a bad entry stops no other library. An empty data folder would open
/// the current folder.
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
                    log::warn!("{}: {e}", file.display());
                    unreadable_file_error(&file)
                }),
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(Registry::default()),
            Err(e) => Err(io_error(&file, e)),
        }
    }

    pub fn save(&self, paths: &Paths) -> ApiResult<()> {
        let file = paths.registry_file();
        let lists = crate::kept_json::Lists { ids: &["id"] };
        let json = crate::kept_json::bytes_over(&file, self, lists, &[])
            .map_err(|e| ApiError::other(e.to_string()))?;
        write_if_changed(&file, &json)?;
        Ok(())
    }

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

    pub fn unread_messages(&self) -> Vec<String> {
        self.unread.iter().map(UnreadLibrary::message).collect()
    }

    /// A library whose entry does not read is not `NotFound`: the changes that another computer
    /// queued for it must wait.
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
