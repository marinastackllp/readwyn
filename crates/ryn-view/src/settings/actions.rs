use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use parking_lot::Mutex;
use ryn_api::devices::{KnownDevice, OnDeviceConnect};
use ryn_api::{
    Accent, ApiError, ApiResult, Appearance, AuthStart, Backend, ConnectedMacs, Connection,
    DamagedFile, DeviceOptions, DictionaryInfo, ErrorKind, Job, JobId, Library3dSettings,
    LibraryId, LibraryInfo, LibraryStats, OfflineBooks, PendingChanges, ReaderSettings,
    ServerStatus, ServiceInfo, StoredFonts,
};

use ryn_text::text;

use crate::failure::not_done;
use crate::open_stores::{OpenStore, OpenStores, Touched};

use super::state::{ConfirmCall, Confirmed, Editing, NameRequest, NameSaved};

#[derive(Debug, Clone, PartialEq)]
pub struct LibrariesReply {
    pub libraries: Vec<LibraryInfo>,
    pub stats: HashMap<LibraryId, LibraryStats>,
    pub stats_unread: HashMap<LibraryId, String>,
    pub jobs: Option<Vec<Job>>,
    pub command_line: Option<ryn_api::CommandLine>,
    pub command_line_folders: Option<ApiResult<Vec<std::path::PathBuf>>>,
    pub unread: Vec<String>,
    pub version: Option<u64>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct EreadersReply {
    pub ereaders: ApiResult<Vec<KnownDevice>>,
    pub connected: Vec<ryn_api::DeviceInfo>,
    pub backups: ApiResult<Vec<ryn_api::DeviceBackup>>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EreaderOptionsReply {
    pub options: DeviceOptions,
    pub on_connect: OnDeviceConnect,
}

#[derive(Debug, Clone, PartialEq)]
pub struct DevicesReply {
    pub status: Option<ServerStatus>,
    pub macs: ConnectedMacs,
    pub connection: ApiResult<Connection>,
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

pub fn load_reader_fonts(backend: &dyn Backend) -> ApiResult<StoredFonts> {
    backend.reader_fonts()
}

pub fn load_libraries(backend: &dyn Backend) -> ApiResult<LibrariesReply> {
    // Read the version first: a change during the load then gives another version at the next
    // check.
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
        jobs: backend.jobs().ok(),
        command_line: backend.command_line().unwrap_or_default(),
        command_line_folders: backend.sandboxed().then(|| backend.command_line_folders()),
        unread: backend.unread_libraries().unwrap_or_default(),
        version,
    })
}

pub fn load_libraries_version(backend: &dyn Backend) -> Option<u64> {
    backend.version(None).ok()
}

pub fn load_services(backend: &dyn Backend) -> ApiResult<Vec<ServiceInfo>> {
    backend.services()
}

pub fn set_library_order(backend: &dyn Backend, libraries: &[LibraryId]) -> ApiResult<()> {
    backend.set_library_order(libraries)
}

pub fn load_jobs(backend: &dyn Backend) -> ApiResult<Option<Vec<Job>>> {
    match backend.jobs() {
        Err(error) if error.kind == ErrorKind::Network => Ok(None),
        jobs => jobs.map(Some),
    }
}

pub fn load_ereaders(backend: &dyn Backend) -> EreadersReply {
    EreadersReply {
        ereaders: backend.known_devices(),
        connected: backend.detect_devices().unwrap_or_default(),
        backups: backend.device_backups(),
    }
}

/// Not in [`load_ereaders`]: the list of the e-readers can wait for another computer, or fail.
pub fn load_ereader_options(backend: &dyn Backend) -> ApiResult<EreaderOptionsReply> {
    Ok(EreaderOptionsReply {
        options: backend.device_options()?,
        on_connect: backend.on_device_connect()?,
    })
}

pub fn load_devices(backend: &dyn Backend) -> DevicesReply {
    let connection = backend.connection();
    let remote = connection.as_ref().is_ok_and(Connection::is_remote);
    DevicesReply {
        status: load_server_status(backend),
        macs: backend.connected_macs().unwrap_or_default(),
        connection,
        this_mac: remote.then(|| backend.this_mac_libraries().map(|l| l.len()).ok()),
        offline: remote.then(|| backend.offline_storage().unwrap_or_default()),
        pending: remote.then(|| backend.pending_changes().unwrap_or_default()),
    }
}

pub fn load_server_status(backend: &dyn Backend) -> Option<ServerStatus> {
    backend.server_status().ok()
}

pub fn save_name(backend: &dyn Backend, request: &NameRequest) -> ApiResult<NameSaved> {
    match &request.editing {
        Editing::Library(id) => backend
            .rename_library(id, &request.name)
            .map(|_| NameSaved::Library)
            .map_err(not_done(|reason| {
                ryn_text::text!("settings-libraries-name-not-saved", reason = reason)
            })),
        Editing::NewLibrary => backend
            .create_library(&request.name)
            .map(|_| NameSaved::Library)
            .map_err(not_done(|reason| {
                ryn_text::text!("settings-libraries-not-created", reason = reason)
            })),
        Editing::Ereader(key) => backend
            .rename_device(key, Some(&request.name))
            .map(|()| NameSaved::Ereader)
            .map_err(not_done(|reason| {
                ryn_text::text!("sync-device-name-not-saved", reason = reason)
            })),
    }
}

pub fn begin_save_name(
    stores: &OpenStores,
    request: NameRequest,
) -> OpenStore<ApiResult<ApiResult<NameSaved>>> {
    let touched = match &request.editing {
        Editing::Library(_) | Editing::NewLibrary => Touched::library_names(),
        Editing::Ereader(key) => Touched::device_name(key),
    };
    stores.begin_change(touched, move |backend| Ok(save_name(backend, &request)))
}

pub fn begin_confirmed(stores: &OpenStores, call: ConfirmCall) -> OpenStore<ApiResult<Confirmed>> {
    let touched = match &call {
        ConfirmCall::RemoveDevice(_) | ConfirmCall::RemoveReaderApp(_) => Touched::server(),
        ConfirmCall::ForgetEreader(key) => Touched::forgotten_device(key),
        ConfirmCall::DisconnectService(id) => Touched::service(id),
        ConfirmCall::RemoveMaterials => Touched::materials(),
        ConfirmCall::RemoveScriptFont(script) => Touched::script_font(*script),
        ConfirmCall::DeleteLibrary(_) => Touched::library_names(),
        ConfirmCall::ResetDamagedFile(DamagedFile::FolderAccess) => Touched::folder_access(),
        ConfirmCall::ResetDamagedFile(_) => Touched::server(),
        ConfirmCall::RemoveDictionary(_)
        | ConfirmCall::RemoveVoicePack(_)
        | ConfirmCall::RemoveOffline => Touched::default(),
    };
    stores.begin_change(touched, move |backend| {
        confirmed(backend, &call).map_err(not_done(|reason| not_confirmed_text(&call, reason)))
    })
}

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

fn not_confirmed_text(call: &ConfirmCall, reason: &str) -> String {
    match call {
        ConfirmCall::RemoveDevice(_) => text!("settings-devices-not-removed", reason = reason),
        ConfirmCall::RemoveReaderApp(_) => {
            text!("settings-reader-apps-not-removed", reason = reason)
        }
        ConfirmCall::ForgetEreader(_) => text!("settings-ereaders-not-forgotten", reason = reason),
        ConfirmCall::RemoveDictionary(_) => {
            text!("settings-reading-dictionary-not-removed", reason = reason)
        }
        ConfirmCall::RemoveVoicePack(_) => text!("listen-voices-not-removed", reason = reason),
        ConfirmCall::DisconnectService(_) => {
            text!("sync-service-not-disconnected", reason = reason)
        }
        ConfirmCall::RemoveOffline => {
            text!("settings-devices-offline-not-removed", reason = reason)
        }
        ConfirmCall::RemoveMaterials => text!("settings-library3d-not-removed", reason = reason),
        ConfirmCall::RemoveScriptFont(_) => text!("reader-font-not-removed", reason = reason),
        ConfirmCall::DeleteLibrary(_) => text!("settings-libraries-not-deleted", reason = reason),
        ConfirmCall::ResetDamagedFile(_) => text!("settings-file-not-reset", reason = reason),
    }
}

struct UnreadAppearance {
    error: ApiError,
    shown: Appearance,
}

/// Each app has its own: tests start more than one app in a process.
#[derive(Clone, Default)]
pub struct AppearanceStore(Arc<Mutex<Option<UnreadAppearance>>>);

impl AppearanceStore {
    pub fn read(&self, backend: &dyn Backend) -> Appearance {
        let read = backend.appearance();
        *self.0.lock() = read.as_ref().err().map(|error| UnreadAppearance {
            error: error.clone(),
            shown: Appearance::default(),
        });
        read.unwrap_or_default()
    }

    pub fn read_error(&self) -> Option<ApiError> {
        self.0.lock().as_ref().map(|u| u.error.clone())
    }

    /// If the stored appearance did not read at the start, only the values that the user changed
    /// since go over it.
    pub fn set(&self, backend: &dyn Backend, appearance: Appearance) -> ApiResult<()> {
        let mut unread = self.0.lock();
        let Some(unread) = unread.as_mut() else {
            return backend.set_appearance(appearance);
        };
        let stored = backend.appearance()?;
        backend.set_appearance(stored.with_changes(unread.shown, appearance))?;
        unread.shown = appearance;
        Ok(())
    }
}

/// Downloads nothing, so the main thread can call it.
pub fn accent_icon(backend: &dyn Backend, accent: Accent, program: &Path) -> Option<PathBuf> {
    backend.accent_icon(accent, program).ok().flatten()
}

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

pub fn device_backups_folder(backend: &dyn Backend) -> ApiResult<PathBuf> {
    backend.device_backups_folder()
}

pub fn compact(backend: &dyn Backend, library: &LibraryId) -> ApiResult<Job> {
    backend.start_compact(library)
}

pub fn stop_job(backend: &dyn Backend, job: JobId) -> ApiResult<()> {
    backend.stop_job(job)
}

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
