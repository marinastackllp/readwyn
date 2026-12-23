//! The question of a quit while an import runs in the app (`QuitWhileImporting.dc.html`):
//! from calibre, or from an e-reader, which always runs in the app. The import runs in the process of the app while the
//! server of this Mac runs in the app: a quit ends that process. Without the question,
//! the import stopped in the middle of a book, and the next start removed the new library
//! as an import that did not end (`docs/storage.md`, "An import that did not end"). So the
//! quit asks first, and "Stop and Quit" stops the import as "Stop import" does: the books
//! that arrived stay, and the app quits when the import has ended.

use std::time::Duration;

use ryn_api::{ApiResult, Backend, Job, JobId, JobKind, JobState, Target};
use ryn_text::text;

use crate::state::ViewState;

/// How long "Stop and Quit" waits for the import to end. The import stops after its
/// current book: a large book file or its conversion can take a while. After this time
/// the app quits: the import then did not end, as after a kill.
pub const STOP_WAIT: Duration = Duration::from_secs(60);

/// How often "Stop and Quit" asks whether the import has ended.
pub const STOP_POLL: Duration = Duration::from_millis(200);

/// The state of the question.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct QuitQuestion {
    /// The import that the alert names, while the alert shows.
    pub asked: Option<JobId>,
    /// "Stop and Quit" waits for the import to end.
    pub stopping: bool,
}

/// What a quit does now.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QuitStep {
    /// The app quits at once.
    Now,
    /// The alert shows: the app quits only after "Stop and Quit".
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
        let this_mac = self.server.connection.target == Target::ThisMac;
        let in_app = self.server.status.as_ref().is_none_or(|s| !s.background);
        let here = this_mac && in_app;
        self.library.extras.jobs.iter().find(|job| {
            job.runs(JobKind::Import) && (here || job.device.as_ref().is_some_and(|d| d.here))
        })
    }

    /// A quit (Quit, or the close of the last library window): asks first if a quit
    /// stops an import ([`ViewState::import_that_a_quit_stops`]).
    pub fn ask_quit(&mut self) -> QuitStep {
        if self.quit.stopping {
            return QuitStep::Wait;
        }
        match self.import_that_a_quit_stops().map(|job| job.id) {
            Some(job) => {
                self.quit.asked = Some(job);
                QuitStep::Ask
            }
            None => QuitStep::Now,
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

/// "Stop and Quit": stops the import `job` as "Stop import" does, and waits until it has
/// ended, at most [`STOP_WAIT`]. The end of the import removes its mark, so the next
/// start keeps the library and the books that arrived. An error of the stop is the error;
/// a job list that does not load while the app waits ends the wait. `pause` waits
/// [`STOP_POLL`] between two looks at the jobs: the UI gives `std::thread::sleep`, as the
/// view crate starts no thread and no timer.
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
