//! The business logic. [`Core`] implements the area traits of [`ryn_api::Backend`], the API
//! that the UI calls. The UI never calls storage, sync-service, device, or importer code
//! directly.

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
    EditReport, ErrorKind, Facets, FetchReport, Filter, Format, HighlightChange, ImportReport,
    LibraryId, LibraryInfo, MetadataLookup, NewHighlight, ReaderBook, ReaderSettings,
    ReadingPosition, ReadingStatus, RenderChapter, SendReport, ServiceChange, ServiceInfo,
    ServiceKey, ServiceProgressSent, ServiceSyncPreview, ServiceSyncReport, SyncChoices,
    SyncDirection, SyncPreview, SyncReport, WordCountReport,
};
use ryn_covers::MAX_COVER_FILE;
use ryn_store::{Clock, Event, Store};

use ryn_assets::accent_icons;
/// The folders of the App Sandbox: `ryn_platform::access` at its old path.
pub mod access {
    pub(crate) use ryn_platform::access::user_home;
    pub use ryn_platform::access::{
        Bookmarks, FolderAccess, Opened, SystemBookmarks, no_access_message, open_in_this_process,
        refused_by_the_sandbox, sandboxed,
    };
}
/// The better covers of a selection of books: `ryn_details::better_covers` at its old path.
mod better_covers {
    pub(crate) use ryn_details::better_covers::found_folder;
}
mod calls;
/// The pages of the OPDS catalogue: `ryn_library_list::catalogue` at its old path.
pub mod catalogue {
    pub use ryn_library_list::catalogue::CatalogueNames;
}
use ryn_reading::comics;
/// The command-line program on the `PATH` of a Mac: `ryn_platform::command_line` at its old
/// path.
mod command_line {
    pub(crate) use ryn_platform::command_line::{install, status};
}
pub mod config;
/// The cover thumbnails of the library grid: `ryn_covers` at its old path.
pub mod covers {
    pub(crate) use ryn_covers::{BOOK, KnownThumbs, add_thumbnails, checked_image, sweep};
    pub use ryn_covers::{GRID, checked_thumbnail};
}
/// The panic hook and the crash reports: `ryn_platform::crash` at its old path.
pub mod crash {
    pub use ryn_platform::crash::{About, install, main_image};
    pub(crate) use ryn_platform::crash::{dismiss, finish_dismissal, pending};
}
/// The edit of the details of a book: `ryn_details::details` at its old path.
mod details {
    pub(crate) use ryn_details::details::{
        book_file_cover, edit_events, edit_events_with_cover, store_cover,
    };
}
use ryn_device_sync::{device_import, device_sync};
/// The e-readers of this computer: `ryn_device_sync::devices` at its old path.
pub mod devices {
    pub use ryn_device_sync::devices::SYNCED_FILES;
}
/// The eject of the volume of a device: `ryn_device_sync::eject` at its old path.
mod eject {
    pub(crate) use ryn_device_sync::eject::system_eject;
}
use ryn_device_sync::ereader;
use ryn_host::fault_probe;
/// Library health: `ryn_health` at its old path.
mod health {
    pub(crate) use ryn_health::KnownHealth;
}
mod hosts;
mod jobs;
pub use ryn_host::kept_json;
/// The language of the app on this computer: `ryn_platform::languages` at its old path.
pub mod languages {
    pub(crate) use ryn_platform::languages::{close_offer, set, setting};
    pub use ryn_platform::languages::{decide, use_in_process};
}
pub mod libraries;
pub use ryn_listening as listening;
use ryn_spines::library3d;
mod many;
use ryn_device_sync::mtp;
/// A book file from the desktop: `ryn_reading::open_file` at its old path.
mod open_file {
    pub(crate) use ryn_reading::open_file::{name_of, sweep_opened_files};
}
use ryn_reading::page_starts;
mod queued;
/// The error of a book file that does not read: the message of its fault, else the error of
/// the reader (`docs/storage.md`, "A book file that the disk cannot read").
pub use reader::format_error as book_file_error;
use ryn_assets::reader_fonts;
use ryn_reading::reader;
/// The events of the reading data: `ryn_host::reading` at its old path.
pub mod reading {
    pub use ryn_host::reading::{MAX_REVIEW, MAX_SHELF_NAME};
    pub(crate) use ryn_host::reading::{
        app_status_events, check_review, check_shelf_name, has_newer_place, page_number,
        progress_events, rating_events, review_events, shelf_change, shelf_events,
        shelf_events_with, spoiler_events,
    };
}
/// The time read in the reader: `ryn_reading::reading_time` at its old path.
pub mod reading_time {
    pub use ryn_reading::reading_time::{SessionOwner, average_reader_seconds};
}
/// The fonts of the scripts (`ryn_assets::script_fonts`) at their old path.
pub mod script_fonts {
    pub use ryn_assets::script_fonts::ready;
    pub(crate) use ryn_assets::script_fonts::{choose, faces_in, table};
}
use ryn_secrets as secrets;
/// The grouped list and the page of a series: `ryn_api::series` at its old path.
pub mod series {
    pub(crate) use ryn_api::series::group_rows;
    pub use ryn_api::series::{group_kept_rows, groups, page};
}
use ryn_library_list::smart;
mod speech;
/// The spine images of the 3D library: `ryn_spines::spines` at its old path.
pub mod spines {
    pub(crate) use ryn_spines::spines::{
        blob_file_spine, book_file_spine, checked_spine, edit_events, file_has_spine,
        library_3d_cover, library_3d_spines, spine_event, spine_of_files,
    };
    pub use ryn_spines::spines::{ground_image, printed_image};
}
/// Reading stats and year in review: `ryn_stats` at its old path.
pub mod stats {
    pub(crate) use ryn_stats::StatsFields;
    /// The time zones of the statistics: `ryn_host::zone` at its old path.
    pub mod zone {
        pub use ryn_host::zone::local_zone_name;
    }
}
/// The calls of the reading services of `SyncCalls` (`ryn_sync_services::calls`).
mod sync {
    pub(crate) use ryn_sync_services::calls::{
        begin_connect, disconnect_service, finish_connect, import_goodreads,
        preview_goodreads_import, preview_service_sync, remove_service_key, send_service_progress,
        services, set_service_key, sync_service,
    };
}
/// The check for a new version on Linux: `ryn_platform::updates` at its old path.
pub mod updates {
    pub(crate) use ryn_platform::updates::dismiss;
    pub use ryn_platform::updates::{LATEST_URL, ServerVersion, VERSION, build};
}

