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
    let worker = Worker::start(()).unwrap();
    let late = worker.run(Duration::from_millis(50), |_, _| {
        std::thread::sleep(Duration::from_millis(400));
        Ok(1)
    });
    assert_eq!(late, Err(MtpError::Busy));
    assert!(worker.busy(), "the thread still runs the late job");
    let next = worker.run(Duration::from_secs(5), |_, _| Ok(2));
    assert_eq!(next, Ok(2));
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

fn late(after: Duration) -> impl Future<Output = u32> {
    let end = Instant::now() + after;
    futures::future::poll_fn(move |context| {
        if Instant::now() >= end {
            return std::task::Poll::Ready(1);
        }
        std::thread::sleep(Duration::from_millis(1));
        context.waker().wake_by_ref();
        std::task::Poll::Pending
    })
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
    let start = Instant::now();
    let answer = block_on_until(
        async move {
            let _guard = guard;
            late(Duration::from_secs(3)).await
        },
        start + Duration::from_millis(100),
    );
    assert_eq!(answer, Err(MtpError::Busy));
    assert!(start.elapsed() >= Duration::from_millis(100));
    assert!(dropped.load(Ordering::SeqCst));
}

#[test]
fn a_request_in_time_gives_its_answer() {
    let later = Instant::now() + Duration::from_secs(5);
    assert_eq!(block_on_until(async { 7 }, later), Ok(7));
    let past = Instant::now();
    assert_eq!(block_on_until(async { 7 }, past), Err(MtpError::Busy));
}

#[test]
fn the_call_limit_bounds_a_request_that_reads_no_file_and_a_write_has_none() {
    let write = Bound {
        deadline: None,
        call: Duration::from_millis(50),
    };
    assert_eq!(write.transfer(late(Duration::from_millis(200))), Ok(1));
    assert_eq!(write.ask(late(Duration::from_secs(3))), Err(MtpError::Busy));
    let read = Bound {
        deadline: Some(Instant::now() + Duration::from_secs(20)),
        call: Duration::from_millis(50),
    };
    let start = Instant::now();
    assert_eq!(read.ask(late(Duration::from_secs(3))), Err(MtpError::Busy));
    assert!(start.elapsed() < Duration::from_secs(5));
    let transfer = Bound {
        deadline: Some(Instant::now() + Duration::from_millis(50)),
        call: Duration::from_secs(20),
    };
    assert_eq!(
        transfer.transfer(late(Duration::from_secs(3))),
        Err(MtpError::Busy)
    );
}
