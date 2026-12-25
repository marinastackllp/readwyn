//! The business logic.

#![cfg_attr(not(test), warn(clippy::unwrap_used))]

use ryn_text::text;
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use parking_lot::Mutex;
use ryn_api::calls::*;
use ryn_api::{
    AddReport, Annotation, ApiError, ApiResult, AuthStart, BookDetail, BookEdit, BookId, BookQuery,
    BookRow, CompactReport, CoverImage, CoverSource, DeviceContents, DeviceInfo, DeviceOptions,
    EditReport, Facets, FetchReport, Filter, HighlightChange, ImportReport, LibraryId, LibraryInfo,
    MetadataLookup, NewHighlight, ReaderBook, ReaderSettings, ReadingPosition, ReadingStatus,
    RenderChapter, SendReport, ServiceChange, ServiceInfo, ServiceKey, ServiceProgressSent,
    ServiceSyncPreview, ServiceSyncReport, SyncChoices, SyncDirection, SyncPreview, SyncReport,
    WordCountReport,
};
use ryn_covers::MAX_COVER_FILE;
use ryn_store::{Clock, Event, Store};

use ryn_assets::accent_icons;
pub mod access {
    pub(crate) use ryn_platform::access::user_home;
    pub use ryn_platform::access::{
        Bookmarks, FolderAccess, Opened, SystemBookmarks, no_access_message, open_in_this_process,
        refused_by_the_sandbox, sandboxed,
    };
}
pub mod better_covers {
    pub use ryn_details::better_covers::found_folder;
}
mod calls;
pub mod catalogue {
    pub use ryn_library_list::catalogue::CatalogueNames;
}
use ryn_reading::comics;
mod command_line {
    pub(crate) use ryn_platform::command_line::{install, status};
}
pub mod config;
pub mod covers {
    pub(crate) use ryn_covers::{BOOK, KnownThumbs, add_thumbnails, checked_image, sweep};
    pub use ryn_covers::{GRID, checked_thumbnail};
}
pub mod crash {
    pub use ryn_platform::crash::{About, install, main_image};
    pub(crate) use ryn_platform::crash::{dismiss, finish_dismissal, pending};
}
mod details {
    pub(crate) use ryn_details::details::{
        book_file_cover, edit_events, edit_events_with_cover, fetch_event, store_cover,
    };
}
use ryn_device_sync::{device_import, device_sync};
pub mod devices {
    pub use ryn_device_sync::{devices::SYNCED_FILES, ereader::Ereader};
}
mod eject {
    pub(crate) use ryn_device_sync::eject::system_eject;
}
use ryn_host::fault_probe;
mod health {
    pub(crate) use ryn_health::KnownHealth;
}
mod hosts;
mod jobs;
pub use ryn_host::kept_json;
pub mod languages {
    pub(crate) use ryn_platform::languages::{close_offer, set, setting};
    pub use ryn_platform::languages::{decide, use_in_process};
}
pub mod libraries;
pub use ryn_listening as listening;
use ryn_spines::library3d;
mod many;
use ryn_device_sync::mtp;
mod open_file {
    pub(crate) use ryn_reading::open_file::{name_of, sweep_opened_files};
}
use ryn_reading::page_starts;
mod queued;
pub use reader::format_error as book_file_error;
use ryn_assets::reader_fonts;
use ryn_reading::reader;
pub mod reading {
    pub use ryn_host::reading::{MAX_REVIEW, MAX_SHELF_NAME, page_number};
    pub(crate) use ryn_host::reading::{
        app_rating_events, app_status_events, check_review, check_shelf_name, review_events,
        set_app_status, set_progress, shelf_change, shelf_events, shelf_events_with,
        spoiler_events,
    };
}
pub mod reading_time {
    pub use ryn_reading::reading_time::{SessionOwner, average_reader_seconds};
}
pub mod script_fonts {
    pub use ryn_assets::script_fonts::ready;
    pub(crate) use ryn_assets::script_fonts::{choose, faces_in, table};
}
use ryn_secrets as secrets;
pub mod series {
    pub(crate) use ryn_api::series::group_rows;
    pub use ryn_api::series::{group_kept_rows, groups, page};
}
use ryn_library_list::smart;
mod speech;
pub mod spines {
    pub(crate) use ryn_spines::spines::{
        blob_file_spine, book_file_spine, checked_spine, edit_events, file_has_spine,
        library_3d_cover, library_3d_spines, spine_event, spine_of_files,
    };
    pub use ryn_spines::spines::{ground_image, printed_image};
}
pub mod stats {
    pub(crate) use ryn_stats::StatsFields;
    pub mod zone {
        pub use ryn_host::zone::local_zone_name;
    }
}
mod sync {
    pub(crate) use ryn_sync_services::calls::{
        begin_connect, disconnect_service, finish_connect, import_goodreads,
        preview_goodreads_import, preview_service_sync, remove_service_key, send_service_progress,
        services, set_service_key, sync_service,
    };
}
pub mod updates {
    pub(crate) use ryn_platform::updates::dismiss;
    pub use ryn_platform::updates::{LATEST_URL, ServerVersion, VERSION, build};
}

