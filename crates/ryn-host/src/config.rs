//! The folders and the files of the app: the paths of the app folders, the safe writes of a
//! file of the app, the reset of a file that does not parse, `config.json`, and
//! `settings.json`.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use ryn_api::fault::Fault;
use ryn_api::{ApiError, ApiResult, LibraryId};
use serde::{Deserialize, Serialize};

pub const APP_NAME: &str = "readwyn";

/// The folder of the app in `%LOCALAPPDATA%` on Windows.
#[cfg(windows)]
// Not UI text: the name of a folder.
pub const WINDOWS_FOLDER: &str = "Readwyn";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Paths {
    /// App state that is not library data: the registry, the device ID, and the
    /// configuration. `~/Library/Application Support/readwyn` on macOS,
    /// `~/.local/share/readwyn` on Linux, `%LOCALAPPDATA%\Readwyn` on Windows.
    pub app_support: PathBuf,
    /// The SQLite caches. `~/Library/Caches/readwyn` on macOS, `~/.cache/readwyn` on
    /// Linux, `%LOCALAPPDATA%\Readwyn\Cache` on Windows. Not backed up. The cache of each
    /// library is here on the start-up disk, also for a data folder on another volume: a read
    /// error of a mapped page of a cache stops the process with a signal, not with an error
    /// of SQLite.
    pub cache_root: PathBuf,
    /// The parent folder of new library data folders.
    pub libraries_root: PathBuf,
    /// The home folder, for the default calibre library location.
    pub home: PathBuf,
    /// The folders where removable devices mount: `/Volumes` on macOS;
    /// `/media/<user>` (Ubuntu, Debian) and `/run/media/<user>` (Fedora) on Linux. None
    /// on Windows: the drives come from the device provider.
    pub mount_roots: Vec<PathBuf>,
}

/// The box of a cover thumbnail, in pixels: the folder of the thumbnails of one size
/// ([`Paths::cover_thumbs`]). The sizes are in `ryn_covers`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ThumbBox {
    pub width: u32,
    pub height: u32,
}

impl Paths {
    /// The standard folders of the system under `home`: the macOS folders, or the
    /// freedesktop base directories on Linux. On Linux, `XDG_DATA_HOME` and
    /// `XDG_CACHE_HOME` replace their defaults only for the home folder of the user, not
    /// for another `home` such as a test home. On Windows, the folders are in
    /// `%LOCALAPPDATA%` (`FOLDERID_LocalAppData`) for the home folder of the user, and in
    /// `<home>\AppData\Local` for another `home`.
    pub fn for_home(home: &Path) -> Paths {
        #[cfg(windows)]
        let (app_support, cache_root, mount_roots) = {
            let own_home = std::env::home_dir().is_some_and(|h| h == home);
            let local = own_home
                .then(crate::known_folders::local_app_data)
                .flatten()
                // Not UI text: the names of folders.
                .unwrap_or_else(|| home.join("AppData").join("Local"));
            let root = local.join(WINDOWS_FOLDER);
            // Not UI text: the name of a folder.
            (root.clone(), root.join("Cache"), Vec::new())
        };
        #[cfg(target_os = "macos")]
        let (app_support, cache_root, mount_roots) = (
            // Not UI text: the name of a folder.
            home.join("Library/Application Support").join(APP_NAME),
            // Not UI text: the name of a folder.
            home.join("Library/Caches").join(APP_NAME),
            vec![PathBuf::from("/Volumes")],
        );
        #[cfg(target_os = "linux")]
        let (app_support, cache_root, mount_roots) = {
            let base = |variable: &str, default: &str| {
                let own_home = std::env::var_os("HOME").is_some_and(|h| Path::new(&h) == home);
                std::env::var_os(variable)
                    .filter(|value| own_home && Path::new(value).is_absolute())
                    .map(PathBuf::from)
                    .unwrap_or_else(|| home.join(default))
            };
            // udisks mounts a device under the login name of the user: `USER`. If `USER` is
            // not set, the login name is the name of the home folder.
            let user = std::env::var("USER")
                .ok()
                .or_else(|| home.file_name().map(|n| n.to_string_lossy().into_owned()))
                .unwrap_or_default();
            (
                base("XDG_DATA_HOME", ".local/share").join(APP_NAME),
                base("XDG_CACHE_HOME", ".cache").join(APP_NAME),
                vec![
                    Path::new("/media").join(&user),
                    Path::new("/run/media").join(&user),
                ],
            )
        };
        Paths {
            // Not UI text: the name of a folder.
            libraries_root: app_support.join("Libraries"),
            app_support,
            cache_root,
            home: home.to_owned(),
            mount_roots,
        }
    }

