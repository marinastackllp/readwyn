//! A long work of one process (an audiobook, the download of a dictionary) that the app and each
//! command of `readwyn-cli` can see and stop. The process that works holds the lock file.

use std::fs::{self, OpenOptions, TryLockError};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, RecvTimeoutError, Sender};
use std::thread::JoinHandle;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

const STEP: Duration = Duration::from_millis(if cfg!(test) { 10 } else { 500 });

const HELD_PAUSE: Duration = Duration::from_millis(if cfg!(test) { 5 } else { 50 });

pub const END_STAYS: Duration = Duration::from_secs(12 * 60 * 60);

#[derive(Serialize, Deserialize)]
struct Shared<S> {
    run: String,
    #[serde(default = "Option::default")]
    state: Option<S>,
    #[serde(default)]
    failed: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Elsewhere<S> {
    Runs(S),
    Failed(String),
}

#[derive(Debug, Clone)]
pub struct SharedWork {
    lock: PathBuf,
}

impl SharedWork {
    pub fn new(lock: PathBuf) -> SharedWork {
        SharedWork { lock }
    }

    pub fn lock(&self) -> &Path {
        &self.lock
    }

    fn state_file(&self) -> PathBuf {
        self.lock.with_extension("state")
    }

    fn stop_file(&self) -> PathBuf {
        self.lock.with_extension("stop")
    }

    fn read<S: DeserializeOwned>(&self) -> Option<Shared<S>> {
        serde_json::from_slice(&fs::read(self.state_file()).ok()?).ok()
    }

    fn write<S: Serialize>(&self, shared: &Shared<S>) {
        let written = serde_json::to_vec(shared)
            .map_err(std::io::Error::other)
            .and_then(|json| ryn_api::fs_temp::replace_without_sync(&self.state_file(), &json));
        if let Err(error) = written {
            log::warn!("the state of a long work: {}: {error}", self.lock.display());
        }
    }

    fn is_held(&self) -> bool {
        OpenOptions::new()
            .read(true)
            .open(&self.lock)
            .is_ok_and(|file| matches!(file.try_lock_shared(), Err(TryLockError::WouldBlock)))
    }

    fn is_stopped(&self, run: &str) -> bool {
        fs::read_to_string(self.stop_file()).is_ok_and(|stopped| stopped == run)
    }

    /// The end of a stopped run removes the state and then the stop, so a run without a stop goes on
    /// only if its state is still there.
    fn goes_on(&self, run: &str) -> bool {
        !self.is_stopped(run)
            && self
                .read::<serde::de::IgnoredAny>()
                .is_some_and(|shared| shared.run == run)
    }

    pub fn elsewhere<S: DeserializeOwned>(&self) -> Option<Elsewhere<S>> {
        let shared = self.read::<S>()?;
        if self.is_held() {
            return shared
                .state
                .filter(|_| self.goes_on(&shared.run))
                .map(Elsewhere::Runs);
        }
        let ended = fs::metadata(self.state_file()).ok()?.modified().ok()?;
        let age = ended.elapsed().unwrap_or_default();
        shared
            .failed
            .filter(|_| age < END_STAYS)
            .map(Elsewhere::Failed)
    }

    pub fn stop(&self) {
        self.stop_if(|| true);
    }

    /// `is_due` comes after the read of the run: the stop then reaches no run that starts later.
    pub fn stop_if(&self, is_due: impl FnOnce() -> bool) {
        let Some(shared) = self.read::<serde::de::IgnoredAny>() else {
            return;
        };
        if !is_due() {
            return;
        }
        if !self.is_held() {
            self.forget();
            return;
        }
        let stop = self.stop_file();
        if let Err(error) = ryn_api::fs_temp::replace_without_sync(&stop, shared.run.as_bytes()) {
            log::warn!("the stop of a long work: {}: {error}", stop.display());
        }
    }

    /// The caller does not work itself: the wait would be for its own lock.
    pub fn wait_for_the_end(&self, limit: Duration) {
        let end = Instant::now() + limit;
        while self.is_held() && Instant::now() < end {
            std::thread::sleep(HELD_PAUSE);
        }
    }

    fn forget(&self) {
        for file in [self.state_file(), self.stop_file()] {
            let _ = fs::remove_file(file);
        }
    }

    /// The caller holds the lock until after [`Sharing::end`].
    pub fn share<S: Serialize>(
        &self,
        state: impl Fn() -> S + Send + 'static,
        stop: Arc<AtomicBool>,
    ) -> Sharing {
        let since = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default();
        let run = format!("{}-{}", std::process::id(), since.as_nanos());
        let shown = |run: &str, state: S| Shared {
            run: run.to_owned(),
            state: Some(state),
            failed: None,
        };
        self.write(&shown(&run, state()));
        let (end, ended) = mpsc::channel();
        let thread = std::thread::Builder::new()
            // Not UI text: the name of a thread.
            .name("ryn-shared-work".to_owned())
            .spawn({
                let (work, run) = (self.clone(), run.clone());
                move || {
                    while ended.recv_timeout(STEP) == Err(RecvTimeoutError::Timeout) {
                        if work.is_stopped(&run) {
                            stop.store(true, Ordering::SeqCst);
                        } else {
                            work.write(&shown(&run, state()));
                        }
                    }
                }
            });
        if let Err(error) = &thread {
            log::warn!("the thread of a shared work did not start: {error}");
        }
        Sharing {
            work: self.clone(),
            run,
            thread: thread.ok().map(|thread| (end, thread)),
        }
    }
}

pub struct Sharing {
    work: SharedWork,
    run: String,
    thread: Option<(Sender<()>, JoinHandle<()>)>,
}

impl Sharing {
    pub fn end(mut self, failed: Option<&str>) {
        self.end_thread();
        if let Some(message) = failed
            && !self.work.is_stopped(&self.run)
        {
            self.work.write(&Shared::<()> {
                run: std::mem::take(&mut self.run),
                state: None,
                failed: Some(message.to_owned()),
            });
        } else {
            self.work.forget();
        }
    }

    fn end_thread(&mut self) {
        if let Some((end, thread)) = self.thread.take() {
            drop(end);
            let _ = thread.join();
        }
    }
}

impl Drop for Sharing {
    fn drop(&mut self) {
        self.end_thread();
    }
}

#[cfg(test)]
#[path = "shared_work_tests.rs"]
mod tests;
