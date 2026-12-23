//! The backend calls of a book file from the desktop.

use std::path::PathBuf;

use ryn_api::{AddReport, ApiError, ApiResult, Backend, FileId, FileOpening, LibraryId};

use super::{AttachRequest, Attached, OpenFileAnswer, OpenFileRequest};
use crate::reader::source::AddTarget;

/// The libraries that can take a file. Without the right to add, the list is empty.
pub fn add_targets(
    backend: &dyn Backend,
    current: Option<&LibraryId>,
    can_add: bool,
) -> Vec<AddTarget> {
    if !can_add {
        return Vec::new();
    }
    let libraries = backend.libraries().unwrap_or_default();
    libraries
        .into_iter()
        .filter_map(|library| {
            let stats = backend.library_stats(&library.id).ok()?;
            Some(AddTarget {
                current: Some(&library.id) == current,
                library: library.id,
                name: library.name,
                books: stats.books,
            })
        })
        .collect()
}

/// Opens the file. A file that does not read is a part of the answer, not an error of the
/// call: the front end says it in the reader, if a reader shows.
pub fn open_book_files(
    backend: &dyn Backend,
    request: &OpenFileRequest,
) -> ApiResult<OpenFileAnswer> {
    let opening = backend.open_file(&request.path, request.current.as_ref());
    let targets = match &opening {
        Ok(FileOpening::Outside(_)) => {
            add_targets(backend, request.current.as_ref(), request.can_add)
        }
        _ => Vec::new(),
    };
    let settings = backend.reader_settings()?;
    Ok(OpenFileAnswer {
        opening: opening.map_err(|e| e.message),
        targets,
        settings,
    })
}

/// Checks that the server that the app shows has `library`, the library of a link: the link can
/// come from a time before a change of the server.
pub fn check_link_library(backend: &dyn Backend, library: &LibraryId) -> ApiResult<()> {
    let libraries = backend.libraries()?;
    if libraries.iter().any(|l| l.id == *library) {
        Ok(())
    } else {
        Err(ApiError::not_found(ryn_text::text!("opened-library-gone")))
    }
}

/// Adds the copy of the file to `library`. A failed add is a part of the answer: the reader
/// says it.
pub fn add_reader_file(
    backend: &dyn Backend,
    library: &LibraryId,
    copy: PathBuf,
) -> ApiResult<Result<AddReport, String>> {
    Ok(backend.add_books(library, &[copy]).map_err(|e| e.message))
}

/// Opens the book that the file became. A failed open is a part of the answer: the reader
/// says it.
pub fn attach_reader(
    backend: &dyn Backend,
    request: &AttachRequest,
) -> ApiResult<Result<Attached, String>> {
    let opened = if request.comic {
        backend
            .open_comic(&request.library, request.book)
            .map(Attached::Comic)
    } else {
        backend
            .open_reader(&request.library, request.book)
            .map(Attached::Book)
    };
    Ok(opened.map_err(|e| e.message))
}

/// Releases the copy of a file that no reader shows.
pub fn close_copy(backend: &dyn Backend, file: FileId) -> ApiResult<()> {
    backend.close_file(file)
}