    pub fn registry_file(&self) -> PathBuf {
        self.app_support.join("libraries.json")
    }

    pub fn device_id_file(&self) -> PathBuf {
        self.app_support.join("device-id")
    }

    pub fn owner_file(&self) -> PathBuf {
        self.app_support.join("owner-id")
    }

    /// The secrets of the headless server of a Linux machine without a display
    /// (`FileSecrets`), with the mode `0600`.
    pub fn secrets_file(&self) -> PathBuf {
        self.app_support.join("secrets.json")
    }

    /// The secrets of the Windows app: one file for each secret, protected with DPAPI
    /// (`DpapiSecrets`).
    pub fn secrets_folder(&self) -> PathBuf {
        self.app_support.join("secrets")
    }

    /// The fonts that the reader added: one file for each face (`docs/reading/reader.md`).
    pub fn fonts_dir(&self) -> PathBuf {
        self.app_support.join("fonts")
    }

    /// The marks of the queued changes that the server applied last for each Mac: one file
    /// for each Mac (`docs/storage.md`, "Readwyn server").
    pub fn queue_marks_folder(&self) -> PathBuf {
        // not ui text: the name of a folder of the app (`docs/storage.md`).
        self.app_support.join("Queue marks")
    }

    /// The jobs that a process stopped when it gave up the libraries, for the process
    /// that takes them next (`docs/storage.md`, "Readwyn server").
    pub fn jobs_to_continue_file(&self) -> PathBuf {
        self.app_support.join("jobs-to-continue.json")
    }

    /// The reading sessions that were open when a process gave up the libraries, for the
    /// process that takes them next (`docs/storage.md`, "Readwyn server").
    pub fn sessions_to_continue_file(&self) -> PathBuf {
        self.app_support.join("sessions-to-continue.json")
    }

    pub fn settings_file(&self) -> PathBuf {
        self.app_support.join("settings.json")
    }

    pub fn config_file(&self) -> PathBuf {
        self.app_support.join("config.json")
    }

    /// The copies of the libraries and of `settings.json` of an early test build, from before
    /// their upgrade (`ryn_store::upgrade`, `crate::settings_upgrade`).
    pub fn upgrade_backups_folder(&self) -> PathBuf {
        // Not UI text: the name of a folder.
        self.app_support.join("Upgrade Backups")
    }

    /// The reports of the panics that closed the app or the background server
    /// (`docs/storage.md`, "Crash reports").
    pub fn crash_reports_folder(&self) -> PathBuf {
        // Not UI text: the name of a folder.
        self.app_support.join("Crash Reports")
    }

    /// The folder for the images that the reader extracts from a book file:
    /// `<cache root>/<library id>/reader/<content hash>`.
    pub fn reader_images(&self, library: &LibraryId, content_hash: &str) -> PathBuf {
        self.cache_root
            .join(&library.0)
            .join("reader")
            .join(content_hash)
    }

    /// The folder for the cover thumbnails of one box size:
    /// `<cache root>/<library id>/covers/<width>x<height>`.
    pub fn cover_thumbs(&self, library: &LibraryId, size: ThumbBox) -> PathBuf {
        self.cache_root
            .join(&library.0)
            .join("covers")
            .join(format!("{}x{}", size.width, size.height))
    }

    /// The kept spine images of the 3D library: `<cache root>/spines/64x512`. Not backed
    /// up; the app makes a missing image again (`docs/storage.md`, "The spine image of a
    /// book").
    pub fn spine_images(&self) -> PathBuf {
        self.cache_root.join("spines").join(format!(
            "{}x{}",
            ryn_api::SPINE_IMAGE_WIDTH,
            ryn_api::SPINE_IMAGE_HEIGHT
        ))
    }

    /// The data folder of My Words, next to the libraries: its log. Backed up.
    pub fn words_folder(&self) -> PathBuf {
        // Not UI text: the name of a folder.
        self.app_support.join("My Words")
    }

    /// The data of the dictionaries that this Mac downloaded: `<app support>/Dictionaries`.
    /// Not backed up: the app downloads it again.
    pub fn dictionaries_folder(&self) -> PathBuf {
        // Not UI text: the name of a folder.
        self.app_support.join("Dictionaries")
    }

    /// The materials of the 3D library that this computer downloaded: `<app support>/3D Library`,
    /// a folder for each version and set. Not backed up: the app downloads them again
    /// (`docs/storage.md`, "The materials of the 3D library").
    pub fn library3d_folder(&self) -> PathBuf {
        // Not UI text: the name of a folder.
        self.app_support.join("3D Library")
    }

