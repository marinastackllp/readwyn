//! The calls of listening: each one takes the backend and a request, and returns the
//! reply. They run off the UI thread.

use ryn_api::{
    ApiResult, AudiobookState, Backend, BookId, LibraryId, ListenControl, ListenRequest,
    ListenStart, ListenState, ReadingPosition, SpeakSettings,
};

use super::reader::BookVoices;

/// Settings › Reading › Listen: the languages of the books of every library, and the
/// languages that the user added.
pub fn load_speak(backend: &dyn Backend) -> ApiResult<SpeakSettings> {
    // A library that cannot answer leaves out its languages.
    let libraries = backend
        .libraries()?
        .iter()
        .filter_map(|library| backend.facets(&library.id).ok())
        .map(|facets| facets.languages)
        .collect();
    let languages = super::model::languages_by_books(libraries);
    backend.speak_settings(&languages)
}

pub fn download_pack(backend: &dyn Backend, pack: &str) -> ApiResult<SpeakSettings> {
    backend.download_voice_pack(pack)?;
    load_speak(backend)
}

pub fn stop_pack(backend: &dyn Backend, pack: &str) -> ApiResult<SpeakSettings> {
    backend.stop_voice_pack_download(pack)?;
    load_speak(backend)
}

pub fn remove_pack(backend: &dyn Backend, pack: &str) -> ApiResult<SpeakSettings> {
    backend.remove_voice_pack(pack)?;
    load_speak(backend)
}

pub fn choose_voice(
    backend: &dyn Backend,
    language: &str,
    voice: Option<&str>,
) -> ApiResult<SpeakSettings> {
    backend.set_language_voice(language, voice)?;
    load_speak(backend)
}

pub fn add_language(backend: &dyn Backend, language: &str) -> ApiResult<SpeakSettings> {
    backend.add_speak_language(language)?;
    load_speak(backend)
}

/// Plays a sample, and returns when it ends or a stop comes.
pub fn play_sample(backend: &dyn Backend, voice: &str) -> ApiResult<()> {
    backend.play_voice_sample(voice)
}

pub fn stop_sample(backend: &dyn Backend) -> ApiResult<()> {
    backend.stop_speaking()
}

pub fn listen(backend: &dyn Backend, request: &ListenRequest) -> ApiResult<ListenStart> {
    backend.listen(request)
}

pub fn listen_state(backend: &dyn Backend) -> ApiResult<ListenState> {
    backend.listen_state()
}

/// A button of the player bar, then the state after it.
pub fn control(backend: &dyn Backend, control: &ListenControl) -> ApiResult<ListenState> {
    backend.listen_control(control)?;
    backend.listen_state()
}

/// Listen from here, Listen from this page: the voice goes to the word of `place`, and
/// plays if it paused.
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

/// The voice chip: goes on in `voice`, and writes it as the voice of the book, as the
/// Voice field of Edit details does.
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

/// "Narration" of the voice chip: goes on with the book's own narration from the place, and
/// sets the voice of the book to Automatic, as the Voice field of Edit details does. A voice
/// that the user chose for the book wins over the narration (`docs/reading/reader.md`, "Read-along
/// audio").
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

/// The voice of its own of the book of the reader, and the voice of its audiobook. A voice
/// of looked-up words (a system voice, "en-GB") is no voice of the book for listening. A
/// book file outside every library (`book` `None`) has neither.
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

/// "Create audiobook" of the sheet of the voice: writes `voice` as the voice of the book
/// first, as the Voice field of Edit details does, so that listening in the reader plays
/// the audiobook. `None` keeps the voice of the book.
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
