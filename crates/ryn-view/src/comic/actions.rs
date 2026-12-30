use std::path::PathBuf;

use ryn_api::{ApiResult, Backend, TimeLeft};

use super::state::{PageRequest, SavePosition, TimeLeftRequest};
use crate::reader::place::place_not_saved;

pub use crate::reader::bookmarks::{add_bookmark, remove_bookmarks};

pub fn save_position(backend: &dyn Backend, request: &SavePosition) -> ApiResult<()> {
    backend
        .set_reading_position(&request.library, request.book, &request.position)
        .map_err(place_not_saved)
}

pub fn update_time_left(
    backend: &dyn Backend,
    request: &TimeLeftRequest,
) -> ApiResult<Option<TimeLeft>> {
    Ok(backend
        .reading_time_left(&request.library, request.book, &request.position)
        .ok())
}

pub fn load_page(backend: &dyn Backend, request: &PageRequest) -> ApiResult<PathBuf> {
    request
        .source
        .page(backend, request.book, request.index as u32)
}
