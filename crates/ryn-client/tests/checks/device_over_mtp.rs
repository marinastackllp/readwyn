use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::mpsc::channel;

use ryn_api::calls::*;
use ryn_api::{
    ApiResult, BookId, ErrorKind, Level, LibraryId, SyncDirection, SyncPreview, SyncReport,
};
use ryn_client::Client;
use ryn_fixtures::mtp::{self as fixtures, Band};
use ryn_mtp::MtpError;
use ryn_mtp::testing::{VirtualBus, VirtualDevice};

use crate::ereader_books::every_change;
use crate::one_computer::WAIT;
use crate::two_computers::{Computer, small_book};

const PLACE: u64 = 1;

struct App {
    holder: Computer,
    _here: Option<Computer>,
    client: Arc<Client>,
    library: LibraryId,
    dune: BookId,
    bus: VirtualBus,
    kindle: PathBuf,
    mount: PathBuf,
}

impl App {
    fn beside_the_background_server() -> App {
        let computer = Computer::new();
        let client = Arc::new(computer.client_beside_the_server());
        App::plug(computer, None, client)
    }

    fn with_another_computer() -> App {
        let (holder, here) = (Computer::new(), Computer::new());
        here.pair_with(&holder, Level::Reading);
        let client = here.client.clone();
        App::plug(holder, Some(here), client)
    }

    fn plug(holder: Computer, here: Option<Computer>, client: Arc<Client>) -> App {
        let mut spec = fixtures::dune().spec;
        spec.cover = None;
        let (library, dune) = holder.library_with(&spec);
        let kindle = holder.paths().home.join("kindle");
        fixtures::write_device(Band::Kindle5_17_1, &kindle).unwrap();
        let bus = VirtualBus::new();
        client.local().use_mtp_bus(Arc::new(bus.clone()));
        let mut app = App {
            holder,
            _here: here,
            client,
            library,
            dune,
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
        let from_device = SyncDirection::FromDevice;
        let preview = self
            .client
            .preview_device_sync(&self.library, &self.mount, from_device);
        preview.unwrap()
    }

    fn apply(&self, preview: &SyncPreview) -> ApiResult<SyncReport> {
        self.client
            .apply_device_sync(&self.library, preview.id, &every_change())
    }

    fn paths_of(&self, book: BookId) -> Vec<String> {
        let files = self.client.device_files(&self.library, book).unwrap();
        files.into_iter().map(|file| file.path).collect()
    }
}

fn an_apply_after_a_refresh_that_failed_changes_no_side(app: &App) {
    let preview = app.preview();
    let sdr = app.mount.join("documents/Dune - Frank Herbert.sdr");
    std::fs::remove_dir_all(&sdr).unwrap();
    std::fs::write(&sdr, b"x").unwrap();
    let counts = app.client.sync_counts(&app.library, &app.mount);
    assert!(counts.is_err(), "{counts:?}");

    let highlights = || {
        let detail = app.client.book(&app.library, app.dune).unwrap();
        detail.annotations.len()
    };
    let applied = app.apply(&preview);
    assert!(applied.is_err(), "{applied:?}");
    let on_the_kindle = app.kindle.join(fixtures::DUNE_ANNOTATIONS);
    assert!(on_the_kindle.is_file(), "the Kindle lost its highlights");
    assert_eq!(highlights(), 0);

    std::fs::remove_file(&sdr).unwrap();
    app.apply(&preview).unwrap();
    assert_eq!(highlights(), 1, "the next try takes the highlight");
}

#[test]
fn an_apply_beside_the_background_server_after_a_refresh_that_failed_changes_no_side() {
    an_apply_after_a_refresh_that_failed_changes_no_side(&App::beside_the_background_server());
}

#[test]
fn an_apply_through_another_computer_after_a_refresh_that_failed_changes_no_side() {
    an_apply_after_a_refresh_that_failed_changes_no_side(&App::with_another_computer());
}

fn a_removal_that_the_kindle_does_not_take_keeps_the_record(app: &App) {
    app.apply(&app.preview()).unwrap();
    let recorded = || app.paths_of(app.dune).len();
    let remove = || {
        app.client
            .remove_from_device(&app.library, app.dune, &app.mount)
    };
    let book = app.kindle.join(fixtures::DUNE_PATH);
    assert_eq!(recorded(), 1);

    for fault in [MtpError::Busy, MtpError::Gone] {
        let leaves = fault == MtpError::Gone;
        if leaves {
            app.bus.unplug_at_next_write(PLACE);
        } else {
            app.bus.fail_next_delete(PLACE, fault.clone());
        }
        let error = remove().unwrap_err();
        assert_eq!(error.message, fault.message("Kindle"));
        assert!(book.is_file(), "{fault:?}");

        let found = app.client.detect_devices().unwrap();
        assert_eq!(found.is_empty(), leaves, "{fault:?}: {found:?}");
        if leaves {
            assert_eq!(app.connect(), app.mount);
        }
        assert_eq!(recorded(), 1, "{fault:?}: the copy is gone");
    }

    remove().unwrap();
    assert!(!book.exists());
    assert_eq!(recorded(), 0);
    assert_eq!(remove().unwrap_err().kind, ErrorKind::NotFound);
}

#[test]
fn a_removal_beside_the_background_server_that_the_kindle_does_not_take_keeps_the_record() {
    a_removal_that_the_kindle_does_not_take_keeps_the_record(&App::beside_the_background_server());
}

#[test]
fn a_removal_through_another_computer_that_the_kindle_does_not_take_keeps_the_record() {
    a_removal_that_the_kindle_does_not_take_keeps_the_record(&App::with_another_computer());
}

#[test]
fn a_read_of_the_kindle_during_a_send_of_the_server_loses_no_sent_book() {
    use ryn_device_sync::send_to_device::WRITE_PAUSE;
    let app = App::beside_the_background_server();
    let books = ["First", "Second"].map(|title| app.holder.add(&app.library, &small_book(title)));
    let (at_second, second) = channel();
    let (go, gate) = channel::<()>();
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
        let send = scope.spawn(|| app.client.send_to_device(&app.library, &books));
        second.recv_timeout(WAIT).expect("the second book");
        app.client.sync_counts(&app.library, &app.mount).unwrap();
        app.client
            .mounted_device_books(&app.library, &app.mount)
            .unwrap();
        drop(go);
        send.join().unwrap().unwrap()
    });
    *WRITE_PAUSE.lock() = None;
    assert_eq!(report.copied, books, "{report:?}");
    for book in books {
        let path = app.paths_of(book).remove(0);
        assert!(app.kindle.join(&path).is_file(), "{path}");
    }
}
