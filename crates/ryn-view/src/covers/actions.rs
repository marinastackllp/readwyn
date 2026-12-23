use ryn_api::{ApiResult, Backend, FoundCovers, Job, JobId};

use super::ApplyCoversRequest;
use crate::many::SelectionTarget;

pub fn start_find_covers(backend: &dyn Backend, target: &SelectionTarget) -> ApiResult<Job> {
    backend.start_find_covers(&target.library, &target.books)
}

pub fn covers_jobs_finished(backend: &dyn Backend, job: JobId) -> ApiResult<FoundCovers> {
    backend.found_covers(job)
}

pub fn apply_covers(backend: &dyn Backend, request: &ApplyCoversRequest) -> ApiResult<u32> {
    backend.apply_found_covers(request.job, &request.books)
}
