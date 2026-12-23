use super::*;

use parking_lot::Mutex;
use std::sync::Arc;

use ryn_reading::reading_time::{Session, doors};

/// What a `HookClock` runs once, at the first reading of the clock while a page turn
/// holds the lock of `session`. The lock finds the page turn: a backtrace does not, as a
/// build without symbols (a test binary without its `.pdb` on Windows) names no function.
struct Hook {
    session: Arc<Mutex<Session>>,
    run: Box<dyn FnOnce() + Send>,
}

/// A clock that moves when the test moves it (and one millisecond at each reading),
/// and that runs its hook after the test sets it.
struct HookClock {
    now: std::sync::atomic::AtomicI64,
    hook: Mutex<Option<Hook>>,
}

impl HookClock {
    fn advance(&self, seconds: i64) {
        self.now
            .fetch_add(seconds * 1000, std::sync::atomic::Ordering::SeqCst);
    }
}

impl ryn_store::Clock for HookClock {
    fn now(&self) -> Timestamp {
        let mut slot = self.hook.lock();
        let in_turn = slot.as_ref().is_some_and(|hook| hook.session.is_locked());
        let hook = if in_turn { slot.take() } else { None };
        drop(slot);
        if let Some(hook) = hook {
            (hook.run)();
        }
        Timestamp(self.now.fetch_add(1, std::sync::atomic::Ordering::SeqCst))
    }
}

fn core_with_a_book() -> (
    tempfile::TempDir,
    std::sync::Arc<HookClock>,
    Core,
    LibraryId,
    BookId,
) {
    use ryn_api::calls::*;
    let dir = tempfile::tempdir().unwrap();
    let paths = crate::config::Paths::for_home(&dir.path().join("home"));
    let clock = std::sync::Arc::new(HookClock {
        now: std::sync::atomic::AtomicI64::new(1_800_000_000_000),
        hook: Mutex::new(None),
    });
    let core = Core::new(
        paths,
        crate::Services {
            clock: clock.clone(),
            secrets: std::sync::Arc::new(crate::MemorySecrets::default()),
            http: std::sync::Arc::new(ryn_http::FakeHttp::new()),
            metadata_sources: Vec::new(),
            sync_services: Vec::new(),
            dictionaries: ryn_dict::Dictionaries::default(),
            speaker: std::sync::Arc::new(ryn_speech::Silent),
        },
    )
    .unwrap();
    core.ensure_a_library().unwrap();
    let library = core.libraries().unwrap()[0].id.clone();
    let file = dir.path().join("Piranesi.epub");
    let spec = ryn_fixtures::books::BookSpec::new("Piranesi", "Susanna Clarke");
    std::fs::write(&file, ryn_fixtures::books::epub(&spec)).unwrap();
    let book = core.add_books(&library, &[file]).unwrap().added[0];
    (dir, clock, core, library, book)
}

#[test]
fn a_session_after_an_idle_drop_goes_on_from_its_last_counted_time() {
    use ryn_api::calls::*;
    let (_dir, clock, core, library, book) = core_with_a_book();
    let time_read = || {
        core.book(&library, book)
            .unwrap()
            .time_spent_seconds
            .unwrap_or(0)
    };
    let before = time_read();
    let mac = SessionOwner::Mac("mac-a".into());
    let reader = core.open_reader_for(&mac, &library, book, false).unwrap();
    let position = ReadingPosition {
        chapter: reader.chapters[0].clone(),
        offset: 5,
    };
    clock.advance(60);
    core.set_reading_position_for(&mac, &library, book, &position)
        .unwrap();
    // 400 s without a page (over the idle limit), then the Mac goes away.
    clock.advance(400);
    core.end_sessions_of(&mac, &|| true);
    assert_eq!(time_read(), before + 60);
    // It comes back 100 s later with a page: the 500 s since the last page count
    // nothing.
    clock.advance(100);
    core.set_reading_position_for(&mac, &library, book, &position)
        .unwrap();
    clock.advance(20);
    core.close_reader_for(&mac, &library, book).unwrap();
    assert_eq!(time_read(), before + 80);

    // A close of a book whose session went away ends it and records nothing more;
    // later pages record nothing.
    core.open_reader_for(&mac, &library, book, false).unwrap();
    clock.advance(30);
    core.set_reading_position_for(&mac, &library, book, &position)
        .unwrap();
    core.end_sessions_of(&mac, &|| true);
    assert_eq!(time_read(), before + 110);
    clock.advance(40);
    core.close_reader_for(&mac, &library, book).unwrap();
    assert!(
        doors::away(doors::sessions(&core.reading_fields))
            .lock()
            .is_empty()
    );
    clock.advance(10);
    core.set_reading_position_for(&mac, &library, book, &position)
        .unwrap();
    clock.advance(10);
    core.set_reading_position_for(&mac, &library, book, &position)
        .unwrap();
    core.close_reader_for(&mac, &library, book).unwrap();
    assert_eq!(time_read(), before + 110);
}