use config::{Paths, Registry, folder_name};
pub(crate) use ryn_host::store::{LibrarySlot, StoreLock, lock_store, open_error, store_error};
pub use ryn_host::store::{call_not_run, libraries_closed};
pub use ryn_reading::open_file::MAX_OPENED_FILE;
pub use secrets::{
    FileSecrets, MemorySecrets, SecretStore, never_reads, refused_item, system_secrets,
};

pub struct Services {
    pub clock: Arc<dyn Clock>,
    pub secrets: Arc<dyn SecretStore>,
    pub http: Arc<dyn ryn_http::HttpClient>,
    /// In order of preference.
    pub metadata_sources: Vec<Arc<dyn ryn_metadata::MetadataSource>>,
    pub sync_services: Vec<Arc<dyn ryn_sync::SyncService>>,
    pub dictionaries: ryn_dict::Dictionaries,
    pub speaker: Arc<dyn ryn_speech::Speaker>,
}

pub use ryn_sync_services::default_sync_services;

pub fn default_metadata_sources(
    http: Arc<dyn ryn_http::HttpClient>,
    google_books_api_key: Option<String>,
) -> Vec<Arc<dyn ryn_metadata::MetadataSource>> {
    vec![
        Arc::new(ryn_metadata::OpenLibrarySource::new(http.clone())),
        Arc::new(ryn_metadata::GoogleBooksSource::new(
            http,
            google_books_api_key,
        )),
    ]
}

pub struct Core {
    paths: Paths,
    services: Services,
    cache_root_seen: std::sync::atomic::AtomicBool,
    device: String,
    owner: String,
    access: Option<access::FolderAccess>,
    registry: Arc<Mutex<Registry>>,
    jobs: jobs::Jobs,
    stores: Mutex<HashMap<LibraryId, Arc<LibrarySlot>>>,
    /// Change and check it under the lock of `stores`.
    released: std::sync::atomic::AtomicBool,
    #[cfg(test)]
    open_pause: Mutex<Option<OpenPause>>,
    sync_fields: ryn_sync_services::SyncFields,
    reading_fields: ryn_reading::ReadingFields,
    add_fields: ryn_add::AddFields,
    known_thumbs: covers::KnownThumbs,
    stats_fields: stats::StatsFields,
    library_list_fields: ryn_library_list::LibraryListFields,
    words_fields: ryn_words::WordsFields,
    speech: ryn_speech::Speech,
    listening: listening::Listening,
    assets_fields: ryn_assets::AssetsFields,
    device_sync_fields: ryn_device_sync::DeviceSyncFields,
    details_fields: ryn_details::DetailsFields,
    spines_fields: ryn_spines::SpinesFields,
    known_health: health::KnownHealth,
    queue_marks: queued::QueueMarks,
}

#[cfg(test)]
type OpenPause = Arc<dyn Fn(&LibraryId) + Send + Sync>;

