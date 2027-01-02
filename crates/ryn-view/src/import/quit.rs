use std::collections::HashSet;
use std::time::Duration;

use ryn_api::{ApiResult, Backend, Job, JobId, JobKind, LibraryId, LibraryInfo, WaitingNote};
use ryn_text::text;

use crate::import::JobsFound;
use crate::state::ViewState;

pub const STOP_WAIT: Duration = Duration::from_secs(60);

pub const STOP_POLL: Duration = Duration::from_millis(200);

pub const JOBS_WAIT: Duration = Duration::from_secs(1);

pub const TEXTS_WAIT: Duration = Duration::from_secs(1);

pub const STORES_WAIT: Duration = Duration::from_secs(30);

/// A quit that waits this long for a change asks the user (the owner, 2026-12-31).
pub const SAVING_WAIT: Duration = Duration::from_secs(30);

/// The wait of the end of the app after "Quit anyway": a change that does not hang still ends.
pub const ANYWAY_WAIT: Duration = Duration::from_secs(1);

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct QuitQuestion {
    pub jobs: Vec<Job>,
    pub libraries: Vec<LibraryInfo>,
    pub asked: Vec<JobId>,
    pub lost: Vec<WaitingNote>,
    /// The alert about a change whose store does not end shows.
    pub saving: bool,
    pub stopping: bool,
    pub restart: bool,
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

    pub fn ask_quit(&mut self) -> QuitStep {
        self.ask_end(false)
    }

    pub fn ask_restart(&mut self) -> QuitStep {
        self.ask_end(true)
    }

    fn ask_end(&mut self, restart: bool) -> QuitStep {
        self.quit.restart = restart;
        self.quit.lost.clear();
        if self.quit.stopping {
            return QuitStep::Wait;
        }
        self.quit.asked = running_imports(&self.quit.jobs).map(|job| job.id).collect();
        if self.quit.asked.is_empty() {
            QuitStep::Now
        } else {
            self.quit.saving = false;
            QuitStep::Ask
        }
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
        let mut asked = (self.quit.jobs.iter()).filter(|job| self.quit.asked.contains(&job.id));
        let job = asked.next()?;
        if asked.next().is_some() {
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
        self.quit.lost.clear();
        self.quit.saving = false;
    }

    pub fn confirm_quit(&mut self) -> bool {
        if self.quit.asked.is_empty() {
            return false;
        }
        self.quit.asked.clear();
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

pub fn stop_imports_for_quit(backend: &dyn Backend, pause: &dyn Fn(Duration)) -> ApiResult<()> {
    let mut asked: Vec<JobId> = Vec::new();
    let mut refused: Vec<JobId> = Vec::new();
    let mut result = Ok(());
    let looks = STOP_WAIT.as_millis() / STOP_POLL.as_millis();
    for _ in 0..looks {
        let jobs = backend.app_jobs()?;
        for job in running_imports(&jobs) {
            if asked.contains(&job.id) {
                continue;
            }
            asked.push(job.id);
            if let Err(error) = backend.stop_job(job.id) {
                refused.push(job.id);
                result = result.and(Err(error));
            }
        }
        if running_imports(&jobs).all(|job| refused.contains(&job.id)) {
            break;
        }
        pause(STOP_POLL);
    }
    result
}

#[cfg(test)]
#[path = "quit_tests.rs"]
mod tests;