#[test]
fn the_sessions_of_a_mac_end_only_while_it_is_still_gone() {
    use ryn_api::calls::*;
    let dir = tempfile::tempdir().unwrap();
    let paths = crate::config::Paths::for_home(&dir.path().join("home"));
    let clock = std::sync::Arc::new(HookClock {
        now: std::sync::atomic::AtomicI64::new(1_800_000_000_000),
        hook: Mutex::new(None),
    });
    let core = Core::new(
        paths,
        crate::Services {
            clock: clock.clone(),
            secrets: std::sync::Arc::new(crate::MemorySecrets::default()),
            http: std::sync::Arc::new(ryn_http::FakeHttp::new()),
            metadata_sources: Vec::new(),
            sync_services: Vec::new(),
            dictionaries: ryn_dict::Dictionaries::default(),
            speaker: std::sync::Arc::new(ryn_speech::Silent),
        },
    )
    .unwrap();
    core.ensure_a_library().unwrap();
    let library = core.libraries().unwrap()[0].id.clone();
    let file = dir.path().join("Piranesi.epub");
    let spec = ryn_fixtures::books::BookSpec::new("Piranesi", "Susanna Clarke");
    std::fs::write(&file, ryn_fixtures::books::epub(&spec)).unwrap();
    let book = core.add_books(&library, &[file]).unwrap().added[0];
    let time_read = || {
        core.book(&library, book)
            .unwrap()
            .time_spent_seconds
            .unwrap_or(0)
    };
    let before = time_read();
    let mac = SessionOwner::Mac("mac-a".into());
    let reader = core.open_reader_for(&mac, &library, book, false).unwrap();
    clock.advance(60);
    let position = ReadingPosition {
        chapter: reader.chapters[0].clone(),
        offset: 5,
    };
    core.set_reading_position_for(&mac, &library, book, &position)
        .unwrap();
    // The Mac came back before the check: its session stays open.
    core.end_sessions_of(&mac, &|| false);
    assert_eq!(time_read(), before);
    clock.advance(30);
    core.set_reading_position_for(&mac, &library, book, &position)
        .unwrap();
    // The Mac is still gone: its session ends, and its time is written.
    core.end_sessions_of(&mac, &|| true);
    assert_eq!(time_read(), before + 90);
    assert!(!ryn_reading::reader::doors::reader_has_open(
        core.as_reading(),
        &library,
        book
    ));
    // The Mac comes back with its reader open: its next page goes on with the session.
    clock.advance(40);
    core.set_reading_position_for(&mac, &library, book, &position)
        .unwrap();
    clock.advance(10);
    core.close_reader_for(&mac, &library, book).unwrap();
    assert_eq!(time_read(), before + 140);
    // After the close, a late page starts nothing.
    clock.advance(10);
    core.set_reading_position_for(&mac, &library, book, &position)
        .unwrap();
    clock.advance(10);
    core.close_reader_for(&mac, &library, book).unwrap();
    assert_eq!(time_read(), before + 140);
    // A Mac that comes back after more than a day starts no session with a page.
    core.open_reader_for(&mac, &library, book, false).unwrap();
    clock.advance(20);
    core.set_reading_position_for(&mac, &library, book, &position)
        .unwrap();
    core.end_sessions_of(&mac, &|| true);
    assert_eq!(time_read(), before + 160);
    clock.advance(25 * 60 * 60);
    core.set_reading_position_for(&mac, &library, book, &position)
        .unwrap();
    clock.advance(10);
    core.close_reader_for(&mac, &library, book).unwrap();
    assert_eq!(time_read(), before + 160);
    assert!(
        doors::away(doors::sessions(&core.reading_fields))
            .lock()
            .is_empty()
    );
}

