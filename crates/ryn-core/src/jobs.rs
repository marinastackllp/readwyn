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
use ryn_host::jobs::{JobIds, listed_jobs, strict_job};
use serde::{Deserialize, Serialize};

use crate::config::{Paths, Registry};
use crate::{Core, lock_store, store_error};

/// A crafted calibre library can give a warning for each of 100,000 rows.
pub(crate) const MAX_JOB_WARNINGS: usize = 1000;

#[derive(Default)]
struct Hold {
    state: Mutex<Held>,
    changed: Condvar,
}

#[derive(Default)]
struct Held {
    on: bool,
    steps: u32,
}

impl Hold {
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

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "kebab-case")]
pub(crate) enum Work {
    Import {
        source: PathBuf,
        at: Timestamp,
        #[serde(default)]
        plan: ryn_add::import::ImportPlan,
    },
    Compact,
    FindCovers {
        books: Vec<BookId>,
        found: FoundCovers,
        /// The book, the found cover in the cache, and the cover file of the book at the time of
        /// the run.
        files: Vec<(BookId, PathBuf, Option<PathBuf>)>,
    },
    FetchDetails {
        books: Vec<(BookId, Vec<DetailField>)>,
        found: FoundDetails,
    },
}

impl Work {
    fn found_something(&self) -> bool {
        match self {
            Work::FindCovers { found, .. } => !found.changes.is_empty(),
            Work::FetchDetails { found, .. } => !found.changes.is_empty(),
            Work::Import { .. } | Work::Compact => false,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct Handed {
    #[serde(deserialize_with = "strict_job")]
    pub job: Job,
    pub work: Work,
    #[serde(default)]
    pub more_warnings: u64,
}

pub(crate) struct Slot {
    job: Mutex<Job>,
    stop: AtomicBool,
    handed: AtomicBool,
    work: Mutex<Option<WorkOf>>,
    more_warnings: AtomicU64,
    hold: Arc<Hold>,
    thread: Mutex<Option<std::thread::JoinHandle<()>>>,
    on_caller: Mutex<bool>,
    caller_ended: Condvar,
    last_write: Mutex<Option<LastWrite>>,
}

type WorkOf = Box<dyn Fn() -> Work + Send + Sync>;
type LastWrite = Box<dyn FnOnce(JobState) -> ApiResult<()> + Send>;

impl Slot {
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

    pub(crate) fn can_move(&self, work: impl Fn() -> Work + Send + Sync + 'static) {
        *self.work.lock() = Some(Box::new(work));
    }

    pub(crate) fn at_end(&self, write: impl FnOnce(JobState) -> ApiResult<()> + Send + 'static) {
        *self.last_write.lock() = Some(Box::new(write));
    }

    fn wait_for_the_caller(&self) {
        let mut on_caller = self.on_caller.lock();
        while *on_caller {
            self.caller_ended.wait(&mut on_caller);
        }
    }

    pub(crate) fn go_on(&self) -> bool {
        self.hold.wait(&self.stop);
        !self.stop.load(Ordering::SeqCst)
    }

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

    pub(crate) fn finish(&self, state: JobState, message: Option<String>) {
        if state == JobState::Stopped && self.handed.load(Ordering::SeqCst) {
            return;
        }
        // The last write runs first: the list never shows an end that the files do not hold.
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
            job.end(state, message);
        });
    }
}

#[derive(Default)]
pub(crate) struct Jobs {
    pub(crate) ids: JobIds,
    list: Mutex<Vec<Arc<Slot>>>,
    hold: Arc<Hold>,
}

impl Jobs {
    pub(crate) fn add(
        &self,
        kind: JobKind,
        library: &LibraryId,
        total: u32,
    ) -> ApiResult<Arc<Slot>> {
        self.add_with(kind, library, total, false)
    }

    pub(crate) fn add_on_caller(
        &self,
        kind: JobKind,
        library: &LibraryId,
        total: u32,
    ) -> ApiResult<Arc<Slot>> {
        self.add_with(kind, library, total, true)
    }

    pub(crate) fn runs_on(&self, library: &LibraryId) -> bool {
        let list = self.list.lock();
        list.iter().any(|slot| slot.job.lock().runs_on(library))
    }

