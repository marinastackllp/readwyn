use std::path::{Path, PathBuf};
use std::sync::{Arc, mpsc};
use std::time::Duration;

use ryn_api::calls::*;
use ryn_api::{
    BookId, BookQuery, LibraryId, SyncChoices, SyncDirection, SyncField, SyncItem, SyncPreview,
};
use ryn_fixtures::kobo::{KoboBook, write_device};

use crate::Core;

const WAIT: Duration = Duration::from_secs(10);

const DUNE: BookId = BookId(1);

/// The tests of this file share `PLAN_PAUSE`.
static ONE_AT_A_TIME: parking_lot::Mutex<()> = parking_lot::const_mutex(());

struct Fixture {
    dir: tempfile::TempDir,
    core: Core,
    lib: LibraryId,
    kobo: PathBuf,
}

/// A rating of the library is in quarter stars, so the library rates Dune 1 star, and the Kobo 4
/// stars.
fn fixture() -> Fixture {
    let dir = tempfile::tempdir().unwrap();
    let mut paths = crate::config::Paths::for_home(&dir.path().join("home"));
    paths.mount_roots = vec![dir.path().join("Volumes")];
    let kobo = paths.mount_roots[0].join("KOBOeReader");
    let mut dune = KoboBook::new(
        "Frank Herbert/Dune - Frank Herbert.epub",
        "Dune",
        "Frank Herbert",
    );
    dune.rating = Some((4, "2024-07-01T09:31:00Z".into()));
    write_device(&kobo, &[dune]);
    ryn_fixtures::calibre::write_standard_library(&paths.home.join("Calibre Library"));
    let core = Core::new(
        paths,
        crate::Services {
            clock: Arc::new(ryn_store::SystemClock),
            secrets: Arc::new(crate::MemorySecrets::default()),
            http: Arc::new(ryn_http::FakeHttp::new()),
            metadata_sources: Vec::new(),
            sync_services: Vec::new(),
            dictionaries: ryn_dict::Dictionaries::default(),
            speaker: Arc::new(ryn_speech::Silent),
        },
    )
    .unwrap();
    let lib = core.import_calibre(None).unwrap().library.id;
    core.set_rating(&lib, DUNE, Some(4)).unwrap();
    Fixture {
        dir,
        core,
        lib,
        kobo,
    }
}

fn dune_ratings(preview: &SyncPreview) -> Vec<&SyncItem> {
    preview
        .rows
        .iter()
        .filter(|r| r.book == DUNE)
        .map(|r| &r.item)
        .filter(|item| {
            matches!(
                item,
                SyncItem::Field {
                    field: SyncField::Rating,
                    ..
                }
            )
        })
        .collect()
}

struct Unpause;

impl Drop for Unpause {
    fn drop(&mut self) {
        *ryn_device_sync::device_sync::PLAN_PAUSE.lock() = None;
    }
}

fn pause_each_build(kobo: &Path) -> (Unpause, mpsc::Receiver<()>, mpsc::Sender<()>) {
    let (entered_tx, entered_rx) = mpsc::channel();
    let (gate_tx, gate_rx) = mpsc::channel::<()>();
    let gate = std::sync::Mutex::new(gate_rx);
    let blocked = kobo.to_owned();
    *ryn_device_sync::device_sync::PLAN_PAUSE.lock() = Some(Arc::new(move |mount: &Path| {
        if mount == blocked.as_path() {
            let _ = entered_tx.send(());
            let _ = gate.lock().unwrap().recv();
        }
    }));
    (Unpause, entered_rx, gate_tx)
}

fn within<'scope, 'env, T: Send + 'scope>(
    scope: &'scope std::thread::Scope<'scope, 'env>,
    call: impl FnOnce() -> T + Send + 'scope,
) -> Result<T, mpsc::RecvTimeoutError> {
    let (tx, rx) = mpsc::channel();
    scope.spawn(move || {
        let _ = tx.send(call());
    });
    rx.recv_timeout(WAIT)
}

