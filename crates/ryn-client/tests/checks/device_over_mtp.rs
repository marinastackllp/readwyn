//! An MTP Kindle of this computer whose library another process holds: the background server
//! of this computer, or Readwyn on another computer. The app holds the session with the
//! Kindle, and the server changes the mirror or a copy of it.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use ryn_api::calls::*;
use ryn_api::{BookId, Level, LibraryId, SyncChoices, SyncDirection, SyncPreview};
use ryn_client::{Client, Host, Identity, NoAgent};
use ryn_core::config::Paths;
use ryn_core::{Core, MemorySecrets, Services};
use ryn_fixtures::mtp::{self as fixtures, Band};
use ryn_mtp::testing::{VirtualBus, VirtualDevice};
use ryn_server::{LibraryLock, Server, ServerConfig};
use ryn_store::StepClock;

const DUNE: BookId = BookId(1);
/// The place of the Kindle on the bus.
const PLACE: u64 = 1;

fn clock() -> Arc<StepClock> {
    StepClock::at(1_800_000_000_000, 1000)
}

fn core(paths: &Paths) -> Arc<Core> {
    let services = Services {
        clock: clock(),
        secrets: Arc::new(MemorySecrets::default()),
        http: Arc::new(ryn_http::FakeHttp::new()),
        metadata_sources: Vec::new(),
        sync_services: Vec::new(),
        dictionaries: ryn_dict::Dictionaries::default(),
        speaker: Arc::new(ryn_speech::Silent),
    };
    Arc::new(Core::new(paths.clone(), services).unwrap())
}

/// The folders of a computer with Readwyn server on, and the server that holds its libraries.
fn computer(home: &Path, name: &str) -> (Paths, Arc<Server>) {
    let mut paths = Paths::for_home(home);
    paths.mount_roots = vec![home.join("Volumes")];
    ServerConfig {
        enabled: true,
        port: 0,
        ..ServerConfig::default()
    }
    .save(&paths.app_support)
    .unwrap();
    let lock = LibraryLock::try_take(&paths.app_support).unwrap().unwrap();
    let server = Server::with_lock(core(&paths), clock(), lock, name.to_owned()).unwrap();
    server.start().unwrap();
    (paths, server)
}

fn client(core: Arc<Core>, host: Host, name: &str) -> Client {
    let identity = Identity {
        mac_id: core.device_id().to_owned(),
        mac_name: name.to_owned(),
    };
    let secrets = Arc::new(MemorySecrets::default());
    Client::new(core, host, identity, secrets, Arc::new(NoAgent))
}

/// The app with the Kindle.
struct App {
    _dir: tempfile::TempDir,
    _servers: Vec<Arc<Server>>,
    client: Client,
    library: LibraryId,
    bus: VirtualBus,
    /// The storage of the Kindle.
    kindle: PathBuf,
    /// The mirror of the Kindle.
    mount: PathBuf,
}

impl App {
    /// The background server of this computer holds the library.
    fn with_background_server() -> App {
        let dir = tempfile::tempdir().unwrap();
        let (paths, server) = computer(&dir.path().join("home"), "Mac A");
        let core = core(&paths);
        let identity = Identity {
            mac_id: core.device_id().to_owned(),
            mac_name: "Mac A".into(),
        };
        let wired = ryn_client::running_server(&core, &identity).expect("the server runs");
        let client = client(core, Host::Socket(wired), "Mac A");
        let library = import(&client, &paths);
        App::plug(dir, vec![server], client, library)
    }

    /// Readwyn on another computer holds the library.
    fn with_another_computer() -> App {
        let dir = tempfile::tempdir().unwrap();
        let (paths_a, server_a) = computer(&dir.path().join("a"), "Mac A");
        let (_, server_b) = computer(&dir.path().join("b"), "Mac B");
        let host = |server: &Arc<Server>| Host::InProcess(server.clone());
        let a = client(server_a.core().clone(), host(&server_a), "Mac A");
        let b = client(server_b.core().clone(), host(&server_b), "Mac B");
        let library = import(&a, &paths_a);
        let code = a.new_pairing_code(Level::Admin).unwrap();
        b.connect_to(&server_a.tcp_address().unwrap().to_string())
            .unwrap();
        b.pair_with_code(&code.code).unwrap();
        App::plug(dir, vec![server_a, server_b], b, library)
    }

    fn plug(
        dir: tempfile::TempDir,
        servers: Vec<Arc<Server>>,
        client: Client,
        library: LibraryId,
    ) -> App {
        let kindle = dir.path().join("kindle");
        fixtures::write_device(Band::Kindle5_17_1, &kindle).unwrap();
        let bus = VirtualBus::new();
        client.local().use_mtp_bus(Arc::new(bus.clone()));
        let mut app = App {
            _dir: dir,
            _servers: servers,
            client,
            library,
            bus,
            kindle,
            mount: PathBuf::new(),
        };
        app.mount = app.connect();
        app
    }

