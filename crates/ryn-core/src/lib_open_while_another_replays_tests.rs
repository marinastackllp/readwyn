use std::sync::{Arc, mpsc};

use ryn_api::calls::*;
use ryn_api::{ErrorKind, LibraryId};

use crate::Core;
use crate::test_support::{WAIT, core, pause_first_open, wait_until};

fn two_closed_libraries(core: &Core) -> (LibraryId, LibraryId) {
    let a = core.create_library("A").unwrap().id;
    let b = core.create_library("B").unwrap().id;
    core.close_all();
    assert!(core.stores.lock().is_empty());
    (a, b)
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
        // The map, this test, and the two calls hold the slot.
        let slot = core.stores.lock().get(a).cloned().unwrap();
        wait_until("the second call of A takes the slot of A", || {
            Arc::strong_count(&slot) == 4
        });
        assert!(
            second_rx.try_recv().is_err(),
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
        // The map, this test, and the call hold the slot.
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
