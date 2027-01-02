use std::path::{Path, PathBuf};

use ryn_api::{
    Annotation, ApiError, ApiResult, Backend, BookAccessibility, BookDetail, BookId, DeviceFile,
    ErrorKind, SendReport, WaitingNote,
};

use ryn_text::text;

use super::dialog::AnnotationsRequest;
use super::pending::{BookChange, FieldChangeRequest};
use super::picked_colours::PickedColours;
use super::state::{
    BookTarget, DetailRequest, DeviceFilesRequest, NoteEdit, UndoDelete, VoiceNameRequest,
};
use crate::failure::not_done;
use crate::open_stores::{OpenStore, OpenStores, Touched};
use crate::reader::highlights::colour_not_saved_text;
use crate::reader::unsaved::UnsavedNotes;

pub fn load_detail(
    backend: &dyn Backend,
    request: &DetailRequest,
) -> ApiResult<Option<BookDetail>> {
    let target = &request.target;
    match backend.book(&target.library, target.book) {
        Ok(detail) => Ok(Some(detail)),
        Err(error) if error.kind == ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error),
    }
}

pub fn load_waiting_reviews(
    backend: &dyn Backend,
    unsaved: &UnsavedNotes,
    asked: &DetailRequest,
    detail: &BookDetail,
) -> Vec<WaitingNote> {
    unsaved.waiting_reviews(backend, asked, detail.review.as_deref())
}

pub fn load_voice_name(
    backend: &dyn Backend,
    request: &VoiceNameRequest,
) -> ApiResult<Option<String>> {
    let voices = crate::edit::actions::listening(backend, &request.language).map(|l| l.voices);
    Ok(voices
        .into_iter()
        .flatten()
        .find(|v| v.id == request.voice)
        .map(|v| v.name))
}

pub fn send_field_change(backend: &dyn Backend, request: &FieldChangeRequest) -> ApiResult<()> {
    request.store.store(backend)
}

pub fn send_field_changes(
    backend: &dyn Backend,
    requests: Vec<FieldChangeRequest>,
) -> Vec<(FieldChangeRequest, ApiResult<()>)> {
    let send = |request| {
        let result = send_field_change(backend, &request);
        (request, result)
    };
    requests.into_iter().map(send).collect()
}

pub(super) fn store_field_change(
    backend: &dyn Backend,
    target: &BookTarget,
    change: &BookChange,
) -> ApiResult<()> {
    match change {
        BookChange::Rating(rating) => backend.set_rating(&target.library, target.book, *rating),
        BookChange::Status(status) => backend.set_status(&target.library, target.book, *status),
        BookChange::Shelf { name, on } => {
            backend.set_shelf(&target.library, target.book, name, *on)
        }
        BookChange::Progress(percent) => {
            backend.record_progress(&target.library, target.book, *percent)
        }
        BookChange::Spoilers(on) => backend.set_review_spoilers(&target.library, target.book, *on),
    }
}

pub fn fetch_metadata(backend: &dyn Backend, target: &BookTarget) -> ApiResult<String> {
    let report = backend.fetch_metadata(&target.library, target.book)?;
    Ok(if report.changed_fields.is_empty() {
        ryn_text::text!(
            "book-metadata-up-to-date",
            sources = ryn_text::join_list(&report.sources_used)
        )
    } else {
        let fields: Vec<String> = report
            .changed_fields
            .iter()
            .map(|f| field_words(f))
            .collect();
        ryn_text::text!(
            "book-metadata-updated",
            fields = ryn_text::join_list(&fields)
        )
    })
}

pub(crate) fn field_words(field: &str) -> String {
    // Not UI text: the keys of the fields; each arm gives the words of its key.
    let words = match field {
        "title" => text!("book-field-title"),
        "authors" => text!("book-field-authors"),
        "series" => text!("book-field-series"),
        "publisher" => text!("book-field-publisher"),
        "published" => text!("book-field-published"),
        "language" => text!("book-field-language"),
        "voice" => text!("book-field-voice"),
        "section" => text!("book-field-section"),
        "pages" => text!("book-field-pages"),
        "page count" => text!("book-field-page-count"),
        "genres" => text!("book-field-genres"),
        "tags" => text!("book-field-tags"),
        "description" => text!("book-field-description"),
        "cover" => text!("book-field-cover"),
        other => {
            return match other.strip_suffix(" identifier") {
                Some(scheme) => text!("book-field-identifier", scheme = scheme),
                None => other.to_owned(),
            };
        }
    };
    words.to_owned()
}

pub fn count_words(backend: &dyn Backend, target: &BookTarget) -> ApiResult<String> {
    let report = backend.count_words(&target.library, target.book)?;
    Ok(ryn_text::text!(
        "book-words-counted-toast",
        words = report.words,
        pages = report.pages
    ))
}

pub fn remove_book(backend: &dyn Backend, target: &BookTarget) -> ApiResult<()> {
    backend
        .remove_book(&target.library, target.book)
        .map_err(not_done(|reason| {
            text!("book-not-removed", reason = reason)
        }))
}

pub fn send_to_device(backend: &dyn Backend, target: &BookTarget) -> ApiResult<SendReport> {
    backend.send_to_device(&target.library, &[target.book])
}

pub fn send_to_mounted_device(
    backend: &dyn Backend,
    target: &BookTarget,
    mount: &Path,
    replace_other: bool,
) -> ApiResult<SendReport> {
    backend.send_to_mounted_device(&target.library, &[target.book], mount, replace_other)
}