    /// The accent icon helpers that this computer made: `<app support>/Accent Icons`, one app
    /// for each accent but Cobalt. Not backed up: the app downloads them again
    /// (`docs/storage.md`, "Accent icons").
    pub fn accent_icons_folder(&self) -> PathBuf {
        // Not UI text: the name of a folder.
        self.app_support.join("Accent Icons")
    }

    /// The Readwyn fonts of the scripts that this computer downloaded: `<app support>/Script
    /// Fonts`, one folder for each script. Not backed up: the app downloads them again
    /// (`docs/storage.md`, "Script fonts"). Not `Fonts`: on the case-insensitive disk of a Mac
    /// that is the folder `fonts` of the fonts of the reader, which the user backs up.
    pub fn script_fonts_folder(&self) -> PathBuf {
        // Not UI text: the name of a folder.
        self.app_support.join("Script Fonts")
    }

    /// The voices that this computer downloaded: `<app support>/Voices`, one folder for each
    /// pack. Not backed up: the app downloads them again (`docs/storage.md`, "Voices").
    pub fn voices_folder(&self) -> PathBuf {
        // Not UI text: the name of a folder.
        self.app_support.join("Voices")
    }

    /// The audiobooks of this computer: `<app support>/Audiobooks/<library id>/<book id>`.
    pub fn audiobooks_folder(&self) -> PathBuf {
        // Not UI text: the name of a folder.
        self.app_support.join("Audiobooks")
    }

    /// The audio cache of listening: `<cache root>/Listening`.
    pub fn listening_cache(&self) -> PathBuf {
        // Not UI text: the name of a folder.
        self.cache_root.join("Listening")
    }

    /// The cache file of My Words: `<cache root>/My Words/index.db`.
    pub fn words_cache(&self) -> PathBuf {
        // Not UI text: the name of a folder.
        self.cache_root.join("My Words").join("index.db")
    }

    /// The root folder of the baked light of the 3D library: `<cache root>/3D light`.
    /// The UI keeps one folder for each library and light under it
    /// (`ryn_scene3d::light_cache::folder`).
    pub fn light_cache(&self) -> PathBuf {
        // Not UI text: the name of a folder.
        self.cache_root.join("3D light")
    }

    /// The cache file of a library: `<cache root>/<library id>/index.db`.
    pub fn cache_file(&self, library: &LibraryId) -> PathBuf {
        self.cache_root.join(&library.0).join("index.db")
    }
}

/// The error of a file or a folder: the message of a fault of the computer, else the path
/// and the error (`ryn_api::fault::io_error`).
pub fn io_error(path: &Path, error: io::Error) -> ApiError {
    ryn_api::fault::io_error(path, &error)
}

/// Writes `contents` to `path` only if the file content differs. The write goes to a
/// temporary file first, then a rename replaces the file.
///
/// Each write has a temporary file of its own (the process ID and a counter in its name):
/// the app and the background server can save the same file at the same time, and a shared
/// temporary file would let one writer truncate the file that the other renames. The data
/// reaches the disk (`sync_all`) before the rename, so that a power loss cannot leave an
/// empty file under the real name (`docs/security.md`). The folder must exist
/// ([`replace_file`]).
pub fn write_if_changed(path: &Path, contents: &[u8]) -> ApiResult<bool> {
    check_folder_of(path)?;
    try_write_if_changed(path, contents).map_err(|e| io_error(path, e))
}

/// [`write_if_changed`] with the error of the file system, for a caller that gives the error
/// in a form of its own.
pub(crate) fn try_write_if_changed(path: &Path, contents: &[u8]) -> io::Result<bool> {
    if fs::read(path).ok().as_deref() == Some(contents) {
        return Ok(false);
    }
    ryn_api::fs_temp::replace(path, contents)?;
    Ok(true)
}

/// [`write_if_changed`] for a file of a cache, which the app can make again: the missing
/// folders of the file are made first.
pub fn write_cache_if_changed(path: &Path, contents: &[u8]) -> ApiResult<bool> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| io_error(parent, e))?;
    }
    write_if_changed(path, contents)
}

/// Replaces `path` with `contents` through a temporary file of its own in the same
/// folder: write, `sync_all`, rename, then a sync of the folder. A reader sees the old
/// file or the new file, never a part of one.
///
/// The folder must exist: a missing folder gives `fault-folder-gone`. The write never makes
/// a folder of the app again. If a folder went away (a renamed or moved folder, a disk that
/// left), a new folder under the old name would get the new file, and the folder that comes
/// back would keep the old file (`docs/storage.md`, "A folder that is gone"). Only the
/// first start makes the app folder (`ryn_core::config::device_id`).
pub fn replace_file(path: &Path, contents: &[u8]) -> ApiResult<()> {
    check_folder_of(path)?;
    // The temporary file holds the ID of this process: the next start removes it if this
    // process stops before the rename (`ryn_api::fs_temp`).
    ryn_api::fs_temp::replace(path, contents).map_err(|e| io_error(path, e))
}

