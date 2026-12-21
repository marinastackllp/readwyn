//! The backend calls of Library health, of its bulk fetches, and of the review of "Add
//! books".

use ryn_api::health::{
    AddChoice, Check, DetailField, Findings, FixPreview, FoundDetails, LibraryHealth, MergePlan,
};
use ryn_api::{
    AddReport, ApiResult, Backend, BookDetail, BookId, CoverImage, Job, JobId, LibraryId,
};

use super::fetch::SaveDetailsRequest;
use super::{
    ApplyFixRequest, DuplicateMergeRequest, FindingsRequest, FixPreviewRequest, MergePlanRequest,
    NotDuplicatesRequest,
};

/// Reads the counts of the panel, the duplicate groups, and the fields that count.
pub fn load_health(backend: &dyn Backend, library: &LibraryId) -> ApiResult<LibraryHealth> {
    backend.library_health(library)
}

/// Reads the files that the checks did not read yet. It returns the number of files.
pub fn check_files(backend: &dyn Backend, library: &LibraryId) -> ApiResult<u32> {
    backend.check_library_files(library)
}

pub fn load_findings(backend: &dyn Backend, request: &FindingsRequest) -> ApiResult<Findings> {
    backend.health_findings(&request.library, request.check)
}

/// "Not duplicates": the books of the group never match each other again.
pub fn mark_not_duplicates(backend: &dyn Backend, request: &NotDuplicatesRequest) -> ApiResult<()> {
    backend.set_not_duplicates(&request.library, &request.books)
}

/// The Undo of "Not duplicates" in the toast: the books can match again.
pub fn undo_not_duplicates(backend: &dyn Backend, request: &NotDuplicatesRequest) -> ApiResult<()> {
    backend.undo_not_duplicates(&request.library, &request.books)
}

pub fn load_merge_plan(backend: &dyn Backend, request: &MergePlanRequest) -> ApiResult<MergePlan> {
    backend.merge_plan(&request.library, request.keep, &request.others)
}

pub fn apply_merge(backend: &dyn Backend, request: &DuplicateMergeRequest) -> ApiResult<()> {
    backend.merge_duplicates(&request.library, &request.merge)
}

/// "Ignore for this book".
pub fn ignore_finding(
    backend: &dyn Backend,
    library: &LibraryId,
    book: BookId,
    check: Check,
) -> ApiResult<()> {
    backend.ignore_finding(library, book, check, true)
}

/// "Show again" of an ignored finding.
pub fn show_finding_again(
    backend: &dyn Backend,
    library: &LibraryId,
    book: BookId,
    check: Check,
) -> ApiResult<()> {
    backend.ignore_finding(library, book, check, false)
}

/// Stores the fields that "Missing details" counts.
pub fn toggle_health_field(backend: &dyn Backend, fields: &[DetailField]) -> ApiResult<()> {
    backend.set_health_fields(fields)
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

/// "Fetch a cover" of a finding: asks every source for a taller cover.
pub fn fetch_taller_cover(
    backend: &dyn Backend,
    library: &LibraryId,
    book: BookId,
) -> ApiResult<Option<CoverImage>> {
    backend.fetch_taller_cover(library, book)
}

/// Reads the book of a finding for Edit details.
pub fn open_edit_for(
    backend: &dyn Backend,
    library: &LibraryId,
    book: BookId,
) -> ApiResult<BookDetail> {
    backend.book(library, book)
}

/// Applies the choices of the review of "Add books".
pub fn apply_add_review(
    backend: &dyn Backend,
    library: &LibraryId,
    choices: &[AddChoice],
) -> ApiResult<AddReport> {
    backend.add_reviewed(library, choices)
}

/// Applies the choices of the review of a file that the reader opened. An error of the
/// call is the inner `Err`, and the reader says it, not the toast.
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

/// "Fetch missing details…" of the selection bar: starts the run on the selected books.
/// The run changes no book until its review.
pub fn start_fetch_details(
    backend: &dyn Backend,
    target: &crate::many::SelectionTarget,
) -> ApiResult<Job> {
    backend.start_fetch_details(&target.library, &target.books)
}

pub fn details_jobs_finished(backend: &dyn Backend, job: JobId) -> ApiResult<FoundDetails> {
    backend.found_details(job)
}

/// Stores the ticked fields of the review. It returns the number of stored fields.
pub fn apply_details(backend: &dyn Backend, request: &SaveDetailsRequest) -> ApiResult<u32> {
    backend.apply_found_details(request.job, &request.picks)
}
