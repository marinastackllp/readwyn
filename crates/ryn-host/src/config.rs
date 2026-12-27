use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use ryn_api::fault::Fault;
use ryn_api::{ApiError, ApiResult, LibraryId};
use serde::{Deserialize, Serialize};

pub const APP_NAME: &str = "readwyn";

#[cfg(windows)]
// Not UI text: the name of a folder.
pub const WINDOWS_FOLDER: &str = "Readwyn";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Paths {
    pub app_support: PathBuf,
    /// Always on the start-up disk: a read error of a mapped page of a cache stops the process with
    /// a signal, not with an error of SQLite.
    pub cache_root: PathBuf,
    pub libraries_root: PathBuf,
    pub home: PathBuf,
    pub mount_roots: Vec<PathBuf>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ThumbBox {
    pub width: u32,
    pub height: u32,
}

impl Paths {
    /// `XDG_DATA_HOME`, `XDG_CACHE_HOME`, and `FOLDERID_LocalAppData` count only for the home
    /// folder of the user, not for another `home` such as a test home.
    pub fn for_home(home: &Path) -> Paths {
        let own = if cfg!(target_os = "linux") {
            std::env::var_os("HOME").map(PathBuf::from)
        } else {
            std::env::home_dir()
        };
        Paths::in_home(home, own.is_some_and(|own| own == home))
    }

    /// For a service of the system, which does not have the variables of the login shell.
    pub fn default_for_home(home: &Path) -> Paths {
        Paths::in_home(home, false)
    }

    fn in_home(home: &Path, own_home: bool) -> Paths {
        #[cfg(windows)]
        let (app_support, cache_root, mount_roots) = {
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
        let _ = own_home;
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
                std::env::var_os(variable)
                    .filter(|value| own_home && Path::new(value).is_absolute())
                    .map(PathBuf::from)
                    .unwrap_or_else(|| home.join(default))
            };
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

    pub fn secrets_file(&self) -> PathBuf {
        self.app_support.join("secrets.json")
    }

    pub fn secrets_folder(&self) -> PathBuf {
        self.app_support.join("secrets")
    }

    pub fn fonts_dir(&self) -> PathBuf {
        self.app_support.join("fonts")
    }

    pub fn queue_marks_folder(&self) -> PathBuf {
        // not ui text: the name of a folder of the app.
        self.app_support.join("Queue marks")
    }

    pub fn jobs_to_continue_file(&self) -> PathBuf {
        self.app_support.join("jobs-to-continue.json")
    }

    pub fn ended_jobs_file(&self) -> PathBuf {
        self.app_support.join("ended-jobs.json")
    }

    pub fn last_job_file(&self) -> PathBuf {
        self.app_support.join("last-job.json")
    }

    pub fn sessions_to_continue_file(&self) -> PathBuf {
        self.app_support.join("sessions-to-continue.json")
    }

    pub fn settings_file(&self) -> PathBuf {
        self.app_support.join("settings.json")
    }

    pub fn config_file(&self) -> PathBuf {
        self.app_support.join("config.json")
    }

    pub fn upgrade_backups_folder(&self) -> PathBuf {
        // Not UI text: the name of a folder.
        self.app_support.join("Upgrade Backups")
    }

    pub fn crash_reports_folder(&self) -> PathBuf {
        // Not UI text: the name of a folder.
        self.app_support.join("Crash Reports")
    }

    pub fn reader_images(&self, library: &LibraryId, content_hash: &str) -> PathBuf {
        self.cache_root
            .join(&library.0)
            .join("reader")
            .join(content_hash)
    }

    pub fn cover_thumbs(&self, library: &LibraryId, size: ThumbBox) -> PathBuf {
        self.cache_root
            .join(&library.0)
            .join("covers")
            .join(format!("{}x{}", size.width, size.height))
    }

    pub fn spine_images(&self) -> PathBuf {
        self.cache_root.join("spines").join(format!(
            "{}x{}",
            ryn_api::SPINE_IMAGE_WIDTH,
            ryn_api::SPINE_IMAGE_HEIGHT
        ))
    }

    pub fn words_folder(&self) -> PathBuf {
        // Not UI text: the name of a folder.
        self.app_support.join("My Words")
    }

    pub fn dictionaries_folder(&self) -> PathBuf {
        // Not UI text: the name of a folder.
        self.app_support.join("Dictionaries")
    }

    pub fn library3d_folder(&self) -> PathBuf {
        // Not UI text: the name of a folder.
        self.app_support.join("3D Library")
    }

    pub fn accent_icons_folder(&self) -> PathBuf {
        // Not UI text: the name of a folder.
        self.app_support.join("Accent Icons")
    }

    /// Not `Fonts`: on the case-insensitive disk of a Mac, that is the folder `fonts` of the
    /// reader.
    pub fn script_fonts_folder(&self) -> PathBuf {
        // Not UI text: the name of a folder.
        self.app_support.join("Script Fonts")
    }

    pub fn voices_folder(&self) -> PathBuf {
        // Not UI text: the name of a folder.
        self.app_support.join("Voices")
    }

    pub fn audiobooks_folder(&self) -> PathBuf {
        // Not UI text: the name of a folder.
        self.app_support.join("Audiobooks")
    }

    pub fn listening_cache(&self) -> PathBuf {
        // Not UI text: the name of a folder.
        self.cache_root.join("Listening")
    }

    /// Not in the folder of the audiobook: on Windows, a folder with an open file does not rename,
    /// and a removal renames it.
    pub fn audiobook_work_folder(&self) -> PathBuf {
        // Not UI text: the name of a folder.
        self.cache_root.join("Audiobook work")
    }

    pub fn words_cache(&self) -> PathBuf {
        // Not UI text: the name of a folder.
        self.cache_root.join("My Words").join("index.db")
    }

    pub fn light_cache(&self) -> PathBuf {
        // Not UI text: the name of a folder.
        self.cache_root.join("3D light")
    }

    pub fn book_source_folder(&self, source: &str) -> PathBuf {
        // Not UI text: the name of a folder.
        self.cache_root.join("Book sources").join(source)
    }

    /// Not in the cache: the queue of the user would go with it.
    pub fn book_downloads_folder(&self) -> PathBuf {
        // Not UI text: the name of a folder.
        self.app_support.join("Book downloads")
    }

    pub fn cache_file(&self, library: &LibraryId) -> PathBuf {
        self.cache_root.join(&library.0).join("index.db")
    }
}

pub fn io_error(path: &Path, error: io::Error) -> ApiError {
    ryn_api::fault::io_error(path, &error)
}

pub fn write_if_changed(path: &Path, contents: &[u8]) -> ApiResult<bool> {
    check_folder_of(path)?;
    try_write_if_changed(path, contents).map_err(|e| io_error(path, e))
}

pub(crate) fn try_write_if_changed(path: &Path, contents: &[u8]) -> io::Result<bool> {
    if fs::read(path).ok().as_deref() == Some(contents) {
        return Ok(false);
    }
    ryn_api::fs_temp::replace(path, contents)?;
    Ok(true)
}

pub fn write_cache_if_changed(path: &Path, contents: &[u8]) -> ApiResult<bool> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| io_error(parent, e))?;
    }
    write_if_changed(path, contents)
}

