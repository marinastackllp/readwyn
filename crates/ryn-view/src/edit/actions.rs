use ryn_api::{
    ApiResult, Backend, BookDetail, BookQuery, BookRow, BooksDetails, CoverImage, EditReport,
    ErrorKind, MetadataLookup, SheetOf, SpeakLanguage, SpinePreview, TypedChanges, TypedDetails,
};

use ryn_text::text;

use super::{
    CoverRequest, LanguageRequest, MetadataRequest, SaveRequest, SpineRequest, VoiceReply,
    VoiceRequest,
};

pub fn load_voice(backend: &dyn Backend, request: &VoiceRequest) -> ApiResult<VoiceReply> {
    Ok(VoiceReply {
        voice: backend.book_voice(&request.library, request.book)?,
        listen: listening(backend, &request.language),
        audiobook: match backend.audiobook(&request.library, request.book) {
            Ok(ryn_api::AudiobookState::Ready { voice, .. }) => Some(voice),
            _ => None,
        },
    })
}

pub fn set_language(
    backend: &dyn Backend,
    request: &LanguageRequest,
) -> ApiResult<Option<SpeakLanguage>> {
    Ok(listening(backend, &request.language))
}

/// Listening is local: another Mac answers with an error, and the sheet then has no voices.
pub(crate) fn listening(backend: &dyn Backend, language: &str) -> Option<SpeakLanguage> {
    let tag = ryn_api::voice::language_tag(language);
    let primary = tag.split('-').next().unwrap_or_default().to_owned();
    backend
        .speak_settings(&[language.to_owned()])
        .ok()?
        .languages
        .into_iter()
        .find(|l| l.language == primary)
}

pub fn load_cover(backend: &dyn Backend, request: &CoverRequest) -> ApiResult<CoverImage> {
    backend.cover_image(&request.library, request.book, &request.source)
}

pub fn load_spine(backend: &dyn Backend, request: &SpineRequest) -> ApiResult<SpinePreview> {
    backend.spine_image(&request.library, request.book, &request.source)
}

pub fn lookup_metadata(
    backend: &dyn Backend,
    request: &MetadataRequest,
) -> ApiResult<MetadataLookup> {
    backend.lookup_metadata(
        &request.asked.library,
        request.asked.book,
        Some(&request.query),
    )
}

pub fn save_edit_now(backend: &dyn Backend, request: &SaveRequest) -> ApiResult<EditReport> {
    backend
        .edit_details(&request.library, request.book, &request.changes)
        .map_err(crate::failure::not_done(|reason| {
            text!("edit-not-saved", reason = reason)
        }))
}

#[derive(Debug, Clone)]
pub enum TypedSheet {
    One(Box<BookDetail>),
    /// The rows in the order of the sheet.
    Many(Vec<BookRow>, Box<BooksDetails>),
}

/// `None`: the library does not have the books any more.
pub fn load_typed_sheet(
    backend: &dyn Backend,
    typed: &TypedDetails,
) -> ApiResult<Option<TypedSheet>> {
    let SheetOf { library, books } = &typed.sheet;
    if let (TypedChanges::One(_), [book]) = (&typed.changes, books.as_slice()) {
        return match backend.book(library, *book) {
            Ok(detail) => Ok(Some(TypedSheet::One(Box::new(detail)))),
            Err(error) if error.kind == ErrorKind::NotFound => Ok(None),
            Err(error) => Err(error),
        };
    }
    let mut rows = backend.list_books(library, &BookQuery::default())?;
    let place = |row: &BookRow| books.iter().position(|book| *book == row.id);
    rows.retain(|row| place(row).is_some());
    rows.sort_by_key(place);
    if rows.is_empty() {
        return Ok(None);
    }
    let books: Vec<_> = rows.iter().map(|row| row.id).collect();
    let shared = backend.books_details(library, &books)?;
    Ok(Some(TypedSheet::Many(rows, Box::new(shared))))
}
