//! The time limit of a preview. A parser has no way to stop in the middle, so the read runs
//! on a thread of its own, and the caller stops waiting for it.

use std::sync::atomic::{AtomicU8, AtomicUsize, Ordering};
use std::sync::{Arc, mpsc};
use std::thread;
use std::time::{Duration, Instant};

use crate::PreviewError;

/// The stack of a read. A parser that recurses has room, as in the conversion, and a page
/// of the stack that nothing touches takes no memory.
const STACK: usize = 256 << 20;

/// The reads that may go on past their time limit. Such a read goes on until its parser
/// ends. This limit keeps the memory of such reads small while the reader goes from file to
/// file.
const MAX_LATE: usize = 2;

static LATE: AtomicUsize = AtomicUsize::new(0);

const RUNNING: u8 = 0;
const ENDED: u8 = 1;
const LEFT: u8 = 2;

/// The state of one read, between its thread and the caller that waits for it.
#[derive(Clone)]
struct Read(Arc<AtomicU8>);

impl Read {
    /// The caller stops waiting. A read that still runs now counts as late.
    fn leave(&self) {
        LATE.fetch_add(1, Ordering::SeqCst);
        let left = self
            .0
            .compare_exchange(RUNNING, LEFT, Ordering::SeqCst, Ordering::SeqCst);
        if left.is_err() {
            LATE.fetch_sub(1, Ordering::SeqCst);
        }
    }
}

/// Ends a read on its thread, also after a panic.
struct End(Read);

impl Drop for End {
    fn drop(&mut self) {
        if self.0.0.swap(ENDED, Ordering::SeqCst) == LEFT {
            LATE.fetch_sub(1, Ordering::SeqCst);
        }
    }
}

enum Step<A, B> {
    First(Result<A, PreviewError>),
    Second(B),
}

/// Runs `first`, then `second`, on one thread, for at most `time`. Gives the result of
/// `first` and, if it came in time, the result of `second`. A `first` that is late or that
/// panics is an error. A `second` that is late or that panics gives `None`.
pub(crate) fn within<A, B>(
    time: Duration,
    first: impl FnOnce() -> Result<A, PreviewError> + Send + 'static,
    second: impl FnOnce() -> B + Send + 'static,
) -> Result<(A, Option<B>), PreviewError>
where
    A: Send + 'static,
    B: Send + 'static,
{
    if LATE.load(Ordering::SeqCst) >= MAX_LATE {
        return Err(PreviewError::Busy);
    }
    let read = Read(Arc::new(AtomicU8::new(RUNNING)));
    let end = End(read.clone());
    let deadline = Instant::now() + time;
    let (sender, receiver) = mpsc::channel();
    thread::Builder::new()
        .name("preview".to_owned())
        .stack_size(STACK)
        .spawn(move || {
            let _end = end;
            let result = first();
            let go_on = result.is_ok();
            // The caller may have stopped waiting: then nothing receives.
            if sender.send(Step::First(result)).is_ok() && go_on {
                let _ = sender.send(Step::Second(second()));
            }
        })
        .map_err(|error| PreviewError::Unreadable(error.to_string()))?;
    let first = match receiver.recv_timeout(time) {
        Ok(Step::First(result)) => result?,
        Ok(Step::Second(_)) => unreachable!("the thread sends `Step::First` first"),
        Err(mpsc::RecvTimeoutError::Timeout) => {
            read.leave();
            return Err(PreviewError::TimedOut);
        }
        Err(mpsc::RecvTimeoutError::Disconnected) => {
            // Not UI text: the reason of an error that the extension gives the system, which then shows its own preview: for developers.
            return Err(PreviewError::Unreadable("the reader stopped".to_owned()));
        }
    };
    let left = deadline.saturating_duration_since(Instant::now());
    let second = match receiver.recv_timeout(left) {
        Ok(Step::Second(value)) => Some(value),
        _ => {
            read.leave();
            None
        }
    };
    Ok((first, second))
}

#[cfg(test)]
#[path = "limit_tests.rs"]
mod tests;