use config::{Paths, Registry, folder_name};
use hosts::load_developer_keys;
pub(crate) use ryn_host::store::{LibrarySlot, StoreLock, lock_store, store_error};
pub use ryn_host::store::{call_not_run, libraries_closed};
pub use ryn_reading::open_file::MAX_OPENED_FILE;
pub use secrets::{FileSecrets, MemorySecrets, SecretStore, system_secrets};

/// The services that the core uses. Tests replace each one with a fake.
pub struct Services {
    pub clock: Arc<dyn Clock>,
    pub secrets: Arc<dyn SecretStore>,
    pub http: Arc<dyn ryn_http::HttpClient>,
    /// Metadata sources in order of preference.
    pub metadata_sources: Vec<Arc<dyn ryn_metadata::MetadataSource>>,
    /// Reading services. Goodreads is the first implementation.
    pub sync_services: Vec<Arc<dyn ryn_sync::SyncService>>,
    /// The dictionaries of the reader's lookup and of My Words, in the order of the code.
    /// The user's order comes first (`docs/reading/dictionaries.md`). Without one, a lookup finds
    /// nothing.
    pub dictionaries: ryn_dict::Dictionaries,
    pub speaker: Arc<dyn ryn_speech::Speaker>,
}

pub use ryn_sync_services::default_sync_services;

