use ryn_api::{ApiResult, Backend, BooksDetails, BooksEditReport, ReadingStatus};

use super::state::{ManyDraft, SaveManyRequest, SelectionTarget};
use crate::book::BookField;
use crate::open_stores::{OpenStore, OpenStores};

pub fn open_edit_many(
    backend: &dyn Backend,
    target: &SelectionTarget,
    mut draft: ManyDraft,
) -> ApiResult<(ManyDraft, BooksDetails)> {
    if let Some(query) = &draft.ungrouped {
        let rows = backend.list_books(&target.library, query)?;
        draft.put_in_order(&rows);
    }
    let shared = backend.books_details(&target.library, &target.books)?;
    Ok((draft, shared))
}

pub fn save_many_now(
    backend: &dyn Backend,
    request: &SaveManyRequest,
) -> ApiResult<BooksEditReport> {
    backend.edit_books(&request.library, &request.books, &request.edit)
}

pub fn set_selection_status(
    backend: &dyn Backend,
    target: &SelectionTarget,
    status: Option<ReadingStatus>,
) -> ApiResult<()> {
    backend.set_books_status(&target.library, &target.books, status)
}

pub fn set_selection_shelf(
    backend: &dyn Backend,
    target: &SelectionTarget,
    shelf: &str,
    on: bool,
) -> ApiResult<()> {
    backend.set_books_shelf(&target.library, &target.books, shelf, on)
}

pub fn begin_selection_status(
    stores: &OpenStores,
    target: SelectionTarget,
    status: Option<ReadingStatus>,
) -> OpenStore<ApiResult<()>> {
    let change = target.change_of(BookField::changed_by_status(status));
    stores.begin_change(change, move |backend| {
        set_selection_status(backend, &target, status)
    })
}

pub fn begin_selection_shelf(
    stores: &OpenStores,
    target: SelectionTarget,
    shelf: String,
    on: bool,
) -> OpenStore<ApiResult<()>> {
    let change = target.change_of(vec![BookField::Shelf(shelf.clone())]);
    stores.begin_change(change, move |backend| {
        set_selection_shelf(backend, &target, &shelf, on)
    })
}

pub fn remove_selection(backend: &dyn Backend, target: &SelectionTarget) -> ApiResult<()> {
    backend.remove_books(&target.library, &target.books)
}
