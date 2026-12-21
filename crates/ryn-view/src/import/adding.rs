//! The progress of "Add books": the count and the meter of the busy toast while a run goes
//! on (`LibraryAddProgress.dc.html`). The front end asks the backend again and again while
//! a run goes on ([`super::actions::poll_add_progress`]).

use ryn_api::{AddProgress, AddStep, LibraryId};
use ryn_text::text;

use crate::asks::Asks;
use crate::state::ViewState;

/// The runs of "Add books" of the window that go on, and their progress (the count and the
/// meter of the busy toast, `LibraryAddProgress.dc.html`).
#[derive(Debug, Clone, Default)]
pub struct Adding {
    /// The number of runs that go on.
    runs: usize,
    /// The library of the last run that began.
    library: Option<LibraryId>,
    /// The polls. A poll asked before a run began or ended is stale.
    polls: Asks,
    /// The last progress that a poll gave while the runs go on.
    progress: Option<AddProgress>,
}

/// What `actions::poll_add_progress` asks. `seq` makes a reply stale: a reply to a poll that
/// was asked before a run began or ended changes nothing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AddPoll {
    pub library: LibraryId,
    pub seq: u64,
}

/// The line and the meter of the busy toast while "Add books" reports its progress.
#[derive(Debug, Clone, PartialEq)]
pub struct BusyProgress {
    /// "Adding book 3 of 12", "Converting book 3 of 12 to EPUB 3", "Uploading book 3 of 12".
    pub line: String,
    /// The share of the files that are done, 0 to 100.
    pub percent: f32,
}

impl ViewState {
    /// A run of "Add books", of a drop, or of the review of "Add books" begins in `library`.
    pub fn begin_add(&mut self, library: &LibraryId) {
        let adding = &mut self.adding;
        if adding.runs == 0 {
            adding.progress = None;
        }
        adding.runs += 1;
        adding.library = Some(library.clone());
        adding.polls.end_all();
    }

    /// A run ended: its reply came, or the call failed. With no run left, the progress goes.
    pub fn end_add(&mut self) {
        let adding = &mut self.adding;
        adding.runs = adding.runs.saturating_sub(1);
        adding.polls.end_all();
        if adding.runs == 0 {
            adding.library = None;
            adding.progress = None;
        }
    }

    /// The request of the next poll, or `None` if no run goes on.
    pub fn add_poll(&self) -> Option<AddPoll> {
        let adding = &self.adding;
        if adding.runs == 0 {
            return None;
        }
        Some(AddPoll {
            library: adding.library.clone()?,
            seq: adding.polls.last(),
        })
    }

    /// Takes the reply of a poll. A stale reply (another `seq`, or no run) changes nothing.
    /// A reply without progress changes nothing either: the toast keeps its line until the
    /// run ends.
    pub fn apply_add_progress(&mut self, asked: &AddPoll, progress: Option<AddProgress>) {
        let adding = &mut self.adding;
        if adding.runs == 0 || !adding.polls.is_latest(asked.seq) {
            return;
        }
        if let Some(progress) = progress {
            adding.progress = Some(progress);
        }
    }

    /// The line and the meter of the busy toast, or `None` before the first progress, with
    /// no run, or with a progress of 0 files.
    pub fn busy_progress(&self) -> Option<BusyProgress> {
        if self.adding.runs == 0 {
            return None;
        }
        let AddProgress { done, total, step } = self.adding.progress?;
        if total == 0 {
            return None;
        }
        // The number of the line is the file in work.
        let n = done.saturating_add(1).min(total);
        let line = match step {
            AddStep::Reading => text!("import-adding-progress", current = n, total = total),
            AddStep::Converting => text!("import-converting-progress", current = n, total = total),
            AddStep::Uploading => text!("import-uploading-progress", current = n, total = total),
        };
        let percent = f64::from(done.min(total)) * 100.0 / f64::from(total);
        Some(BusyProgress {
            line,
            percent: percent as f32,
        })
    }
}

#[cfg(test)]
#[path = "adding_tests.rs"]
mod tests;
