//! The question of a quit while an import runs in the app (`QuitWhileImporting.dc.html`):
//! from calibre, or from an e-reader, which always runs in the app. The import runs in the process of the app while the
//! server of this Mac runs in the app, whatever Mac the window shows: a quit ends that process. Without the question,
//! the import stopped in the middle of a book, and the next start removed the new library
//! as an import that did not end. So the quit asks first, and "Stop and Quit" stops the
//! import as "Stop import" does: the books that arrived stay, and the app quits when the
//! import has ended, or after [`STOP_WAIT`]. Several imports can run at once, one in each
//! library: the quit stops them all. A restart of the app ends the process too: it
//! asks the same, and the app starts again after the stop.

use std::time::Duration;

use ryn_api::{ApiResult, Backend, Job, JobId, JobKind, LibraryId, LibraryInfo};
use ryn_text::text;

use crate::import::JobsFound;
use crate::state::ViewState;

/// How long "Stop and Quit" waits for the imports to end. The import stops after its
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
    /// The jobs in the process of the app (`LibraryCalls::app_jobs`), at the last look.
    pub jobs: Vec<Job>,
    /// The libraries of this Mac at the last quit. The window can show those of another Mac.
    pub libraries: Vec<LibraryInfo>,
    /// The imports that the alert is about, while the alert shows.
    pub asked: Vec<JobId>,
    /// "Stop and Quit" waits for the imports to end.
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
    /// True if the jobs decide the next [`ViewState::ask_quit`]: the front end first reads
    /// them again ([`jobs_for_quit`]). The jobs of the state can be old, because the watch
    /// of the jobs waits while the app is hidden: an import can have ended or started since.
    pub fn quit_needs_jobs(&self) -> bool {
        !self.quit.stopping
    }

    /// A quit (Quit, the close of the last library window, or a quit by the system): asks
    /// first if an import runs in the process of the app.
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
        // The alert of an import that has ended since goes too.
        self.quit.asked = running_imports(&self.quit.jobs).map(|job| job.id).collect();
        if self.quit.asked.is_empty() {
            QuitStep::Now
        } else {
            QuitStep::Ask
        }
    }

    /// The title and the text of the alert, while it shows. For one import, the text counts
    /// the books that arrived, and names their library.
    pub fn quit_alert(&self) -> Option<(String, String)> {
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

    /// An import from an e-reader can go into a library of the Mac that the window shows, and
    /// each other import of the app goes into a library of this Mac.
    fn name_for_quit(&self, library: &LibraryId) -> &str {
        (self.library.libraries.iter())
            .chain(&self.quit.libraries)
            .find(|l| &l.id == library)
            .map_or("", |l| l.name.as_str())
    }

    /// "Keep importing", Escape: the alert closes, and the app does not quit.
    pub fn cancel_quit(&mut self) {
        self.quit.asked.clear();
    }

    /// "Stop and Quit": the alert closes. True if the front end now stops the imports
    /// ([`stop_imports_for_quit`]); the busy line says `window-quit-stopping-import`
    /// meanwhile.
    pub fn confirm_quit(&mut self) -> bool {
        if self.quit.asked.is_empty() {
            return false;
        }
        self.quit.asked.clear();
        self.quit.stopping = true;
        true
    }
}

fn running_imports(jobs: &[Job]) -> impl Iterator<Item = &Job> {
    jobs.iter().filter(|job| job.runs(JobKind::Import))
}

/// The jobs of now for a quit ([`ViewState::quit_needs_jobs`]), for
/// [`ViewState::apply_jobs_found`]. If the call fails, the state keeps its jobs.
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

/// "Stop and Quit": stops each import in the process of the app as "Stop import" does, also
/// one that started while the alert showed, and waits until none runs, at most
/// [`STOP_WAIT`]. The stop removes the mark of the import, so the next start
/// keeps the library and the books that arrived, also if the wait ends before the import
/// does. The first error of a stop is the error, after the wait for the other imports; a job
/// list that does not load ends the wait. `pause` waits [`STOP_POLL`] between two looks at
/// the jobs: the UI gives `std::thread::sleep`, as the view crate starts no thread and no
/// timer.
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
