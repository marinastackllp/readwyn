//! The backend calls of the merge sheet and the split sheet.

use ryn_api::{
    ApiResult, Backend, LibraryId, MergeReport, MergeRequest, SplitOutline, SplitReport,
    SplitRequest,
};

use super::state::OpenSplitRequest;
use crate::many::SelectionTarget;

/// Reads the page count of each book of the merge sheet, in the order of the books.
pub fn open_merge(backend: &dyn Backend, target: &SelectionTarget) -> ApiResult<Vec<Option<u32>>> {
    target
        .books
        .iter()
        .map(|&b| backend.book(&target.library, b).map(|d| d.page_count))
        .collect::<ApiResult<Vec<_>>>()
}

/// Makes the new book of the merge sheet.
pub fn merge_now(
    backend: &dyn Backend,
    library: &LibraryId,
    request: &MergeRequest,
) -> ApiResult<MergeReport> {
    backend.merge_books(library, request)
}

/// Reads the table of contents of the book of the split sheet.
pub fn open_split(backend: &dyn Backend, request: &OpenSplitRequest) -> ApiResult<SplitOutline> {
    backend.split_outline(&request.library, request.book)
}

/// Makes the new books of the split sheet.
pub fn split_now(
    backend: &dyn Backend,
    library: &LibraryId,
    request: &SplitRequest,
) -> ApiResult<SplitReport> {
    backend.split_book(library, request)
}