/// Refuses a write of `path` if its folder is gone ([`replace_file`]).
fn check_folder_of(path: &Path) -> ApiResult<()> {
    let parent = path.parent().ok_or_else(|| {
        // Not UI text: an error for developers: the app writes only files in a folder.
        ApiError::invalid(format!("{} is not a file in a folder", path.display()))
    })?;
    if !parent.is_dir() {
        return Err(Fault::FolderGone.error());
    }
    Ok(())
}

/// Makes the folder `dir` in its parent folder, if `dir` is missing. The parent folder must
/// exist: a missing parent gives `fault-folder-gone`, and nothing is made
/// ([`replace_file`]).
pub fn make_folder(dir: &Path) -> ApiResult<()> {
    make_folders(dir, 1)
}

/// Makes the folder `dir` and at most `levels` missing folders in all
/// (`ryn_api::fs_temp::make_folders`). More missing folders give `fault-folder-gone`, and
/// nothing is made.
pub fn make_folders(dir: &Path, levels: usize) -> ApiResult<()> {
    ryn_api::fs_temp::make_folders(dir, levels).map_err(|e| io_error(dir, e))
}

/// The fault of a file of the app that did not read, if a save must not replace the file:
/// each error but a missing file in a folder that is there. The values of such a file are
/// not known, so a save of the defaults with one change would lose the other values.
pub fn unread_fault(file: &Path, error: &io::Error) -> Option<Fault> {
    match Fault::of_io(file, error) {
        Some(Fault::FileGone) => None,
        Some(fault) => Some(fault),
        None => Some(Fault::DiskError),
    }
}

/// The error of a file of the app at `path` that reads but does not parse: a newer version
/// of the app wrote it, or it is damaged. The app keeps such a file as it is, and never
/// writes the defaults or new values over it (`docs/process.md`, "The data of the user").
/// The error has the mark `ErrorMark::FileDoesNotParse`: Settings offers "Reset…" for the
/// files that it can reset ([`reset_unparsed_file`]).
pub fn unreadable_file_error(path: &Path) -> ApiError {
    // Not UI text: the path for the log. The message names the file by what it holds.
    log::warn!("{} does not parse", path.display());
    ApiError::new(
        ryn_api::ErrorKind::Io,
        ryn_text::text!("core-file-unreadable", what = app_file(path)),
    )
    .marked(ryn_api::ErrorMark::FileDoesNotParse)
}

/// What the file of the app `path` holds, as the key of `$what` of `core-file-unreadable`
/// and `core-reset-file-reads`. A message names a file of the app folder by what it holds,
/// not by its path (`docs/ui/text.md`, "The words that a message does not use").
fn app_file(path: &Path) -> &'static str {
    match path.file_name().and_then(|name| name.to_str()) {
        Some("server.json") => "server",
        Some("access.json") => "access",
        Some("jobs-to-continue.json") => "tasks",
        Some("connection.json") => "connection",
        _ => "other",
    }
}

/// The name that the file or the secret `name` takes at a reset ([`reset_unparsed_file`]):
/// `<name>.damaged-<time>`, the time in UTC to the second as `2027-01-15T08-00-00Z`. The name
/// has no `:`, which Windows refuses in a file name. The app never removes a file or an item of
/// that name: the user can remove it.
pub fn damaged_name(name: &str, at: ryn_api::Timestamp) -> String {
    aside_name(name, "damaged", at)
}

/// The name of a copy of the file `name` that the app sets aside at `at` for the reason
/// `mark`: `<name>.<mark>-<time>`, for example `settings.json.damaged-2027-01-15T08-00-00Z`.
pub fn aside_name(name: &str, mark: &str, at: ryn_api::Timestamp) -> String {
    let d = at.to_datetime();
    format!(
        "{name}.{mark}-{:04}-{:02}-{:02}T{:02}-{:02}-{:02}Z",
        d.year(),
        u8::from(d.month()),
        d.day(),
        d.hour(),
        d.minute(),
        d.second()
    )
}

/// The most seconds after the time of a reset that the damaged file takes for a name of
/// its own ([`reset_unparsed_file`]).
const DAMAGED_NAME_TRIES: i64 = 60;

