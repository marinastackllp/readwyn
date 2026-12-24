use std::sync::atomic::{AtomicBool, Ordering};

use ryn_api::{
    ApiResult, AudiobookState, Backend, BookId, LibraryId, ListenControl, ListenRequest,
    ListenStart, ListenState, ReadingPosition, SpeakSettings,
};

use super::reader::BookVoices;

pub fn load_speak(
    backend: &dyn Backend,
    picker_language: Option<&str>,
) -> ApiResult<SpeakSettings> {
    let libraries = backend
        .libraries()?
        .iter()
        .filter_map(|library| backend.facets(&library.id).ok())
        .map(|facets| facets.languages)
        .collect();
    let mut languages = super::model::languages_by_books(libraries);
    if let Some(picker_language) =
        picker_language.filter(|picker_language| !languages.iter().any(|l| l == picker_language))
    {
        languages.push(picker_language.to_owned());
    }
    backend.speak_settings(&languages)
}

pub fn download_pack(
    backend: &dyn Backend,
    pack: &str,
    picker_language: Option<&str>,
) -> ApiResult<SpeakSettings> {
    backend.download_voice_pack(pack)?;
    load_speak(backend, picker_language)
}

pub fn stop_pack(
    backend: &dyn Backend,
    pack: &str,
    picker_language: Option<&str>,
) -> ApiResult<SpeakSettings> {
    backend.stop_voice_pack_download(pack)?;
    load_speak(backend, picker_language)
}

pub fn remove_pack(
    backend: &dyn Backend,
    pack: &str,
    picker_language: Option<&str>,
) -> ApiResult<SpeakSettings> {
    backend.remove_voice_pack(pack)?;
    load_speak(backend, picker_language)
}

pub fn choose_voice(
    backend: &dyn Backend,
    language: &str,
    voice: Option<&str>,
) -> ApiResult<SpeakSettings> {
    backend.set_language_voice(language, voice)?;
    load_speak(backend, Some(language))
}

pub fn add_language(backend: &dyn Backend, language: &str) -> ApiResult<SpeakSettings> {
    backend.add_speak_language(language)?;
    load_speak(backend, None)
}

pub fn play_sample(backend: &dyn Backend, voice: &str) -> ApiResult<()> {
    backend.play_voice_sample(voice)
}

pub fn stop_sample(backend: &dyn Backend) -> ApiResult<()> {
    backend.stop_speaking()
}

/// The backend gives a stop and a start no order, so a stop can run before a start that the user
/// asked for first.
pub fn listen(
    backend: &dyn Backend,
    request: &ListenRequest,
    stopped: &AtomicBool,
) -> ApiResult<ListenStart> {
    if stopped.load(Ordering::SeqCst) {
        return Ok(ListenStart::Stopped);
    }
    let start = backend.listen(request);
    if !stopped.load(Ordering::SeqCst) {
        return start;
    }
    if matches!(start, Ok(ListenStart::Started(_) | ListenStart::Narration)) {
        backend.listen_control(&ListenControl::Stop)?;
    }
    Ok(ListenStart::Stopped)
}

pub fn listen_state(backend: &dyn Backend) -> ApiResult<ListenState> {
    backend.listen_state()
}

pub fn control(backend: &dyn Backend, control: &ListenControl) -> ApiResult<ListenState> {
    backend.listen_control(control)?;
    backend.listen_state()
}

pub fn listen_from(
    backend: &dyn Backend,
    place: ReadingPosition,
    paused: bool,
) -> ApiResult<ListenState> {
    backend.listen_control(&ListenControl::Seek(place))?;
    if paused {
        backend.listen_control(&ListenControl::Resume)?;
    }
    backend.listen_state()
}

pub fn listen_in_voice(
    backend: &dyn Backend,
    book: Option<(&LibraryId, BookId)>,
    voice: &str,
) -> ApiResult<ListenState> {
    if let Some((library, book)) = book {
        backend.edit_details(
            library,
            book,
            &ryn_api::BookEdit {
                voice: Some(Some(voice.to_owned())),
                ..ryn_api::BookEdit::default()
            },
        )?;
    }
    control(backend, &ListenControl::Voice(voice.to_owned()))
}

/// A voice that the user chose for the book wins over the narration, so this removes it.
pub fn listen_in_narration(
    backend: &dyn Backend,
    book: Option<(&LibraryId, BookId)>,
) -> ApiResult<ListenState> {
    if let Some((library, book)) = book {
        backend.edit_details(
            library,
            book,
            &ryn_api::BookEdit {
                voice: Some(None),
                ..ryn_api::BookEdit::default()
            },
        )?;
    }
    control(backend, &ListenControl::Narration)
}

pub fn book_voices(
    backend: &dyn Backend,
    book: Option<(&LibraryId, BookId)>,
) -> ApiResult<BookVoices> {
    let Some((library, book)) = book else {
        return Ok(BookVoices::default());
    };
    let own = backend
        .book_voice(library, book)?
        .chosen
        .filter(|tag| ryn_api::listen::is_voice_id(tag));
    let audiobook = match backend.audiobook(library, book)? {
        AudiobookState::Ready { voice, .. } => Some(voice),
        _ => None,
    };
    Ok(BookVoices { own, audiobook })
}

/// Asks only this computer: `book_voices` can wait for the other computer.
pub fn read_only(backend: &dyn Backend) -> bool {
    backend
        .connection()
        .is_ok_and(|connection| !connection.effective_level().is_admin())
}

pub fn audiobook(
    backend: &dyn Backend,
    library: &LibraryId,
    book: BookId,
) -> ApiResult<AudiobookState> {
    backend.audiobook(library, book)
}

pub fn create_audiobook(
    backend: &dyn Backend,
    library: &LibraryId,
    book: BookId,
) -> ApiResult<AudiobookState> {
    backend.create_audiobook(library, book)?;
    backend.audiobook(library, book)
}

pub fn create_audiobook_in(
    backend: &dyn Backend,
    library: &LibraryId,
    book: BookId,
    voice: Option<&str>,
) -> ApiResult<AudiobookState> {
    if let Some(voice) = voice {
        backend.edit_details(
            library,
            book,
            &ryn_api::BookEdit {
                voice: Some(Some(voice.to_owned())),
                ..ryn_api::BookEdit::default()
            },
        )?;
    }
    create_audiobook(backend, library, book)
}

pub fn stop_audiobook(
    backend: &dyn Backend,
    library: &LibraryId,
    book: BookId,
) -> ApiResult<AudiobookState> {
    backend.stop_audiobook(library, book)?;
    backend.audiobook(library, book)
}

pub fn remove_audiobook(
    backend: &dyn Backend,
    library: &LibraryId,
    book: BookId,
) -> ApiResult<AudiobookState> {
    backend.remove_audiobook(library, book)?;
    backend.audiobook(library, book)
}

#[cfg(test)]
#[path = "actions_tests.rs"]
mod tests;
