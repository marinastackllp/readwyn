use ryn_api::health::{
    AddChoice, Check, Findings, FixPreview, FoundDetails, LibraryHealth, MergePlan,
};
use ryn_api::{
    AddReport, ApiResult, AppliedFound, Backend, BookDetail, BookId, CoverImage, Job, JobId,
    LibraryId,
};

use ryn_text::text;

use super::fetch::{BulkStart, SaveDetailsRequest};
use super::{
    ApplyFixRequest, DuplicateMergeRequest, FindingsRequest, FixPreviewRequest, MergePlanRequest,
    NotDuplicatesRequest, SaveFieldsRequest,
};
use crate::failure::not_done;
use crate::open_stores::{OpenStore, OpenStores, Touched};
use crate::opened::actions::{AddedFile, with_place};
use crate::opened::place::PlaceOfAdd;

pub fn load_health(backend: &dyn Backend, library: &LibraryId) -> ApiResult<LibraryHealth> {
    backend.library_health(library)
}

pub fn check_files(backend: &dyn Backend, library: &LibraryId) -> ApiResult<u32> {
    backend.check_library_files(library)
}

pub fn load_findings(backend: &dyn Backend, request: &FindingsRequest) -> ApiResult<Findings> {
    backend.health_findings(&request.library, request.check)
}

pub fn begin_not_duplicates(
    stores: &OpenStores,
    request: NotDuplicatesRequest,
) -> OpenStore<ApiResult<()>> {
    let touched = Touched::not_duplicates(&request.library, &request.books);
    stores.begin_change_without_limit(touched, move |backend| {
        backend.set_not_duplicates(&request.library, &request.books)
    })
}

pub fn begin_undo_not_duplicates(
    stores: &OpenStores,
    request: NotDuplicatesRequest,
) -> OpenStore<ApiResult<()>> {
    let touched = Touched::not_duplicates(&request.library, &request.books);
    stores.begin_change_without_limit(touched, move |backend| {
        backend
            .undo_not_duplicates(&request.library, &request.books)
            .map_err(not_done(|reason| {
                text!("health-mark-not-changed", reason = reason)
            }))
    })
}

pub fn load_merge_plan(backend: &dyn Backend, request: &MergePlanRequest) -> ApiResult<MergePlan> {
    backend.merge_plan(&request.library, request.keep, &request.others)
}

pub fn begin_merge(
    stores: &OpenStores,
    request: DuplicateMergeRequest,
) -> OpenStore<ApiResult<()>> {
    let DuplicateMergeRequest { library, merge, .. } = request;
    let books = merge.others.iter().copied().chain([merge.keep]);
    stores.begin_change_without_limit(Touched::whole_books(&library, books), move |backend| {
        backend
            .merge_duplicates(&library, &merge)
            .map_err(not_done(|reason| {
                text!("health-not-merged", reason = reason)
            }))
    })
}

pub fn begin_ignore_finding(
    stores: &OpenStores,
    library: LibraryId,
    book: BookId,
    check: Check,
    ignored: bool,
) -> OpenStore<ApiResult<()>> {
    let touched = Touched::finding(&library, book, check);
    stores.begin_change_without_limit(touched, move |backend| {
        backend.ignore_finding(&library, book, check, ignored)
    })
}

pub fn save_health_fields(backend: &dyn Backend, request: &SaveFieldsRequest) -> ApiResult<()> {
    request.store.store(backend)
}

pub fn load_fix_preview(
    backend: &dyn Backend,
    request: &FixPreviewRequest,
) -> ApiResult<FixPreview> {
    backend.preview_fix(&request.library, &request.request)
}

pub fn begin_fix(stores: &OpenStores, request: ApplyFixRequest) -> OpenStore<ApiResult<()>> {
    let touched = Touched::fixes(&request.library, &request.changes);
    stores.begin_change_without_limit(touched, move |backend| {
        backend
            .apply_fix(&request.library, &request.changes)
            .map_err(not_done(|reason| text!("edit-not-saved", reason = reason)))
    })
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
    stores: &OpenStores,
    place: &PlaceOfAdd,
) -> ApiResult<Result<AddedFile, String>> {
    let added = backend.add_reviewed(library, choices);
    Ok(with_place(backend, library, added, stores, place))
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

pub fn begin_save_details(
    stores: &OpenStores,
    library: &LibraryId,
    request: SaveDetailsRequest,
) -> OpenStore<ApiResult<AppliedFound>> {
    let touched = Touched::found_details(library, &request.picks);
    stores.begin_change_without_limit(touched, move |backend| {
        backend
            .apply_found_details(request.job, &request.picks)
            .map_err(not_done(|reason| text!("edit-not-saved", reason = reason)))
    })
}