fn read_cover_file(path: &std::path::Path) -> ApiResult<Vec<u8>> {
    read_image_file(path, "cover")
}

pub(crate) fn read_image_file(path: &std::path::Path, what: &str) -> ApiResult<Vec<u8>> {
    use std::io::Read;
    let not_a_file = || ApiError::invalid(text!("core-image-not-image", what = what));
    if !fs::metadata(path)
        .map_err(|e| image_file_error(path, e))?
        .is_file()
    {
        return Err(not_a_file());
    }
    // The path can become a pipe after the check, and the open of a pipe waits for a writer.
    let file = ryn_api::fs_open::read_no_wait(path).map_err(|e| image_file_error(path, e))?;
    let metadata = file.metadata().map_err(|e| image_file_error(path, e))?;
    if !metadata.is_file() {
        return Err(not_a_file());
    }
    if metadata.len() > MAX_COVER_FILE {
        return Err(ApiError::invalid(text!(
            "core-image-too-large",
            what = what,
            size = MAX_COVER_FILE >> 20
        )));
    }
    let mut bytes = Vec::with_capacity(metadata.len() as usize);
    // The file can grow after the check.
    file.take(MAX_COVER_FILE + 1)
        .read_to_end(&mut bytes)
        .map_err(|e| image_file_error(path, e))?;
    if bytes.len() as u64 > MAX_COVER_FILE {
        return Err(ApiError::invalid(text!(
            "core-image-too-large",
            what = what,
            size = MAX_COVER_FILE >> 20
        )));
    }
    Ok(bytes)
}

fn image_file_error(path: &Path, error: std::io::Error) -> ApiError {
    let name = open_file::name_of(path);
    match error.kind() {
        std::io::ErrorKind::NotFound => {
            ApiError::not_found(text!("core-open-gone", name = name.as_str()))
        }
        std::io::ErrorKind::PermissionDenied => {
            ApiError::invalid(text!("core-open-no-access", name = name.as_str()))
        }
        _ => match ryn_api::fault::Fault::of_io(path, &error) {
            Some(fault) => fault.error(),
            None => {
                log::warn!("a file does not read: {}: {error}", path.display());
                ApiError::invalid(text!("core-open-cannot-read", name = name.as_str()))
            }
        },
    }
}

impl Core {
    pub fn production(home: &std::path::Path) -> ApiResult<Core> {
        let paths = Paths::for_home(home);
        let secrets = system_secrets(&paths);
        Core::production_with_secrets(paths, secrets)
    }

    pub fn production_with_secrets(
        mut paths: Paths,
        secrets: Arc<dyn SecretStore>,
    ) -> ApiResult<Core> {
        // In the App Sandbox, `paths.home` is the container; calibre is in the real home.
        if access::sandboxed()
            && let Some(user) = access::user_home()
        {
            paths.home = user;
        }
        let config = config::AppConfig::load(&paths);
        let http: Arc<dyn ryn_http::HttpClient> = Arc::new(ryn_http::UreqClient::default());
        let key = match (config.goodreads_key, config.goodreads_secret) {
            (Some(key), Some(secret)) => ryn_sync::DeveloperKey { key, secret },
            _ => ryn_sync::DeveloperKey::placeholder(),
        };
        let dictionaries = ryn_dict::with_downloads(&paths.dictionaries_folder());
        let mut core = Core::new(
            paths,
            Services {
                clock: Arc::new(ryn_store::SystemClock),
                secrets,
                http: http.clone(),
                metadata_sources: default_metadata_sources(
                    http.clone(),
                    config.google_books_api_key,
                ),
                sync_services: default_sync_services(
                    Arc::new(ryn_http::Paced::new(http, ryn_sync::GOODREADS_PACE)),
                    key,
                ),
                dictionaries,
                speaker: ryn_speech::system(),
            },
        )?;
        core.sync_fields.config_fault = config.fault;
        Ok(core)
    }

