//! A job that writes ignores its deadline: its caller gets [`MtpError::Busy`] at the limit, and the
//! thread finishes the job when the device answers.

use std::future::Future;
use std::pin::pin;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::mpsc;
use std::task::{Context, Poll};
use std::time::{Duration, Instant};

use futures::task::ArcWake;
use parking_lot::Mutex;

use crate::MtpError;

type Job<S> = Box<dyn FnOnce(&mut S) + Send>;

pub(crate) struct Worker<S: 'static> {
    jobs: Mutex<Option<mpsc::Sender<Job<S>>>>,
    running: Arc<AtomicBool>,
    writes: Writes,
}

#[derive(Clone, Default)]
pub(crate) struct Writes(Arc<AtomicUsize>);

impl Writes {
    #[must_use = "the write ends when the guard drops"]
    pub(crate) fn begin(&self) -> WriteGuard {
        self.0.fetch_add(1, Ordering::SeqCst);
        WriteGuard(self.clone())
    }

    pub(crate) fn any(&self) -> bool {
        self.0.load(Ordering::SeqCst) > 0
    }
}

pub(crate) struct WriteGuard(Writes);

impl Drop for WriteGuard {
    fn drop(&mut self) {
        self.0.0.fetch_sub(1, Ordering::SeqCst);
    }
}

impl<S: Send + 'static> Worker<S> {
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
            .map_err(|_| MtpError::Local(ryn_api::fault::Fault::LowMemory.message()))?;
        Ok(Worker {
            jobs: Mutex::new(Some(sender)),
            running,
            writes: Writes::default(),
        })
    }

    pub(crate) fn run_write<T: Send + 'static>(
        &self,
        limit: Duration,
        job: impl FnOnce(&mut S) -> Result<T, MtpError> + Send + 'static,
    ) -> Result<T, MtpError> {
        let write = self.writes.begin();
        self.run(limit, move |state, _| {
            let _write = write;
            job(state)
        })
    }

    pub(crate) fn writes(&self) -> &Writes {
        &self.writes
    }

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
                // Before the answer: a check right after it must not find the job running.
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
            Err(mpsc::RecvTimeoutError::Disconnected) => Err(MtpError::Gone),
        }
    }

    pub(crate) fn busy(&self) -> bool {
        self.running.load(Ordering::SeqCst)
    }

    pub(crate) fn stop(&self) {
        self.jobs.lock().take();
    }
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct Bound {
    pub(crate) deadline: Option<Instant>,
    pub(crate) call: Duration,
}

impl Bound {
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

    pub(crate) fn transfer<F: Future>(self, request: F) -> Result<F::Output, MtpError> {
        self.until(request, self.deadline)
    }

    fn until<F: Future>(self, request: F, end: Option<Instant>) -> Result<F::Output, MtpError> {
        match end {
            Some(end) => block_on_until(request, end),
            None => Ok(futures::executor::block_on(request)),
        }
    }
}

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