#[test]
fn the_library_answers_while_a_sync_preview_reads_the_kobo() {
    let _one = ONE_AT_A_TIME.lock();
    let Fixture {
        dir,
        core,
        lib,
        kobo,
    } = fixture();
    let (_unpause, entered, gate) = pause_each_build(&kobo);

    std::thread::scope(|scope| {
        // A failed assertion drops the gate: the preview ends, and the scope does not hang.
        let gate = gate;
        let (core, lib, kobo) = (&core, &lib, &kobo);
        let preview =
            scope.spawn(move || core.preview_device_sync(lib, kobo, SyncDirection::FromDevice));
        entered
            .recv_timeout(WAIT)
            .expect("the preview comes to its read of the Kobo");

        let listed = within(scope, move || {
            core.list_books(lib, &BookQuery::default()).is_ok()
        });
        let rated = within(scope, move || core.set_rating(lib, DUNE, Some(12)).is_ok());
        drop(gate);
        let preview = preview.join().unwrap();

        let stuck = "on the library did not answer within 10 s while a sync preview read \
                     the Kobo: the plan reads the e-reader and parses the books with the \
                     store of the library held (Core::preview_sync_of -> with_store -> \
                     build), so a slow e-reader blocks every caller of the library";
        match listed {
            Ok(ok) => assert!(ok, "list_books failed while the preview read the Kobo"),
            Err(_) => panic!("list_books {stuck}"),
        }
        match rated {
            Ok(ok) => assert!(ok, "set_rating failed while the preview read the Kobo"),
            Err(_) => panic!("set_rating {stuck}"),
        }
        let preview = preview.unwrap();
        let ratings = dune_ratings(&preview);
        assert_eq!(ratings.len(), 1, "{:?}", preview.rows);
        let SyncItem::Field { from, .. } = ratings[0] else {
            unreachable!()
        };
        assert_eq!(
            from.as_deref(),
            Some(ryn_device_sync::device_sync::label_of_rating(3).as_str())
        );
    });
    drop(dir);
}

#[test]
fn the_library_answers_while_the_sync_counts_read_the_kobo() {
    let _one = ONE_AT_A_TIME.lock();
    let Fixture {
        dir,
        core,
        lib,
        kobo,
    } = fixture();
    let (_unpause, entered, gate) = pause_each_build(&kobo);

    std::thread::scope(|scope| {
        let gate = gate;
        let (core, lib, kobo) = (&core, &lib, &kobo);
        let counts = scope.spawn(move || core.sync_counts(lib, kobo));
        entered
            .recv_timeout(WAIT)
            .expect("the counts come to their read of the Kobo");

        let listed = within(scope, move || {
            core.list_books(lib, &BookQuery::default()).is_ok()
        });
        drop(gate);
        let counts = counts.join().unwrap();

        assert_eq!(
            listed,
            Ok(true),
            "list_books on the library did not answer within 10 s while the sync counts \
             read the Kobo: the counts build each plan with the store of the library held"
        );
        assert!(counts.is_ok(), "{counts:?}");
    });
    drop(dir);
}

#[test]
fn a_change_of_the_library_during_the_read_builds_the_plan_again() {
    let _one = ONE_AT_A_TIME.lock();
    let Fixture {
        dir,
        core,
        lib,
        kobo,
    } = fixture();
    let before = core
        .preview_device_sync(&lib, &kobo, SyncDirection::FromDevice)
        .unwrap();
    assert_eq!(dune_ratings(&before).len(), 1, "{:?}", before.rows);
    let (_unpause, entered, gate) = pause_each_build(&kobo);

    std::thread::scope(|scope| {
        let gate = gate;
        let (core, lib, kobo) = (&core, &lib, &kobo);
        let preview =
            scope.spawn(move || core.preview_device_sync(lib, kobo, SyncDirection::FromDevice));
        entered
            .recv_timeout(WAIT)
            .expect("the preview comes to its read of the Kobo");
        let rated = within(scope, move || core.set_rating(lib, DUNE, Some(16)).is_ok());
        drop(gate);
        let preview = preview.join().unwrap();

        assert_eq!(
            rated,
            Ok(true),
            "set_rating did not end within 10 s while the preview read the Kobo"
        );
        let preview = preview.unwrap();
        assert_eq!(
            dune_ratings(&preview),
            Vec::<&SyncItem>::new(),
            "the plan came from the library before the change of the rating"
        );
    });
    drop(dir);
}

