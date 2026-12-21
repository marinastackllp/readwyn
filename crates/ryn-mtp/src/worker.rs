//! The thread of one MTP device. `mtp-rs` is async and needs no runtime of its own: each
//! job runs its futures on this thread. The caller waits for the answer at most the time
//! limit of the call, and the job gets the end of that wait as its deadline.
//!
//! Each request that reads no file (a listing, the description of an object or of the
//! storage) has the call limit ([`crate::Limits::call`]) through [`Bound::ask`], also in a
//! job that writes. In a job that reads, a transfer of a file has the deadline of the job
//! ([`Bound::transfer`]). At its limit, the future of the request drops: the thread is free
//! again, and the buffer of the request stops growing. This is a bound in time. A bound in
//! memory needs a cap on the bytes of one request in `mtp-rs` (`crate::responder::Limits`).
//!
//! A drop in the middle of a request is safe: `mtp-rs` marks the session
//! (`TransactionScope`), and its next request first ends the transaction that stopped
//! (`recover_if_needed`): a cancel and a drain of the pipe, or on Android a read of the rest
//! of the transfer, before it sends its own command. On Windows a drop only ends the wait
//! (`crate::usb`).
//!
//! An upload, a rename, a delete, a new folder, and the close never run under a timer: a
//! drop could stop a write in the middle. The requests that `mtp-rs` sends inside an upload
//! have no limit either: the `GetObjectInfo` that reads back the date of an upload that the
//! device held open (`learn_dates`), and the `GetObjectInfo` that asks if the object of an
//! upload whose source stopped is gone. A limit on them would cut the upload. A job that
//! writes ignores its deadline: its caller gets [`MtpError::Busy`] at the limit, and the
//! thread finishes the job when the device answers: the Windows Portable Devices stack can
//! stop a call for minutes (`docs/devices/kindle.md`, "Kindles that connect over MTP").
//!
//! If a listing of a job that writes passes the limit, the job stops there with
//! [`MtpError::Busy`]: the user reads the message `mtp-busy` ("The Kindle is busy and does
//! not answer. Wait a moment, then try again."). The device
//! then holds the state before the write, or the new file in place with a hidden old file
//! (`.ryn-old`) or a hidden whole copy (`.ryn-new`); the next list of the folder deletes the
//! old file or puts the copy in place (`crate::replace::recover`).

use std::future::Future;
use std::pin::pin;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc;
use std::task::{Context, Poll};
use std::time::{Duration, Instant};

use futures::task::ArcWake;
use parking_lot::Mutex;

use crate::MtpError;

type Job<S> = Box<dyn FnOnce(&mut S) + Send>;

/// A thread that owns the state `S` of one device and runs its jobs in turn.
pub(crate) struct Worker<S: 'static> {
    jobs: Mutex<Option<mpsc::Sender<Job<S>>>>,
    /// True while a job runs: a job that passed its time limit keeps the thread.
    running: Arc<AtomicBool>,
}

