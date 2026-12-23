use ryn_api::{ApiResult, Backend, BooksDetails, BooksEditReport, ReadingStatus};

use super::state::{SaveManyRequest, SelectionTarget};

pub fn open_edit_many(backend: &dyn Backend, target: &SelectionTarget) -> ApiResult<BooksDetails> {
    backend.books_details(&target.library, &target.books)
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

pub fn remove_selection(backend: &dyn Backend, target: &SelectionTarget) -> ApiResult<()> {
    backend.remove_books(&target.library, &target.books)
}