pub fn set_available_offline(
    backend: &dyn Backend,
    target: &BookTarget,
    on: bool,
) -> ApiResult<Vec<BookId>> {
    let failed = |reason: &str| match on {
        true => text!("book-offline-not-kept", reason = reason),
        false => text!("book-offline-not-removed", reason = reason),
    };
    backend
        .set_available_offline(&target.library, target.book, on)
        .map_err(not_done(failed))?;
    backend.offline_books(&target.library)
}

pub fn open_book(backend: &dyn Backend, target: &BookTarget) -> ApiResult<PathBuf> {
    backend.book_file(&target.library, target.book)
}

pub fn reveal_book_file(backend: &dyn Backend, target: &BookTarget) -> ApiResult<PathBuf> {
    backend.book_file(&target.library, target.book)
}

pub fn reload_annotations(
    backend: &dyn Backend,
    request: &AnnotationsRequest,
) -> ApiResult<BookDetail> {
    backend.book(&request.target.library, request.target.book)
}

pub fn save_annotation(
    backend: &dyn Backend,
    target: &BookTarget,
    edit: NoteEdit,
) -> ApiResult<ryn_api::ChangedNote> {
    backend.update_highlight(&target.library, target.book, &edit.id, &edit.change)
}

pub fn begin_highlight_edit(
    stores: &OpenStores,
    picked: &PickedColours,
    target: BookTarget,
    edit: NoteEdit,
) -> OpenStore<ApiResult<ryn_api::ChangedNote>> {
    let touched = Touched::highlight_edit(&target, &edit.id, &edit.change);
    let pick = picked.begin(&target, &edit);
    stores.begin_change_without_limit(touched, move |backend| {
        pick.store(|| save_annotation(backend, &target, edit))
            .map_err(|error| ApiError {
                message: colour_not_saved_text(&error),
                ..error
            })
    })
}

pub fn begin_delete_shown(
    stores: &OpenStores,
    shown: UndoDelete,
) -> OpenStore<ApiResult<UndoDelete>> {
    let touched = Touched::highlight(&shown.target, &shown.annotation.id);
    stores.begin_change_without_limit(touched, move |backend| {
        delete_shown_highlight(backend, shown).map_err(not_done(|reason| {
            text!("reader-highlight-not-deleted", reason = reason)
        }))
    })
}

pub fn begin_undo_delete(stores: &OpenStores, undo: UndoDelete) -> OpenStore<ApiResult<()>> {
    let touched = Touched::highlight(&undo.target, &undo.annotation.id);
    stores.begin_change_without_limit(touched, move |backend| {
        undo_delete(backend, &undo.target, &undo.annotation)
    })
}

pub fn delete_annotation(backend: &dyn Backend, target: &BookTarget, id: &str) -> ApiResult<()> {
    backend.delete_highlight(&target.library, target.book, id)
}

fn delete_shown_highlight(backend: &dyn Backend, shown: UndoDelete) -> ApiResult<UndoDelete> {
    let UndoDelete { target, annotation } = shown;
    let stored = backend.highlight_to_delete(&target.library, target.book, &annotation)?;
    delete_annotation(backend, &target, &annotation.id)?;
    Ok(UndoDelete {
        annotation: stored.unwrap_or(annotation),
        target,
    })
}

pub fn undo_delete(
    backend: &dyn Backend,
    target: &BookTarget,
    annotation: &Annotation,
) -> ApiResult<()> {
    backend
        .restore_highlight(&target.library, target.book, annotation)
        .map_err(not_done(|reason| {
            text!("reader-highlight-not-restored", reason = reason)
        }))
}

/// While the other Mac cannot be reached, the banner of the library says so already.
pub fn load_device_files(
    backend: &dyn Backend,
    request: &DeviceFilesRequest,
) -> ApiResult<Vec<DeviceFile>> {
    let target = &request.target;
    match backend.device_files(&target.library, target.book) {
        Err(error) if request.remote && error.kind == ErrorKind::Network => Ok(Vec::new()),
        result => result,
    }
}

pub fn remove_from_device(
    backend: &dyn Backend,
    target: &BookTarget,
    mount: &Path,
) -> ApiResult<()> {
    backend.remove_from_device(&target.library, target.book, mount)
}

/// After an error, the Highlights tab gives the estimate of the core.
pub fn load_page_starts(
    backend: &dyn Backend,
    target: &BookTarget,
) -> ApiResult<Option<ryn_api::PageStarts>> {
    Ok(backend
        .reader_page_starts(&target.library, target.book)
        .unwrap_or(None))
}

/// After an error, the Highlights tab of a later session gives the estimate of the core.
pub fn keep_page_starts(backend: &dyn Backend, target: &BookTarget, starts: &ryn_api::PageStarts) {
    let _ = backend.set_reader_page_starts(&target.library, target.book, starts);
}

/// A file that does not read shows as a book without information. A network error stays, so that
/// the next look at the tab asks again.
pub fn load_accessibility(
    backend: &dyn Backend,
    target: &BookTarget,
) -> ApiResult<BookAccessibility> {
    match backend.book_accessibility(&target.library, target.book) {
        Err(error)
            if matches!(
                error.kind,
                ErrorKind::NotFound | ErrorKind::Invalid | ErrorKind::Io
            ) =>
        {
            Ok(BookAccessibility::default())
        }
        answer => answer,
    }
}

#[cfg(test)]
#[path = "actions_tests.rs"]
mod tests;

pub fn send_service_progress(
    backend: &dyn Backend,
    request: &super::send_progress::SendProgressRequest,
) -> ApiResult<ryn_api::ServiceProgressSent> {
    backend.send_service_progress(
        &request.target.library,
        &request.service,
        request.target.book,
    )
}
