//! The question of a quit while an import runs in the app (`QuitWhileImporting.dc.html`):
//! from calibre, or from an e-reader, which always runs in the app. The import runs in the process of the app while the
//! server of this Mac runs in the app: a quit ends that process. Without the question,
//! the import stopped in the middle of a book, and the next start removed the new library
//! as an import that did not end (`docs/storage.md`, "An import that did not end"). So the
//! quit asks first, and "Stop and Quit" stops the import as "Stop import" does: the books
//! that arrived stay, and the app quits when the import has ended, or after [`STOP_WAIT`].
//! A restart of the app ends the process too: it asks the same, and the app starts again
//! after the stop.

use std::time::Duration;

use ryn_api::{ApiResult, Backend, Job, JobId, JobKind, JobState, Target};
use ryn_text::text;

use crate::import::JobsFound;
use crate::state::ViewState;

/// How long "Stop and Quit" waits for the import to end. The import stops after its
/// current book: a large book file or its conversion can take a while. After this time
/// the app quits inside that book. The library and the books that arrived stay also then:
/// the stop removed the mark of the import (`Core::stop` of `ryn-core`), so the next start
/// does not undo it. Only the current book is not in the library.
pub const STOP_WAIT: Duration = Duration::from_secs(60);

/// How often "Stop and Quit" asks whether the import has ended.
pub const STOP_POLL: Duration = Duration::from_millis(200);

/// How long a quit waits for the jobs of now ([`jobs_for_quit`]). The server in the app
/// answers at once. After this time the jobs of the state decide.
pub const JOBS_WAIT: Duration = Duration::from_secs(1);

/// The state of the question.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct QuitQuestion {
    /// The import that the alert names, while the alert shows.
    pub asked: Option<JobId>,
    /// "Stop and Quit" waits for the import to end.
    pub stopping: bool,
    /// The app starts again after "Stop and Quit": the last request was a restart
    /// ([`ViewState::ask_restart`]), not a quit.
    pub restart: bool,
}

/// What a quit does now.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QuitStep {
    /// The app quits at once.
    Now,
    /// An alert shows: the app does not quit now.
    Ask,
    /// "Stop and Quit" runs already: the quit waits for it.
    Wait,
}

impl ViewState {
    /// The import that a quit of the app stops: an import from an e-reader of this
    /// computer, or a running import from calibre while the
    /// window shows the libraries of this Mac and the server of this Mac runs in the app.
    /// The background server keeps its import when the app quits, and the import of
    /// another Mac runs there. A status that did not load counts as the server in the app.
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

    /// True if the jobs decide the next [`ViewState::ask_quit`]: the front end first reads
    /// them again ([`jobs_for_quit`]). The jobs of the state can be old, because the watch
    /// of the jobs waits while the app is hidden: an import can have ended or started since.
    pub fn quit_needs_jobs(&self) -> bool {
        !self.quit.stopping
            && (self.imports_run_in_the_app() || self.import_that_a_quit_stops().is_some())
    }

    /// A quit (Quit, the close of the last library window, or a quit by the system): asks
    /// first if a quit stops an import ([`ViewState::import_that_a_quit_stops`]).
    pub fn ask_quit(&mut self) -> QuitStep {
        self.ask_end(false)
    }

    /// A restart of the app ("Restart now" of the language of the app): asks as a quit does,
    /// and the app starts again after "Stop and Quit".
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
                // The alert of an import that has ended since goes too.
                self.quit.asked = None;
                QuitStep::Now
            }
        }
    }

    /// The title and the text of the alert, while it shows. The text counts the books that
    /// arrived, and names their library.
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

    /// "Keep importing", Escape: the alert closes, and the app does not quit.
    pub fn cancel_quit(&mut self) {
        self.quit.asked = None;
    }

    /// "Stop and Quit": the alert closes. Gives the import to stop
    /// ([`stop_import_for_quit`]); the busy line says `window-quit-stopping-import`
    /// meanwhile.
    pub fn confirm_quit(&mut self) -> Option<JobId> {
        let job = self.quit.asked.take()?;
        self.quit.stopping = true;
        Some(job)
    }
}

/// The jobs of now for a quit ([`ViewState::quit_needs_jobs`]), for
/// [`ViewState::apply_jobs_found`]. If the call fails, the state keeps its jobs.
pub fn jobs_for_quit(backend: &dyn Backend) -> JobsFound {
    JobsFound {
        jobs: backend.jobs().ok(),
        ..JobsFound::default()
    }
}

/// "Stop and Quit": stops the import `job` as "Stop import" does, and waits until it has
/// ended, at most [`STOP_WAIT`]. The stop removes the mark of the import, so the next start
/// keeps the library and the books that arrived, also if the wait ends before the import
/// does. An error of the stop is the error; a job list that does not load while the app
/// waits ends the wait. `pause` waits [`STOP_POLL`] between two looks at the jobs: the UI
/// gives `std::thread::sleep`, as the view crate starts no thread and no timer.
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
