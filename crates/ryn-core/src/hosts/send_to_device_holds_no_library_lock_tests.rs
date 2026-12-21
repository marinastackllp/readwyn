//! "Send to device" converts and writes the books of a Kobo without the lock of the
//! library: the list of the library, the book screen, and the writes of the reader answer
//! while the send writes a book. The send records the paths after the writes, and keeps
//! away a record that a call in the meantime made wrong.
//!
//! No file of the send can stall the write in a test: the send refuses a blob that is a
//! named pipe (`crate::blobs`), and it reads the files of the device and the reading copy
//! of a comic only if they are regular files. So the tests pause the send before the write
//! of its book (`WRITE_PAUSE`), and call the library while the send waits.

use std::path::{Path, PathBuf};
use std::sync::{Arc, mpsc};
use std::time::Duration;

use ryn_api::calls::*;
use ryn_api::{BookId, BookQuery, LibraryId};

use crate::Core;

/// How long a test waits for a step that must come. A regression fails the test, and does
/// not hang it.
const WAIT: Duration = Duration::from_secs(10);

/// Piranesi: an EPUB of the standard library.
const PIRANESI: BookId = BookId(7);

/// The tests of this file share `WRITE_PAUSE`: one runs at a time.
static ONE_AT_A_TIME: parking_lot::Mutex<()> = parking_lot::const_mutex(());

struct Fixture {
    dir: tempfile::TempDir,
    core: Core,
    lib: LibraryId,
    kobo: PathBuf,
}

fn fixture() -> Fixture {
    let dir = tempfile::tempdir().unwrap();
    let mut paths = crate::config::Paths::for_home(&dir.path().join("home"));
    paths.mount_roots = vec![dir.path().join("Volumes")];
    let kobo = paths.mount_roots[0].join("KOBOeReader");
    ryn_fixtures::kobo::write_device(&kobo, &[]);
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
    Fixture {
        dir,
        core,
        lib,
        kobo,
    }
}

/// Takes the pause away when the test ends, also when it fails.
struct Unpause;

impl Drop for Unpause {
    fn drop(&mut self) {
        *ryn_device_sync::send_to_device::WRITE_PAUSE.lock() = None;
    }
}

/// Pauses each send to `kobo` before the write of a book. The send sends on the returned
/// receiver, then waits until the returned sender sends or drops.
fn pause_before_write(kobo: &Path) -> (Unpause, mpsc::Receiver<()>, mpsc::Sender<()>) {
    let (entered_tx, entered_rx) = mpsc::channel();
    let (gate_tx, gate_rx) = mpsc::channel::<()>();
    let gate = std::sync::Mutex::new(gate_rx);
    let blocked = kobo.to_owned();
    *ryn_device_sync::send_to_device::WRITE_PAUSE.lock() = Some(Arc::new(move |mount: &Path| {
        if mount == blocked.as_path() {
            let _ = entered_tx.send(());
            let _ = gate.lock().unwrap().recv();
        }
    }));
    (Unpause, entered_rx, gate_tx)
}

#[test]
fn the_library_answers_while_a_send_writes_a_book_to_the_kobo() {
    let _one = ONE_AT_A_TIME.lock();
    let Fixture {
        dir,
        core,
        lib,
        kobo,
    } = fixture();
    let (_unpause, entered, gate) = pause_before_write(&kobo);

    std::thread::scope(|scope| {
        // A failed assertion drops the gate: the send ends, and the scope does not hang.
        let gate = gate;
        let (core, lib) = (&core, &lib);
        let send = scope.spawn(move || core.send_to_device(lib, &[PIRANESI]));
        entered
            .recv_timeout(WAIT)
            .expect("the send comes to the write of its book");

        let (listed_tx, listed_rx) = mpsc::channel();
        scope.spawn(move || {
            let _ = listed_tx.send(core.list_books(lib, &BookQuery::default()).is_ok());
        });
        let listed = listed_rx.recv_timeout(WAIT);
        drop(gate);
        let report = send.join().unwrap().unwrap();

        match listed {
            Ok(ok) => assert!(ok, "list_books failed while the send wrote a book"),
            Err(_) => panic!(
                "list_books on the library did not answer within 10 s while \"Send to \
                 device\" wrote a book to the Kobo: the send converts and writes each book \
                 with the store of the library held (Core::send_to_device_of -> with_store), \
                 so a slow conversion or a slow e-reader blocks every caller of the library"
            ),
        }
        // The send still writes the book and records its path after the pause.
        assert_eq!(report.copied, [PIRANESI], "{report:?}");
        let recorded = core.book_device_paths(lib, PIRANESI).unwrap();
        assert_eq!(recorded.len(), 1, "{recorded:?}");
        assert_eq!(recorded[0].1, "Books/Susanna Clarke - Piranesi.kepub.epub");
    });
    drop(dir);
}

/// A "Forget" of the device while the send writes removes the records of the device: the
/// send does not record its paths after it. The file stays on the Kobo, and the next send
/// finds it by its bytes and records it.
#[test]
fn a_forget_of_the_device_while_the_send_writes_keeps_the_records_away() {
    let _one = ONE_AT_A_TIME.lock();
    let Fixture {
        dir,
        core,
        lib,
        kobo,
    } = fixture();
    let (unpause, entered, gate) = pause_before_write(&kobo);

    std::thread::scope(|scope| {
        let gate = gate;
        let (core, lib) = (&core, &lib);
        let send = scope.spawn(move || core.send_to_device(lib, &[PIRANESI]));
        entered
            .recv_timeout(WAIT)
            .expect("the send comes to the write of its book");

        let (forgot_tx, forgot_rx) = mpsc::channel();
        scope.spawn(move || {
            let forgot = core.device_books(lib).and_then(|contents| {
                let key = contents
                    .registered
                    .expect("the send registers the device")
                    .key;
                core.forget_device(&key)
            });
            let _ = forgot_tx.send(forgot.is_ok());
        });
        let forgot = forgot_rx.recv_timeout(WAIT);
        drop(gate);
        let report = send.join().unwrap().unwrap();

        assert_eq!(
            forgot,
            Ok(true),
            "the forget of the device did not end within 10 s while the send wrote a book"
        );
        assert_eq!(report.copied, [PIRANESI], "{report:?}");
        assert_eq!(
            core.book_device_paths(lib, PIRANESI).unwrap(),
            [],
            "the send recorded its path for a device that a forget removed while it wrote"
        );
    });

    drop(unpause);
    let again = core.send_to_device(&lib, &[PIRANESI]).unwrap();
    assert_eq!(again.already_on_device, [PIRANESI], "{again:?}");
    let recorded = core.book_device_paths(&lib, PIRANESI).unwrap();
    assert_eq!(recorded.len(), 1, "{recorded:?}");
    assert_eq!(recorded[0].1, "Books/Susanna Clarke - Piranesi.kepub.epub");
    drop(dir);
}