/// Open Library first, then Google Books.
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
    /// True once this process saw the cache root: at the start, or when a store opened. A
    /// cache root that was never there is no folder that is gone (`refine_store_error`).
    cache_root_seen: std::sync::atomic::AtomicBool,
    device: String,
    /// The owner of the server. Every change that the core writes belongs to the owner.
    owner: String,
    /// In the App Sandbox: the folders that the user selected (`access`).
    access: Option<access::FolderAccess>,
    registry: Arc<Mutex<Registry>>,
    /// The imports and compactions since the core started.
    jobs: jobs::Jobs,
    /// The slot of the store of each library that a call used since the last close. A call
    /// holds the lock of `stores` only to find, add, or take a slot. It never holds it while
    /// a store opens or closes: the open of one library does not stop the calls of another
    /// library ([`Core::store`]).
    stores: Mutex<HashMap<LibraryId, Arc<LibrarySlot>>>,
    /// True while this process does not hold the libraries: it gave them to another
    /// process ([`Core::release_libraries`]). The core then opens no library. Changed under
    /// the lock of `stores`, and [`Core::store`] checks it under that lock before it takes a
    /// slot. The release then closes each slot of the map: it waits for an open that runs,
    /// and that open keeps no store.
    released: std::sync::atomic::AtomicBool,
    /// Runs in the open of a store, just before its log replays, for the tests of the locks.
    #[cfg(test)]
    open_pause: Mutex<Option<OpenPause>>,
    /// The state of the accounts and of the developer keys (`ryn_sync_services::SyncFields`).
    sync_fields: ryn_sync_services::SyncFields,
    /// The state of the open books of the readers (`ryn_reading::ReadingFields`).
    reading_fields: ryn_reading::ReadingFields,
    /// The state of "Add books" and of the conversion checks (`ryn_add::AddFields`).
    add_fields: ryn_add::AddFields,
    /// The cover thumbnails known to exist, so a list does not check each file.
    known_thumbs: covers::KnownThumbs,
    /// The state of the stats, while the libraries do not change (`ryn_stats::StatsFields`).
    stats_fields: stats::StatsFields,
    /// The state of the library list (`ryn_library_list::LibraryListFields`).
    library_list_fields: ryn_library_list::LibraryListFields,
    /// The state of My Words and of the downloads of the dictionaries.
    words_fields: ryn_words::WordsFields,
    /// The speech of a looked-up term, with the speaker of the services.
    speech: ryn_speech::Speech,
    /// Listening, the downloads of voices, and the audiobooks (`listening`).
    listening: listening::Listening,
    /// The state of the downloads of the assets (`ryn_assets::AssetsFields`).
    assets_fields: ryn_assets::AssetsFields,
    /// The state of the e-reader area (`ryn_device_sync::DeviceSyncFields`).
    device_sync_fields: ryn_device_sync::DeviceSyncFields,
    /// The state of the runs of "Find better covers" and "Fetch missing details"
    /// (`ryn_details::DetailsFields`).
    details_fields: ryn_details::DetailsFields,
    /// The state of the spines (`ryn_spines::SpinesFields`).
    spines_fields: ryn_spines::SpinesFields,
    /// The last count of Library health of each library.
    known_health: health::KnownHealth,
    /// The sends of queued changes of other Macs, one at a time (`queued`).
    queue_marks: queued::QueueMarks,
}

/// The pause of the tests in the open of a store (`Core::open_pause`).
#[cfg(test)]
type OpenPause = Arc<dyn Fn(&LibraryId) + Send + Sync>;

/// Reads a cover image file that the user chose. Only a regular file of at most
/// [`MAX_COVER_FILE`] bytes: a folder, a device, or a pipe is refused.
fn read_cover_file(path: &std::path::Path) -> ApiResult<Vec<u8>> {
    read_image_file(path, "cover")
}