    pub fn new(paths: Paths, services: Services) -> ApiResult<Core> {
        #[cfg(test)]
        ryn_test_rules::deadlock::start();
        for folder in [
            paths.app_support.clone(),
            paths.crash_reports_folder(),
            paths.fonts_dir(),
            paths.cache_root.clone(),
            better_covers::found_folder(&paths.cache_root),
            paths.spine_images(),
        ] {
            ryn_api::fs_temp::sweep(&folder);
        }
        for folder in [
            paths.app_support.clone(),
            paths.app_support.join("kobo-backups"),
            paths.voices_folder(),
            paths.script_fonts_folder(),
            paths.accent_icons_folder(),
        ] {
            ryn_api::fs_temp::sweep_folders(&folder);
        }
        listening::sweep_packs(&paths.voices_folder());
        accent_icons::sweep(&paths.accent_icons_folder());
        open_file::sweep_opened_files(&paths.cache_root);
        listening::sweep_removed(&paths.audiobooks_folder());
        ryn_api::fs_temp::sweep_folders(&paths.cache_root.join(device_import::STAGING_FOLDER));
        crash::finish_dismissal(&paths.crash_reports_folder());
        device_sync::finish_stopped_writes_at_start(&paths);
        ryn_host::settings_upgrade::upgrade_settings(&paths);
        let device = config::device_id(&paths)?;
        let owner = config::owner_id(&paths)?;
        let registry = Registry::load(&paths)?;
        config::sweep_orphan_caches(&paths, &registry);
        let cache_root_there = paths.cache_root.is_dir();
        let sync_fields = ryn_sync_services::SyncFields::new(&services.sync_services);
        let speech = ryn_speech::Speech::new(services.speaker.clone());
        let access = access::sandboxed().then(|| {
            access::FolderAccess::new(
                paths.app_support.join("access.json"),
                Arc::new(access::SystemBookmarks),
            )
        });
        let mtp = ryn_mtp::Devices::new(paths.app_support.join(mtp::MIRRORS_FOLDER));
        let mut core = Core {
            paths,
            services,
            access,
            device,
            owner,
            registry: Arc::new(Mutex::new(registry)),
            jobs: jobs::Jobs::default(),
            stores: Mutex::new(HashMap::new()),
            released: std::sync::atomic::AtomicBool::new(false),
            #[cfg(test)]
            open_pause: Mutex::new(None),
            sync_fields,
            reading_fields: ryn_reading::ReadingFields::default(),
            add_fields: ryn_add::AddFields::default(),
            known_thumbs: covers::KnownThumbs::default(),
            stats_fields: stats::StatsFields::default(),
            cache_root_seen: std::sync::atomic::AtomicBool::new(cache_root_there),
            library_list_fields: ryn_library_list::LibraryListFields::default(),
            words_fields: ryn_words::WordsFields::default(),
            speech,
            listening: listening::Listening::default(),
            assets_fields: ryn_assets::AssetsFields::default(),
            device_sync_fields: ryn_device_sync::DeviceSyncFields::new(
                mtp,
                Arc::new(eject::system_eject),
            ),
            details_fields: ryn_details::DetailsFields::default(),
            spines_fields: ryn_spines::SpinesFields::default(),
            known_health: health::KnownHealth::default(),
            queue_marks: queued::QueueMarks::default(),
        };
        core.jobs.ids = ryn_host::jobs::JobIds::new(core.paths.last_job_file());
        core.jobs.ended = Arc::new(ryn_host::ended_jobs::EndedJobs::new(
            core.paths.ended_jobs_file(),
            core.services.clock.clone(),
        ));
        Ok(core)
    }

    pub fn paths(&self) -> &Paths {
        &self.paths
    }

    pub fn set_sandbox(&mut self, bookmarks: Option<Arc<dyn access::Bookmarks>>) {
        self.access = bookmarks.map(|bookmarks| {
            access::FolderAccess::new(self.paths.app_support.join("access.json"), bookmarks)
        });
    }

    pub(crate) fn open_access(&self, path: &std::path::Path) -> bool {
        self.access.as_ref().is_none_or(|access| access.open(path))
    }

    pub fn owner(&self) -> &str {
        &self.owner
    }

