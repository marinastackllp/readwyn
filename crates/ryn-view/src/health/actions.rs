use ryn_api::health::{
    AddChoice, Check, Findings, FixPreview, FoundDetails, LibraryHealth, MergePlan,
};
use ryn_api::{
    AddReport, ApiResult, Backend, BookDetail, BookId, CoverImage, Job, JobId, LibraryId,
};

use super::fetch::{BulkStart, SaveDetailsRequest};
use super::{
    ApplyFixRequest, DuplicateMergeRequest, FindingsRequest, FixPreviewRequest, MergePlanRequest,
    NotDuplicatesRequest, SaveFieldsRequest,
};

pub fn load_health(backend: &dyn Backend, library: &LibraryId) -> ApiResult<LibraryHealth> {
    backend.library_health(library)
}

pub fn check_files(backend: &dyn Backend, library: &LibraryId) -> ApiResult<u32> {
    backend.check_library_files(library)
}

pub fn load_findings(backend: &dyn Backend, request: &FindingsRequest) -> ApiResult<Findings> {
    backend.health_findings(&request.library, request.check)
}

pub fn mark_not_duplicates(backend: &dyn Backend, request: &NotDuplicatesRequest) -> ApiResult<()> {
    backend.set_not_duplicates(&request.library, &request.books)
}

pub fn undo_not_duplicates(backend: &dyn Backend, request: &NotDuplicatesRequest) -> ApiResult<()> {
    backend.undo_not_duplicates(&request.library, &request.books)
}

pub fn load_merge_plan(backend: &dyn Backend, request: &MergePlanRequest) -> ApiResult<MergePlan> {
    backend.merge_plan(&request.library, request.keep, &request.others)
}

pub fn apply_merge(backend: &dyn Backend, request: &DuplicateMergeRequest) -> ApiResult<()> {
    backend.merge_duplicates(&request.library, &request.merge)
}

pub fn ignore_finding(
    backend: &dyn Backend,
    library: &LibraryId,
    book: BookId,
    check: Check,
) -> ApiResult<()> {
    backend.ignore_finding(library, book, check, true)
}

pub fn show_finding_again(
    backend: &dyn Backend,
    library: &LibraryId,
    book: BookId,
    check: Check,
) -> ApiResult<()> {
    backend.ignore_finding(library, book, check, false)
}

pub fn save_health_fields(backend: &dyn Backend, request: &SaveFieldsRequest) -> ApiResult<()> {
    backend.set_health_fields(&request.fields)
}

pub fn load_fix_preview(
    backend: &dyn Backend,
    request: &FixPreviewRequest,
) -> ApiResult<FixPreview> {
    backend.preview_fix(&request.library, &request.request)
}

pub fn apply_fix(backend: &dyn Backend, request: &ApplyFixRequest) -> ApiResult<()> {
    backend.apply_fix(&request.library, &request.changes)
}

pub fn fetch_taller_cover(
    backend: &dyn Backend,
    library: &LibraryId,
    book: BookId,
) -> ApiResult<Option<CoverImage>> {
    backend.fetch_taller_cover(library, book)
}

pub fn open_edit_for(
    backend: &dyn Backend,
    library: &LibraryId,
    book: BookId,
) -> ApiResult<BookDetail> {
    backend.book(library, book)
}

pub fn apply_add_review(
    backend: &dyn Backend,
    library: &LibraryId,
    choices: &[AddChoice],
) -> ApiResult<AddReport> {
    backend.add_reviewed(library, choices)
}

/// An error of the call is the inner `Err`: the reader says it, not the toast.
pub fn apply_file_review(
    backend: &dyn Backend,
    library: &LibraryId,
    choices: &[AddChoice],
) -> ApiResult<Result<AddReport, String>> {
    Ok(backend
        .add_reviewed(library, choices)
        .map_err(|e| e.message))
}

pub fn start_health_fetch(
    backend: &dyn Backend,
    library: &LibraryId,
    check: Check,
) -> ApiResult<Job> {
    backend.start_health_fetch(library, check)
}

pub fn start_bulk(backend: &dyn Backend, start: &BulkStart) -> ApiResult<Job> {
    match start {
        BulkStart::Check(library, check) => start_health_fetch(backend, library, *check),
        BulkStart::Details(target) => start_fetch_details(backend, target),
        BulkStart::Covers(target) => crate::covers::actions::start_find_covers(backend, target),
    }
}

pub fn start_fetch_details(
    backend: &dyn Backend,
    target: &crate::many::SelectionTarget,
) -> ApiResult<Job> {
    backend.start_fetch_details(&target.library, &target.books)
}

pub fn details_jobs_finished(backend: &dyn Backend, job: JobId) -> ApiResult<FoundDetails> {
    backend.found_details(job)
}

pub fn apply_details(backend: &dyn Backend, request: &SaveDetailsRequest) -> ApiResult<u32> {
    backend.apply_found_details(request.job, &request.picks)
}
