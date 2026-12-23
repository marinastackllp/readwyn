//! The backend calls of the Settings window.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use parking_lot::Mutex;
use ryn_api::devices::{KnownDevice, OnDeviceConnect};
use ryn_api::{
    Accent, AddedFont, ApiError, ApiResult, Appearance, AuthStart, Backend, ConnectedMacs,
    Connection, DeviceOptions, DictionaryInfo, Job, JobId, Library3dSettings, LibraryId,
    LibraryInfo, LibraryStats, OfflineBooks, PendingChanges, ReaderSettings, ServerStatus,
    ServiceInfo,
};

use super::state::{ConfirmCall, Confirmed, Editing, NameRequest, NameSaved};

#[derive(Debug, Clone, PartialEq)]
pub struct LibrariesReply {
    pub libraries: Vec<LibraryInfo>,
    pub stats: HashMap<LibraryId, LibraryStats>,
    /// The message of each library whose figures do not read, for example a library that a
    /// newer version of the app made.
    pub stats_unread: HashMap<LibraryId, String>,
    pub jobs: Vec<Job>,
    /// The command-line program of this app on a Mac (Settings › Libraries › Command line).
    pub command_line: Option<ryn_api::CommandLine>,
    /// The folders of the command line in the App Sandbox, or the error of their load
    /// ([`super::command_line::CommandLineGroup::apply_folders_load`]). `None` outside the
    /// sandbox.
    pub command_line_folders: Option<ApiResult<Vec<std::path::PathBuf>>>,
    /// The message for each entry of the list of the libraries that does not read
    /// (`SettingsLibrariesUnread.dc.html`).
    pub unread: Vec<String>,
    /// The version of the list of libraries ([`load_libraries_version`]), or `None` if it
    /// does not read.
    pub version: Option<u64>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct EreadersReply {
    pub ereaders: Vec<KnownDevice>,
    pub options: DeviceOptions,
    pub on_connect: OnDeviceConnect,
    /// The devices that are connected now, also a device that has not synced yet.
    pub connected: Vec<ryn_api::DeviceInfo>,
    /// The backups of the e-readers on this computer (`super::backups`). An error of the
    /// list does not stop the load of the tab.
    pub backups: ApiResult<Vec<ryn_api::DeviceBackup>>,
}

/// The reply of [`load_devices`]. The last three fields are `None` while the window does
/// not show the libraries of another device.
#[derive(Debug, Clone, PartialEq)]
pub struct DevicesReply {
    pub status: Option<ServerStatus>,
    pub macs: ConnectedMacs,
    pub connection: Connection,
    pub this_mac: Option<Option<usize>>,
    pub offline: Option<OfflineBooks>,
    pub pending: Option<PendingChanges>,
}

pub fn load_connection(backend: &dyn Backend) -> ApiResult<Connection> {
    backend.connection()
}

pub fn load_library3d(backend: &dyn Backend) -> ApiResult<Library3dSettings> {
    backend.library_3d_settings()
}

/// The materials of the 3D library on this computer, for Settings › 3D library.
pub fn load_materials(backend: &dyn Backend) -> ApiResult<ryn_api::Library3dMaterials> {
    backend.library_3d_materials(None)
}

pub fn stop_materials(backend: &dyn Backend) -> ApiResult<()> {
    backend.stop_library_3d_materials_download()
}

pub fn load_reading(backend: &dyn Backend) -> ApiResult<ReaderSettings> {
    backend.reader_settings()
}

pub fn load_dictionaries(backend: &dyn Backend) -> ApiResult<Vec<DictionaryInfo>> {
    backend.dictionaries()
}

/// Reads the fonts that the reader added.
pub fn load_reader_fonts(backend: &dyn Backend) -> ApiResult<Vec<AddedFont>> {
    backend.reader_fonts()
}

/// Reads the libraries with their figures and the jobs.
pub fn load_libraries(backend: &dyn Backend) -> ApiResult<LibrariesReply> {
    // The version comes first: a change after it gives another version at the next check.
    let version = load_libraries_version(backend);
    let libraries = backend.libraries()?;
    let mut stats = HashMap::new();
    let mut stats_unread = HashMap::new();
    for LibraryInfo { id, .. } in &libraries {
        match backend.library_stats(id) {
            Ok(figures) => {
                stats.insert(id.clone(), figures);
            }
            Err(error) => {
                stats_unread.insert(id.clone(), error.message);
            }
        }
    }
    Ok(LibrariesReply {
        libraries,
        stats,
        stats_unread,
        jobs: backend.jobs().unwrap_or_default(),
        // The group is a help, not a part of the libraries: an error hides it.
        command_line: backend.command_line().unwrap_or_default(),
        command_line_folders: backend.sandboxed().then(|| backend.command_line_folders()),
        // The libraries that read show also if the messages do not load.
        unread: backend.unread_libraries().unwrap_or_default(),
        version,
    })
}

/// Reads the version of the list of libraries: it changes with the order, the names, and the
/// libraries, also if another device changes them. A server that does not answer gives
/// `None`.
pub fn load_libraries_version(backend: &dyn Backend) -> Option<u64> {
    backend.version(None).ok()
}

/// Reads the reading services of Settings › Reading services.
pub fn load_services(backend: &dyn Backend) -> ApiResult<Vec<ServiceInfo>> {
    backend.services()
}

/// Sets the order of the libraries that the user dragged in Settings › Libraries
/// ([`super::state::SettingsState::begin_move_library`]).
pub fn set_library_order(backend: &dyn Backend, libraries: &[LibraryId]) -> ApiResult<()> {
    backend.set_library_order(libraries)
}

pub fn load_jobs(backend: &dyn Backend) -> ApiResult<Vec<Job>> {
    backend.jobs()
}

pub fn load_ereaders(backend: &dyn Backend) -> ApiResult<EreadersReply> {
    Ok(EreadersReply {
        ereaders: backend.known_devices()?,
        options: backend.device_options()?,
        on_connect: backend.on_device_connect()?,
        // A device that cannot be read leaves the list of connected devices empty.
        connected: backend.detect_devices().unwrap_or_default(),
        backups: backend.device_backups(),
    })
}

/// Reads what Other devices shows. A connection to another device also reads the
/// libraries of this Mac, the offline books, and the changes that wait.
pub fn load_devices(backend: &dyn Backend) -> ApiResult<DevicesReply> {
    let connection = backend.connection()?;
    let remote = connection.is_remote();
    Ok(DevicesReply {
        status: backend.server_status().ok(),
        macs: backend.connected_macs().unwrap_or_default(),
        connection,
        this_mac: remote.then(|| backend.this_mac_libraries().map(|l| l.len()).ok()),
        offline: remote.then(|| backend.offline_storage().unwrap_or_default()),
        pending: remote.then(|| backend.pending_changes().unwrap_or_default()),
    })
}

/// Saves the name in edit: a library name, a new library, or an e-reader name.
pub fn save_name(backend: &dyn Backend, request: &NameRequest) -> ApiResult<NameSaved> {
    match &request.editing {
        Editing::Library(id) => backend
            .rename_library(id, &request.name)
            .map(|_| NameSaved::Library),
        Editing::NewLibrary => backend
            .create_library(&request.name)
            .map(|_| NameSaved::Library),
        Editing::Ereader(key) => backend
            .rename_device(key, Some(&request.name))
            .map(|()| NameSaved::Ereader),
    }
}

/// Makes the change that the user confirmed in an alert.
pub fn confirmed(backend: &dyn Backend, call: &ConfirmCall) -> ApiResult<Confirmed> {
    match call {
        ConfirmCall::RemoveDevice(id) => backend.remove_mac(id).map(|()| Confirmed::DeviceRemoved),
        ConfirmCall::RemoveReaderApp(id) => backend
            .remove_reader_app(id)
            .map(|()| Confirmed::ReaderAppRemoved),
        ConfirmCall::ForgetEreader(key) => backend
            .forget_device(key)
            .map(|()| Confirmed::EreaderForgotten),
        ConfirmCall::RemoveDictionary(name) => backend
            .remove_dictionary(name)
            .map(|()| Confirmed::DictionaryRemoved),
        ConfirmCall::RemoveVoicePack(pack) => backend
            .remove_voice_pack(pack)
            .map(|()| Confirmed::VoicesRemoved),
        ConfirmCall::DisconnectService(id) => backend
            .disconnect_service(id)
            .map(|()| Confirmed::ServiceDisconnected),
        ConfirmCall::RemoveOffline => backend
            .remove_offline_books()
            .map(|()| Confirmed::OfflineRemoved),
        ConfirmCall::RemoveMaterials => backend
            .remove_library_3d_materials()
            .map(|()| Confirmed::MaterialsRemoved),
        ConfirmCall::RemoveScriptFont(script) => backend
            .remove_script_font(*script)
            .map(|()| Confirmed::ScriptFontRemoved),
        ConfirmCall::DeleteLibrary(library) => backend
            .delete_library(library)
            .map(|()| Confirmed::LibraryDeleted),
        ConfirmCall::ResetDamagedFile(file) => backend
            .reset_damaged_file(*file)
            .map(|()| Confirmed::FileReset(*file)),
    }
}

/// An appearance that did not read at the start of the app.
struct UnreadAppearance {
    error: ApiError,
    /// The appearance that the app shows, as of its last save: the default one at first.
    shown: Appearance,
}

/// The appearance is one for the process, as the theme that shows it. `None`: the app shows
/// the stored appearance.
static UNREAD_APPEARANCE: Mutex<Option<UnreadAppearance>> = Mutex::new(None);

/// The appearance that the user stored, for the start of the app. A read that fails gives the
/// default appearance: the app shows it until its end, says the fault
/// ([`unread_appearance`]), and never stores it over the appearance of the user
/// ([`set_appearance`]).
pub fn stored_appearance(backend: &dyn Backend) -> Appearance {
    let read = backend.appearance();
    *UNREAD_APPEARANCE.lock() = read.as_ref().err().map(|error| UnreadAppearance {
        error: error.clone(),
        shown: Appearance::default(),
    });
    read.unwrap_or_default()
}

/// The error of [`stored_appearance`], if the stored appearance did not read.
pub fn unread_appearance() -> Option<ApiError> {
    UNREAD_APPEARANCE.lock().as_ref().map(|u| u.error.clone())
}

/// Stores `appearance`, the appearance that the app shows now. If the stored one did not read
/// at the start, only the values that the user changed since go over it: the app reads it
/// again first, and a read that fails again fails the save.
pub fn set_appearance(backend: &dyn Backend, appearance: Appearance) -> ApiResult<()> {
    let mut unread = UNREAD_APPEARANCE.lock();
    let Some(unread) = unread.as_mut() else {
        return backend.set_appearance(appearance);
    };
    let stored = backend.appearance()?;
    backend.set_appearance(stored.with_changes(unread.shown, appearance))?;
    unread.shown = appearance;
    Ok(())
}

/// The accent icon helper of `accent` if this computer has its icon. `program` is
/// the program of the helpers in the app. It downloads nothing, so the main thread can ask it.
/// A failure gives none: the app shows the flat icon.
pub fn accent_icon(backend: &dyn Backend, accent: Accent, program: &Path) -> Option<PathBuf> {
    backend.accent_icon(accent, program).ok().flatten()
}

/// Downloads the icon of `accent` and makes its helper. It returns when the download ends.
pub fn download_accent_icon(
    backend: &dyn Backend,
    accent: Accent,
    program: &Path,
) -> ApiResult<PathBuf> {
    backend.download_accent_icon(accent, program)
}

pub fn set_on_device_connect(backend: &dyn Backend, action: OnDeviceConnect) -> ApiResult<()> {
    backend.set_on_device_connect(action)
}

pub fn set_device_options(backend: &dyn Backend, options: DeviceOptions) -> ApiResult<()> {
    backend.set_device_options(options)
}

/// The folder of the backups of the e-readers.
pub fn device_backups_folder(backend: &dyn Backend) -> ApiResult<PathBuf> {
    backend.device_backups_folder()
}

pub fn compact(backend: &dyn Backend, library: &LibraryId) -> ApiResult<Job> {
    backend.start_compact(library)
}

pub fn stop_job(backend: &dyn Backend, job: JobId) -> ApiResult<()> {
    backend.stop_job(job)
}

/// Starts the connection of a reading service. The reply holds the service and the page
/// that the browser opens.
pub fn begin_connect(backend: &dyn Backend, service: String) -> ApiResult<(String, AuthStart)> {
    let start = backend.begin_connect(&service)?;
    Ok((service, start))
}

pub fn finish_connect(backend: &dyn Backend, service: &str) -> ApiResult<()> {
    backend.finish_connect(service)
}

pub fn set_library3d(backend: &dyn Backend, settings: &Library3dSettings) -> ApiResult<()> {
    backend.set_library_3d_settings(settings)
}

#[cfg(test)]
#[path = "actions_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "actions_unread_appearance_tests.rs"]
mod unread_appearance_tests;
