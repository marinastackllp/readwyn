use ryn_api::{
    ApiResult, Backend, LibraryId, MergeReport, MergeRequest, SplitOutline, SplitReport,
    SplitRequest,
};

use super::state::OpenSplitRequest;
use crate::many::SelectionTarget;

pub fn open_merge(backend: &dyn Backend, target: &SelectionTarget) -> ApiResult<Vec<Option<u32>>> {
    target
        .books
        .iter()
        .map(|&b| backend.book(&target.library, b).map(|d| d.page_count))
        .collect::<ApiResult<Vec<_>>>()
}

pub fn merge_now(
    backend: &dyn Backend,
    library: &LibraryId,
    request: &MergeRequest,
) -> ApiResult<MergeReport> {
    backend.merge_books(library, request)
}

pub fn open_split(backend: &dyn Backend, request: &OpenSplitRequest) -> ApiResult<SplitOutline> {
    backend.split_outline(&request.library, request.book)
}

pub fn split_now(
    backend: &dyn Backend,
    library: &LibraryId,
    request: &SplitRequest,
) -> ApiResult<SplitReport> {
    backend.split_book(library, request)
}