    fn add_with(
        &self,
        kind: JobKind,
        library: &LibraryId,
        total: u32,
        on_caller: bool,
    ) -> ApiResult<Arc<Slot>> {
        let mut list = self.list.lock();
        if list.iter().any(|slot| slot.job.lock().runs_on(library)) {
            return Err(ApiError::invalid(text!("core-jobs-busy")));
        }
        let id = self.ids.next();
        let slot = self.slot(Job::running(id, kind, library, total));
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

    fn add_failed(&self, kind: JobKind, library: &LibraryId, message: String) {
        let id = self.ids.next();
        let slot = self.slot(Job::running(id, kind, library, 0));
        slot.finish(JobState::Failed, Some(message));
        self.list.lock().push(slot);
    }

    fn take(&self, mut job: Job, more_warnings: u64) -> Arc<Slot> {
        if job.state == JobState::Running {
            job.current = None;
            job.step = None;
            job.seconds_left = None;
            job.message = None;
        }
        self.ids.skip_to(job.id);
        let slot = self.slot(job);
        slot.more_warnings.store(more_warnings, Ordering::SeqCst);
        let mut list = self.list.lock();
        let id = slot.snapshot().id;
        list.retain(|s| s.snapshot().id != id);
        list.push(slot.clone());
        slot
    }

    fn forget_handed(&self) {
        self.list
            .lock()
            .retain(|slot| !slot.handed.load(Ordering::SeqCst));
    }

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

    /// The last run of each kind in each library, as the review of a window shows only that one.
    fn ended_runs(&self) -> Vec<Handed> {
        let slots = self.list.lock().clone();
        let mut runs: Vec<Handed> = Vec::new();
        for slot in slots {
            let job = slot.snapshot();
            if job.state == JobState::Running {
                continue;
            }
            let work = slot.work.lock().as_ref().map(|work| work());
            if let Some(work) = work.filter(Work::found_something) {
                runs.retain(|r| (r.job.kind, &r.job.library) != (job.kind, &job.library));
                runs.push(Handed {
                    job,
                    work,
                    more_warnings: 0,
                });
            }
        }
        runs
    }

    fn all(&self) -> Vec<Job> {
        self.list.lock().iter().map(|s| s.snapshot()).collect()
    }

    /// Gives the library of an import whose mark goes now. A handed import goes on in another
    /// process with its mark. An import on the thread of its call keeps it too: if the call cannot
    /// remove the new library, the next start removes it by the mark.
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

fn spawn_with(
    builder: std::thread::Builder,
    slot: Arc<Slot>,
    work: impl FnOnce(&Slot) + Send + 'static,
) -> ApiResult<()> {
    let kept = slot.clone();
    // Hold the lock until the handle is in the slot, so a wait never misses the thread.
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

pub(crate) fn run_on_caller(slot: &Slot, work: impl FnOnce(&Slot)) {
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| work(slot)));
    if result.is_err() {
        slot.finish(
            JobState::Failed,
            Some(text!("core-job-stopped-unexpectedly").into()),
        );
    }
}

fn not_started(slot: &Slot, _error: &std::io::Error) -> ApiError {
    let message = text!("core-job-stopped-unexpectedly").to_owned();
    slot.finish(JobState::Failed, Some(message.clone()));
    ApiError::other(message)
}

/// Call it before `Store::end_compaction`, which removes the commit file.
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
    #[doc(hidden)]
    pub fn hold_jobs(&self, on: bool) {
        let hold = &self.jobs.hold;
        *hold.state.lock() = Held { on, steps: 0 };
        hold.changed.notify_all();
    }

    #[doc(hidden)]
    pub fn let_jobs_take(&self, steps: u32) {
        let hold = &self.jobs.hold;
        hold.state.lock().steps += steps;
        hold.changed.notify_all();
    }

    /// The list goes before a job starts, so a job never starts twice.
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
        // A newer version can have written the list: it stays for a process that reads it.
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
                // An empty list starts no job in the next process. The old list would start them
                // again there without their marks.
                if crate::config::replace_file(&file, b"[]").is_err() {
                    // The next process continues these jobs, so their import marks stay.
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
            let Job { library, state, .. } = slot.snapshot();
            let import = matches!(work, Work::Import { .. });
            let started = match &removed {
                Err(error) if state == JobState::Running => Err(error.clone()),
                _ => match work {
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

    fn read_handed(&self) -> ApiResult<Vec<Handed>> {
        let file = self.paths.jobs_to_continue_file();
        match std::fs::read(&file) {
            Ok(bytes) => serde_json::from_slice(&bytes)
                .map_err(|_| crate::config::unreadable_file_error(&file)),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(Vec::new()),
            Err(error) => Err(crate::config::io_error(&file, error)),
        }
    }

    pub(crate) fn handed_import_libraries(&self) -> ApiResult<HashSet<LibraryId>> {
        Ok(self
            .read_handed()?
            .into_iter()
            .filter(|handed| matches!(handed.work, Work::Import { .. }))
            .map(|handed| handed.job.library)
            .collect())
    }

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

    fn hand_over_jobs(&self) {
        let handed = self.jobs.hand_over_all();
        // After the release, the list belongs to the next holder of the libraries.
        let mut ended = match self.refuse_if_released() {
            Ok(()) => self.jobs.ended_runs(),
            Err(_) => Vec::new(),
        };
        ended.retain(|run| self.library(&run.job.library).is_ok());
        if handed.is_empty() && ended.is_empty() {
            return;
        }
        let file = self.paths.jobs_to_continue_file();
        let written = self.read_handed().and_then(|mut all| {
            all.extend(ended);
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
                    // If this write fails, the commit file stays, and the next open of the library
                    // records the same time.
                    let at = at.unwrap_or_else(|| clock.now());
                    if note_compaction(&registry, &paths, &library, at).is_ok() {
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

    pub(crate) fn stop_all_jobs_and_wait(&self) {
        self.hand_over_jobs();
    }

    /// The mark of an import goes at once: the process can end before the current book does
    /// (`ryn_view::import::quit::STOP_WAIT`), and the next start must keep the books that arrived.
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