/// The error of a reset of a file that the app can read: it is not there, or it parses now
/// (another process wrote it since the user saw the message). The reset changes nothing.
pub fn reset_refused(path: &Path) -> ApiError {
    ApiError::invalid(ryn_text::text!(
        "core-reset-file-reads",
        what = app_file(path)
    ))
}

/// "Reset…" of the file of the app `path` that reads but does not parse (`parses` says no):
/// the bytes of the file go to a new file beside it ([`damaged_name`], never over another
/// file), made durable; then `fresh` replaces the file in one step
/// (`ryn_api::fs_temp::replace`). So the file is the damaged file or the fresh file at any
/// time, and its bytes are never lost (`docs/storage.md`, "A reset of a file that does not
/// parse"). Gives the path of the damaged file.
///
/// A file that is not there or that parses gives [`reset_refused`], and a file that does not
/// read gives the error of its fault: nothing changes. If the replace fails, the file stays
/// as it was, and its copy beside it stays too.
pub fn reset_unparsed_file(
    path: &Path,
    parses: impl Fn(&[u8]) -> bool,
    fresh: &[u8],
    at: ryn_api::Timestamp,
) -> ApiResult<PathBuf> {
    reset_unparsed_file_with(path, parses, fresh, at, |path, fresh| {
        ryn_api::fs_temp::replace(path, fresh)
    })
}

/// [`reset_unparsed_file`] with the step that writes the fresh file: a test makes it fail.
fn reset_unparsed_file_with(
    path: &Path,
    parses: impl Fn(&[u8]) -> bool,
    fresh: &[u8],
    at: ryn_api::Timestamp,
    replace: impl FnOnce(&Path, &[u8]) -> io::Result<()>,
) -> ApiResult<PathBuf> {
    let bytes = match fs::read(path) {
        Ok(bytes) => bytes,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Err(reset_refused(path)),
        Err(e) => return Err(io_error(path, e)),
    };
    if parses(&bytes) {
        return Err(reset_refused(path));
    }
    let aside = set_aside(path, &bytes, "damaged", at)?;
    replace(path, fresh).map_err(|e| io_error(path, e))?;
    Ok(aside)
}

/// Writes `bytes`, the content of the file `path`, beside it as
/// `<name>.<mark>-<time>` ([`aside_name`]): the first name of the 60 seconds from `at` that
/// no file has. So no later copy writes over it. The copy keeps the permissions of `path`
/// (`ryn_api::fs_temp::write_new_with_permissions`): a file that only its owner reads stays
/// so. The one home of a copy aside of a file of the app (`docs/storage.md`, "A reset of a
/// file that does not parse").
pub fn set_aside(
    path: &Path,
    bytes: &[u8],
    mark: &str,
    at: ryn_api::Timestamp,
) -> ApiResult<PathBuf> {
    let (Some(folder), Some(name)) = (path.parent(), path.file_name()) else {
        // Not UI text: an error for developers: the app sets aside only a file in a folder.
        return Err(ApiError::invalid(format!(
            "{} is not a file in a folder",
            path.display()
        )));
    };
    let name = name.to_string_lossy();
    let permissions = fs::metadata(path).ok().map(|m| m.permissions());
    for second in 0..DAMAGED_NAME_TRIES {
        let at = ryn_api::Timestamp(at.0 + second * 1000);
        let candidate = folder.join(aside_name(&name, mark, at));
        let written = match &permissions {
            Some(permissions) => {
                ryn_api::fs_temp::write_new_with_permissions(&candidate, bytes, permissions.clone())
            }
            None => ryn_api::fs_temp::write_new(&candidate, bytes),
        };
        match written {
            Ok(()) => return Ok(candidate),
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => {}
            Err(e) => return Err(io_error(&candidate, e)),
        }
    }
    Err(io_error(
        path,
        io::Error::from(io::ErrorKind::AlreadyExists),
    ))
}

/// Local configuration in `config.json`. It never holds user tokens; those are in the
/// Keychain.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct AppConfig {
    /// The owner's Goodreads developer key. If it is missing, Goodreads sync uses a
    /// placeholder and reports that it is not configured.
    #[serde(default)]
    pub goodreads_key: Option<String>,
    #[serde(default)]
    pub goodreads_secret: Option<String>,
    #[serde(default)]
    pub google_books_api_key: Option<String>,
}

impl AppConfig {
    pub fn load(paths: &Paths) -> AppConfig {
        fs::read(paths.config_file())
            .ok()
            .and_then(|bytes| {
                serde_json::from_slice(ryn_parse::bytes::without_utf8_bom(&bytes)).ok()
            })
            .unwrap_or_default()
    }
}

