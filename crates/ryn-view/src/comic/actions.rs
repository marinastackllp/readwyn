use std::path::PathBuf;

use ryn_api::{ApiResult, Backend, TimeLeft};

use super::state::{CloseRequest, PageRequest, SavePosition, TimeLeftRequest};

pub use crate::reader::bookmarks::{add_bookmark, remove_bookmarks};

pub fn close(backend: &dyn Backend, request: &CloseRequest) -> ApiResult<()> {
    if let Some(file) = request.spent {
        backend.close_file(file)?;
    }
    let stored = match (request.source.library(), &request.position) {
        (Some(library), Some(position)) => {
            backend.set_reading_position(library, request.book, position)
        }
        _ => Ok(()),
    };
    request.source.close(backend, request.book)?;
    stored
}

pub fn save_position(backend: &dyn Backend, request: &SavePosition) -> ApiResult<()> {
    backend.set_reading_position(&request.library, request.book, &request.position)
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
