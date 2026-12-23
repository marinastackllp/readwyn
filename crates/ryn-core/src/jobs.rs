//! Jobs: an import from calibre, a compaction, and "Find better covers" run in the
//! background, with progress and Stop (`docs/features.md` rows 1, 9, and 24). The run of an
//! import is in `ryn_add::import`, and the run of "Find better covers" is in `ryn-details`.
//!
//! A compaction holds the library lock while it runs.

use ryn_text::text;
use std::collections::HashSet;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

use parking_lot::{Condvar, Mutex};
use ryn_api::health::{DetailField, FoundDetails};
use ryn_api::{
    ApiError, ApiResult, BookId, FoundCovers, Job, JobId, JobKind, JobState, LibraryId, Timestamp,
};
use serde::{Deserialize, Serialize};

use crate::config::{Paths, Registry};
use crate::{Core, lock_store, store_error};

/// The most warnings that a job keeps: 1,000. The warnings past it are counted, and one more
/// warning gives the count when the job ends. A real import gives a few warnings for each
/// book with a problem; a crafted library can give a warning for each of 100,000 rows
/// (`docs/security.md`).
pub(crate) const MAX_JOB_WARNINGS: usize = 1000;

/// Lets tests hold every job before its next step.
#[derive(Default)]
struct Hold {
    state: Mutex<Held>,
    changed: Condvar,
}

#[derive(Default)]
struct Held {
    on: bool,
    /// The steps that held jobs may still take.
    steps: u32,
}

impl Hold {
    /// Waits while the jobs are held. A stopped job does not wait.
    fn wait(&self, stop: &AtomicBool) {
        let mut held = self.state.lock();
        while held.on && !stop.load(Ordering::SeqCst) {
            if held.steps > 0 {
                held.steps -= 1;
                return;
            }
            self.changed.wait(&mut held);
        }
    }

    fn wake(&self) {
        let _held = self.state.lock();
        self.changed.notify_all();
    }
}

/// What a job needs to start again in another core where it stopped: the core of the
/// background server, when the app gives it the libraries (`docs/engine/server.md`, "Which
/// process holds the libraries").
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "kebab-case")]
pub(crate) enum Work {
    /// An import from the calibre library in `source`. Each book takes the time `at`.
    /// `plan` gives the books that the import stores and their IDs.
    Import {
        source: PathBuf,
        at: Timestamp,
        #[serde(default)]
        plan: ryn_add::import::ImportPlan,
    },
    /// A compaction. A stopped compaction changed nothing: it starts again.
    Compact,
    /// "Find better covers" on `books`, with what it found so far. The job goes on after
    /// the books that it looked at (`Job::done`).
    FindCovers {
        books: Vec<BookId>,
        found: FoundCovers,
        /// For each found cover: its file in the cache, and the cover file of the book at
        /// the time of the run.
        files: Vec<(BookId, PathBuf, Option<PathBuf>)>,
    },
    /// "Fetch missing details" on `books`, with what it found so far. The job goes on
    /// after the books that it looked at (`Job::done`).
    FetchDetails {
        books: Vec<(BookId, Vec<DetailField>)>,
        found: FoundDetails,
    },
}

/// A job that a core stopped and handed over, with its progress: its ID, its kind, its
/// library, the books done, the warnings so far, and what it needs to start again. In the
/// process that handed it over, the job stays in the list as running.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct Handed {
    /// The job, read strictly ([`strict_job`]).
    #[serde(deserialize_with = "strict_job")]
    pub job: Job,
    pub work: Work,
    /// The warnings past [`MAX_JOB_WARNINGS`] that the job counted so far.
    #[serde(default)]
    pub more_warnings: u64,
}

/// A job of `jobs-to-continue.json` as it is: a kind, a state, or a step of a newer version
/// fails the read of the list. A [`Job`] of an answer reads such values as `Other` or as no
/// step (`ryn_api::newer`), but a list of a newer version stays as it is for the newer
/// process that continues it (`docs/storage.md`, "Readwyn server").
fn strict_job<'de, D: serde::Deserializer<'de>>(deserializer: D) -> Result<Job, D::Error> {
    use serde::de::Error;
    let value = serde_json::Value::deserialize(deserializer)?;
    let job: Job = serde_json::from_value(value.clone()).map_err(D::Error::custom)?;
    let newer_step = job.step.is_none() && value.get("step").is_some_and(|step| !step.is_null());
    if job.kind == JobKind::Other || job.state == JobState::Other || newer_step {
        // Not UI text: the error of a parser, for the log.
        return Err(D::Error::custom("a job of a newer version"));
    }
    Ok(job)
}