    /// Connects the Kindle, and gives its mirror.
    fn connect(&self) -> PathBuf {
        let kindle = VirtualDevice::new(ryn_mtp::KINDLE, PLACE, "Kindle", self.kindle.clone());
        self.bus.plug(kindle);
        let found = self.client.detect_devices().unwrap();
        assert_eq!(found.len(), 1, "{found:?}");
        found[0].mount_point.clone()
    }

    fn preview(&self) -> SyncPreview {
        self.client
            .preview_device_sync(&self.library, &self.mount, SyncDirection::FromDevice)
            .unwrap()
    }

    fn apply(&self, preview: &SyncPreview) -> ryn_api::ApiResult<ryn_api::SyncReport> {
        let choices = SyncChoices {
            merge: true,
            unchecked: Vec::new(),
        };
        self.client
            .apply_device_sync(&self.library, preview.id, &choices)
    }
}

fn import(client: &Client, paths: &Paths) -> LibraryId {
    ryn_fixtures::calibre::write_standard_library(&paths.home.join("Calibre Library"));
    client.import_calibre(None).unwrap().library.id
}

fn apps() -> [(&'static str, App); 2] {
    [
        ("the background server", App::with_background_server()),
        ("another computer", App::with_another_computer()),
    ]
}

/// A refresh of the mirror that failed after the review: the apply brings the mirror to the
/// state of the Kindle first, and while that fails, neither side changes.
#[test]
fn an_apply_after_a_refresh_that_failed_changes_no_side() {
    for (name, app) in apps() {
        let preview = app.preview();
        // A file at the place of the folder of the reading state of Dune: the files of the
        // folder cannot come into the mirror.
        let sdr = app.mount.join("documents/Dune - Frank Herbert.sdr");
        std::fs::remove_dir_all(&sdr).unwrap();
        std::fs::write(&sdr, b"x").unwrap();
        let counts = app.client.sync_counts(&app.library, &app.mount);
        assert!(counts.is_err(), "{name}: {counts:?}");

        let highlights = || app.client.book(&app.library, DUNE).unwrap().annotations;
        let before = highlights();
        let applied = app.apply(&preview);
        assert!(
            app.kindle.join(fixtures::DUNE_ANNOTATIONS).is_file(),
            "{name}: the Kindle lost its highlights: {applied:?}"
        );
        assert!(applied.is_err(), "{name}: {applied:?}");
        assert_eq!(highlights(), before, "{name}: {applied:?}");

        std::fs::remove_file(&sdr).unwrap();
        app.apply(&preview).unwrap();
        assert_ne!(highlights(), before, "{name}");
    }
}

/// "Remove from device" of a book whose Kindle leaves, or is busy, before the file goes: the
/// server keeps the record of the book, so a second removal finds it.
#[test]
fn a_removal_that_the_kindle_does_not_take_keeps_the_record_of_the_book() {
    use ryn_mtp::MtpError;
    for fault in [MtpError::Gone, MtpError::Busy] {
        for (name, app) in apps() {
            app.apply(&app.preview()).unwrap();
            let files = || app.client.device_files(&app.library, DUNE).unwrap();
            let remove = || {
                app.client
                    .remove_from_device(&app.library, DUNE, &app.mount)
            };
            assert_eq!(files().len(), 1, "{name}, {fault:?}");
            let book = app.kindle.join(fixtures::DUNE_PATH);

            let leaves = fault == MtpError::Gone;
            if leaves {
                app.bus.unplug_at_next_write(PLACE);
            } else {
                app.bus.fail_next_delete(PLACE, fault.clone());
            }
            let error = remove().unwrap_err();
            assert_eq!(error.message, fault.message("Kindle"), "{name}");
            assert!(book.is_file(), "{name}, {fault:?}");

            let found = app.client.detect_devices().unwrap();
            assert_eq!(found.is_empty(), leaves, "{name}, {fault:?}: {found:?}");
            if leaves {
                assert_eq!(app.connect(), app.mount, "{name}");
            }
            assert_eq!(files().len(), 1, "{name}, {fault:?}: the copy is gone");
            remove().unwrap();
            assert!(!book.exists(), "{name}, {fault:?}");
            assert!(files().is_empty(), "{name}, {fault:?}");
            let error = remove().unwrap_err();
            assert_eq!(
                error.kind,
                ryn_api::ErrorKind::NotFound,
                "{name}: {error:?}"
            );
        }
    }
}
