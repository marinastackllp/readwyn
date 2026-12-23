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

struct App {
    _dir: tempfile::TempDir,
    _servers: Vec<Arc<Server>>,
    client: Client,
    library: LibraryId,
    bus: VirtualBus,
    kindle: PathBuf,
    mount: PathBuf,
}

impl App {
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

#[test]
fn an_apply_after_a_refresh_that_failed_changes_no_side() {
    for (name, app) in apps() {
        let preview = app.preview();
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

#[test]
fn a_read_of_the_kindle_during_a_send_of_the_server_loses_no_sent_book() {
    use ryn_device_sync::send_to_device::WRITE_PAUSE;
    const BOOKS: [BookId; 2] = [BookId(3), BookId(7)];
    let app = App::with_background_server();
    let (at_second, second) = std::sync::mpsc::channel();
    let (go, gate) = std::sync::mpsc::channel::<()>();
    let paused = std::sync::Mutex::new((0, gate));
    let mount = app.mount.clone();
    *WRITE_PAUSE.lock() = Some(Arc::new(move |at: &Path| {
        let mut paused = paused.lock().unwrap();
        paused.0 += usize::from(at == mount);
        if at == mount && paused.0 == 2 {
            at_second.send(()).unwrap();
            let _ = paused.1.recv();
        }
    }));
    let report = std::thread::scope(|scope| {
        let go = go;
        let send = scope.spawn(|| app.client.send_to_device(&app.library, &BOOKS));
        let wait = std::time::Duration::from_secs(60);
        second.recv_timeout(wait).expect("the second book");
        app.client.sync_counts(&app.library, &app.mount).unwrap();
        app.client
            .mounted_device_books(&app.library, &app.mount)
            .unwrap();
        drop(go);
        send.join().unwrap().unwrap()
    });
    *WRITE_PAUSE.lock() = None;
    assert_eq!(report.copied, BOOKS, "{report:?}");
    for book in BOOKS {
        let files = app.client.device_files(&app.library, book).unwrap();
        let file = app.kindle.join(&files[0].path);
        assert!(file.is_file(), "{} is not on the Kindle", file.display());
    }
}