/// The kind and the library of each job of a list of handed jobs (`bytes`) that does not
/// parse as a whole, for each job whose kind and library read. A list that is no JSON array
/// gives none.
fn listed_jobs(bytes: &[u8]) -> Vec<(JobKind, LibraryId)> {
    #[derive(Deserialize)]
    struct Head {
        kind: JobKind,
        library: LibraryId,
    }
    #[derive(Deserialize)]
    struct Listed {
        job: Head,
    }
    serde_json::from_slice::<Vec<serde_json::Value>>(bytes)
        .unwrap_or_default()
        .into_iter()
        .filter_map(|value| serde_json::from_value::<Listed>(value).ok())
        // A kind of a newer version is no kind that this version reads.
        .filter(|listed| listed.job.kind != JobKind::Other)
        .map(|listed| (listed.job.kind, listed.job.library))
        .collect()
}

/// One job, its stop request, and its thread.
pub(crate) struct Slot {
    job: Mutex<Job>,
    stop: AtomicBool,
    /// True if the job stopped because the core gave the libraries to another process.
    /// The job then stays running in the list: it goes on there ([`Jobs::hand_over_all`]).
    handed: AtomicBool,
    /// What the job needs to start again elsewhere, if it can.
    work: Mutex<Option<WorkOf>>,
    /// The warnings past [`MAX_JOB_WARNINGS`].
    more_warnings: AtomicU64,
    hold: Arc<Hold>,
    /// The thread of a job that runs in the background ([`spawn`]).
    thread: Mutex<Option<std::thread::JoinHandle<()>>>,
    /// True while a call runs the job on its own thread (`import_calibre`).
    on_caller: Mutex<bool>,
    caller_ended: Condvar,
    /// The last write of the job ([`Slot::at_end`]).
    last_write: Mutex<Option<LastWrite>>,
}

type WorkOf = Box<dyn Fn() -> Work + Send + Sync>;
type LastWrite = Box<dyn FnOnce(JobState) -> ApiResult<()> + Send>;

impl Slot {
    /// Ends the job of a call that runs it on its own thread ([`Jobs::add_on_caller`]) for
    /// [`Jobs::hand_over_all`]. The call ends it when it drops its `ryn_host::jobs::OnCaller`,
    /// after its last write.
    pub(crate) fn end_on_caller(&self) {
        *self.on_caller.lock() = false;
        self.caller_ended.notify_all();
    }

    pub(crate) fn update(&self, f: impl FnOnce(&mut Job)) {
        f(&mut self.job.lock());
    }

    pub(crate) fn snapshot(&self) -> Job {
        self.job.lock().clone()
    }

    /// Sets what the job needs to start again in another core ([`Work`]). A job without
    /// it stops for good when the core gives up the libraries.
    pub(crate) fn can_move(&self, work: impl Fn() -> Work + Send + Sync + 'static) {
        *self.work.lock() = Some(Box::new(work));
    }

    /// Sets the last write of the job: [`Slot::finish`] runs it once with the final state,
    /// before the list shows the job as ended. A job that stops for the hand-over does not
    /// run it: the job goes on in another process.
    pub(crate) fn at_end(&self, write: impl FnOnce(JobState) -> ApiResult<()> + Send + 'static) {
        *self.last_write.lock() = Some(Box::new(write));
    }

    /// Waits until the call that runs the job on its own thread returns.
    fn wait_for_the_caller(&self) {
        let mut on_caller = self.on_caller.lock();
        while *on_caller {
            self.caller_ended.wait(&mut on_caller);
        }
    }

    /// Waits while the jobs are held, then tells if the job may go on.
    pub(crate) fn go_on(&self) -> bool {
        self.hold.wait(&self.stop);
        !self.stop.load(Ordering::SeqCst)
    }

