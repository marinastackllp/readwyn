use ryn_api::{ApiResult, Backend, LibraryId, SmartPreview, SmartRules, SmartShelf};

use ryn_text::text;

use super::{ShelfDeleteRequest, ShelfRenameRequest, SmartDeleteRequest, SmartSaveRequest};
use crate::failure::not_done;
use crate::open_stores::{OpenStore, OpenStores, Touched};

pub fn preview_smart_shelf(
    backend: &dyn Backend,
    library: &LibraryId,
    rules: &SmartRules,
) -> ApiResult<SmartPreview> {
    backend.preview_smart_shelf(library, rules)
}

pub fn begin_save_smart_shelf(
    stores: &OpenStores,
    request: SmartSaveRequest,
) -> OpenStore<ApiResult<SmartShelf>> {
    let touched = Touched::each_shelf(&request.library);
    stores.begin_change_without_limit(touched, move |backend| {
        let id = request.id.as_deref();
        backend
            .save_smart_shelf(&request.library, id, &request.name, &request.rules)
            .map_err(not_done(|reason| text!("smart-not-saved", reason = reason)))
    })
}

pub fn begin_delete_smart_shelf(
    stores: &OpenStores,
    request: SmartDeleteRequest,
) -> OpenStore<ApiResult<()>> {
    let touched = Touched::each_shelf(&request.library);
    stores.begin_change_without_limit(touched, move |backend| {
        backend
            .remove_smart_shelf(&request.library, &request.id)
            .map_err(not_done(|reason| {
                text!("smart-not-deleted", reason = reason)
            }))
    })
}

pub fn begin_rename_shelf(
    stores: &OpenStores,
    request: ShelfRenameRequest,
) -> OpenStore<ApiResult<()>> {
    let touched = Touched::each_shelf(&request.library);
    stores.begin_change_without_limit(touched, move |backend| {
        backend
            .rename_shelf(&request.library, &request.shelf, &request.name)
            .map_err(not_done(|reason| text!("smart-not-saved", reason = reason)))
    })
}

pub fn begin_delete_shelf(
    stores: &OpenStores,
    request: ShelfDeleteRequest,
) -> OpenStore<ApiResult<()>> {
    let touched = Touched::each_shelf(&request.library);
    stores.begin_change_without_limit(touched, move |backend| {
        backend
            .remove_shelf(&request.library, &request.shelf)
            .map_err(not_done(|reason| {
                text!("smart-not-deleted", reason = reason)
            }))
    })
}
