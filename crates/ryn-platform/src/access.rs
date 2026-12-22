//! Access to the folders that the user selected, in the App Sandbox (the Mac App Store
//! build).
//!
//! The sandbox lets the app read a folder outside its container only after the user
//! selects it in a Finder dialog: a calibre library, or a Kobo. The app keeps a
//! security-scoped bookmark of each selected folder in `access.json` in the app folder.
//! A bookmark gives access again after a restart, and also to the background server,
//! which runs the same app in the same container. Outside the sandbox, nothing here runs.
//! Linux has no App Sandbox: there, the app opens every folder without a bookmark.

use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use base64::Engine;
use parking_lot::Mutex;
use ryn_api::{ApiError, ApiResult, FolderUse};
use ryn_host::kept_json;
use serde::{Deserialize, Serialize};

/// True if the app runs in the App Sandbox. macOS sets `APP_SANDBOX_CONTAINER_ID` in the
/// environment of a sandboxed process. Linux has no App Sandbox.
pub fn sandboxed() -> bool {
    cfg!(target_os = "macos") && std::env::var_os("APP_SANDBOX_CONTAINER_ID").is_some()
}

/// The home folder of the user, from the user database. In the App Sandbox, `HOME` is
/// the container of the app; the default calibre library is in the real home folder.
/// On Windows, the profile folder of the user (`FOLDERID_Profile`).
#[cfg(windows)]
pub fn user_home() -> Option<PathBuf> {
    ryn_host::known_folders::profile()
}

/// The home folder of the user, from the user database (`ryn_api::home::passwd_home`).
#[cfg(unix)]
pub fn user_home() -> Option<PathBuf> {
    ryn_api::home::passwd_home().map(PathBuf::from)
}

pub trait Bookmarks: Send + Sync {
    /// A bookmark of `folder` with the access of `with`. The process must have access to it
    /// now.
    fn create(&self, folder: &Path, with: FolderUse) -> ApiResult<Vec<u8>>;
    /// Opens a bookmark: the process gets access to its folder. The open never mounts a
    /// volume. `None` if the bookmark does not resolve, for example because the Kobo is not
    /// connected.
    fn open(&self, bookmark: &[u8]) -> Option<Opened>;
}

/// A bookmark that [`Bookmarks::open`] opened.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Opened {
    /// The folder of the bookmark.
    pub folder: PathBuf,
    /// The system says that the bookmark is stale (the folder moved, or the system
    /// changed): it opens now, but it can stop to open later. [`FolderAccess::open`] then
    /// makes the bookmark again and saves it.
    pub stale: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
struct AccessFile {
    /// The folders and files that the user selected for a task of the app: a calibre
    /// library, an e-reader, a book file.
    #[serde(default)]
    folders: Vec<Entry>,
    /// The folders that the user allowed for the command-line program, in Settings ›
    /// Libraries › Command line, in the order of the user (`docs/engine/cli.md`, "In the App
    /// Sandbox").
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    command_line: Vec<Entry>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct Entry {
    /// The folder when the user selected it.
    path: PathBuf,
    /// The bookmark, in base64.
    bookmark: String,
    /// The access of the bookmark. A renewal of a stale bookmark keeps it. Each entry has
    /// it: an entry without it (an earlier build wrote the file) makes the file one that
    /// does not parse, so no entry gets less access than its feature needs by a guess.
    access: FolderUse,
}

pub struct FolderAccess {
    file: PathBuf,
    bookmarks: Arc<dyn Bookmarks>,
    /// The folders that the user selected in this process: the Finder dialog gave the
    /// process the access to each one.
    selected: Mutex<HashSet<PathBuf>>,
    /// The bookmarks (in base64) that this process opened. An entry whose bookmark is here
    /// does not open again. Two limits: after the renewal of a stale bookmark this set holds
    /// the old text, so the new bookmark opens again once; and a bookmark that resolves to a
    /// folder that does not hold the path never goes into the set, so it opens at each call.
    opened: Mutex<HashSet<String>>,
}

impl FolderAccess {
    pub fn new(file: PathBuf, bookmarks: Arc<dyn Bookmarks>) -> FolderAccess {
        FolderAccess {
            file,
            bookmarks,
            selected: Mutex::new(HashSet::new()),
            opened: Mutex::new(HashSet::new()),
        }
    }

    fn load(&self) -> AccessFile {
        self.read().unwrap_or_default()
    }

