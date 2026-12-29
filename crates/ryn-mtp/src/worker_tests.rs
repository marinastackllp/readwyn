use std::cell::{Cell, RefCell};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use super::*;

thread_local! {
    static EVENTS: RefCell<Vec<&'static str>> = const { RefCell::new(Vec::new()) };
    static ASKS_BEFORE_DROP: Cell<Option<usize>> = const { Cell::new(None) };
}

pub(crate) fn note(event: &'static str) {
    EVENTS.with(|events| events.borrow_mut().push(event));
}

pub(crate) fn take_events() -> Vec<&'static str> {
    EVENTS.with(|events| events.take())
}

pub(super) fn drops_now() -> bool {
    ASKS_BEFORE_DROP.with(|left| match left.get() {
        Some(0) => {
            left.set(None);
            true
        }
        Some(n) => {
            left.set(Some(n - 1));
            false
        }
        None => false,
    })
}

pub(crate) fn drop_ask_after(asks: Option<usize>) -> bool {
    ASKS_BEFORE_DROP.with(|left| left.replace(asks).is_some())
}

#[test]
fn a_job_gives_its_answer() {
    let worker = Worker::start(41u32).unwrap();
    let answer = worker
        .run(Duration::from_secs(5), |state, _| {
            *state += 1;
            Ok(*state)
        })
        .unwrap();
    assert_eq!(answer, 42);
}

#[test]
fn a_job_past_its_time_limit_is_busy_and_the_next_job_waits_for_it() {
    let worker = Worker::start(Vec::new()).unwrap();
    let (started, wait_for_start) = mpsc::channel();
    let (release, released) = mpsc::channel::<()>();
    let late = worker.run(Duration::from_millis(10), move |done: &mut Vec<u32>, _| {
        started.send(()).unwrap();
        released.recv().unwrap();
        done.push(1);
        Ok(1)
    });
    assert_eq!(late, Err(MtpError::Busy));
    wait_for_start.recv().unwrap();
    assert!(worker.busy(), "the thread still runs the late job");
    release.send(()).unwrap();
    let next = worker.run(Duration::from_secs(20), |done, _| {
        done.push(2);
        Ok(done.clone())
    });
    assert_eq!(next, Ok(vec![1, 2]));
    assert!(!worker.busy());
}

#[test]
fn a_stopped_worker_takes_no_job() {
    let worker = Worker::start(()).unwrap();
    worker.stop();
    assert_eq!(
        worker.run(Duration::from_secs(1), |_, _| Ok(())),
        Err(MtpError::Gone)
    );
}

#[test]
fn a_request_drops_at_its_deadline() {
    struct Dropped(Arc<AtomicBool>);
    impl Drop for Dropped {
        fn drop(&mut self) {
            self.0.store(true, Ordering::SeqCst);
        }
    }
    let dropped = Arc::new(AtomicBool::new(false));
    let guard = Dropped(dropped.clone());
    let deadline = Instant::now() + Duration::from_millis(10);
    let answer = block_on_until(
        async move {
            let _guard = guard;
            std::future::pending::<u32>().await
        },
        deadline,
    );
    assert_eq!(answer, Err(MtpError::Busy));
    assert!(Instant::now() >= deadline);
    assert!(dropped.load(Ordering::SeqCst));
}

#[test]
fn a_request_in_time_gives_its_answer() {
    let later = Instant::now() + Duration::from_secs(20);
    assert_eq!(block_on_until(async { 7 }, later), Ok(7));
    let past = Instant::now();
    assert_eq!(block_on_until(async { 7 }, past), Err(MtpError::Busy));
}

#[test]
fn the_call_limit_bounds_a_request_that_reads_no_file_and_a_write_has_none() {
    let now = Instant::now();
    let later = Some(now + Duration::from_secs(60));
    let (none, long) = (Duration::ZERO, Duration::from_secs(60));
    for (deadline, call, transfers, asks) in [
        (None, none, true, false),
        (None, long, true, true),
        (later, none, true, false),
        (later, long, true, true),
        (Some(now), long, false, false),
    ] {
        let bound = Bound { deadline, call };
        let answer = |given: bool| if given { Ok(7) } else { Err(MtpError::Busy) };
        let case = format!("deadline {deadline:?}, call {call:?}");
        assert_eq!(bound.transfer(async { 7 }), answer(transfers), "{case}");
        assert_eq!(bound.ask(async { 7 }), answer(asks), "{case}");
    }
}