/// Settings that the user changes in the app. The app writes this file; the user edits
/// `config.json`.
///
/// A key of `settings.json` that the app does not know changes nothing: the other values
/// load. A value of a known key that the app does not read (for example an accent of a newer
/// version) loses only its key: the other keys load, and the key reads as its default. The
/// same holds inside a group of settings (`reader`, `device`, `appearance`, an entry of
/// `devices`): a key of the group that does not read loses only that key. A save keeps each
/// key that the app does not know and each value that it does not read, also inside a group,
/// as the file held them, until the user changes that setting here (`Settings::file`). So an
/// older version keeps the settings of a newer version. Only a setting whose value the user
/// changed here, and an entry that the user removed here, change in the file. This holds also
/// for a map or a group that the file leaves out when it is empty (for example
/// `script_fonts`, `devices`, `service_syncs`, `speak_voices`, `update_later`,
/// `library_3d.libraries`), if it becomes empty here or if the app read it as empty: the
/// entries that the user removed here go, the entries that the user added here go in, and
/// each entry that the app does not read stays. A key that the save or the load leaves out is
/// such a map or group if an empty object at that key reads as the same settings. Else it is
/// an entry: an entry that the user removed goes whole, with its keys of a newer version, and
/// an entry that the user added here replaces an entry of the same key that the app did not
/// read.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Settings {
    /// The options of a device that has no options of its own in `devices`.
    #[serde(default)]
    pub device: ryn_api::DeviceOptions,
    #[serde(default)]
    pub reader: ryn_api::ReaderSettings,
    /// The appearance of the app. The Dock tile plug-in
    /// (`macos/dock-tile/ReadwynDockTile.m`) reads `appearance.accent` while the app is
    /// closed.
    #[serde(default)]
    pub appearance: Option<ryn_api::Appearance>,
    /// The options of each device that has its own, by device key. The other devices
    /// have the options of `device`. The options of a device are settings of the Mac that
    /// the device is connected to, not library data.
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub devices: std::collections::BTreeMap<String, ryn_api::DeviceOptions>,
    /// The setting "When an e-reader connects".
    #[serde(default)]
    pub on_device_connect: ryn_api::OnDeviceConnect,
    /// The time of the last sync with each reading service, by service ID.
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub service_syncs: std::collections::BTreeMap<String, ryn_api::Timestamp>,
    /// The order of the dictionaries of the lookup, by name. Empty until the user sets it.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub dictionary_order: Vec<String>,
    /// The voice of each language that the user chose in Settings › Reading › Listen, by
    /// BCP 47 primary tag (`docs/reading/listening.md`).
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub speak_voices: std::collections::BTreeMap<String, String>,
    /// The languages that the user added to the Speak section ("Another language…").
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub speak_languages: Vec<String>,
    /// The speed of listening: 0.75 to 2.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub listen_speed: Option<f32>,
    /// The settings and the state of the 3D library on this Mac: the look speed, the
    /// card of the controls, and the tiers of each library.
    #[serde(default)]
    pub library_3d: ryn_api::Library3dSettings,
    /// The years whose card of year in review the user opened or dismissed, for each
    /// library (`docs/reading/stats.md`, "The years").
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub year_review_closed_by_library: std::collections::BTreeMap<ryn_api::LibraryId, Vec<i32>>,
    /// "Later" on the notice of a new version on Linux (`docs/platforms/linux.md`, "Updates"): the
    /// version of each kind whose notice the user hid.
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub update_later: std::collections::BTreeMap<ryn_api::UpdateKind, String>,
    /// The fields that the check "Missing details" of Library health counts: a setting of
    /// the Mac of the server. `None`: the default fields,
    /// `ryn_api::health::DetailField::DEFAULT`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub health_fields: Option<Vec<ryn_api::health::DetailField>>,
    /// The fault of the read of `settings.json`, if the file is there but did not read (a
    /// disk error, no access, a folder that is gone). Then the values are the defaults, and
    /// [`Settings::save`] fails with the fault: a save would replace the settings of the
    /// user with the defaults.
    #[serde(skip)]
    unread: Option<Fault>,
    /// The language of the app that the user chose in Settings › Language: a folder of
    /// `locales/`. `None`: the same as the system (`docs/ui/text.md`, "The language of the
    /// app").
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
    /// The languages whose offer at the top of the library the user closed with "Not now".
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub language_offers_closed: Vec<String>,
    /// The font of each script that the user chose, by script id (`ryn_api::Script::id`):
    /// the Readwyn font or the font of the system (the module doc of
    /// `crates/ryn-assets/src/script_fonts.rs`; the end of a download sets `readwyn`:
    /// `Downloads::start`).
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub script_fonts: std::collections::BTreeMap<String, ryn_api::ScriptFontUse>,
    /// The file as this version read it, for [`Settings::save`]: each key that this version
    /// does not know and each value that it does not read go back to the file until the
    /// user changes that setting here (`docs/storage.md`, "Files of the app folder").
    #[serde(skip)]
    pub file: Option<SettingsFile>,
}