    /// Adds `warnings` to the job, as far as it keeps [`MAX_JOB_WARNINGS`], and counts the
    /// rest.
    pub(crate) fn warn(&self, warnings: impl IntoIterator<Item = String>) {
        let mut job = self.job.lock();
        for warning in warnings {
            if job.warnings.len() < MAX_JOB_WARNINGS {
                job.warnings.push(warning);
            } else {
                self.more_warnings.fetch_add(1, Ordering::SeqCst);
            }
        }
    }

    /// Ends the job. A job that stopped for the hand-over stays running: another core
    /// goes on with it.
    pub(crate) fn finish(&self, state: JobState, message: Option<String>) {
        if state == JobState::Stopped && self.handed.load(Ordering::SeqCst) {
            return;
        }
        // A last write that fails fails the job with the message of its fault: the list never
        // shows an end that the files do not hold.
        let last_write = self.last_write.lock().take();
        let (state, message) = match last_write.map(|write| write(state)) {
            Some(Err(error)) => (JobState::Failed, Some(error.message)),
            _ => (state, message),
        };
        self.update(|job| {
            let more = self.more_warnings.swap(0, Ordering::SeqCst);
            if more > 0 {
                job.warnings
                    .push(text!("core-job-more-warnings", count = more));
            }
            job.state = state;
            job.message = message;
            job.current = None;
            job.step = None;
            if state == JobState::Done {
                job.percent = 100;
                job.seconds_left = Some(0);
            }
        });
    }
}

/// The jobs since the core started.
#[derive(Default)]
pub(crate) struct Jobs {
    next: AtomicU64,
    list: Mutex<Vec<Arc<Slot>>>,
    hold: Arc<Hold>,
}

impl Jobs {
    /// A new running job of `kind` on `library`, unless the library runs a job.
    pub(crate) fn add(
        &self,
        kind: JobKind,
        library: &LibraryId,
        total: u32,
    ) -> ApiResult<Arc<Slot>> {
        self.add_with(kind, library, total, false)
    }

    /// A new running job that the call runs on its own thread: [`Jobs::hand_over_all`]
    /// waits until the call ends it ([`Slot::end_on_caller`]).
    pub(crate) fn add_on_caller(
        &self,
        kind: JobKind,
        library: &LibraryId,
        total: u32,
    ) -> ApiResult<Arc<Slot>> {
        self.add_with(kind, library, total, true)
    }

    /// True if `library` runs a job.
    pub(crate) fn runs_on(&self, library: &LibraryId) -> bool {
        self.list.lock().iter().any(|slot| {
            let job = slot.job.lock();
            job.library == *library && job.state == JobState::Running
        })
    }

    fn add_with(
        &self,
        kind: JobKind,
        library: &LibraryId,
        total: u32,
        on_caller: bool,
    ) -> ApiResult<Arc<Slot>> {
        let mut list = self.list.lock();
        if list.iter().any(|slot| {
            let job = slot.job.lock();
            job.library == *library && job.state == JobState::Running
        }) {
            return Err(ApiError::invalid(text!("core-jobs-busy")));
        }
        let id = JobId(self.next.fetch_add(1, Ordering::SeqCst) + 1);
        let slot = self.slot(Job {
            id,
            kind,
            library: library.clone(),
            state: JobState::Running,
            done: 0,
            total,
            percent: 0,
            current: None,
            step: None,
            seconds_left: None,
            message: None,
            warnings: Vec::new(),
            problem_books: 0,
        });
        *slot.on_caller.lock() = on_caller;
        list.push(slot.clone());
        Ok(slot)
    }

    fn slot(&self, job: Job) -> Arc<Slot> {
        Arc::new(Slot {
            job: Mutex::new(job),
            stop: AtomicBool::new(false),
            handed: AtomicBool::new(false),
            work: Mutex::new(None),
            more_warnings: AtomicU64::new(0),
            hold: self.hold.clone(),
            thread: Mutex::new(None),
            on_caller: Mutex::new(false),
            caller_ended: Condvar::new(),
            last_write: Mutex::new(None),
        })
    }

