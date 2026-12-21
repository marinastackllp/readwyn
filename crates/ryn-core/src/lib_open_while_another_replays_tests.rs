//! The open of a store holds only the slot of its library ([`Core::store`]): a library
//! opens while another library replays its log, a second call of the same library waits
//! for that open and gets the same store, and a close during an open keeps no store.

use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, mpsc};
use std::time::{Duration, Instant};

use ryn_api::calls::*;
use ryn_api::{ErrorKind, LibraryId};

use crate::Core;

/// How long a test waits for a step that must come. A regression fails the test, and does
/// not hang it.
const WAIT: Duration = Duration::from_secs(10);

fn core(home: &Path) -> Core {
    let http = Arc::new(ryn_http::FakeHttp::new());
    Core::new(
        crate::config::Paths::for_home(home),
        crate::Services {
            clock: Arc::new(ryn_store::SystemClock),
            secrets: Arc::new(crate::MemorySecrets::default()),
            http: http.clone(),
            metadata_sources: crate::default_metadata_sources(http.clone(), None),
            sync_services: crate::default_sync_services(
                http,
                ryn_sync::DeveloperKey {
                    key: "k".into(),
                    secret: "s".into(),
                },
            ),
            dictionaries: ryn_dict::Dictionaries::default(),
            speaker: Arc::new(ryn_speech::Silent),
        },
    )
    .unwrap()
}

/// Pauses the first open of the store of `paused`, just before its log replays. The open
/// sends on the first channel when it pauses, and goes on when the second channel sends or
/// drops. A test keeps the sender in its scope, so a failed assertion drops it and the
/// paused open ends.
fn pause_first_open(core: &Core, paused: &LibraryId) -> (mpsc::Receiver<()>, mpsc::Sender<()>) {
    let (entered_tx, entered_rx) = mpsc::channel();
    let (gate_tx, gate_rx) = mpsc::channel::<()>();
    let gate = std::sync::Mutex::new(gate_rx);
    let first = AtomicBool::new(true);
    let paused = paused.clone();
    *core.open_pause.lock() = Some(Arc::new(move |id: &LibraryId| {
        if *id == paused && first.swap(false, Ordering::SeqCst) {
            let _ = entered_tx.send(());
            let _ = gate.lock().unwrap().recv();
        }
    }));
    (entered_rx, gate_tx)
}

/// Two libraries whose stores are closed.
fn two_closed_libraries(core: &Core) -> (LibraryId, LibraryId) {
    let a = core.create_library("A").unwrap().id;
    let b = core.create_library("B").unwrap().id;
    core.close_all();
    assert!(core.stores.lock().is_empty());
    (a, b)
}

/// Waits until `done` is true, at most [`WAIT`].
fn wait_until(what: &str, done: impl Fn() -> bool) {
    let started = Instant::now();
    while !done() {
        assert!(started.elapsed() < WAIT, "{what}");
        std::thread::sleep(Duration::from_millis(1));
    }
}

#[test]
fn a_library_opens_while_another_library_replays_its_log() {
    let dir = tempfile::tempdir().unwrap();
    let core = core(dir.path());
    let (a, b) = two_closed_libraries(&core);
    let (entered, gate_tx) = pause_first_open(&core, &a);
    std::thread::scope(|scope| {
        let gate = gate_tx;
        let (core, a, b) = (&core, &a, &b);
        let (first_tx, first_rx) = mpsc::channel();
        scope.spawn(move || {
            let _ = first_tx.send(core.store(a));
        });
        entered
            .recv_timeout(WAIT)
            .expect("the open of A pauses before its log replays");

        let (other_tx, other_rx) = mpsc::channel();
        scope.spawn(move || {
            let _ = other_tx.send(core.with_store(b, |_| Ok(())));
        });
        other_rx
            .recv_timeout(WAIT)
            .expect("B opens while A replays its log")
            .unwrap();

        let (second_tx, second_rx) = mpsc::channel();
        scope.spawn(move || {
            let _ = second_tx.send(core.store(a));
        });
        assert!(
            matches!(
                second_rx.recv_timeout(Duration::from_millis(300)),
                Err(mpsc::RecvTimeoutError::Timeout)
            ),
            "a second call of A waits for the open of A"
        );

        drop(gate);
        let first = first_rx.recv_timeout(WAIT).unwrap().unwrap();
        let second = second_rx.recv_timeout(WAIT).unwrap().unwrap();
        assert!(Arc::ptr_eq(&first, &second), "both calls get one store");
        assert!(Arc::ptr_eq(&first, &core.store(a).unwrap()));
    });
}