#[test]
fn a_library_that_changes_during_each_build_fails_the_preview() {
    let _one = ONE_AT_A_TIME.lock();
    let Fixture {
        dir,
        core,
        lib,
        kobo,
    } = fixture();
    let (_unpause, entered, gate) = pause_each_build(&kobo);

    std::thread::scope(|scope| {
        let gate = gate;
        let (core, lib, kobo) = (&core, &lib, &kobo);
        let preview =
            scope.spawn(move || core.preview_device_sync(lib, kobo, SyncDirection::FromDevice));
        for rating in [8, 12, 20] {
            entered
                .recv_timeout(WAIT)
                .expect("the preview comes to its read of the Kobo");
            let rated = within(scope, move || {
                core.set_rating(lib, DUNE, Some(rating)).is_ok()
            });
            assert_eq!(
                rated,
                Ok(true),
                "set_rating while the preview read the Kobo"
            );
            gate.send(()).unwrap();
        }
        drop(gate);
        let error = preview
            .join()
            .unwrap()
            .expect_err("a library that changed during each build gives no plan");
        assert_eq!(error.message, ryn_text::text!("core-sync-out-of-date"));
        assert!(
            entered.try_recv().is_err(),
            "the preview built more than 3 times"
        );
    });

    assert!(
        ryn_device_sync::doors::pending_sync(&core.device_sync_fields)
            .lock()
            .is_empty(),
        "a preview that failed kept a plan"
    );
    let failed = ryn_device_sync::doors::next_preview(&core.device_sync_fields)
        .load(std::sync::atomic::Ordering::SeqCst)
        - 1;
    let error = core
        .apply_device_sync(&lib, failed, &SyncChoices::default())
        .expect_err("an apply of the preview that failed");
    assert_eq!(error.message, ryn_text::text!("core-sync-out-of-date"));
    drop(dir);
}

#[test]
fn the_counts_stand_when_the_library_changes_during_each_build() {
    let _one = ONE_AT_A_TIME.lock();
    let Fixture {
        dir,
        core,
        lib,
        kobo,
    } = fixture();
    let (_unpause, entered, gate) = pause_each_build(&kobo);

    std::thread::scope(|scope| {
        let gate = gate;
        let (core, lib, kobo) = (&core, &lib, &kobo);
        let counts = scope.spawn(move || core.sync_counts(lib, kobo));
        for rating in [8, 12, 20] {
            entered
                .recv_timeout(WAIT)
                .expect("the counts come to their read of the Kobo");
            let rated = within(scope, move || {
                core.set_rating(lib, DUNE, Some(rating)).is_ok()
            });
            assert_eq!(rated, Ok(true), "set_rating while the counts read the Kobo");
            gate.send(()).unwrap();
        }
        drop(gate);
        let counts = counts.join().unwrap();
        assert!(
            counts.is_ok(),
            "the counts failed when the library changed: {counts:?}"
        );
    });
    drop(dir);
}

#[test]
fn an_apply_finds_the_mount_of_its_preview() {
    let _one = ONE_AT_A_TIME.lock();
    let Fixture {
        dir,
        core,
        lib,
        kobo,
    } = fixture();
    let preview = core
        .preview_device_sync(&lib, &kobo, SyncDirection::FromDevice)
        .unwrap();
    let fields = &core.device_sync_fields;
    assert_eq!(fields.pending_mount(preview.id), Some(kobo.clone()));
    assert_eq!(fields.pending_mount(preview.id + 1), None);
    drop(dir);
}
