//! The backend calls of the page reader of a comic.

use std::path::PathBuf;

use ryn_api::{ApiResult, Backend, TimeLeft};

use super::state::{CloseRequest, PageRequest, SavePosition, TimeLeftRequest};

pub use crate::reader::bookmarks::{add_bookmark, remove_bookmarks};

/// Closes the comic. The copy of a file that became a book goes first. The place is
/// stored before the comic closes. A failed store does not stop the close, and it is the
/// error of the action if the close works.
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

/// Reads the time left from the place. A failure gives no time left, and it is no error.
pub fn update_time_left(
    backend: &dyn Backend,
    request: &TimeLeftRequest,
) -> ApiResult<Option<TimeLeft>> {
    Ok(backend
        .reading_time_left(&request.library, request.book, &request.position)
        .ok())
}

/// Extracts the image of one page.
pub fn load_page(backend: &dyn Backend, request: &PageRequest) -> ApiResult<PathBuf> {
    request
        .source
        .page(backend, request.book, request.index as u32)
}
