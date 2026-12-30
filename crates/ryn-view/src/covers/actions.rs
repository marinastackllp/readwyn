use ryn_api::{ApiResult, AppliedFound, Backend, FoundCovers, Job, JobId, LibraryId};

use ryn_text::text;

use super::ApplyCoversRequest;
use crate::failure::not_done;
use crate::many::SelectionTarget;
use crate::open_stores::{OpenStore, OpenStores, Touched};

pub fn start_find_covers(backend: &dyn Backend, target: &SelectionTarget) -> ApiResult<Job> {
    backend.start_find_covers(&target.library, &target.books)
}

pub fn covers_jobs_finished(backend: &dyn Backend, job: JobId) -> ApiResult<FoundCovers> {
    backend.found_covers(job)
}

pub fn begin_replace_covers(
    stores: &OpenStores,
    library: &LibraryId,
    request: ApplyCoversRequest,
) -> OpenStore<ApiResult<AppliedFound>> {
    let touched = Touched::covers(library, &request.books);
    stores.begin_change_without_limit(touched, move |backend| {
        backend
            .apply_found_covers(request.job, &request.books)
            .map_err(not_done(|reason| {
                text!("covers-not-replaced", reason = reason)
            }))
    })
}