    /// A job of `kind` on `library` that failed before it could run, with `message`: the
    /// list shows the fault ([`Core::continue_handed_jobs`]).
    fn add_failed(&self, kind: JobKind, library: &LibraryId, message: String) {
        let id = JobId(self.next.fetch_add(1, Ordering::SeqCst) + 1);
        let slot = self.slot(Job {
            id,
            kind,
            library: library.clone(),
            state: JobState::Running,
            done: 0,
            total: 0,
            percent: 0,
            current: None,
            step: None,
            seconds_left: None,
            message: None,
            warnings: Vec::new(),
            problem_books: 0,
        });
        slot.finish(JobState::Failed, Some(message));
        self.list.lock().push(slot);
    }

    /// A running job that another core handed over: it keeps its ID and its progress, so
    /// the list shows one job that goes on. It takes the place of a job with the same ID.
    fn take(&self, mut job: Job, more_warnings: u64) -> Arc<Slot> {
        job.state = JobState::Running;
        job.current = None;
        job.step = None;
        job.seconds_left = None;
        job.message = None;
        self.next.fetch_max(job.id.0, Ordering::SeqCst);
        let slot = self.slot(job);
        slot.more_warnings.store(more_warnings, Ordering::SeqCst);
        let mut list = self.list.lock();
        let id = slot.snapshot().id;
        list.retain(|s| s.snapshot().id != id);
        list.push(slot.clone());
        slot
    }

    /// Removes the jobs that this core handed over: they went on in another process.
    fn forget_handed(&self) {
        self.list
            .lock()
            .retain(|slot| !slot.handed.load(Ordering::SeqCst));
    }

    /// Stops each running job and waits until its thread ends. A stopped job ends after
    /// its current step: an import keeps the books that arrived. After this, no job
    /// writes to a library.
    ///
    /// A job that can move ([`Slot::can_move`]) and that the user did not stop stays
    /// running in the list, and the result holds it: another core starts it again where
    /// it stopped.
    fn hand_over_all(&self) -> Vec<(Arc<Slot>, Handed)> {
        let slots: Vec<Arc<Slot>> = self.list.lock().clone();
        let mut moving = Vec::new();
        for slot in &slots {
            let moves = slot.work.lock().is_some()
                && slot.snapshot().state == JobState::Running
                && !slot.stop.load(Ordering::SeqCst);
            if moves {
                slot.handed.store(true, Ordering::SeqCst);
                moving.push(slot.clone());
            }
            slot.stop.store(true, Ordering::SeqCst);
        }
        self.hold.wake();
        for slot in &slots {
            let thread = slot.thread.lock().take();
            if let Some(thread) = thread {
                let _ = thread.join();
            }
            slot.wait_for_the_caller();
        }
        let mut handed = Vec::new();
        for slot in moving {
            let job = slot.snapshot();
            // A job that ended on its own before it saw the stop does not move.
            let work = slot.work.lock().as_ref().map(|work| work());
            match work {
                Some(work) if job.state == JobState::Running => {
                    let more_warnings = slot.more_warnings.load(Ordering::SeqCst);
                    handed.push((
                        slot.clone(),
                        Handed {
                            job,
                            work,
                            more_warnings,
                        },
                    ));
                }
                _ => slot.handed.store(false, Ordering::SeqCst),
            }
        }
        handed
    }

    fn all(&self) -> Vec<Job> {
        self.list.lock().iter().map(|s| s.snapshot()).collect()
    }

    /// Stops the job `id`. The result is the library of an import whose mark goes now,
    /// not at the end of the import ([`Core::stop`]).
    ///
    /// The mark of two imports stays. An import that this core handed over goes on in another
    /// process with its mark. A call that runs an import on its own thread
    /// ([`Jobs::add_on_caller`]) removes the new library after a stop, and if that fails, the
    /// next start removes it by the mark.
    fn stop(&self, id: JobId) -> ApiResult<Option<LibraryId>> {
        let list = self.list.lock();
        let slot = list
            .iter()
            .find(|s| s.job.lock().id == id)
            // Not UI text: an error for developers: the app names only a job of the list.
            .ok_or_else(|| ApiError::not_found(format!("no job {}", id.0)))?;
        slot.stop.store(true, Ordering::SeqCst);
        self.hold.wake();
        let job = slot.snapshot();
        let keeps_its_books = job.kind == JobKind::Import
            && job.state == JobState::Running
            && !slot.handed.load(Ordering::SeqCst)
            && !*slot.on_caller.lock();
        Ok(keeps_its_books.then_some(job.library))
    }
}

