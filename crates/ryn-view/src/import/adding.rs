use ryn_api::{AddProgress, AddStep, LibraryId};
use ryn_text::text;

use crate::asks::Asks;
use crate::state::{ViewState, Wait};

#[derive(Debug, Clone, Default)]
pub struct Adding {
    runs: usize,
    library: Option<LibraryId>,
    polls: Asks,
    progress: Option<AddProgress>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AddPoll {
    pub library: LibraryId,
    pub seq: u64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct BusyProgress {
    pub line: String,
    pub percent: f32,
}

impl ViewState {
    pub fn begin_add(&mut self, library: &LibraryId) {
        let adding = &mut self.adding;
        if adding.runs == 0 {
            adding.progress = None;
        }
        adding.runs += 1;
        adding.library = Some(library.clone());
        adding.polls.end_all();
    }

    pub fn end_add(&mut self) {
        let adding = &mut self.adding;
        adding.runs = adding.runs.saturating_sub(1);
        adding.polls.end_all();
        if adding.runs == 0 {
            adding.library = None;
            adding.progress = None;
        } else {
            self.notices.hold(Wait::Kept);
        }
    }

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

    pub fn apply_add_progress(&mut self, asked: &AddPoll, progress: Option<AddProgress>) {
        let adding = &mut self.adding;
        if adding.runs == 0 || !adding.polls.is_latest(asked.seq) {
            return;
        }
        if let Some(progress) = progress {
            adding.progress = Some(progress);
        }
    }

    pub fn add_line_shows(&self) -> bool {
        let adds = [
            text!("import-adding-books"),
            text!("health-screen-adding-books"),
        ];
        let busy = self.notices.busy.as_deref();
        busy.is_some_and(|busy| adds.contains(&busy))
    }

    pub fn busy_progress(&self) -> Option<BusyProgress> {
        if self.adding.runs == 0 {
            return None;
        }
        let AddProgress { done, total, step } = self.adding.progress?;
        if total == 0 {
            return None;
        }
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