impl<S: Send + 'static> Worker<S> {
    /// Starts the thread with the state `state`. The thread ends when the worker drops and
    /// the last job ends.
    pub(crate) fn start(state: S) -> Result<Worker<S>, MtpError> {
        let (sender, receiver) = mpsc::channel::<Job<S>>();
        let running = Arc::new(AtomicBool::new(false));
        let flag = running.clone();
        std::thread::Builder::new()
            // Not UI text: the name of a thread.
            .name("readwyn-mtp".to_owned())
            .spawn(move || {
                let mut state = state;
                for job in receiver {
                    flag.store(true, Ordering::SeqCst);
                    job(&mut state);
                    flag.store(false, Ordering::SeqCst);
                }
            })
            .map_err(|e| MtpError::Local(e.to_string()))?;
        Ok(Worker {
            jobs: Mutex::new(Some(sender)),
            running,
        })
    }

    /// Runs `job` on the thread and waits at most `limit` for its answer. The job gets the
    /// end of the wait as its deadline: `None` if the limit is too far for the clock. A job
    /// that does not answer in time gives [`MtpError::Busy`]; its answer then goes nowhere.
    pub(crate) fn run<T: Send + 'static>(
        &self,
        limit: Duration,
        job: impl FnOnce(&mut S, Option<Instant>) -> Result<T, MtpError> + Send + 'static,
    ) -> Result<T, MtpError> {
        let deadline = Instant::now().checked_add(limit);
        let (answer, wait) = mpsc::sync_channel(1);
        let running = self.running.clone();
        let sent = self.jobs.lock().as_ref().is_some_and(|jobs| {
            jobs.send(Box::new(move |state| {
                let result = job(state, deadline);
                // The thread is free before the caller hears the answer: a check of the
                // state right after the answer never finds the job running.
                running.store(false, Ordering::SeqCst);
                let _ = answer.send(result);
            }))
            .is_ok()
        });
        if !sent {
            return Err(MtpError::Gone);
        }
        match wait.recv_timeout(limit) {
            Ok(result) => result,
            Err(mpsc::RecvTimeoutError::Timeout) => Err(MtpError::Busy),
            // The job panicked: the thread is gone.
            Err(mpsc::RecvTimeoutError::Disconnected) => Err(MtpError::Gone),
        }
    }

    /// True while a job runs, also one whose caller stopped waiting.
    pub(crate) fn busy(&self) -> bool {
        self.running.load(Ordering::SeqCst)
    }

    /// Takes no new job. The thread ends after the jobs that it has.
    pub(crate) fn stop(&self) {
        self.jobs.lock().take();
    }
}

/// The time that a job gives each of its requests. A job that writes has no deadline.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Bound {
    /// The end of the wait of the caller, in a job that reads. `None`: no deadline.
    pub(crate) deadline: Option<Instant>,
    /// The limit of one request that reads no file: [`crate::Limits::call`]. The tests set
    /// a shorter one.
    pub(crate) call: Duration,
}

impl Bound {
    /// Runs a request that reads no file: a listing, or the description of an object or
    /// of the storage. It drops after the call limit or at the deadline, whichever comes
    /// first.
    pub(crate) fn ask<F: Future>(self, request: F) -> Result<F::Output, MtpError> {
        #[cfg(test)]
        tests::note("ask");
        #[cfg(test)]
        if tests::drops_now() {
            return Err(MtpError::Busy);
        }
        let limit = Instant::now().checked_add(self.call);
        let end = match (self.deadline, limit) {
            (Some(deadline), Some(limit)) => Some(deadline.min(limit)),
            (deadline, limit) => deadline.or(limit),
        };
        self.until(request, end)
    }

    /// Runs a request that moves a file, or opens the session. It drops at the deadline; in
    /// a job that writes, it runs to its end.
    pub(crate) fn transfer<F: Future>(self, request: F) -> Result<F::Output, MtpError> {
        self.until(request, self.deadline)
    }

    /// `request` on this thread, to its end or to `end`. `None`: to its end.
    fn until<F: Future>(self, request: F, end: Option<Instant>) -> Result<F::Output, MtpError> {
        match end {
            Some(end) => block_on_until(request, end),
            None => Ok(futures::executor::block_on(request)),
        }
    }
}

/// Runs `future` on this thread to its end, or until `deadline`: then the future drops,
/// and the answer is [`MtpError::Busy`], the fault of a device that does not answer in time.
/// A deadline that passed drops the future before its first poll.
pub(crate) fn block_on_until<F: Future>(
    future: F,
    deadline: Instant,
) -> Result<F::Output, MtpError> {
    let waker = futures::task::waker(Arc::new(Unpark(std::thread::current())));
    let mut context = Context::from_waker(&waker);
    let mut future = pin!(future);
    loop {
        if Instant::now() >= deadline {
            return Err(MtpError::Busy);
        }
        if let Poll::Ready(output) = future.as_mut().poll(&mut context) {
            return Ok(output);
        }
        std::thread::park_timeout(deadline.saturating_duration_since(Instant::now()));
    }
}

/// Wakes the thread that waits in [`block_on_until`].
struct Unpark(std::thread::Thread);

impl ArcWake for Unpark {
    fn wake_by_ref(unpark: &Arc<Self>) {
        unpark.0.unpark();
    }
}

#[cfg(test)]
#[path = "worker_tests.rs"]
pub(crate) mod tests;

#[cfg(test)]
#[path = "worker_endless_tests.rs"]
mod endless_tests;