    pub fn device_id(&self) -> &str {
        &self.device
    }

    pub fn secrets(&self) -> &Arc<dyn SecretStore> {
        &self.services.secrets
    }

    /// Waits until each job ends: a job keeps its own store, and a second writer of the log would
    /// give the same sequence numbers to other records.
    pub fn close_all(&self) {
        self.close_libraries(false);
    }

    pub fn release_libraries(&self) {
        self.close_libraries(true);
    }

    pub fn hold_libraries(&self) {
        {
            let _stores = self.stores.lock();
            self.released
                .store(false, std::sync::atomic::Ordering::SeqCst);
        }
        ryn_sync_services::read_saved_keys_again(self);
        self.as_add().undo_unfinished_imports();
    }

    fn close_libraries(&self, release: bool) {
        self.stop_all_jobs_and_wait();
        if release {
            // Before the release, so that the time of the open readings still goes into the
            // libraries.
            self.as_reading().end_all_sessions();
        }
        let open = {
            let mut stores = self.stores.lock();
            if release {
                self.released
                    .store(true, std::sync::atomic::Ordering::SeqCst);
            }
            std::mem::take(&mut *stores)
        };
        for slot in open.values() {
            slot.close();
        }
        self.words_fields.close();
        self.reading_fields.empty_reader();
    }

    pub(crate) fn refuse_if_released(&self) -> ApiResult<()> {
        if self.released.load(std::sync::atomic::Ordering::SeqCst) {
            Err(libraries_closed())
        } else {
            Ok(())
        }
    }

    fn library(&self, id: &LibraryId) -> ApiResult<LibraryInfo> {
        self.registry.lock().get(id).cloned()
    }

    fn store(&self, id: &LibraryId) -> ApiResult<Arc<StoreLock>> {
        loop {
            let info = self.library(id)?;
            let slot = {
                let mut stores = self.stores.lock();
                self.refuse_if_released()?;
                stores
                    .entry(id.clone())
                    .or_insert_with(|| Arc::new(LibrarySlot::new()))
                    .clone()
            };
            let mut held = slot.store.lock();
            if slot.is_closed() {
                continue;
            }
            if let Some(store) = held.as_ref() {
                return Ok(store.clone());
            }
            let store = Arc::new(StoreLock::new(self.open_store(id, &info)?));
            if slot.is_closed() {
                return Err(libraries_closed());
            }
            *held = Some(store.clone());
            return Ok(store);
        }
    }

    fn open_store(&self, id: &LibraryId, info: &LibraryInfo) -> ApiResult<Store> {
        if !info.data_folder.is_dir() {
            return Err(ryn_api::fault::Fault::FolderGone.error());
        }
        ryn_host::library_file::check_library_format(&info.data_folder)?;
        // Before the open: a cache root that goes away during the open is then a folder that is
        // gone (`refine_store_error`).
        let _ = std::fs::create_dir_all(&self.paths.cache_root);
        if self.paths.cache_root.is_dir() {
            self.cache_root_seen
                .store(true, std::sync::atomic::Ordering::Relaxed);
        }
        #[cfg(test)]
        {
            let pause = self.open_pause.lock().clone();
            if let Some(pause) = pause {
                pause(id);
            }
        }
        let mut store = ryn_host::store::upgrade(&self.paths, id, &info.data_folder)
            .and_then(|()| {
                Store::open(
                    &info.data_folder,
                    &self.paths.cache_file(id),
                    self.services.clock.clone(),
                    &self.owner,
                )
            })
            .map_err(|e| self.refine_store_error(id, &info.data_folder, open_error(e)))?;
        self.cache_root_seen
            .store(true, std::sync::atomic::Ordering::Relaxed);
        // On its own thread: in a library of 10,000 books, the lists of these folders took 230 ms
        // of the first open. A sweep removes only the files of a process that stopped, so it can
        // run beside the calls.
        let (blobs, cache_root, library) = (
            store.blobs().clone(),
            self.paths.cache_root.clone(),
            id.clone(),
        );
        let (known_thumbs, thumbs) = (
            self.known_thumbs.clone(),
            self.paths.cover_thumbs(id, covers::GRID),
        );
        let sweep = move || {
            // First, because the first list needs this index.
            known_thumbs.load(&thumbs);
            ryn_tts::narrator::background_priority();
            blobs.sweep();
            comics::sweep(&cache_root, &library);
            covers::sweep(&cache_root, &library);
        };
        let _ = std::thread::Builder::new()
            .name("readwyn-sweep".to_owned())
            .spawn(sweep);
        if let Some(at) = store.take_finished_compaction() {
            crate::jobs::note_compaction(&self.registry, &self.paths, id, at)?;
            // If the commit file stays, the next open only records the time again.
            let _ = store.end_compaction();
        }
        Ok(store)
    }

