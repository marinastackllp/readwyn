use std::sync::mpsc::channel;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use super::*;

#[test]
fn a_chain_of_threads_ends_before_the_call_returns() {
    crate::own_process!();
    let (go, mut waits) = channel::<()>();
    let done = Arc::new(Mutex::new(Vec::new()));
    let threads: Vec<_> = (0..4)
        .map(|number| {
            let (next, next_waits) = channel::<()>();
            let waits = std::mem::replace(&mut waits, next_waits);
            let done = done.clone();
            std::thread::spawn(move || {
                waits.recv().unwrap();
                let began = Instant::now();
                while began.elapsed() < Duration::from_millis(2) {}
                done.lock().unwrap().push(number);
                next.send(()).ok();
            })
        })
        .collect();
    until_the_other_threads_wait();
    assert_eq!(*done.lock().unwrap(), [0; 0]);
    go.send(()).unwrap();
    until_the_other_threads_wait();
    assert_eq!(*done.lock().unwrap(), [0, 1, 2, 3]);
    threads.into_iter().for_each(|one| one.join().unwrap());
}

#[test]
fn two_threads_in_the_call_do_not_wait_for_each_other() {
    crate::own_process!();
    std::thread::scope(|scope| {
        scope.spawn(until_the_other_threads_wait);
        until_the_other_threads_wait();
    });
}

#[test]
fn a_lock_that_a_child_holds_for_a_moment_is_taken_after_it() {
    let mut answers = [None, None, Some("the lock")].into_iter();
    let lock = until_the_lock_is_free(|| answers.next().expect("no try after the lock"));
    assert_eq!(lock, "the lock");
}