pub fn replace_file(path: &Path, contents: &[u8]) -> ApiResult<()> {
    check_folder_of(path)?;
    ryn_api::fs_temp::replace(path, contents).map_err(|e| io_error(path, e))
}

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

pub fn make_folder(dir: &Path) -> ApiResult<()> {
    make_folders(dir, 1)
}

pub fn make_folders(dir: &Path, levels: usize) -> ApiResult<()> {
    ryn_api::fs_temp::make_folders(dir, levels).map_err(|e| io_error(dir, e))
}

pub fn unread_fault(file: &Path, error: &io::Error) -> Option<Fault> {
    match Fault::of_io(file, error) {
        Some(Fault::FileGone) => None,
        Some(fault) => Some(fault),
        None => Some(Fault::DiskError),
    }
}

pub fn unreadable_file_error(path: &Path) -> ApiError {
    // Not UI text: the path for the log. The message names the file by what it holds.
    log::warn!("{} does not parse", path.display());
    ApiError::new(
        ryn_api::ErrorKind::Io,
        ryn_text::text!("core-file-unreadable", what = app_file(path)),
    )
    .marked(ryn_api::ErrorMark::FileDoesNotParse)
}

fn app_file(path: &Path) -> &'static str {
    match path.file_name().and_then(|name| name.to_str()) {
        Some("server.json") => "server",
        Some("access.json") => "access",
        Some("jobs-to-continue.json") => "tasks",
        Some("connection.json") => "connection",
        Some("macs.json") => "devices",
        Some("reader-apps.json") => "apps",
        _ => "other",
    }
}

pub fn damaged_name(name: &str, at: ryn_api::Timestamp) -> String {
    aside_name(name, "damaged", at)
}

/// The time has no `:`: Windows refuses it in a file name.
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

