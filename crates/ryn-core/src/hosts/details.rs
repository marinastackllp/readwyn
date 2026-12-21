//! The glue of `ryn-details`: `impl DetailsHost for Core`, the work of its jobs as a variant of
//! `jobs::Work`, and the methods of `Core` that forward to the details and the covers of a book
//! (`ryn_details`).

use std::sync::Arc;
use std::time::Duration;

use ryn_api::{ApiResult, BookDetail, BookId, Job, JobKind, LibraryId};
use ryn_details::jobs::{Slot as DetailsSlot, Work as DetailsWork};
use ryn_details::{DetailsFields, DetailsHost};
use ryn_store::Store;

use crate::Core;
use crate::jobs::Work;

impl DetailsHost for Core {
    fn details_fields(&self) -> &DetailsFields {
        &self.details_fields
    }

    fn metadata_sources(&self) -> &[Arc<dyn ryn_metadata::MetadataSource>] {
        &self.services.metadata_sources
    }

    fn source_name(&self, id: &str) -> String {
        Core::source_name(self, id)
    }

    fn add_job(
        &self,
        kind: JobKind,
        library: &LibraryId,
        total: u32,
    ) -> ApiResult<Arc<DetailsSlot>> {
        let slot: Arc<DetailsSlot> = self.jobs.add(kind, library, total)?;
        Ok(slot)
    }

    fn all_jobs(&self) -> Vec<Job> {
        Core::all_jobs(self)
    }

    fn book(&self, library: &LibraryId, book: BookId) -> ApiResult<BookDetail> {
        ryn_api::calls::BookCalls::book(self, library, book)
    }

    fn detail_reader(&self) -> fn(&Store, BookId) -> ApiResult<BookDetail> {
        Core::detail
    }
}

/// The work of a job of `ryn-details` as the variant of the same name of `jobs::Work`, so a
/// handed job keeps its format (`hosts/jobs.rs`).
impl From<DetailsWork> for Work {
    fn from(work: DetailsWork) -> Work {
        match work {
            DetailsWork::FindCovers {
                books,
                found,
                files,
            } => Work::FindCovers {
                books,
                found,
                files,
            },
            DetailsWork::FetchDetails { books, found } => Work::FetchDetails { books, found },
        }
    }
}

impl Core {
    /// `Core` as the host of `ryn-details`.
    pub(crate) fn as_details(&self) -> &dyn DetailsHost {
        self
    }

    /// The pace of the paced jobs for the tests (`ryn_details`).
    #[doc(hidden)]
    pub fn set_cover_pace(&self, pace: Duration) {
        self.as_details().set_cover_pace(pace);
    }
}
