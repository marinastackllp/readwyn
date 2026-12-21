//! The calls of the sheet of a smart shelf.

use ryn_api::{ApiResult, Backend, LibraryId, SmartPreview, SmartRules, SmartShelf};

use super::{ShelfDeleteRequest, ShelfRenameRequest, SmartDeleteRequest, SmartSaveRequest};

/// Counts the books that `rules` match. It stores nothing.
pub fn preview_smart_shelf(
    backend: &dyn Backend,
    library: &LibraryId,
    rules: &SmartRules,
) -> ApiResult<SmartPreview> {
    backend.preview_smart_shelf(library, rules)
}

/// Stores a new shelf, or the changes of a shelf.
pub fn save_smart_shelf(
    backend: &dyn Backend,
    request: &SmartSaveRequest,
) -> ApiResult<SmartShelf> {
    backend.save_smart_shelf(
        &request.library,
        request.id.as_deref(),
        &request.name,
        &request.rules,
    )
}

/// Deletes a shelf. Its books stay.
pub fn delete_smart_shelf(backend: &dyn Backend, request: &SmartDeleteRequest) -> ApiResult<()> {
    backend.remove_smart_shelf(&request.library, &request.id)
}

/// Renames a shelf by hand: its books go on the new name, in one write.
pub fn rename_shelf(backend: &dyn Backend, request: &ShelfRenameRequest) -> ApiResult<()> {
    backend.rename_shelf(&request.library, &request.shelf, &request.name)
}

/// Takes every book off a shelf by hand. The books stay.
pub fn delete_shelf(backend: &dyn Backend, request: &ShelfDeleteRequest) -> ApiResult<()> {
    backend.remove_shelf(&request.library, &request.shelf)
}
