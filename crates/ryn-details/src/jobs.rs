//! The jobs of this crate in the job list of the host. The list and its threads are in
//! `ryn-core` (`jobs::Slot`, `jobs::spawn`): `ryn-core` implements
//! [`ryn_host::jobs::JobSlot`] for its slot with the work of this crate ([`Work`]), and gives
//! a new slot through [`crate::DetailsHost::add_job`].

use std::path::PathBuf;

use ryn_api::health::{DetailField, FoundDetails};
use ryn_api::{BookId, FoundCovers};

pub(crate) use ryn_host::jobs::spawn;

/// A job of the list of the host, as the runs of this crate name it.
pub type Slot = ryn_host::jobs::Slot<Work>;

/// What a job of this crate needs to start again in another core where it stopped.
/// `ryn-core` keeps it as the variant of the same name of its `jobs::Work`.
pub enum Work {
    /// "Find better covers" on `books`, with what it found so far. The job goes on after
    /// the books that it looked at (`Job::done`).
    FindCovers {
        books: Vec<BookId>,
        found: FoundCovers,
        /// For each found cover: its file in the cache, and the cover file of the book at
        /// the time of the run.
        files: Vec<(BookId, PathBuf, Option<PathBuf>)>,
    },
    /// "Fetch missing details" on `books`, with what it found so far. The job goes on
    /// after the books that it looked at (`Job::done`).
    FetchDetails {
        books: Vec<(BookId, Vec<DetailField>)>,
        found: FoundDetails,
    },
}