#[test]
fn a_page_turn_during_the_close_of_the_reader_counts_the_reading_time_once() {
    use ryn_api::calls::*;
    use std::sync::Arc;
    use std::time::Duration;

    let dir = tempfile::tempdir().unwrap();
    let paths = crate::config::Paths::for_home(&dir.path().join("home"));
    let clock = Arc::new(HookClock {
        now: std::sync::atomic::AtomicI64::new(1_800_000_000_000),
        hook: Mutex::new(None),
    });
    let core = Arc::new(
        Core::new(
            paths,
            crate::Services {
                clock: clock.clone(),
                secrets: Arc::new(crate::MemorySecrets::default()),
                http: Arc::new(ryn_http::FakeHttp::new()),
                metadata_sources: Vec::new(),
                sync_services: Vec::new(),
                dictionaries: ryn_dict::Dictionaries::default(),
                speaker: Arc::new(ryn_speech::Silent),
            },
        )
        .unwrap(),
    );
    core.ensure_a_library().unwrap();
    let library = core.libraries().unwrap()[0].id.clone();
    let file = dir.path().join("Piranesi.epub");
    let spec = ryn_fixtures::books::BookSpec::new("Piranesi", "Susanna Clarke");
    std::fs::write(&file, ryn_fixtures::books::epub(&spec)).unwrap();
    let book = core.add_books(&library, &[file]).unwrap().added[0];
    let time_read = || {
        core.book(&library, book)
            .unwrap()
            .time_spent_seconds
            .unwrap_or(0)
    };
    let before = time_read();

    let reader = core.open_reader(&library, book).unwrap();
    clock.advance(60);
    // The reader closes on another thread while the page turn reads the clock.
    let (sent, closed) = std::sync::mpsc::channel();
    let closer = core.clone();
    let closing = library.clone();
    let session = doors::live(doors::sessions(&core.reading_fields))
        .lock()
        .get(&(SessionOwner::ThisMac, library.clone(), book))
        .cloned()
        .expect("the reader has a session");
    *clock.hook.lock() = Some(Hook {
        session,
        run: Box::new(move || {
            let close = std::thread::spawn(move || closer.close_reader(&closing, book).unwrap());
            std::thread::sleep(Duration::from_millis(200));
            sent.send(close).unwrap();
        }),
    });
    let position = ReadingPosition {
        chapter: reader.chapters[0].clone(),
        offset: 5,
    };
    core.set_reading_position(&library, book, &position)
        .unwrap();
    closed
        .recv_timeout(Duration::from_secs(10))
        .expect("the page turn read the clock")
        .join()
        .unwrap();
    assert_eq!(time_read(), before + 60);

    // The closed session does not come back: a later close or open writes nothing.
    clock.advance(30);
    core.close_reader(&library, book).unwrap();
    core.open_reader(&library, book).unwrap();
    core.close_reader(&library, book).unwrap();
    assert_eq!(time_read(), before + 60);
}

/// A paired Mac goes away while this process gives the libraries to another process: the
/// thread of its connection ends its sessions (`Core::end_sessions_of`), and the release
/// (`Core::release_libraries`) runs after the sessions left the list and before their time
/// is written. The release waits for that write, so the time is in the library on disk. Before
/// the fix, the write came after the release and failed, and the time stayed only in the
/// memory of a process that no longer holds the library: `offline_time` of `ryn-client` read
/// 36,000 s in place of 36,060 s in a gate of 2026-12-18, on a server with a load of 60 to 150.
#[test]
fn a_release_waits_for_the_write_of_a_session_that_another_thread_ends() {
    use ryn_api::calls::*;
    use std::sync::mpsc;
    use std::time::Duration;
    let (_dir, clock, core, library, book) = core_with_a_book();
    let time_read = |core: &Core| {
        core.book(&library, book)
            .unwrap()
            .time_spent_seconds
            .unwrap_or(0)
    };
    let before = time_read(&core);
    let mac = SessionOwner::Mac("mac-a".into());
    let reader = core.open_reader_for(&mac, &library, book, false).unwrap();
    let position = ReadingPosition {
        chapter: reader.chapters[0].clone(),
        offset: 5,
    };
    clock.advance(60);
    core.set_reading_position_for(&mac, &library, book, &position)
        .unwrap();

    // The end of the sessions stops after they left the list, until the test lets it go.
    let (out_tx, out_rx) = mpsc::channel();
    let (go_tx, go_rx) = mpsc::channel::<()>();
    let go_rx = Mutex::new(go_rx);
    *doors::sessions(&core.reading_fields)
        .pauses
        .out_of_the_list
        .lock() = Some(Box::new(move || {
        let _ = out_tx.send(());
        let _ = go_rx.lock().recv();
    }));
    let (step_tx, step_rx) = mpsc::channel();
    let waits = step_tx.clone();
    *doors::sessions(&core.reading_fields)
        .pauses
        .release_waits
        .lock() = Some(Box::new(move || {
        let _ = waits.send("waits");
    }));
    std::thread::scope(|scope| {
        let (core, mac) = (&core, &mac);
        scope.spawn(move || core.end_sessions_of(mac, &|| true));
        out_rx
            .recv_timeout(Duration::from_secs(60))
            .expect("the end of the sessions did not take them out of the list");
        scope.spawn(move || {
            core.release_libraries();
            let _ = step_tx.send("released");
        });
        // The release comes to its wait for the end that runs, or it ended without it.
        let step = step_rx
            .recv_timeout(Duration::from_secs(60))
            .expect("the release neither came to its wait nor ended");
        let _ = go_tx.send(());
        assert_eq!(
            step, "waits",
            "the release ended before the time was written"
        );
    });
    core.hold_libraries();
    assert_eq!(time_read(&core), before + 60);
}
