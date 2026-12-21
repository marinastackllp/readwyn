use std::cell::{Cell, RefCell};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use super::*;

thread_local! {
    /// What the session did on this thread: `ask` ([`Bound::ask`]), `upload`, `settle`
    /// (`crate::responder`).
    static EVENTS: RefCell<Vec<&'static str>> = const { RefCell::new(Vec::new()) };
    /// The number of requests that read no file ([`Bound::ask`]) that run on this thread
    /// before one drops as at its limit. `None`: none drops.
    static ASKS_BEFORE_DROP: Cell<Option<usize>> = const { Cell::new(None) };
}

/// Notes `event` on this thread.
pub(crate) fn note(event: &'static str) {
    EVENTS.with(|events| events.borrow_mut().push(event));
}

/// The events of this thread since the last call.
pub(crate) fn take_events() -> Vec<&'static str> {
    EVENTS.with(|events| events.take())
}

/// True if the request that [`Bound::ask`] starts now drops: the seam of the tests that stop
/// a job at each of its requests ([`drop_ask_after`]).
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

/// On the thread of the caller (the thread of a device in a job): after `asks` requests
/// that read no file, the next one drops at once, with [`MtpError::Busy`]. `None`: none
/// drops. Gives true if the drop that was set before did not happen.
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

/// A job that runs to its end, as a job that writes does, keeps the
/// thread after the limit of its caller.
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

/// A request that ends after `after`, with the answer 1: a device that answers late. The
/// request gives the thread back between its polls, as a USB transfer does.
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

/// A request that does not end in time drops at its deadline: the answer is busy, and the
/// future is gone (its drop ran).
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

/// A request that ends gives its answer; a deadline that passed drops a request before it
/// starts.
#[test]
fn a_request_in_time_gives_its_answer() {
    let later = Instant::now() + Duration::from_secs(5);
    assert_eq!(block_on_until(async { 7 }, later), Ok(7));
    let past = Instant::now();
    assert_eq!(block_on_until(async { 7 }, past), Err(MtpError::Busy));
}

/// A request that reads no file has the call limit, also in a job that writes, and also
/// before the deadline of a job that reads. In a job that writes, a transfer has no limit.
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
