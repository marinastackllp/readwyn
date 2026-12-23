//! A quit ends the process of the app, and an import that runs in it. The next start removes a new
//! library whose import did not end, so a quit asks first and stops the import.

use std::time::Duration;

use ryn_api::{ApiResult, Backend, Job, JobId, JobKind, JobState, Target};
use ryn_text::text;

use crate::import::JobsFound;
use crate::state::ViewState;

/// The import stops after its current book, and a large book or its conversion can take a while.
/// After this time only the current book is lost: the stop removed the mark of the import, so the
/// next start does not undo it.
pub const STOP_WAIT: Duration = Duration::from_secs(60);

pub const STOP_POLL: Duration = Duration::from_millis(200);

pub const JOBS_WAIT: Duration = Duration::from_secs(1);

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct QuitQuestion {
    pub asked: Option<JobId>,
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
    /// The background server keeps its import when the app quits, and the import of another Mac
    /// runs there. An import from an e-reader of this computer always runs in the app.
    pub fn import_that_a_quit_stops(&self) -> Option<&Job> {
        let here = self.imports_run_in_the_app();
        self.library.extras.jobs.iter().find(|job| {
            job.runs(JobKind::Import) && (here || job.device.as_ref().is_some_and(|d| d.here))
        })
    }

    fn imports_run_in_the_app(&self) -> bool {
        let this_mac = self.server.connection.target == Target::ThisMac;
        let in_app = self.server.status.as_ref().is_none_or(|s| !s.background);
        this_mac && in_app
    }

    /// True if the front end reads the jobs again before the quit. The watch of the jobs waits
    /// while the app is hidden, so the jobs of the state can be old.
    pub fn quit_needs_jobs(&self) -> bool {
        !self.quit.stopping
            && (self.imports_run_in_the_app() || self.import_that_a_quit_stops().is_some())
    }

    pub fn ask_quit(&mut self) -> QuitStep {
        self.ask_end(false)
    }

    pub fn ask_restart(&mut self) -> QuitStep {
        self.ask_end(true)
    }

    fn ask_end(&mut self, restart: bool) -> QuitStep {
        self.quit.restart = restart;
        if self.quit.stopping {
            return QuitStep::Wait;
        }
        match self.import_that_a_quit_stops().map(|job| job.id) {
            Some(job) => {
                self.quit.asked = Some(job);
                QuitStep::Ask
            }
            None => {
                self.quit.asked = None;
                QuitStep::Now
            }
        }
    }

    pub fn quit_alert(&self) -> Option<(String, String)> {
        let asked = self.quit.asked?;
        let job = self.library.extras.jobs.iter().find(|j| j.id == asked)?;
        let library = self
            .library
            .libraries
            .iter()
            .find(|l| l.id == job.library)
            .map(|l| l.name.clone())
            .unwrap_or_default();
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

    pub fn cancel_quit(&mut self) {
        self.quit.asked = None;
    }

    pub fn confirm_quit(&mut self) -> Option<JobId> {
        let job = self.quit.asked.take()?;
        self.quit.stopping = true;
        Some(job)
    }
}

pub fn jobs_for_quit(backend: &dyn Backend) -> JobsFound {
    JobsFound {
        jobs: backend.jobs().ok(),
        ..JobsFound::default()
    }
}

pub fn stop_import_for_quit(
    backend: &dyn Backend,
    job: JobId,
    pause: &dyn Fn(Duration),
) -> ApiResult<()> {
    backend.stop_job(job)?;
    let looks = STOP_WAIT.as_millis() / STOP_POLL.as_millis();
    for _ in 0..looks {
        let running = backend
            .jobs()?
            .iter()
            .any(|j| j.id == job && j.state == JobState::Running);
        if !running {
            return Ok(());
        }
        pause(STOP_POLL);
    }
    Ok(())
}

#[cfg(test)]
#[path = "quit_tests.rs"]
mod tests;