    /// The saved bookmarks. A missing file holds none. A read error (the file exists but
    /// cannot be read now) and a file that does not parse (a newer version wrote it, or it
    /// is damaged) are errors: `remember`, `allow`, and `disallow` must not replace a file
    /// whose bookmarks they could not read. Such a file opens no bookmark ([`Self::load`]),
    /// and stays as it is.
    fn read(&self) -> ApiResult<AccessFile> {
        match fs::read(&self.file) {
            Ok(bytes) => serde_json::from_slice(&bytes)
                .map_err(|_| ryn_host::config::unreadable_file_error(&self.file)),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(AccessFile::default()),
            Err(e) => Err(ryn_host::config::io_error(&self.file, e)),
        }
    }

    /// Remembers `folder`, which the user just selected, with the access of `with`. A new
    /// bookmark of the same folder replaces the old one.
    pub fn remember(&self, folder: &Path, with: FolderUse) -> ApiResult<()> {
        let entry = self.entry(folder, with)?;
        let mut file = self.read()?;
        file.folders.retain(|e| e.path != folder);
        file.folders.push(entry);
        self.save(&file)?;
        self.selected.lock().insert(folder.to_owned());
        Ok(())
    }

    /// Allows `folder`, which the user just selected, for the command-line program. Its
    /// security-scoped bookmark goes in the list `command_line` of `access.json`, apart from
    /// the folders of the tasks of the app (a calibre library, an e-reader). A folder that
    /// the list has keeps its place, with a new bookmark. The bookmark is read-write: a
    /// command writes the file of `--out` or `--cover-out` there.
    pub fn allow(&self, folder: &Path) -> ApiResult<()> {
        let entry = self.entry(folder, FolderUse::ReadWrite)?;
        let mut file = self.read()?;
        match file.command_line.iter_mut().find(|e| e.path == folder) {
            Some(old) => *old = entry,
            None => file.command_line.push(entry),
        }
        self.save(&file)?;
        self.selected.lock().insert(folder.to_owned());
        Ok(())
    }

    /// The folders that the user allowed for the command-line program, in the order of the
    /// user.
    pub fn allowed(&self) -> ApiResult<Vec<PathBuf>> {
        Ok(self
            .read()?
            .command_line
            .into_iter()
            .map(|e| e.path)
            .collect())
    }

    /// Takes `folder` from the folders of the command-line program. A selection of the same
    /// folder for a task of the app stays. This process opens the folder again only through
    /// another entry: the system keeps the access that the process has until it ends.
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

    /// "Reset…" of an `access.json` that does not parse (a newer version wrote it, or it is
    /// damaged): the file goes aside under a new name, byte for byte, and an empty list takes
    /// its place (`ryn_host::config::reset_unparsed_file`). The app forgets the bookmark of
    /// every folder, calibre library, e-reader, and folder of the command-line program that the
    /// user allowed: the user selects each one again when the app asks for it. The files in
    /// those folders stay. This process opens
    /// no folder from the old file any more. A file that parses is an error, and nothing
    /// changes. Gives the path of the damaged file.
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

    /// The entry of `folder`, with a new bookmark of it with the access of `with`.
    fn entry(&self, folder: &Path, with: FolderUse) -> ApiResult<Entry> {
        let bookmark = self.bookmarks.create(folder, with)?;
        Ok(Entry {
            path: folder.to_owned(),
            bookmark: base64::engine::general_purpose::STANDARD.encode(bookmark),
            access: with,
        })
    }

    fn save(&self, file: &AccessFile) -> ApiResult<()> {
        // The keys of a newer version stay (`ryn_host::kept_json`).
        let json = kept_json::bytes_over(&self.file, file, kept_json::Lists::default(), &[])
            .map_err(|e| ApiError::other(e.to_string()))?;
        // A temporary file and a rename, as for every other app file: a crash or a full
        // disk during the write leaves the old file, never an empty one that would drop
        // every bookmark (`docs/security.md`).
        ryn_host::config::replace_file(&self.file, &json)
    }

    /// Forgets the bookmark of exactly `path`: a book file that the background server got
    /// from the system, once the app read it. A folder of the user stays. A failed write
    /// only keeps a bookmark that nothing needs.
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

