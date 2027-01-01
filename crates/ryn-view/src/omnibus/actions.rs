use ryn_api::{
    ApiResult, Backend, LibraryId, MergeReport, MergeRequest, SplitOutline, SplitReport,
    SplitRequest,
};

use super::state::OpenSplitRequest;
use crate::many::SelectionTarget;
use crate::open_stores::{OpenStore, OpenStores, Touched};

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

pub fn begin_merge(
    stores: &OpenStores,
    library: LibraryId,
    request: MergeRequest,
) -> OpenStore<ApiResult<MergeReport>> {
    let touched = Touched::whole_books(&library, request.books.iter().copied());
    stores.begin_change_without_limit(touched, move |backend| {
        merge_now(backend, &library, &request)
    })
}

pub fn open_split(backend: &dyn Backend, request: &OpenSplitRequest) -> ApiResult<SplitOutline> {
    backend.split_outline(&request.library, request.book)
}

pub fn begin_split(
    stores: &OpenStores,
    library: LibraryId,
    request: SplitRequest,
) -> OpenStore<ApiResult<SplitReport>> {
    let touched = Touched::whole_books(&library, [request.book]);
    stores.begin_change_without_limit(touched, move |backend| {
        backend.split_book(&library, &request)
    })
}