/// Reads an image file that the user chose as `what` (`cover` or `spine`), as
/// [`read_cover_file`] does. The spine image has the limit of a cover.
pub(crate) fn read_image_file(path: &std::path::Path, what: &str) -> ApiResult<Vec<u8>> {
    use std::io::Read;
    let not_a_file = || ApiError::invalid(text!("core-image-not-image", what = what));
    // A check before the open: the open of a pipe waits for a writer.
    if !fs::metadata(path)
        .map_err(|e| image_file_error(path, e))?
        .is_file()
    {
        return Err(not_a_file());
    }
    // The open does not wait if the path became a pipe after the check (`ryn_api::fs_open`);
    // a regular file reads as usual.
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
    // The file can grow after the check: read one byte more than the limit to see it.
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

/// The refusal of an image file that does not open or read: the message names the file
/// under the clean text rule (`open_file::name_of`). The error of the system names the
/// path as it is, with its line breaks, its characters that set the direction, and its
/// terminal escapes (`docs/security.md`, "Clean text"). A fault of the computer, for example
/// a disk error, gives the message of the fault (`docs/storage.md`, "Faults of the
/// computer"), as the open of a book file does (`open_file::open_regular`).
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
    /// The core with the real services: the system clock, the keychain of the system, HTTP, and
    /// the standard folders under `home`. The Goodreads developer key comes from
    /// `config.json`; without it Goodreads uses a placeholder.
    pub fn production(home: &std::path::Path) -> ApiResult<Core> {
        Core::production_with_secrets(home, system_secrets(&Paths::for_home(home)))
    }

    /// The core with the real services and the secrets of `secrets`. The headless server
    /// of a Linux machine without a display keeps its secrets in a file (`FileSecrets`).
    pub fn production_with_secrets(
        home: &std::path::Path,
        secrets: Arc<dyn SecretStore>,
    ) -> ApiResult<Core> {
        let mut paths = Paths::for_home(home);
        // In the App Sandbox, `home` is the container; calibre is in the real home.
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
        Core::new(
            paths,
            Services {
                clock: Arc::new(ryn_store::SystemClock),
                secrets,
                http: http.clone(),
                metadata_sources: default_metadata_sources(
                    http.clone(),
                    config.google_books_api_key,
                ),
                // Goodreads allows one request a second (`ryn_sync::GOODREADS_PACE`).
                sync_services: default_sync_services(
                    Arc::new(ryn_http::Paced::new(http, ryn_sync::GOODREADS_PACE)),
                    key,
                ),
                dictionaries,
                speaker: ryn_speech::system(),
            },
        )
    }

    pub fn new(paths: Paths, services: Services) -> ApiResult<Core> {
        #[cfg(test)]
        ryn_test_rules::deadlock::start();
        // The temporary files of a step that stopped (a power loss, a kill) go before the app
        // reads its files (`docs/storage.md`, "Faults of the computer"). A library sweeps
        // its own folder when it opens.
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
        // A removal of the 3D materials, of a voice pack, of the font of a script, or of a
        // failed backup that stopped after its rename (`ryn_api::fs_temp::remove_folder`),
        // and the staging folder of a backup whose process stopped
        // (`ryn_device::backups::new_staging_folder`).
        for folder in [
            paths.app_support.clone(),
            paths.app_support.join("kobo-backups"),
            paths.voices_folder(),
            paths.script_fonts_folder(),
            paths.accent_icons_folder(),
        ] {
            ryn_api::fs_temp::sweep_folders(&folder);
        }
        // A write of the `ready` marker of a voice pack that stopped (`listening`).
        listening::sweep_packs(&paths.voices_folder());
        // A write of the Info.plist of an accent icon helper that stopped (`accent_icons`).
        accent_icons::sweep(&paths.accent_icons_folder());
        // A copy of a book file from the desktop whose write stopped (`open_file`).
        open_file::sweep_opened_files(&paths.cache_root);
        listening::sweep_removed(&paths.audiobooks_folder());
        // The copies and the covers of an import from an e-reader (`device_import`).
        ryn_api::fs_temp::sweep_folders(&paths.cache_root.join(device_import::STAGING_FOLDER));
        // A dismissal of crash reports whose removal stopped (`crash::finish_dismissal`).
        crash::finish_dismissal(&paths.crash_reports_folder());
        // A sync to an e-reader that stopped in the middle goes back before the app reads
        // the e-reader (`docs/devices/kindle.md`, "A sync that stops").
        device_sync::finish_stopped_writes_at_start(&paths);
        ryn_host::settings_upgrade::upgrade_settings(&paths);
        let device = config::device_id(&paths)?;
        let owner = config::owner_id(&paths)?;
        let registry = Registry::load(&paths)?;
        config::sweep_orphan_caches(&paths, &registry);
        let cache_root_there = paths.cache_root.is_dir();
        let speech = ryn_speech::Speech::new(services.speaker.clone());
        let access = access::sandboxed().then(|| {
            access::FolderAccess::new(
                paths.app_support.join("access.json"),
                Arc::new(access::SystemBookmarks),
            )
        });
        let unread_keys = load_developer_keys(&services);
        let mtp = ryn_mtp::Devices::new(paths.app_support.join(mtp::MIRRORS_FOLDER));
        let core = Core {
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
            sync_fields: ryn_sync_services::SyncFields::new(unread_keys),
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
        Ok(core)
    }

    pub fn paths(&self) -> &Paths {
        &self.paths
    }

    /// Runs the core as in the App Sandbox with `bookmarks`, or outside it with `None`.
    pub fn set_sandbox(&mut self, bookmarks: Option<Arc<dyn access::Bookmarks>>) {
        self.access = bookmarks.map(|bookmarks| {
            access::FolderAccess::new(self.paths.app_support.join("access.json"), bookmarks)
        });
    }

    /// In the App Sandbox: opens each remembered bookmark that holds `path`, with the access
    /// of its feature (`FolderAccess::open`). True outside the sandbox, and if the process has
    /// access.
    pub(crate) fn open_access(&self, path: &std::path::Path) -> bool {
        self.access.as_ref().is_none_or(|access| access.open(path))
    }

    pub fn owner(&self) -> &str {
        &self.owner
    }

    /// The ID of this Mac: the ID of its server.
    pub fn device_id(&self) -> &str {
        &self.device
    }

    /// The secrets of this Mac: the Keychain, the Secret Service, or `secrets.json`. The
    /// server keeps its key there (`docs/storage.md`, "Keychain items").
    pub fn secrets(&self) -> &Arc<dyn SecretStore> {
        &self.services.secrets
    }

    /// Closes every open library, My Words, and the open book. The next call opens them
    /// again. Each running job stops first, and the call waits until its thread ends: a
    /// job keeps its own store of a library, and a second writer of the log of that
    /// library would give the same sequence numbers to other records (`docs/engine/server.md`,
    /// "Which process holds the libraries"). A job that the user did not stop goes on in
    /// the process that takes the libraries next ([`Core::continue_handed_jobs`]). A call
    /// that took a store before and locks it after gets [`libraries_closed`], and the
    /// close waits until a call that holds a store ends. An open of a store that runs
    /// ends first, and its call gets [`libraries_closed`].
    pub fn close_all(&self) {
        self.close_libraries(false);
    }

    /// Ends every open reading session and writes its time, closes everything as
    /// [`Core::close_all`] does, and opens no library until the process takes the
    /// libraries again ([`Core::hold_libraries`]): another process holds them now, for
    /// example the background server. A call of a library, of My Words, or
    /// of the list of libraries that changes it gets [`libraries_closed`] meanwhile, so
    /// the core never writes next to the process that holds the libraries.
    pub fn release_libraries(&self) {
        self.close_libraries(true);
    }

    /// The process holds the libraries, at its start or again: the core opens them again
    /// (`Server::with_lock`), and the imports that did not end go
    /// (`undo_unfinished_imports` of `ryn_add::import_marks`).
    pub fn hold_libraries(&self) {
        {
            let _stores = self.stores.lock();
            self.released
                .store(false, std::sync::atomic::Ordering::SeqCst);
        }
        // No other process holds the libraries now: an import with the mark of a process
        // that stopped is undone (`undo_unfinished_imports` of `ryn_add::import_marks`).
        self.as_add().undo_unfinished_imports();
    }

    fn close_libraries(&self, release: bool) {
        self.stop_all_jobs_and_wait();
        if release {
            // The time of the open readings goes into the libraries before they go: a
            // paired Mac whose connection the release ended, and the window.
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
        // The slots close after the lock of `stores` drops: a close waits for an open that
        // runs and for a call that holds a store, and the calls of other libraries go on.
        for slot in open.values() {
            slot.close();
        }
        self.words_fields.close();
        self.reading_fields.empty_reader();
    }

    /// Fails with [`libraries_closed`] while another process holds the libraries.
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

    /// The store of a library, opened at its first use. The open holds only the lock of
    /// the slot of the library (`LibrarySlot`), not the lock of `stores`: a call of the same
    /// library waits for the open and gets the same store, and a call of another library
    /// does not wait. An open that fails leaves the slot empty, and the next call tries
    /// again. A close that comes during the open makes the open fail with
    /// [`libraries_closed`], and the store that it opened goes.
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
                // A close or a delete took the slot out of the map after this call found
                // it. The next round finds the released flag, the missing library, or a new
                // slot.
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

    /// Opens the store of a library: the log replays into the cache. [`Core::store`] calls
    /// it under the lock of the slot of the library.
    fn open_store(&self, id: &LibraryId, info: &LibraryInfo) -> ApiResult<Store> {
        // A library whose folder is gone (a disk that left, a folder that the user moved)
        // does not open as an empty library (`docs/storage.md`, "Faults of the computer").
        if !info.data_folder.is_dir() {
            return Err(ryn_api::fault::Fault::FolderGone.error());
        }
        // A library of a newer version does not open: this version would skip the records
        // that it does not know (`docs/storage.md`, "Design: append-only log and SQLite
        // cache").
        libraries::check_library_format(&info.data_folder)?;
        // The cache root is a cache: the core makes it before the open, so that a cache
        // root that goes away during the open is a folder that is gone
        // (`refine_store_error`).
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
            .map_err(|e| self.refine_store_error(id, &info.data_folder, store_error(e)))?;
        // The open made the cache root if it was missing.
        self.cache_root_seen
            .store(true, std::sync::atomic::Ordering::Relaxed);
        // The temporary files of a step that stopped, in the blobs, the comic cache, and the
        // thumbnails, go on a thread of their own: in a library of 10,000 books these
        // folders hold more than 40,000 files, and their lists took 230 ms of the first
        // open in the VM (`docs/storage.md`, "The first read of a library"). A sweep
        // removes only the files of a process that stopped, so it can run beside the calls
        // of the library.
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
            // First the index of the thumbnails, which the first list needs, while the
            // first list reads the cache.
            known_thumbs.load(&thumbs);
            // The sweep is no work that the user waits for: it gives way to the calls of
            // the library.
            ryn_tts::narrator::background_priority();
            blobs.sweep();
            comics::sweep(&cache_root, &library);
            covers::sweep(&cache_root, &library);
        };
        // Without a thread, the files stay until the next open, and the first list reads
        // the index of the thumbnails itself: no fault.
        let _ = std::thread::Builder::new()
            .name("readwyn-sweep".to_owned())
            .spawn(sweep);
        // A compaction that the open finished gets its time in the list of libraries.
        if let Some(at) = store.take_finished_compaction() {
            crate::jobs::note_compaction(&self.registry, &self.paths, id, at)?;
            // The time is recorded: the commit file goes. If it stays, the next open
            // records the time again, and nothing else.
            let _ = store.end_compaction();
        }
        Ok(store)
    }

    /// Runs `f` with the store of a library. Calls on one library run one at a time.
    pub(crate) fn with_store<T>(
        &self,
        id: &LibraryId,
        f: impl FnOnce(&mut Store) -> ApiResult<T>,
    ) -> ApiResult<T> {
        ryn_host::with_store(self, id, f)
    }

    /// The error of a library step, with the fault that a probe of the library folder and
    /// the cache folder finds if the words of `error` do not tell it (`fault_probe`).
    fn refine_store_error(
        &self,
        id: &LibraryId,
        data_folder: &std::path::Path,
        error: ApiError,
    ) -> ApiError {
        let cache = self.paths.cache_file(id);
        let cache_folder = cache.parent().unwrap_or(data_folder);
        // The open of a store makes the cache folder of the library: a cache folder that is
        // not there yet is no folder that is gone. The probe then takes the cache root, if
        // this process saw it: a cache root that was there and is gone is a fault, but a
        // cache root that was never there (the open makes it) is not.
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
            // Another window or another copy of the app can remove the book that this one shows.
            .ok_or_else(|| ApiError::not_found(text!("core-book-gone")))?;
        detail.page_count_estimated = detail.page_count.is_some()
            && detail.word_count.map(ryn_formats::estimate_pages) == detail.page_count;
        // The section of the 3D library (`docs/library/3d.md`, "Genres").
        detail.section.automatic = ryn_library3d::automatic_genre(&detail.genres, &detail.tags);
        // The calibre importer keeps the calibre book ID and the calibre UUID. A book that
        // got another ID (an import into a library that had books) keeps its calibre ID in
        // an extra field.
        if detail.extra.contains_key(ryn_importer::CALIBRE_UUID) {
            let calibre = detail
                .extra
                .get(ryn_importer::CALIBRE_ID)
                .and_then(|id| id.parse().ok())
                .unwrap_or(book.0);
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

    /// Makes a new library. With `importing`, its identity file has the mark of an import
    /// that has not ended (`config::LibraryFile::importing`).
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

    /// Makes a new library with the name that `name_of` gives from the list of libraries.
    /// `name_of` runs under the lock of the list, as the creation does: two calls at once
    /// never choose the same free name.
    pub(crate) fn create_library_with(
        &self,
        importing: bool,
        name_of: impl FnOnce(&Registry) -> ApiResult<String>,
    ) -> ApiResult<LibraryInfo> {
        // The list of libraries belongs to the process that holds them.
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
        // The app folder is there since the start; a write never makes it again
        // (`docs/storage.md`, "Faults of the computer"): only the folder of the libraries and
        // the new library folder are made.
        config::make_folder(&self.paths.libraries_root)?;
        // The new folder gets its identity file under a temporary name with the ID of this
        // process, then its own name in one rename. A second copy of the app that starts
        // meanwhile keeps a folder of a process that runs: it never takes the new folder for
        // a library whose creation stopped (`undo_unfinished_imports` of `ryn-add`).
        let making = self
            .paths
            .libraries_root
            .join(ryn_api::fs_temp::temporary_name("library"));
        if let Err(error) = config::make_folder(&making) {
            // A folder that the call made before the sync of the folder above failed is new
            // and empty: it goes.
            let _ = fs::remove_dir(&making);
            return Err(error);
        }
        // The mark of an import goes in before the library is registered: a stop between the
        // two leaves a folder that the next start can tell from a library of the user.
        if let Err(error) = config::write_library_file(&making, &id, importing) {
            // The folder is new and holds nothing of the user: it goes.
            let _ = fs::remove_dir_all(&making);
            return Err(error);
        }
        // The rename never replaces an entry, and it tries again while another program
        // holds a file of the folder for a short time (`ryn_api::fs_retry::rename_new`). A
        // folder that another process made at the name meanwhile gives the next free name.
        loop {
            match ryn_api::fs_retry::rename_new(&making, &data_folder) {
                Ok(()) => break,
                Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists && n < 1000 => {
                    // The next name that no library of the list has.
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
            // The folder is new and holds nothing of the user: it goes, so a retry gets its
            // name.
            let _ = fs::remove_dir_all(&data_folder);
            return Err(config::io_error(&self.paths.libraries_root, error));
        }
        let info = LibraryInfo {
            id,
            name: name.to_owned(),
            data_folder,
        };
        registry.libraries.push(info.clone());
        registry.save(&self.paths)?;
        Ok(info)
    }

    fn device(&self) -> ApiResult<ereader::Ereader> {
        self.device_sync()
            .ereaders()
            .into_iter()
            .next()
            .ok_or_else(|| ApiError::new(ErrorKind::NotConnected, text!("core-no-device")))
    }

    /// The name of a metadata source or a reading service, by its ID: "Open Library" for
    /// `openlibrary`. An unknown ID is its own name.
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

    /// The names that the book screen shows for the sources of a book's details, and the
    /// time left at the reading speed of the library.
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
