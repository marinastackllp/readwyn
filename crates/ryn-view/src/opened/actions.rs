use std::path::PathBuf;

use ryn_api::{AddReport, ApiError, ApiResult, Backend, FileId, FileOpening, LibraryId};

use super::place::{PlaceOfAdd, has_progress};
use super::{
    AttachAnswer, AttachRequest, Attached, FileAdded, OpenFileAnswer, OpenFileRequest, file_added,
};
use crate::book::BookTarget;
use crate::reader::source::AddTarget;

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

pub fn open_book_files(
    backend: &dyn Backend,
    request: &OpenFileRequest,
) -> ApiResult<OpenFileAnswer> {
    // Before the open: a failure after it would leave a file open that no reader shows.
    let settings = backend.reader_settings()?;
    let opening = backend.open_file(&request.path, request.current.as_ref());
    let targets = match &opening {
        Ok(FileOpening::Outside(_)) => {
            add_targets(backend, request.current.as_ref(), request.can_add)
        }
        _ => Vec::new(),
    };
    Ok(OpenFileAnswer {
        opening: opening.map_err(|e| e.message),
        targets,
        settings,
    })
}

/// The link can come from a time before a change of the server.
pub fn check_link_library(backend: &dyn Backend, library: &LibraryId) -> ApiResult<()> {
    let libraries = backend.libraries()?;
    if libraries.iter().any(|l| l.id == *library) {
        Ok(())
    } else {
        Err(ApiError::not_found(ryn_text::text!("opened-library-gone")))
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct AddedFile {
    pub report: AddReport,
    pub place: ApiResult<()>,
}

/// The end of the app waits only for this work: it also stores the place.
pub fn add_reader_file(
    backend: &dyn Backend,
    library: &LibraryId,
    copy: PathBuf,
    place: &PlaceOfAdd,
) -> ApiResult<Result<AddedFile, String>> {
    let added = backend.add_books(library, &[copy]);
    Ok(with_place(backend, library, added, place))
}

pub(crate) fn with_place(
    backend: &dyn Backend,
    library: &LibraryId,
    added: ApiResult<AddReport>,
    place: &PlaceOfAdd,
) -> Result<AddedFile, String> {
    let report = added.map_err(|e| e.message)?;
    let left = match file_added(&report) {
        FileAdded::Attach(book) => place.added(BookTarget {
            library: library.clone(),
            book,
        }),
        FileAdded::Failed(_) | FileAdded::Review => None,
    };
    let place = left.map_or(Ok(()), |left| left.store(backend));
    Ok(AddedFile { report, place })
}

pub fn attach_reader(
    backend: &dyn Backend,
    request: &AttachRequest,
) -> ApiResult<Result<AttachAnswer, String>> {
    // An unknown progress counts as progress: the page of the file must not replace it.
    let has_progress = backend
        .book(&request.library, request.book)
        .ok()
        .is_none_or(|detail| has_progress(&detail));
    let opened = if request.comic {
        backend
            .open_comic(&request.library, request.book)
            .map(Attached::Comic)
    } else {
        backend
            .open_reader(&request.library, request.book)
            .map(Attached::Book)
    };
    Ok(opened
        .map(|opened| AttachAnswer {
            opened,
            has_progress,
        })
        .map_err(|e| e.message))
}

pub fn close_copy(backend: &dyn Backend, file: FileId) -> ApiResult<()> {
    backend.close_file(file)
}
