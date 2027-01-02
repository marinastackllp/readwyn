use std::collections::HashSet;
use std::time::Duration;

use ryn_api::{
    ApiError, ApiResult, Backend, Job, JobId, JobKind, LibraryId, LibraryInfo, WaitingNote,
};
use ryn_text::text;

use crate::import::JobsFound;
use crate::long_tasks::{LongTask, LongTasks, RunningTask, TaskId};
use crate::state::ViewState;

pub const STOP_WAIT: Duration = Duration::from_secs(60);

pub const STOP_POLL: Duration = Duration::from_millis(200);

pub const JOBS_WAIT: Duration = Duration::from_secs(1);

/// A long task that ends in this time needs no question.
pub const TASKS_WAIT: Duration = Duration::from_secs(1);

pub const TEXTS_WAIT: Duration = Duration::from_secs(1);

pub const STORES_WAIT: Duration = Duration::from_secs(30);

/// A quit that waits this long for a change asks the user.
pub const SAVING_WAIT: Duration = Duration::from_secs(30);

/// The wait of the end of the app after "Quit anyway": a change that does not hang still ends.
pub const ANYWAY_WAIT: Duration = Duration::from_secs(1);

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct QuitQuestion {
    pub jobs: Vec<Job>,
    pub libraries: Vec<LibraryInfo>,
    pub asked: Vec<JobId>,
    pub tasks: Vec<RunningTask>,
    /// The long tasks that the user stops with this quit: it does not ask about them again.
    pub stopped: Vec<TaskId>,
    pub lost: Vec<WaitingNote>,
    /// The alert about a change whose store does not end shows.
    pub saving: bool,
    pub stopping: bool,
    pub restart: bool,
}

impl QuitQuestion {
    fn asked_work(&self) -> (Vec<&Job>, Vec<LongTask>) {
        let asked = self.jobs.iter().filter(|job| self.asked.contains(&job.id));
        let (imports, fetches): (Vec<&Job>, Vec<&Job>) =
            asked.partition(|job| job.kind == JobKind::Import);
        let tasks = self.tasks.iter().map(|one| one.task);
        let fetches = fetches.iter().map(|job| match job.kind {
            JobKind::FindCovers => LongTask::FindCovers,
            _ => LongTask::FindDetails,
        });
        (imports, tasks.chain(fetches).collect())
    }