const DAMAGED_NAME_TRIES: i64 = 60;

pub fn reset_refused(path: &Path) -> ApiError {
    ApiError::invalid(ryn_text::text!(
        "core-reset-file-reads",
        what = app_file(path)
    ))
}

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

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct AppConfig {
    #[serde(default)]
    pub goodreads_key: Option<String>,
    #[serde(default)]
    pub goodreads_secret: Option<String>,
    #[serde(default)]
    pub google_books_api_key: Option<String>,
    #[serde(skip)]
    pub fault: Option<ApiError>,
}

impl AppConfig {
    pub fn load(paths: &Paths) -> AppConfig {
        let file = paths.config_file();
        let read = match fs::read(&file) {
            // The error of serde can quote a key of the file, so the log does not get it.
            Ok(bytes) => serde_json::from_slice(ryn_parse::bytes::without_utf8_bom(&bytes))
                .map_err(|_| unreadable_file_error(&file)),
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(AppConfig::default()),
            Err(e) => {
                log::warn!("{}: {e}", file.display());
                Err(io_error(&file, e))
            }
        };
        read.unwrap_or_else(|fault| AppConfig {
            fault: Some(fault),
            ..AppConfig::default()
        })
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Settings {
    #[serde(default)]
    pub device: ryn_api::DeviceOptions,
    #[serde(default)]
    pub reader: ryn_api::ReaderSettings,
    /// The Dock tile plug-in (`macos/dock-tile/ReadwynDockTile.m`) reads `appearance.accent` from
    /// the file.
    #[serde(default)]
    pub appearance: Option<ryn_api::Appearance>,
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub devices: std::collections::BTreeMap<String, ryn_api::DeviceOptions>,
    #[serde(default)]
    pub on_device_connect: ryn_api::OnDeviceConnect,
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub service_syncs: std::collections::BTreeMap<String, ryn_api::Timestamp>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub dictionary_order: Vec<String>,
    /// By BCP 47 primary tag.
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub speak_voices: std::collections::BTreeMap<String, String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub speak_languages: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub listen_speed: Option<f32>,
    #[serde(default)]
    pub library_3d: ryn_api::Library3dSettings,
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub year_review_closed_by_library: std::collections::BTreeMap<ryn_api::LibraryId, Vec<i32>>,
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub update_later: std::collections::BTreeMap<ryn_api::UpdateKind, String>,
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub unseen_imports: ryn_api::UnseenImports,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub health_fields: Option<Vec<ryn_api::health::DetailField>>,
    #[serde(skip)]
    unread: Option<Fault>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub language_offers_closed: Vec<String>,
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub script_fonts: std::collections::BTreeMap<String, ryn_api::ScriptFontUse>,
    #[serde(skip)]
    pub file: Option<SettingsFile>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct SettingsFile {
    pub held: serde_json::Value,
    pub read: serde_json::Value,
}

impl Settings {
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

    /// For a value that the app later sends back whole. With `load`, a file that did not read would
    /// give the defaults, and the app would save them as new settings.
    pub fn read(paths: &Paths) -> ApiResult<Settings> {
        let settings = Settings::load(paths);
        settings.readable()?;
        Ok(settings)
    }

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

    pub fn readable(&self) -> ApiResult<()> {
        match self.unread {
            Some(fault) => Err(fault.error()),
            None => Ok(()),
        }
    }

    pub fn update<T>(
        paths: &Paths,
        change: impl FnOnce(&mut Settings) -> ApiResult<T>,
    ) -> ApiResult<T> {
        Settings::update_set(paths, &[], change)
    }

    /// `set` holds JSON pointers of groups that the UI sends whole. If the change leaves a group
    /// equal, each value that the user sees goes into the file, also over a value of a newer
    /// version. Else only the changed values go in.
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

    #[cfg(any(test, feature = "test-support"))]
    pub fn save(&self, paths: &Paths, set: &[String]) -> ApiResult<()> {
        self.save_unlocked(paths, set)
    }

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

fn settings_parse(bytes: &[u8]) -> bool {
    serde_json::from_slice::<serde_json::Value>(ryn_parse::bytes::without_utf8_bom(bytes))
        .is_ok_and(|value| value.is_object())
}

/// Not `settings.json` itself: a save replaces that file with a rename, and the lock of the old
/// file does not hold the new one.
fn settings_lock_path(paths: &Paths) -> PathBuf {
    paths.app_support.join("settings.lock")
}

pub(crate) struct SettingsLock {
    _threads: parking_lot::MutexGuard<'static, ()>,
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