    /// Opens each remembered folder that holds `path`: a folder of a task of the app, and a
    /// folder of the command-line program. The process gets the access of each bookmark, so
    /// a calibre library (read-only) that is also a folder of the command line, or that holds
    /// one (read-write), gives the command line its read-write access. True if this process
    /// has access to a folder that holds `path`.
    pub fn open(&self, path: &Path) -> bool {
        if self
            .selected
            .lock()
            .iter()
            .any(|folder| path.starts_with(folder))
        {
            return true;
        }
        let file = self.load();
        let mut open = false;
        for entry in file.folders.into_iter().chain(file.command_line) {
            if !path.starts_with(&entry.path) {
                continue;
            }
            if self.opened.lock().contains(&entry.bookmark) {
                open = true;
                continue;
            }
            let Ok(bookmark) = base64::engine::general_purpose::STANDARD.decode(&entry.bookmark)
            else {
                continue;
            };
            if let Some(opened) = self.bookmarks.open(&bookmark)
                && path.starts_with(&opened.folder)
            {
                if opened.stale {
                    self.renew(&entry.bookmark, &opened.folder, entry.access);
                }
                self.opened.lock().insert(entry.bookmark);
                open = true;
            }
        }
        open
    }

    /// Makes the stale bookmark `old` (in base64) of `folder` again with the access of
    /// `with`, while the process has access to the folder, and saves the new bookmark in
    /// each entry that holds `old`. If a step fails, the old bookmark stays: it opened now,
    /// and the next open tries again.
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
            let _ = self.save(&file);
        }
    }
}

/// The access of a process that is not the core, for example the command-line program: in
/// the App Sandbox, it opens each remembered bookmark that holds `path` for this process,
/// with the access of its feature ([`FolderAccess::open`]). The
/// command-line program reads a book file of `book add`, which it uploads, and a file of
/// `--rules`, and
/// writes a file of `--out`, itself (`crates/ryn-cli/src/user_files.rs`). True outside the
/// sandbox, and if the process has access.
pub fn open_in_this_process(paths: &ryn_host::config::Paths, path: &Path) -> bool {
    !sandboxed()
        || FolderAccess::new(
            paths.app_support.join("access.json"),
            Arc::new(SystemBookmarks),
        )
        .open(path)
}

/// True if the App Sandbox refuses this process `error`, of a file that it reads or writes:
/// the folder of the file is not a folder that the user allowed.
pub fn refused_by_the_sandbox(error: &std::io::Error) -> bool {
    sandboxed() && error.kind() == std::io::ErrorKind::PermissionDenied
}

/// The message of a file of a command in a folder that the App Sandbox refuses: it names
/// `folder` and the place of Settings that allows it.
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

    fn open(&self, bookmark: &[u8]) -> Option<Opened> {
        mac::open(bookmark)
    }
}

/// Linux has no security-scoped bookmarks. `sandboxed` is false there, so the app never
/// asks for one.
#[cfg(not(target_os = "macos"))]
mod mac {
    use std::path::Path;

    use ryn_api::{ApiError, ApiResult, FolderUse};

    pub fn create(folder: &Path, _with: FolderUse) -> ApiResult<Vec<u8>> {
        Err(ApiError::other(format!(
            // Not UI text: an error for developers; only macOS keeps bookmarks of folders.
            "this system has no bookmark for {}",
            folder.display()
        )))
    }

    pub fn open(_bookmark: &[u8]) -> Option<super::Opened> {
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
        // A read-write bookmark only for a place that the app writes: with the entitlement
        // `com.apple.security.files.user-selected.executable`, the app can make a file
        // without `com.apple.quarantine` in each place with read-write access
        // (`docs/security.md`, "Secrets and the sandbox"). If the system refuses a read-write
        // bookmark, a read-only one keeps the reads of the feature.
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

    pub fn open(bookmark: &[u8]) -> Option<super::Opened> {
        let data = NSData::with_bytes(bookmark);
        let mut stale = Bool::NO;
        // A bookmark of a volume that is not mounted (a Kobo that is not connected, a share
        // of the network) does not resolve: the open does not mount it, and shows no UI.
        // SAFETY: `data` is a bookmark that `create` made; `stale` is a valid out pointer
        // that lives across the call.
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
        // SAFETY: the URL comes from a security-scoped bookmark. The access lasts as long
        // as the process.
        if !unsafe { url.startAccessingSecurityScopedResource() } {
            return None;
        }
        url.path().map(|path| super::Opened {
            folder: PathBuf::from(path.to_string()),
            stale: stale.as_bool(),
        })
    }
}

#[cfg(test)]
#[path = "access_tests.rs"]
mod tests;