/// Runs `work` on its own thread. A panic fails the job. The slot keeps the thread, so
/// [`Core::close_all`] can wait for it.
pub(crate) fn spawn(
    name: &str,
    slot: Arc<Slot>,
    work: impl FnOnce(&Slot) + Send + 'static,
) -> ApiResult<()> {
    spawn_with(
        std::thread::Builder::new().name(name.to_owned()),
        slot,
        work,
    )
}

/// [`spawn`] with the thread that `builder` makes. A thread that does not start fails the
/// job ([`not_started`]).
fn spawn_with(
    builder: std::thread::Builder,
    slot: Arc<Slot>,
    work: impl FnOnce(&Slot) + Send + 'static,
) -> ApiResult<()> {
    let kept = slot.clone();
    // The lock is held until the handle is in the slot, so a wait for the thread never
    // misses it.
    let mut thread = kept.thread.lock();
    let handle = builder
        .spawn(move || {
            let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| work(&slot)));
            if result.is_err() {
                slot.finish(
                    JobState::Failed,
                    Some(text!("core-job-stopped-unexpectedly").into()),
                );
            }
        })
        .map_err(|e| not_started(&kept, &e))?;
    *thread = Some(handle);
    Ok(())
}

/// Runs `work` of a job on the thread of its call. A panic fails the job, as on a thread of
/// its own ([`spawn`]): the library is not left busy.
pub(crate) fn run_on_caller(slot: &Slot, work: impl FnOnce(&Slot)) {
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| work(slot)));
    if result.is_err() {
        slot.finish(
            JobState::Failed,
            Some(text!("core-job-stopped-unexpectedly").into()),
        );
    }
}

/// The error of a job whose thread does not start: the job fails in the list with a
/// message of the UI, and its last write runs ([`Slot::at_end`]), so the library is not
/// left busy and the mark of an import goes. The error of the system (no memory, too many
/// threads) names nothing that the user can act on.
fn not_started(slot: &Slot, _error: &std::io::Error) -> ApiError {
    let message = text!("core-job-stopped-unexpectedly").to_owned();
    slot.finish(JobState::Failed, Some(message.clone()));
    ApiError::other(message)
}

/// Records the time `now` of a compaction of `library` in `libraries.json`, after the last
/// step in the store and before `Store::end_compaction` removes the commit file.
pub(crate) fn note_compaction(
    registry: &Mutex<Registry>,
    paths: &Paths,
    library: &LibraryId,
    now: Timestamp,
) -> ApiResult<()> {
    let mut registry = registry.lock();
    registry.compacted.insert(library.clone(), now);
    registry.save(paths)
}

impl Core {
    /// Holds every job before its next step while `on` is true. Tests use it to see a
    /// job while it runs, and to stop it at a known point.
    /// A stopped job does not wait.
    #[doc(hidden)]
    pub fn hold_jobs(&self, on: bool) {
        let hold = &self.jobs.hold;
        *hold.state.lock() = Held { on, steps: 0 };
        hold.changed.notify_all();
    }

    /// Lets the held jobs take `steps` more steps (an import: one book each), then holds
    /// them again. Tests use it to stop a job at a known point.
    #[doc(hidden)]
    pub fn let_jobs_take(&self, steps: u32) {
        let hold = &self.jobs.hold;
        hold.state.lock().steps += steps;
        hold.changed.notify_all();
    }

