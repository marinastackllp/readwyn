use super::*;

use parking_lot::Mutex;
use std::sync::Arc;

use ryn_api::calls::*;
use ryn_reading::reading_time::{Session, doors};

use crate::test_support::{WAIT, core_with_a_book, time_read, wait_until};

struct Hook {
    session: Arc<Mutex<Session>>,
    run: Box<dyn FnOnce() + Send>,
}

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

fn piranesi() -> (tempfile::TempDir, Arc<HookClock>, Core, LibraryId, BookId) {
    let clock = Arc::new(HookClock {
        now: std::sync::atomic::AtomicI64::new(1_800_000_000_000),
        hook: Mutex::new(None),
    });
    let spec = ryn_fixtures::books::BookSpec::new("Piranesi", "Susanna Clarke");
    let (dir, core, library, book) = core_with_a_book(clock.clone(), &spec);
    (dir, clock, core, library, book)
}

#[test]
fn a_session_after_an_idle_drop_goes_on_from_its_last_counted_time() {
    let (_dir, clock, core, library, book) = piranesi();
    let time_read = || time_read(&core, &library, book);
    let mac = SessionOwner::Mac("mac-a".into());
    let reader = core.open_reader_for(&mac, &library, book, false).unwrap();
    let position = ReadingPosition {
        chapter: reader.chapters[0].clone(),
        offset: 5,
    };
    clock.advance(60);
    core.set_reading_position_for(&mac, &library, book, &position)
        .unwrap();
    clock.advance(400);
    core.end_sessions_of(&mac, &|| true);
    assert_eq!(time_read(), 60);
    clock.advance(100);
    core.set_reading_position_for(&mac, &library, book, &position)
        .unwrap();
    clock.advance(20);
    core.close_reader_for(&mac, &library, book).unwrap();
    assert_eq!(time_read(), 80);

    core.open_reader_for(&mac, &library, book, false).unwrap();
    clock.advance(30);
    core.set_reading_position_for(&mac, &library, book, &position)
        .unwrap();
    core.end_sessions_of(&mac, &|| true);
    assert_eq!(time_read(), 110);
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
    assert_eq!(time_read(), 110);
}

#[test]
fn the_sessions_of_a_mac_end_only_while_it_is_still_gone() {
    let (_dir, clock, core, library, book) = piranesi();
    let time_read = || time_read(&core, &library, book);
    let mac = SessionOwner::Mac("mac-a".into());
    let reader = core.open_reader_for(&mac, &library, book, false).unwrap();
    clock.advance(60);
    let position = ReadingPosition {
        chapter: reader.chapters[0].clone(),
        offset: 5,
    };
    core.set_reading_position_for(&mac, &library, book, &position)
        .unwrap();
    core.end_sessions_of(&mac, &|| false);
    assert_eq!(time_read(), 0);
    clock.advance(30);
    core.set_reading_position_for(&mac, &library, book, &position)
        .unwrap();
    core.end_sessions_of(&mac, &|| true);
    assert_eq!(time_read(), 90);
    assert!(!ryn_reading::reader::doors::reader_has_open(
        core.as_reading(),
        &library,
        book
    ));
    clock.advance(40);
    core.set_reading_position_for(&mac, &library, book, &position)
        .unwrap();
    clock.advance(10);
    core.close_reader_for(&mac, &library, book).unwrap();
    assert_eq!(time_read(), 140);
    clock.advance(10);
    core.set_reading_position_for(&mac, &library, book, &position)
        .unwrap();
    clock.advance(10);
    core.close_reader_for(&mac, &library, book).unwrap();
    assert_eq!(time_read(), 140);
    core.open_reader_for(&mac, &library, book, false).unwrap();
    clock.advance(20);
    core.set_reading_position_for(&mac, &library, book, &position)
        .unwrap();
    core.end_sessions_of(&mac, &|| true);
    assert_eq!(time_read(), 160);
    clock.advance(25 * 60 * 60);
    core.set_reading_position_for(&mac, &library, book, &position)
        .unwrap();
    clock.advance(10);
    core.close_reader_for(&mac, &library, book).unwrap();
    assert_eq!(time_read(), 160);
    assert!(
        doors::away(doors::sessions(&core.reading_fields))
            .lock()
            .is_empty()
    );
}

#[test]
fn a_page_turn_during_the_close_of_the_reader_counts_the_reading_time_once() {
    let (_dir, clock, core, library, book) = piranesi();
    let core = Arc::new(core);
    let time_read = || time_read(&core, &library, book);

    let reader = core.open_reader(&library, book).unwrap();
    clock.advance(60);
    let (sent, closed) = std::sync::mpsc::channel();
    let closer = core.clone();
    let closing = library.clone();
    let fields = core.clone();
    let key = (SessionOwner::ThisMac, library.clone(), book);
    let session = doors::live(doors::sessions(&core.reading_fields))
        .lock()
        .get(&key)
        .cloned()
        .expect("the reader has a session");
    *clock.hook.lock() = Some(Hook {
        session,
        run: Box::new(move || {
            let close = std::thread::spawn(move || closer.close_reader(&closing, book).unwrap());
            wait_until("the close takes the session out of the list", || {
                !doors::live(doors::sessions(&fields.reading_fields))
                    .lock()
                    .contains_key(&key)
            });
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
        .recv_timeout(WAIT)
        .expect("the page turn read the clock")
        .join()
        .unwrap();
    assert_eq!(time_read(), 60);

    clock.advance(30);
    core.close_reader(&library, book).unwrap();
    core.open_reader(&library, book).unwrap();
    core.close_reader(&library, book).unwrap();
    assert_eq!(time_read(), 60);
}

#[test]
fn a_release_waits_for_the_write_of_a_session_that_another_thread_ends() {
    use std::sync::mpsc;
    let (_dir, clock, core, library, book) = piranesi();
    let mac = SessionOwner::Mac("mac-a".into());
    let reader = core.open_reader_for(&mac, &library, book, false).unwrap();
    let position = ReadingPosition {
        chapter: reader.chapters[0].clone(),
        offset: 5,
    };
    clock.advance(60);
    core.set_reading_position_for(&mac, &library, book, &position)
        .unwrap();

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
            .recv_timeout(WAIT)
            .expect("the end of the sessions did not take them out of the list");
        scope.spawn(move || {
            core.release_libraries();
            let _ = step_tx.send("released");
        });
        let step = step_rx
            .recv_timeout(WAIT)
            .expect("the release neither came to its wait nor ended");
        let _ = go_tx.send(());
        assert_eq!(
            step, "waits",
            "the release ended before the time was written"
        );
    });
    core.hold_libraries();
    assert_eq!(time_read(&core, &library, book), 60);
}