    pub(crate) fn with_store<T>(
        &self,
        id: &LibraryId,
        f: impl FnOnce(&mut Store) -> ApiResult<T>,
    ) -> ApiResult<T> {
        ryn_host::with_store(self, id, f)
    }

    fn refine_store_error(
        &self,
        id: &LibraryId,
        data_folder: &std::path::Path,
        error: ApiError,
    ) -> ApiError {
        let cache = self.paths.cache_file(id);
        let cache_folder = cache.parent().unwrap_or(data_folder);
        // The open makes the cache folder and the cache root, so a missing one is no fault. Only a
        // cache root that this process saw can be gone.
        let seen = self
            .cache_root_seen
            .load(std::sync::atomic::Ordering::Relaxed);
        let folders: &[&std::path::Path] = if cache_folder.is_dir() {
            &[data_folder, cache_folder]
        } else if seen {
            &[data_folder, self.paths.cache_root.as_path()]
        } else {
            &[data_folder]
        };
        let files = ryn_store::cache::cache_files(&cache);
        let files: Vec<&std::path::Path> = files.iter().map(std::path::PathBuf::as_path).collect();
        fault_probe::refine_with_files(error, folders, &files)
    }

    fn detail(store: &Store, book: BookId) -> ApiResult<BookDetail> {
        let mut detail = store
            .cache()
            .book(book, store.blobs())
            .map_err(store_error)?
            .ok_or_else(|| ApiError::not_found(text!("core-book-gone")))?;
        detail.section.automatic = ryn_library3d::automatic_genre(&detail.genres, &detail.tags);
        // An import gives a book another ID if the library had books or the calibre ID is out of
        // range, and keeps its calibre ID in an extra field.
        if detail.extra.contains_key(ryn_importer::CALIBRE_UUID) {
            let calibre = detail
                .extra
                .get(ryn_importer::CALIBRE_ID)
                .and_then(|id| id.parse().ok())
                .unwrap_or(book.0 as i64);
            detail.origin = ryn_api::BookOrigin::Calibre { book: calibre };
        }
        for annotation in &mut detail.annotations {
            annotation.page = annotation
                .location
                .as_ref()
                .map(|l| reading::page_number(l, detail.page_count));
        }
        Ok(detail)
    }

    pub(crate) fn create_library_marked(
        &self,
        name: &str,
        importing: bool,
    ) -> ApiResult<LibraryInfo> {
        let name = name.trim();
        if name.is_empty() {
            // Not UI text: an error for developers: the app asks for a name first.
            return Err(ApiError::invalid("a library needs a name"));
        }
        self.create_library_with(importing, |registry| {
            libraries::check_name_free(registry, name, None)?;
            Ok(name.to_owned())
        })
    }