#[test]
fn a_close_during_an_open_gives_the_call_an_error_and_keeps_no_store() {
    let dir = tempfile::tempdir().unwrap();
    let core = core(dir.path());
    let (a, _) = two_closed_libraries(&core);
    let (entered, gate_tx) = pause_first_open(&core, &a);
    std::thread::scope(|scope| {
        let gate = gate_tx;
        let (core, a) = (&core, &a);
        let (opened_tx, opened_rx) = mpsc::channel();
        scope.spawn(move || {
            let _ = opened_tx.send(core.with_store(a, |_| Ok(())));
        });
        entered
            .recv_timeout(WAIT)
            .expect("the open of A pauses before its log replays");
        let slot = core.stores.lock().get(a).cloned().expect("A has a slot");

        let (closed_tx, closed_rx) = mpsc::channel();
        scope.spawn(move || {
            core.close_all();
            let _ = closed_tx.send(());
        });
        // The close takes the slot out of the map and marks it, then waits for the open.
        wait_until("the close marks the slot of A", || slot.is_closed());
        assert!(!core.stores.lock().contains_key(a));

        drop(gate);
        let error = opened_rx.recv_timeout(WAIT).unwrap().unwrap_err();
        assert_eq!(error.kind, ErrorKind::Network);
        assert_eq!(error.message, crate::libraries_closed().message);
        closed_rx.recv_timeout(WAIT).expect("the close ends");
        assert!(
            slot.store.lock().is_none(),
            "the closed slot keeps no store"
        );
        assert!(!core.stores.lock().contains_key(a), "no store of A is open");
    });
    // The next call opens the library again.
    core.with_store(&a, |_| Ok(())).unwrap();
}

#[test]
fn a_call_that_waits_for_a_slot_that_a_close_takes_opens_a_new_slot() {
    let dir = tempfile::tempdir().unwrap();
    let core = core(dir.path());
    let (a, _) = two_closed_libraries(&core);
    let old = core.store(&a).unwrap();
    let slot = core.stores.lock().get(&a).cloned().unwrap();
    std::thread::scope(|scope| {
        let (core, a) = (&core, &a);
        let held = slot.store.lock();
        let (opened_tx, opened_rx) = mpsc::channel();
        scope.spawn(move || {
            let _ = opened_tx.send(core.store(a));
        });
        // The map, this test, and the call hold the slot: the call waits for its lock.
        wait_until("the call takes the slot of A", || {
            Arc::strong_count(&slot) == 3
        });

        let (closed_tx, closed_rx) = mpsc::channel();
        scope.spawn(move || {
            core.close_all();
            let _ = closed_tx.send(());
        });
        wait_until("the close marks the slot of A", || slot.is_closed());
        drop(held);

        let new = opened_rx.recv_timeout(WAIT).unwrap().unwrap();
        closed_rx.recv_timeout(WAIT).expect("the close ends");
        assert!(!Arc::ptr_eq(&old, &new), "the call opens the store again");
        assert!(
            crate::lock_store(&old).is_err(),
            "the close closed the old store"
        );
        assert!(crate::lock_store(&new).is_ok(), "the new store is open");
        let current = core.stores.lock().get(a).cloned().unwrap();
        assert!(!Arc::ptr_eq(&current, &slot), "the call made a new slot");
    });
}