    pub fn asks_only_about_imports(&self) -> bool {
        self.asked_work().1.is_empty()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QuitStep {
    Now,
    Ask,
    Wait,
}

impl ViewState {
    /// True if the front end reads the jobs again before the quit. The watch of the jobs waits
    /// while the app is hidden, so the jobs of the state can be old.
    pub fn quit_needs_jobs(&self) -> bool {
        !self.quit.stopping
    }

    pub fn tasks_to_ask(&self, tasks: &LongTasks) -> Vec<RunningTask> {
        let status = self.server.status.as_ref();
        let in_app = !status.is_some_and(|s| s.background);
        let mut running = tasks.stopped_by_quit(in_app);
        running.retain(|one| !self.quit.stopped.contains(&one.id));
        running
    }

    pub fn ask_quit(&mut self, tasks: Vec<RunningTask>) -> QuitStep {
        self.ask_end(false, tasks)
    }

    pub fn ask_restart(&mut self, tasks: Vec<RunningTask>) -> QuitStep {
        self.ask_end(true, tasks)
    }

    fn ask_end(&mut self, restart: bool, tasks: Vec<RunningTask>) -> QuitStep {
        self.quit.restart = restart;
        self.quit.lost.clear();
        if self.quit.stopping {
            return QuitStep::Wait;
        }
        self.quit.asked = jobs_to_ask(&self.quit.jobs).map(|job| job.id).collect();
        self.quit.tasks = tasks;
        if self.quit.asked.is_empty() && self.quit.tasks.is_empty() {
            QuitStep::Now
        } else {
            self.quit.saving = false;
            QuitStep::Ask
        }
    }

    /// For the tasks that began since the question. The jobs are not in it: the quit goes on if a stop
    /// of a job fails.
    pub fn ask_about_new_tasks(&mut self, tasks: Vec<RunningTask>) -> QuitStep {
        if tasks.is_empty() {
            return QuitStep::Now;
        }
        self.quit.asked.clear();
        self.quit.lost.clear();
        self.quit.tasks = tasks;
        self.quit.stopping = false;
        self.quit.saving = false;
        QuitStep::Ask
    }

    /// The system can refuse a restart, and then the app goes on: a later quit asks again.
    pub fn restart_asked(&mut self) {
        self.quit.stopping = false;
        self.quit.stopped.clear();
    }

    /// Call it as the last question of a quit.
    pub fn ask_about_lost(&mut self, lost: Vec<WaitingNote>) -> QuitStep {
        self.quit.lost = lost;
        if self.quit.lost.is_empty() {
            return QuitStep::Now;
        }
        // The user can cancel, and a later quit must not wait for a stop that has ended.
        self.quit.stopping = false;
        self.quit.saving = false;
        QuitStep::Ask
    }

    pub fn quit_alert(&self) -> Option<(String, String)> {
        if !self.quit.lost.is_empty() {
            return Some(lost_alert(&self.quit.lost));
        }
        if self.quit.saving {
            return Some((
                text!("window-quit-saving-title").to_owned(),
                text!("window-quit-saving-text").to_owned(),
            ));
        }
        let (imports, tasks) = self.quit.asked_work();
        if !tasks.is_empty() {
            // The question about several tasks is right for an import beside them too.
            let tasks: Vec<LongTask> = (imports.iter().map(|_| LongTask::AddBooks))
                .chain(tasks)
                .collect();
            return LongTask::question(&tasks);
        }
        let job = *imports.first()?;
        if imports.len() > 1 {
            return Some((
                text!("window-quit-imports-title").to_owned(),
                text!("window-quit-imports-text").to_owned(),
            ));
        }
        let library = self.name_for_quit(&job.library);
        Some((
            match &job.device {
                Some(device) => text!(
                    "window-quit-importing-device-title",
                    device = device.name.as_str()
                ),
                None => text!("window-quit-importing-title").to_string(),
            },
            text!(
                "window-quit-importing-text",
                count = job.done,
                library = library
            ),
        ))
    }

    /// An import from an e-reader can go into a library of the Mac that the window shows.
    fn name_for_quit(&self, library: &LibraryId) -> &str {
        (self.library.libraries.iter())
            .chain(&self.quit.libraries)
            .find(|l| &l.id == library)
            .map_or("", |l| l.name.as_str())
    }

    pub fn cancel_quit(&mut self) {
        self.quit.asked.clear();
        self.quit.tasks.clear();
        self.quit.stopped.clear();
        self.quit.lost.clear();
        self.quit.saving = false;
    }

    pub fn confirm_quit(&mut self) -> bool {
        if self.quit.asked.is_empty() && self.quit.tasks.is_empty() {
            return false;
        }
        self.quit.asked.clear();
        let stopped = std::mem::take(&mut self.quit.tasks);
        self.quit.stopped.extend(stopped.iter().map(|one| one.id));
        self.quit.stopping = true;
        true
    }
}

fn lost_alert(lost: &[WaitingNote]) -> (String, String) {
    // The reader and the book page can each hold a text for one highlight.
    let places: HashSet<_> = lost
        .iter()
        .map(|text| (&text.library, text.book, &text.highlight))
        .collect();
    let reviews = places.iter().filter(|place| place.2.is_none()).count();
    let notes = places.len() - reviews;
    if reviews == 0 {
        (
            text!("window-quit-lost-notes-title", count = notes),
            text!("window-quit-lost-notes-text", count = notes),
        )
    } else if notes == 0 {
        (
            text!("window-quit-lost-reviews-title", count = reviews),
            text!("window-quit-lost-reviews-text", count = reviews),
        )
    } else {
        (
            text!("window-quit-lost-both-title").to_owned(),
            text!("window-quit-lost-both-text").to_owned(),
        )
    }
}

fn running_imports(jobs: &[Job]) -> impl Iterator<Item = &Job> {
    jobs.iter().filter(|job| job.runs(JobKind::Import))
}

/// The jobs that lose their rest at the end of the app.
fn jobs_to_ask(jobs: &[Job]) -> impl Iterator<Item = &Job> {
    jobs.iter().filter(|job| {
        job.runs(JobKind::Import)
            || job.runs(JobKind::FetchDetails)
            || job.runs(JobKind::FindCovers)
    })
}

pub fn jobs_for_quit(backend: &dyn Backend) -> JobsFound {
    let app_jobs = backend.app_jobs().ok();
    let importing =
        (app_jobs.as_deref()).is_some_and(|jobs| running_imports(jobs).next().is_some());
    JobsFound {
        app_jobs,
        this_mac: (importing.then(|| backend.this_mac_libraries().ok())).flatten(),
        ..JobsFound::default()
    }
}

/// Stops the jobs, and waits for them and for the `stopped` tasks that must end before the app.
pub fn stop_for_quit(
    backend: &dyn Backend,
    tasks: &LongTasks,
    stopped: &[TaskId],
    pause: &dyn Fn(Duration),
) -> ApiResult<()> {
    let mut stop = StopJobs::default();
    let looks = STOP_WAIT.as_millis() / STOP_POLL.as_millis();
    for _ in 0..looks {
        if stop.have_ended(backend) && !tasks.must_end(stopped) {
            break;
        }
        pause(STOP_POLL);
    }
    stop.failure.map_or(Ok(()), Err)
}

#[derive(Default)]
struct StopJobs {
    asked: Vec<JobId>,
    refused: Vec<JobId>,
    is_unread: bool,
    failure: Option<ApiError>,
}

impl StopJobs {
    /// Asks each job once to stop. A job that refuses, or a list that does not read, holds no quit.
    fn have_ended(&mut self, backend: &dyn Backend) -> bool {
        if self.is_unread {
            return true;
        }
        let jobs = match backend.app_jobs() {
            Ok(jobs) => jobs,
            Err(error) => {
                self.is_unread = true;
                self.failure = Some(error);
                return true;
            }
        };
        for job in jobs_to_ask(&jobs) {
            if self.asked.contains(&job.id) {
                continue;
            }
            self.asked.push(job.id);
            if let Err(error) = backend.stop_job(job.id) {
                self.refused.push(job.id);
                self.failure.get_or_insert(error);
            }
        }
        jobs_to_ask(&jobs).all(|job| self.refused.contains(&job.id))
    }
}

#[cfg(test)]
#[path = "quit_tests.rs"]
mod tests;