    /// Starts again each job that another core handed over to this one, where it stopped, and
    /// removes the list. The process calls it when it takes the libraries (`Server::with_lock`):
    /// the background server, or the app again if the background server did not start. Each job
    /// keeps its ID, so the window follows the same job through the socket. An import skips the
    /// books that the library has already, because a book keeps its calibre book ID
    /// (`continue_import` of `ryn_add::import`); "Find better covers" and "Fetch missing
    /// details" go on after the books that they looked at, and keep what they found: each book
    /// is looked up once; a
    /// compaction starts again: a stopped compaction changed nothing. The jobs that this core
    /// handed over before leave its list: they went on in the other process. A job that cannot
    /// start again (for example, its calibre folder or its library is gone) shows as failed, with
    /// the reason, and an import that fails so loses its mark: the books that arrived stay.
    ///
    /// A list that does not read stays for the next process, and no job starts. Each library with
    /// the mark of an import whose process no longer runs (an import that can wait in the list)
    /// gets a failed import job with the message of the fault, so the user knows; the import keeps
    /// its mark, and the library stays (`undo_unfinished_imports` of `ryn_add::import_marks`).
    ///
    /// The list goes before a job starts: a job never starts twice. If the list does not go, it is
    /// replaced by an empty list, and each job of the list fails with the fault. If neither works,
    /// no job starts: the list stays as it is, and the next process continues its jobs, with their
    /// marks. Each job of the list shows here as a failed job with the fault, and keeps its mark.
    ///
    /// The other rules of `jobs-to-continue.json` (`docs/storage.md`, "Readwyn server";
    /// `Core::hand_over_jobs`, [`Core::handed_imports`], `undo_unfinished_imports` of
    /// `ryn_add::import_marks`):
    ///
    /// - If the file does not parse (a job of a newer version, or a damaged file), it stays as it
    ///   is. A job whose kind, state, or import step this version does not know is a job of a newer
    ///   version: the file reads each job strictly, not with the fallbacks of an answer of a newer
    ///   server (`strict_job`). The process that takes the libraries starts no job. The hand-over,
    ///   the start of a core, and the server treat it as a file that does not read. The list of the
    ///   jobs shows `core-file-unreadable` as a failed job for each job of the file whose kind and
    ///   library read, and as a failed import job for each other library whose import mark names a
    ///   process that no longer runs.
    /// - If the empty list does not reach the disk either, the imports keep their marks.
    /// - If the file is lost (the user removed it), the jobs stay stopped. An import into an empty
    ///   library keeps the books that arrived. An import into a new library keeps the mark of the
    ///   process that handed it over: when that process no longer runs, the next start undoes the
    ///   import (`docs/storage.md`, "An import that did not end").
    pub fn continue_handed_jobs(&self) {
        self.jobs.forget_handed();
        let file = self.paths.jobs_to_continue_file();
        let bytes = match std::fs::read(&file) {
            Ok(bytes) => bytes,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return,
            Err(error) => {
                self.show_unread_hand_over(crate::config::io_error(&file, error), &[]);
                return;
            }
        };
        // A list that does not parse (a job of a newer version, or a damaged file) stays as
        // it is for a process that reads it, and no job starts. Its jobs are not "no job".
        let Ok(handed) = serde_json::from_slice::<Vec<Handed>>(&bytes) else {
            self.show_unread_hand_over(
                crate::config::unreadable_file_error(&file),
                &listed_jobs(&bytes),
            );
            return;
        };
        let removed = match ryn_api::fs_retry::remove_file(&file) {
            Ok(()) => Ok(()),
            Err(error) => {
                let error = crate::config::io_error(&file, error);
                // An empty list starts no job in the next process either: the jobs fail
                // here, and an import loses its mark. A list that stays as it was would
                // start them again there without their marks.
                if crate::config::replace_file(&file, b"[]").is_err() {
                    // The list stays as it is, and the next process continues its jobs with
                    // their marks. The jobs show here as failed with the fault, so the user
                    // knows; the marks stay.
                    for Handed { job, .. } in &handed {
                        self.jobs
                            .add_failed(job.kind, &job.library, error.message.clone());
                    }
                    return;
                }
                Err(error)
            }
        };
        for Handed {
            job,
            work,
            more_warnings,
        } in handed
        {
            let slot = self.jobs.take(job, more_warnings);
            let library = slot.snapshot().library;
            let import = matches!(work, Work::Import { .. });
            let started = match &removed {
                Err(error) => Err(error.clone()),
                Ok(()) => match work {
                    Work::Import { source, at, plan } => {
                        self.as_add()
                            .continue_import(slot.clone(), source, at, plan)
                    }
                    Work::Compact => self.spawn_compact(slot.clone()).map(|_| ()),
                    Work::FindCovers {
                        books,
                        found,
                        files,
                    } => self
                        .as_details()
                        .continue_find_covers(slot.clone(), books, found, files),
                    Work::FetchDetails { books, found } => self
                        .as_details()
                        .continue_fetch_details(slot.clone(), books, found),
                },
            };
            if let Err(e) = started {
                slot.finish(JobState::Failed, Some(e.message));
                if import {
                    self.as_add().clear_import_mark(&library);
                }
            }
        }
    }

