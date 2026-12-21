//! The backend calls of "Find better covers".

use ryn_api::{ApiResult, Backend, FoundCovers, Job, JobId};

use super::ApplyCoversRequest;
use crate::many::SelectionTarget;

/// Starts the run on the selected books. The run changes no cover.
pub fn start_find_covers(backend: &dyn Backend, target: &SelectionTarget) -> ApiResult<Job> {
    backend.start_find_covers(&target.library, &target.books)
}

/// Reads what the finished run `job` found.
pub fn covers_jobs_finished(backend: &dyn Backend, job: JobId) -> ApiResult<FoundCovers> {
    backend.found_covers(job)
}

/// Replaces the covers of the ticked books. The reply is the number of replaced covers.
pub fn apply_covers(backend: &dyn Backend, request: &ApplyCoversRequest) -> ApiResult<u32> {
    backend.apply_found_covers(request.job, &request.books)
}
