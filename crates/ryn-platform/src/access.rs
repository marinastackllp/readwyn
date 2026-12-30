use std::collections::HashMap;
use std::fs;
use std::path::{Component, Path, PathBuf};
use std::sync::{Arc, OnceLock};

use base64::Engine;
use parking_lot::Mutex;
use ryn_api::{ApiError, ApiResult, FolderUse};
use ryn_host::kept_json;
use serde::{Deserialize, Serialize};

pub fn sandboxed() -> bool {
    cfg!(target_os = "macos") && std::env::var_os("APP_SANDBOX_CONTAINER_ID").is_some()
}

#[cfg(windows)]
pub fn user_home() -> Option<PathBuf> {
    ryn_host::known_folders::profile()
}

/// In the App Sandbox, `HOME` is the container of the app.
#[cfg(unix)]
pub fn user_home() -> Option<PathBuf> {
    ryn_api::home::passwd_home().map(PathBuf::from)
}

pub trait Bookmarks: Send + Sync {
    fn create(&self, folder: &Path, with: FolderUse) -> ApiResult<Vec<u8>>;
    /// It does not start the access of a folder of `started` again: the system counts each start.
    fn open(&self, bookmark: &[u8], started: &[PathBuf]) -> Option<Opened>;
    /// The ID of the volume that holds `folder` now. `None`: the system does not tell it.
    fn volume(&self, _folder: &Path) -> Option<String> {
        None
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Opened {
    pub folder: PathBuf,
    /// A stale bookmark opens now, but it can stop to open later.
    pub stale: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
struct AccessFile {
    #[serde(default)]
    folders: Vec<Entry>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    command_line: Vec<Entry>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct Entry {
    path: PathBuf,
    bookmark: String,
    /// An entry without it must not parse: a guess could give less access than the feature needs.
    access: FolderUse,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    volume: Option<String>,
}

impl Entry {
    fn is_for_the_folder_of(&self, other: &Entry) -> bool {
        self.path == other.path && self.volume == other.volume
    }
}

pub struct FolderAccess {
    file: PathBuf,
    bookmarks: Arc<dyn Bookmarks>,
    selected: Mutex<HashMap<PathBuf, Option<String>>>,
    /// The folders whose access this process started, for each bookmark. Each bookmark has its own
    /// lock: a disk that does not answer must not block the other folders.
    opened: Mutex<HashMap<String, Arc<Mutex<Vec<PathBuf>>>>>,
}

impl FolderAccess {
    pub fn new(file: PathBuf, bookmarks: Arc<dyn Bookmarks>) -> FolderAccess {
        FolderAccess {
            file,
            bookmarks,
            selected: Mutex::new(HashMap::new()),
            opened: Mutex::new(HashMap::new()),
        }
    }

    fn load(&self) -> AccessFile {
        self.read().unwrap_or_default()
    }

    /// A function that writes the file calls this one, not `load`: it must not replace a file whose
    /// bookmarks it could not read.
    fn read(&self) -> ApiResult<AccessFile> {
        match fs::read(&self.file) {
            Ok(bytes) => serde_json::from_slice(&bytes)
                .map_err(|_| ryn_host::config::unreadable_file_error(&self.file)),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(AccessFile::default()),
            Err(e) => Err(ryn_host::config::io_error(&self.file, e)),
        }
    }

    pub fn remember(&self, folder: &Path, with: FolderUse) -> ApiResult<()> {
        let entry = self.entry(folder, with)?;
        let volume = entry.volume.clone();
        let mut file = self.read()?;
        file.folders.retain(|e| !e.is_for_the_folder_of(&entry));
        file.folders.push(entry);
        self.save(&file)?;
        self.selected.lock().insert(folder.to_owned(), volume);
        Ok(())
    }

    /// Read-write: a command writes the file of `--out` or `--cover-out` there.
    pub fn allow(&self, folder: &Path) -> ApiResult<()> {
        let entry = self.entry(folder, FolderUse::ReadWrite)?;
        let volume = entry.volume.clone();
        let mut file = self.read()?;
        let same = |e: &&mut Entry| e.is_for_the_folder_of(&entry);
        match file.command_line.iter_mut().find(same) {
            Some(old) => *old = entry,
            None => file.command_line.push(entry),
        }
        self.save(&file)?;
        self.selected.lock().insert(folder.to_owned(), volume);
        Ok(())
    }

    pub fn allowed(&self) -> ApiResult<Vec<PathBuf>> {
        let mut folders = Vec::new();
        for entry in self.read()?.command_line {
            if !folders.contains(&entry.path) {
                folders.push(entry.path);
            }
        }
        Ok(folders)
    }

    /// The system keeps the access that this process has until it ends.
    pub fn disallow(&self, folder: &Path) -> ApiResult<()> {
        let mut file = self.read()?;
        let count = file.command_line.len();
        file.command_line.retain(|e| e.path != folder);
        if file.command_line.len() != count {
            self.save(&file)?;
        }
        self.selected.lock().remove(folder);
        Ok(())
    }

    pub fn reset(&self, at: ryn_api::Timestamp) -> ApiResult<PathBuf> {
        let fresh = serde_json::to_vec_pretty(&AccessFile::default())
            .map_err(|e| ApiError::other(e.to_string()))?;
        let aside = ryn_host::config::reset_unparsed_file(
            &self.file,
            |bytes| serde_json::from_slice::<AccessFile>(bytes).is_ok(),
            &fresh,
            at,
        )?;
        self.selected.lock().clear();
        self.opened.lock().clear();
        Ok(aside)
    }

    fn entry(&self, folder: &Path, with: FolderUse) -> ApiResult<Entry> {
        let bookmark = self.bookmarks.create(folder, with)?;
        Ok(Entry {
            path: folder.to_owned(),
            bookmark: base64::engine::general_purpose::STANDARD.encode(bookmark),
            access: with,
            volume: self.bookmarks.volume(folder),
        })
    }

    fn save(&self, file: &AccessFile) -> ApiResult<()> {
        let json = kept_json::bytes_over(&self.file, file, kept_json::Lists::default(), &[])
            .map_err(|e| ApiError::other(e.to_string()))?;
        ryn_host::config::replace_file(&self.file, &json)
    }

    pub fn forget(&self, path: &Path) {
        let Ok(mut file) = self.read() else {
            return;
        };
        let count = file.folders.len();
        file.folders.retain(|e| e.path != path);
        if file.folders.len() != count {
            let _ = self.save(&file);
        }
    }

    /// Opens every bookmark that holds `path`: one can be read-only (a calibre library) and another
    /// read-write (a folder of the command line).
    pub fn open(&self, path: &Path) -> bool {
        let real = resolved(path);
        let is_in = |folder: &Path| real.starts_with(resolved(folder));
        let selected = self.selected.lock().clone();
        if selected
            .iter()
            .any(|(folder, volume)| is_in(folder) && self.is_on(folder, volume.as_deref()))
        {
            return true;
        }
        let file = self.load();
        let mut open = false;
        for entry in file.folders.into_iter().chain(file.command_line) {
            if !is_in(&entry.path) || !self.is_on(&entry.path, entry.volume.as_deref()) {
                continue;
            }
            let Ok(bookmark) = base64::engine::general_purpose::STANDARD.decode(&entry.bookmark)
            else {
                continue;
            };
            let started = self
                .opened
                .lock()
                .entry(entry.bookmark.clone())
                .or_default()
                .clone();
            let mut started = started.lock();
            if started.iter().any(|folder| is_in(folder)) {
                open = true;
                continue;
            }
            // The bookmark follows a folder that the user moved, also back to `path`.
            let Some(opened) = self.bookmarks.open(&bookmark, &started) else {
                continue;
            };
            if !started.contains(&opened.folder) {
                started.push(opened.folder.clone());
            }
            drop(started);
            if is_in(&opened.folder) {
                if opened.stale {
                    self.renew(&entry.bookmark, &opened.folder, entry.access);
                }
                open = true;
            }
        }
        open
    }

    /// Two e-readers of one maker have the same mount path.
    fn is_on(&self, folder: &Path, volume: Option<&str>) -> bool {
        volume.is_none_or(|known| {
            let now = self.bookmarks.volume(folder);
            now.is_none_or(|now| now == known)
        })
    }

    fn renew(&self, old: &str, folder: &Path, with: FolderUse) {
        let Ok(new) = self.entry(folder, with) else {
            return;
        };
        let Ok(mut file) = self.read() else {
            return;
        };
        let mut changed = false;
        for entry in file.folders.iter_mut().chain(file.command_line.iter_mut()) {
            if entry.bookmark == old {
                entry.bookmark.clone_from(&new.bookmark);
                changed = true;
            }
        }
        if changed {
            // Before the save: another thread reads the new bookmark from the file.
            let started = Arc::new(Mutex::new(vec![folder.to_owned()]));
            self.opened.lock().insert(new.bookmark, started);
            let _ = self.save(&file);
        }
    }
}

/// The end of the path that the system does not resolve keeps its names: a file that a command makes,
/// or a folder that the sandbox still hides.
fn resolved(path: &Path) -> PathBuf {
    for known in path.ancestors() {
        let (Ok(mut real), Ok(rest)) = (known.canonicalize(), path.strip_prefix(known)) else {
            continue;
        };
        for part in rest.components() {
            if part == Component::ParentDir {
                real.pop();
            } else {
                real.push(part);
            }
        }
        return real;
    }
    path.to_owned()
}

pub fn open_in_this_process(paths: &ryn_host::config::Paths, path: &Path) -> bool {
    static ACCESS: OnceLock<FolderAccess> = OnceLock::new();
    !sandboxed()
        || ACCESS
            .get_or_init(|| {
                let file = paths.app_support.join("access.json");
                FolderAccess::new(file, Arc::new(SystemBookmarks))
            })
            .open(path)
}

pub fn refused_by_the_sandbox(error: &std::io::Error) -> bool {
    sandboxed() && error.kind() == std::io::ErrorKind::PermissionDenied
}

pub fn no_access_message(folder: &Path) -> String {
    ryn_text::text!(
        "core-command-line-no-access",
        folder = folder.display().to_string()
    )
}

pub struct SystemBookmarks;

impl Bookmarks for SystemBookmarks {
    fn create(&self, folder: &Path, with: FolderUse) -> ApiResult<Vec<u8>> {
        mac::create(folder, with)
    }

    fn open(&self, bookmark: &[u8], started: &[PathBuf]) -> Option<Opened> {
        mac::open(bookmark, started)
    }

    fn volume(&self, folder: &Path) -> Option<String> {
        mac::volume(folder)
    }
}

#[cfg(not(target_os = "macos"))]
mod mac {
    use std::path::{Path, PathBuf};

    use ryn_api::{ApiError, ApiResult, FolderUse};

    pub fn create(folder: &Path, _with: FolderUse) -> ApiResult<Vec<u8>> {
        Err(ApiError::other(format!(
            // Not UI text: an error for developers; only macOS keeps bookmarks of folders.
            "this system has no bookmark for {}",
            folder.display()
        )))
    }

    pub fn open(_bookmark: &[u8], _started: &[PathBuf]) -> Option<super::Opened> {
        None
    }

    pub fn volume(_folder: &Path) -> Option<String> {
        None
    }
}

#[cfg(target_os = "macos")]
mod mac {
    use std::path::{Path, PathBuf};

    use objc2::rc::Retained;
    use objc2::runtime::Bool;
    use objc2_foundation::{
        NSData, NSString, NSURL, NSURLBookmarkCreationOptions, NSURLBookmarkResolutionOptions,
        NSURLVolumeUUIDStringKey,
    };
    use ryn_api::{ApiError, ApiResult, FolderUse};

    pub fn create(folder: &Path, with: FolderUse) -> ApiResult<Vec<u8>> {
        let url = NSURL::fileURLWithPath(&NSString::from_str(&folder.to_string_lossy()));
        let bookmark = |options| {
            url.bookmarkDataWithOptions_includingResourceValuesForKeys_relativeToURL_error(
                options, None, None,
            )
        };
        let read_only = NSURLBookmarkCreationOptions::WithSecurityScope
            | NSURLBookmarkCreationOptions::SecurityScopeAllowOnlyReadAccess;
        // Read-write only for a place that the app writes: there, the app can make a file without
        // `com.apple.quarantine`, because of the entitlement
        // `com.apple.security.files.user-selected.executable`.
        let data = match with {
            FolderUse::Read => bookmark(read_only),
            FolderUse::ReadWrite => bookmark(NSURLBookmarkCreationOptions::WithSecurityScope)
                .or_else(|_| bookmark(read_only)),
        }
        .map_err(|error| {
            log::warn!(
                "a bookmark of {}: {}",
                folder.display(),
                error.localizedDescription()
            );
            ApiError::other(ryn_text::text!(
                "core-no-access",
                folder = folder.display().to_string()
            ))
        })?;
        Ok(data.to_vec())
    }

    pub fn open(bookmark: &[u8], started: &[PathBuf]) -> Option<super::Opened> {
        let data = NSData::with_bytes(bookmark);
        let mut stale = Bool::NO;
        // SAFETY: `data` is a bookmark that `create` made; `stale` is a valid out pointer that
        // lives across the call.
        let url: Retained<NSURL> = unsafe {
            NSURL::URLByResolvingBookmarkData_options_relativeToURL_bookmarkDataIsStale_error(
                &data,
                NSURLBookmarkResolutionOptions::WithSecurityScope
                    | NSURLBookmarkResolutionOptions::WithoutUI
                    | NSURLBookmarkResolutionOptions::WithoutMounting,
                None,
                &mut stale,
            )
        }
        .ok()?;
        let folder = PathBuf::from(url.path()?.to_string());
        // SAFETY: the URL comes from a security-scoped bookmark. The access lasts as long
        // as the process.
        if !started.contains(&folder) && !unsafe { url.startAccessingSecurityScopedResource() } {
            return None;
        }
        Some(super::Opened {
            folder,
            stale: stale.as_bool(),
        })
    }

    pub fn volume(folder: &Path) -> Option<String> {
        let url = NSURL::fileURLWithPath(&NSString::from_str(&folder.to_string_lossy()));
        let mut id = None;
        // SAFETY: `id` is a valid out pointer that lives across the call; the key is a constant of
        // Foundation.
        unsafe { url.getResourceValue_forKey_error(&mut id, NSURLVolumeUUIDStringKey) }.ok()?;
        let id = id?.downcast::<NSString>().ok()?;
        Some(id.to_string())
    }
}

#[cfg(test)]
#[path = "access_tests.rs"]
mod tests;