    /// Shows the error `error` of a list of handed jobs that does not read or does not parse:
    /// a failed job with the message of the error for each job of `listed` (the jobs of the
    /// list whose kind and library read, [`listed_jobs`]), and a failed import job for each
    /// other library whose import mark names a process that no longer runs
    /// ([`Core::continue_handed_jobs`]).
    fn show_unread_hand_over(&self, error: ApiError, listed: &[(JobKind, LibraryId)]) {
        let marked: Vec<LibraryId> = self
            .registry
            .lock()
            .libraries
            .iter()
            .filter(|l| ryn_add::import_marks::import_stopped(&l.data_folder))
            .map(|l| l.id.clone())
            .filter(|id| !listed.contains(&(JobKind::Import, id.clone())))
            .collect();
        let marked = marked.into_iter().map(|library| (JobKind::Import, library));
        for (kind, library) in listed.iter().cloned().chain(marked) {
            self.jobs.add_failed(kind, &library, error.message.clone());
        }
    }

    /// The jobs that wait in `jobs-to-continue.json` for the process that takes the
    /// libraries. No file is no job. A file that does not read is the error with its fault,
    /// and a file that does not parse (a job of a newer version, also a kind, a state, or a
    /// step that this version does not know: [`strict_job`]; or a damaged file) is the
    /// error of the file: neither is ever taken as no job, and neither is replaced.
    fn read_handed(&self) -> ApiResult<Vec<Handed>> {
        let file = self.paths.jobs_to_continue_file();
        match std::fs::read(&file) {
            Ok(bytes) => serde_json::from_slice(&bytes)
                .map_err(|_| crate::config::unreadable_file_error(&file)),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(Vec::new()),
            Err(error) => Err(crate::config::io_error(&file, error)),
        }
    }

    /// The libraries whose imports wait in `jobs-to-continue.json`: the start of a core
    /// does not undo them, also when the process that handed them over no longer runs
    /// (`undo_unfinished_imports` of `ryn_add::import_marks`). A list that does not read is
    /// the error.
    pub(crate) fn handed_import_libraries(&self) -> ApiResult<HashSet<LibraryId>> {
        Ok(self
            .read_handed()?
            .into_iter()
            .filter(|handed| matches!(handed.work, Work::Import { .. }))
            .map(|handed| handed.job.library)
            .collect())
    }

    /// The imports that another core handed over to this one, with the calibre folder
    /// that each one reads: [`Core::continue_handed_jobs`] starts them. The process that
    /// takes the libraries keeps these folders until the import ends, also an upload of a
    /// paired Mac. A list that does not read is the error: the process then keeps every
    /// upload folder.
    pub fn handed_imports(&self) -> ApiResult<Vec<(JobId, PathBuf)>> {
        Ok(self
            .read_handed()?
            .into_iter()
            .filter_map(|Handed { job, work, .. }| match work {
                Work::Import { source, .. } => Some((job.id, source)),
                _ => None,
            })
            .collect())
    }