/// The text of `settings.json` at a load, and the settings that this version read from it.
#[derive(Debug, Clone, PartialEq)]
pub struct SettingsFile {
    /// The values of the file as they are.
    pub held: serde_json::Value,
    /// The settings that this version read, as it writes them.
    pub read: serde_json::Value,
}

impl Settings {
    /// The settings of `settings.json`. A missing file gives the defaults. A file that does
    /// not parse gives the defaults too: a save moves it aside under a name of its own
    /// ([`damaged_name`]) and writes the new file, so the user can change the settings
    /// again and the bytes of the file stay. A file that does not read gives the defaults,
    /// and a save of them fails ([`Settings::save`]).
    pub fn load(paths: &Paths) -> Settings {
        let file = paths.settings_file();
        match fs::read(&file) {
            Ok(bytes) => Settings::from_text(&bytes),
            Err(e) => Settings {
                unread: unread_fault(&file, &e),
                ..Settings::default()
            },
        }
    }

    /// The settings of `settings.json` for a value that the app shows and later sends back
    /// whole (the reader settings, the appearance). A file that does not read gives the
    /// error of its fault, not the defaults: the app would save the defaults with the
    /// change of the user as new settings, through a read that works (`docs/storage.md`,
    /// "Faults of the computer"). A missing file gives the defaults.
    pub fn read(paths: &Paths) -> ApiResult<Settings> {
        let settings = Settings::load(paths);
        settings.readable()?;
        Ok(settings)
    }

    /// The settings of the text of `settings.json`. A value that does not read loses only
    /// its own key, also inside a group of settings: the other keys load (`docs/storage.md`,
    /// "Files of the app folder"). A byte order mark of UTF-8 in front of the text, as
    /// editors of Windows save it, is not part of the settings.
    pub fn from_text(bytes: &[u8]) -> Settings {
        let bytes = ryn_parse::bytes::without_utf8_bom(bytes);
        let Ok(held) = serde_json::from_slice::<serde_json::Value>(bytes) else {
            return Settings::default();
        };
        let mut settings: Settings = crate::kept_json::readable::<Settings>(&held)
            .and_then(|readable| serde_json::from_value(readable).ok())
            .unwrap_or_default();
        if held.is_object()
            && let Ok(read) = serde_json::to_value(&settings)
        {
            settings.file = Some(SettingsFile { held, read });
        }
        settings
    }

    pub fn appearance(&self) -> ryn_api::Appearance {
        self.appearance.unwrap_or_default()
    }

    /// The fault of the read of `settings.json`, if the file is there but did not read. A
    /// change that must not go on over settings that did not read (a removal whose choice
    /// stays in the file) calls this first in [`Settings::update`].
    pub fn readable(&self) -> ApiResult<()> {
        match self.unread {
            Some(fault) => Err(fault.error()),
            None => Ok(()),
        }
    }

    /// The one way to change `settings.json`: loads the settings, gives them to `change`,
    /// and saves them if `change` changed them, all under the lock of the settings. The app
    /// and the background server both write the file, and each has many threads: without
    /// the lock, two changes at the same time each save the file that they loaded, and the
    /// second save loses the first change. If `change` fails, nothing is saved. A change
    /// that changes nothing writes nothing, also over settings that did not read
    /// ([`Settings::save`]).
    pub fn update<T>(
        paths: &Paths,
        change: impl FnOnce(&mut Settings) -> ApiResult<T>,
    ) -> ApiResult<T> {
        Settings::update_set(paths, &[], change)
    }

