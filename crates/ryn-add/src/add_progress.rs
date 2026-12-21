//! The progress of the runs of "Add books" in each library, for
//! `BookCalls::add_progress`: the count and the meter of the toast.
//!
//! Each run has a share of the record of its library. Two runs in one library at the same
//! time add up. The lock of the record is held only to change or to copy the numbers,
//! never while a run calls the store or the disk.

use std::collections::HashMap;

use parking_lot::Mutex;
use ryn_api::{AddProgress, AddStep, LibraryId};

/// The runs of "Add books" that go on, by library.
#[derive(Default)]
pub(crate) struct AddRuns(Mutex<Shares>);

#[derive(Default)]
struct Shares {
    /// The id of the next run.
    next: u64,
    /// The share of each run that goes on, by its id.
    runs: HashMap<LibraryId, Vec<(u64, AddProgress)>>,
}

impl AddRuns {
    /// Starts a run of `total` files in `library`. The share of the run leaves the record
    /// when the guard drops: at the end of the run, also by an error or a panic.
    pub(crate) fn start(&self, library: &LibraryId, total: u32) -> AddRun<'_> {
        let mut shares = self.0.lock();
        let id = shares.next;
        shares.next += 1;
        let progress = AddProgress {
            done: 0,
            total,
            step: AddStep::Reading,
        };
        shares
            .runs
            .entry(library.clone())
            .or_default()
            .push((id, progress));
        AddRun {
            runs: self,
            library: library.clone(),
            id,
        }
    }

    /// The progress of the runs in `library`, added up, or `None` if no run goes on. The
    /// step is Converting if a run converts a file.
    pub(crate) fn get(&self, library: &LibraryId) -> Option<AddProgress> {
        let shares = self.0.lock();
        let runs = shares.runs.get(library).filter(|runs| !runs.is_empty())?;
        let mut sum = AddProgress::default();
        for (_, run) in runs {
            sum.done = sum.done.saturating_add(run.done);
            sum.total = sum.total.saturating_add(run.total);
            if run.step == AddStep::Converting {
                sum.step = AddStep::Converting;
            }
        }
        Some(sum)
    }
}

/// The share of one run of "Add books" in the record of its library.
pub(crate) struct AddRun<'a> {
    runs: &'a AddRuns,
    library: LibraryId,
    id: u64,
}

impl AddRun<'_> {
    /// Sets the share of the run to `progress`.
    pub(crate) fn report(&self, progress: AddProgress) {
        let mut shares = self.runs.0.lock();
        if let Some(share) = shares
            .runs
            .get_mut(&self.library)
            .and_then(|runs| runs.iter_mut().find(|(id, _)| *id == self.id))
        {
            share.1 = progress;
        }
    }
}

impl Drop for AddRun<'_> {
    fn drop(&mut self) {
        let mut shares = self.runs.0.lock();
        if let Some(runs) = shares.runs.get_mut(&self.library) {
            runs.retain(|(id, _)| *id != self.id);
            if runs.is_empty() {
                shares.runs.remove(&self.library);
            }
        }
    }
}

#[cfg(test)]
#[path = "add_progress_tests.rs"]
mod tests;