    pub(crate) fn create_library_with(
        &self,
        importing: bool,
        name_of: impl FnOnce(&Registry) -> ApiResult<String>,
    ) -> ApiResult<LibraryInfo> {
        self.refuse_if_released()?;
        let mut registry = self.registry.lock();
        let name = name_of(&registry)?;
        let name = name.as_str();
        let base = folder_name(name);
        let mut data_folder = self.paths.libraries_root.join(&base);
        let mut n = 2;
        while data_folder.exists()
            || registry
                .libraries
                .iter()
                .any(|l| l.data_folder == data_folder)
        {
            data_folder = self.paths.libraries_root.join(format!("{base} {n}"));
            n += 1;
        }
        let id = LibraryId(uuid::Uuid::new_v4().simple().to_string());
        config::make_folder(&self.paths.libraries_root)?;
        // A temporary name with the ID of this process, then one rename: a second copy of the app
        // that starts meanwhile must not take the folder for a library whose creation stopped
        // (`undo_unfinished_imports`).
        let making = self
            .paths
            .libraries_root
            .join(ryn_api::fs_temp::temporary_name("library"));
        if let Err(error) = config::make_folder(&making) {
            let _ = fs::remove_dir(&making);
            return Err(error);
        }
        if let Err(error) = config::write_library_file(&making, &id, importing) {
            let _ = fs::remove_dir_all(&making);
            return Err(error);
        }
        loop {
            match ryn_api::fs_retry::rename_new(&making, &data_folder) {
                Ok(()) => break,
                Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists && n < 1000 => {
                    loop {
                        data_folder = self.paths.libraries_root.join(format!("{base} {n}"));
                        n += 1;
                        if !registry
                            .libraries
                            .iter()
                            .any(|l| l.data_folder == data_folder)
                        {
                            break;
                        }
                    }
                }
                Err(error) => {
                    let _ = fs::remove_dir_all(&making);
                    return Err(config::io_error(&data_folder, error));
                }
            }
        }
        if let Err(error) = ryn_api::fs_temp::sync_folder_checked(&self.paths.libraries_root) {
            let _ = fs::remove_dir_all(&data_folder);
            return Err(config::io_error(&self.paths.libraries_root, error));
        }
        let info = LibraryInfo {
            id,
            name: name.to_owned(),
            data_folder,
        };
        let saved = registry.change(&self.paths, |list| list.libraries.push(info.clone()));
        if let Err(error) = saved {
            // A save can fail after it replaced the file.
            if Registry::load(&self.paths).is_ok_and(|list| list.get(&info.id).is_err()) {
                let _ = fs::remove_dir_all(&info.data_folder);
            }
            return Err(error);
        }
        Ok(info)
    }

    pub(crate) fn source_name(&self, id: &str) -> String {
        self.services
            .metadata_sources
            .iter()
            .find(|s| s.id() == id)
            .map(|s| s.name())
            .or_else(|| {
                self.services
                    .sync_services
                    .iter()
                    .find(|s| s.id() == id)
                    .map(|s| s.name())
            })
            .map_or_else(|| id.to_owned(), str::to_owned)
    }

    fn complete_detail(&self, library: &LibraryId, detail: &mut BookDetail) -> ApiResult<()> {
        if let Some(fetched) = &mut detail.metadata_fetched {
            fetched.sources = fetched
                .sources
                .iter()
                .map(|s| self.source_name(s))
                .collect();
        }
        for review in &mut detail.service_reviews {
            review.name = self.source_name(&review.service);
        }
        if comics::comic_file(detail).is_some() {
            let position = self.with_store(library, |store| {
                store
                    .cache()
                    .reading_position(detail.row.id)
                    .map_err(store_error)
            })?;
            detail.comic = self
                .as_reading()
                .comic_facts(library, detail, position.as_ref());
        }
        detail.time_left_seconds = if detail.row.formats.iter().any(|f| f.is_comic()) {
            ryn_api::reading_time::comic_time_left(detail, self.as_reading().comic_speed(library)?)
        } else {
            ryn_api::reading_time::book_time_left(detail, self.as_reading().reading_speed(library)?)
        };
        Ok(())
    }
}

#[cfg(test)]
#[path = "lib_store_poison_tests.rs"]
mod store_poison_tests;

#[cfg(test)]
#[path = "lib_store_error_probe_tests.rs"]
mod store_error_probe_tests;

#[cfg(test)]
#[path = "lib_image_file_errors_tests.rs"]
mod image_file_errors_tests;

#[cfg(test)]
#[path = "lib_open_while_another_replays_tests.rs"]
mod open_while_another_replays_tests;