    /// [`Settings::update`] for a change that sets the groups of settings `set` as a whole
    /// (JSON pointers, for example `/device`). The UI sends the whole group for a change of
    /// one value, so:
    ///
    /// - A group that the change does not change is set as the user sees it: each value
    ///   goes into the file, also a value that this version read in place of a value of a
    ///   newer version. So the user can set "Books" over a Kindle content type of a newer
    ///   version.
    /// - In a group that the change changes, only the changed values go into the file: a
    ///   value of a newer version beside them stays ([`Settings::save`]).
    ///
    /// A key of a newer version in a group stays (`crate::kept_json::values_under`).
    pub fn update_set<T>(
        paths: &Paths,
        set: &[String],
        change: impl FnOnce(&mut Settings) -> ApiResult<T>,
    ) -> ApiResult<T> {
        let _held = SettingsLock::take(paths);
        let mut settings = Settings::load(paths);
        let before = settings.clone();
        let out = change(&mut settings)?;
        let (was, now) = (
            serde_json::to_value(&before),
            serde_json::to_value(&settings),
        );
        let group = |value: &serde_json::Result<serde_json::Value>, pointer: &str| {
            value
                .as_ref()
                .ok()
                .and_then(|v| v.pointer(pointer))
                .cloned()
        };
        let unchanged: Vec<String> = set
            .iter()
            .filter(|pointer| group(&was, pointer) == group(&now, pointer))
            .cloned()
            .collect();
        if settings != before || !unchanged.is_empty() {
            settings.save_unlocked(paths, &unchanged)?;
        }
        Ok(out)
    }

    /// Saves the settings. Settings whose file did not read are not saved: the step fails
    /// with the fault of the read, and the file stays as it was (`docs/storage.md`, "Faults
    /// of the computer"). A change of the settings goes through [`Settings::update`], which
    /// holds the lock of the settings: a save without the lock can lose the change of
    /// another thread or process. Each value of the groups of settings that the user set
    /// (`set`, JSON pointers) goes into the file ([`Settings::update_set`]).
    ///
    /// Only this crate saves the settings in the production code. A test of another crate
    /// that writes a file of the settings as it is takes the feature `test-support`.
    #[cfg(any(test, feature = "test-support"))]
    pub fn save(&self, paths: &Paths, set: &[String]) -> ApiResult<()> {
        self.save_unlocked(paths, set)
    }

    /// The body of [`Settings::save`]: [`Settings::update_set`] calls it under the lock.
    fn save_unlocked(&self, paths: &Paths, set: &[String]) -> ApiResult<()> {
        self.readable()?;
        let error = |e: serde_json::Error| ApiError::other(e.to_string());
        let now = serde_json::to_value(self).map_err(error)?;
        let set: Vec<String> = set
            .iter()
            .flat_map(|group| crate::kept_json::values_under(&now, group))
            .collect();
        let out = match &self.file {
            Some(file) => crate::kept_json::kept::<Settings>(
                &file.held,
                &file.read,
                &now,
                crate::kept_json::Lists::default(),
                &set,
            ),
            None => now,
        };
        let json = serde_json::to_vec_pretty(&out).map_err(error)?;
        let path = paths.settings_file();
        // A file that does not parse goes aside under a name of its own first, and the new
        // file takes its place: the app never deletes or overwrites it.
        if let Ok(bytes) = fs::read(&path)
            && !settings_parse(&bytes)
        {
            reset_unparsed_file(&path, settings_parse, &json, ryn_api::Timestamp::now())?;
            return Ok(());
        }
        write_if_changed(&path, &json)?;
        Ok(())
    }
}

/// Whether the bytes of `settings.json` parse: a JSON object. A value in it that does not
/// read loses only its key ([`Settings::from_text`]).
fn settings_parse(bytes: &[u8]) -> bool {
    serde_json::from_slice::<serde_json::Value>(ryn_parse::bytes::without_utf8_bom(bytes))
        .is_ok_and(|value| value.is_object())
}

/// The lock file of [`Settings::update`] in the app folder. The lock is not on
/// `settings.json` itself: a save replaces that file with a rename, and the lock of the old
/// file would not hold the new one.
fn settings_lock_path(paths: &Paths) -> PathBuf {
    paths.app_support.join("settings.lock")
}

/// The lock of [`Settings::update`]: a lock of this process for its threads, and the lock
/// of [`settings_lock_path`] for the other processes (the app and the background server).
/// Both go when the value drops.
pub(crate) struct SettingsLock {
    _threads: parking_lot::MutexGuard<'static, ()>,
    // `None` if there is no lock (`ryn_api::fs_temp::hold_lock`): the change goes on with the
    // lock of this process only, and the save gives its own fault.
    _file: Option<fs::File>,
}

impl SettingsLock {
    pub(crate) fn take(paths: &Paths) -> SettingsLock {
        static THREADS: parking_lot::Mutex<()> = parking_lot::Mutex::new(());
        let threads = THREADS.lock();
        SettingsLock {
            _threads: threads,
            _file: ryn_api::fs_temp::hold_lock(&settings_lock_path(paths)),
        }
    }
}

#[cfg(test)]
#[path = "config_settings_update_tests.rs"]
mod settings_update_tests;

#[cfg(test)]
#[path = "config_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "config_reset_tests.rs"]
mod reset_tests;
