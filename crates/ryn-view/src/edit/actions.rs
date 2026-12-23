//! The backend calls of the edit sheet of one book.

use ryn_api::{
    ApiResult, Backend, CoverImage, EditReport, MetadataLookup, SpeakLanguage, SpinePreview,
};

use super::{
    CoverRequest, LanguageRequest, MetadataRequest, SaveRequest, SpineRequest, VoiceReply,
    VoiceRequest,
};

/// The voice of the book (the backend detects it if the book has none yet), the voices
/// of its language that read books aloud, and the voice of its audiobook.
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

/// The voices of the chosen language that read books aloud.
pub fn set_language(
    backend: &dyn Backend,
    request: &LanguageRequest,
) -> ApiResult<Option<SpeakLanguage>> {
    Ok(listening(backend, &request.language))
}

/// The row of `language` (an ISO 639-2 code) of Settings › Reading › Listen. `None` if
/// the backend has no voices: listening is local, and another Mac answers with an error.
fn listening(backend: &dyn Backend, language: &str) -> Option<SpeakLanguage> {
    let tag = ryn_api::voice::language_tag(language);
    let primary = tag.split('-').next().unwrap_or_default().to_owned();
    backend
        .speak_settings(&[language.to_owned()])
        .ok()?
        .languages
        .into_iter()
        .find(|l| l.language == primary)
}

/// A new cover for the sheet. It stores nothing.
pub fn load_cover(backend: &dyn Backend, request: &CoverRequest) -> ApiResult<CoverImage> {
    backend.cover_image(&request.library, request.book, &request.source)
}

/// A new spine image for the sheet. It stores nothing.
pub fn load_spine(backend: &dyn Backend, request: &SpineRequest) -> ApiResult<SpinePreview> {
    backend.spine_image(&request.library, request.book, &request.source)
}

/// "Fetch details" in the sheet: asks the metadata sources about the book, with the
/// title and the authors that the sheet shows. It stores nothing.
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

/// Saves the changed fields.
pub fn save_edit_now(backend: &dyn Backend, request: &SaveRequest) -> ApiResult<EditReport> {
    backend.edit_details(&request.library, request.book, &request.changes)
}