    /// Stops each running job, waits until its thread ends, and keeps the jobs that can
    /// move for the process that takes the libraries next ([`Core::continue_handed_jobs`]).
    /// A list that waits already (a hand-over that no process took yet) stays, and the new
    /// jobs join it. If that list does not read, or the new list does not reach the disk,
    /// no job moves: each one fails here with the fault, an import loses its mark and keeps
    /// the books that arrived, and the list stays as it was.
    fn hand_over_jobs(&self) {
        let handed = self.jobs.hand_over_all();
        if handed.is_empty() {
            return;
        }
        let file = self.paths.jobs_to_continue_file();
        let written = self.read_handed().and_then(|mut all| {
            all.extend(handed.iter().map(|(_, job)| job.clone()));
            let json =
                serde_json::to_vec_pretty(&all).map_err(|e| ApiError::other(e.to_string()))?;
            crate::config::replace_file(&file, &json)
        });
        let Err(error) = written else {
            return;
        };
        for (slot, job) in handed {
            slot.handed.store(false, Ordering::SeqCst);
            slot.finish(JobState::Failed, Some(error.message.clone()));
            if matches!(job.work, Work::Import { .. }) {
                self.as_add().clear_import_mark(&job.job.library);
            }
        }
    }

    pub(crate) fn begin_compact(&self, library: &LibraryId) -> ApiResult<Job> {
        self.store(library)?;
        let slot = self.jobs.add(JobKind::Compact, library, 0)?;
        self.spawn_compact(slot)
    }

    /// Runs the compaction of `slot` on its own thread. The job can move to another core:
    /// a stopped compaction changed nothing, so it starts again there.
    fn spawn_compact(&self, slot: Arc<Slot>) -> ApiResult<Job> {
        let job = slot.snapshot();
        let library = job.library.clone();
        let store = self.store(&library)?;
        let registry = self.registry.clone();
        let paths = self.paths.clone();
        let clock = self.services.clock.clone();
        slot.can_move(|| Work::Compact);
        spawn("ryn-compact", slot, move |slot| {
            let result = lock_store(&store).and_then(|mut store| {
                let report = store
                    .compact_with(&mut |percent| {
                        slot.update(|job| job.percent = percent);
                        slot.go_on()
                    })
                    .map_err(store_error)?;
                Ok(report.map(|_| store.take_finished_compaction()))
            });
            match result {
                Ok(Some(at)) => {
                    // The compaction is done, and its change of the library stays. The time
                    // of its commit goes into the list of libraries. If that write fails
                    // (another program holds libraries.json), the commit file stays, and the
                    // next open of the library records the same time ([`note_compaction`]):
                    // the job is done all the same.
                    let at = at.unwrap_or_else(|| clock.now());
                    if note_compaction(&registry, &paths, &library, at).is_ok() {
                        // The time is recorded: the commit file goes. If it stays, the next
                        // open records the time again and deletes no blob that a book names.
                        // The job tells the error as a warning.
                        let ended = lock_store(&store)
                            .and_then(|mut store| store.end_compaction().map_err(store_error));
                        if let Err(error) = ended {
                            slot.warn([error.message]);
                        }
                    }
                    slot.finish(JobState::Done, None)
                }
                Ok(None) => slot.finish(JobState::Stopped, None),
                Err(e) => slot.finish(JobState::Failed, Some(e.message)),
            }
        })?;
        Ok(job)
    }

    pub(crate) fn all_jobs(&self) -> Vec<Job> {
        self.jobs.all()
    }

    /// Stops each running job and waits until its thread ends ([`Core::close_all`]). A
    /// job that can move goes on in the process that takes the libraries next.
    pub(crate) fn stop_all_jobs_and_wait(&self) {
        self.hand_over_jobs();
    }

    /// The user stops the job `id`. An import loses its mark at once: it ends only after its
    /// current book, and the process can end before that ("Stop and Quit" waits a limited
    /// time, `ryn_view::import::quit::STOP_WAIT`). The books that arrived are whole, so the
    /// next start keeps the library.
    pub(crate) fn stop(&self, id: JobId) -> ApiResult<()> {
        if let Some(library) = self.jobs.stop(id)? {
            self.as_add().clear_import_mark(&library);
        }
        Ok(())
    }
}

#[cfg(test)]
#[path = "jobs_bounded_warnings_tests.rs"]
mod bounded_warnings_tests;

#[cfg(test)]
#[path = "jobs_last_write_tests.rs"]
mod last_write_tests;

#[cfg(test)]
#[path = "jobs_stop_of_an_import_tests.rs"]
mod stop_of_an_import_tests;

#[cfg(test)]
#[path = "jobs_format_tests.rs"]
mod format_tests;
