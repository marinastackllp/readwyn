use std::sync::atomic::{AtomicBool, Ordering};

use ryn_api::{
    ApiError, ApiResult, AudiobookState, Backend, BookId, LibraryId, ListenControl, ListenRequest,
    ListenStart, ListenState, ReadingPosition, SpeakSettings,
};

use ryn_text::text;

use super::reader::BookVoices;
use crate::failure::not_done;
use crate::open_stores::{OpenStore, OpenStores, Touched};
use crate::reader::place::setting_not_saved;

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
    backend
        .download_voice_pack(pack)
        .map_err(not_done(|reason| {
            ryn_text::text!("shared-download-not-started", reason = reason)
        }))?;
    load_speak(backend, picker_language)
}

pub fn stop_pack(
    backend: &dyn Backend,
    pack: &str,
    picker_language: Option<&str>,
) -> ApiResult<SpeakSettings> {
    backend
        .stop_voice_pack_download(pack)
        .map_err(not_done(|reason| {
            ryn_text::text!("shared-download-not-stopped", reason = reason)
        }))?;
    load_speak(backend, picker_language)
}

pub fn begin_remove_pack(stores: &OpenStores, pack: String) -> OpenStore<ApiResult<()>> {
    stores.begin_change(Touched::default(), move |backend| {
        backend.remove_voice_pack(&pack).map_err(voices_not_removed)
    })
}

fn voices_not_removed(error: ApiError) -> ApiError {
    not_done(|reason| text!("listen-voices-not-removed", reason = reason))(error)
}

fn audiobook_not_removed(error: ApiError) -> ApiError {
    not_done(|reason| text!("listen-audiobook-not-removed", reason = reason))(error)
}

pub fn begin_choose_voice(
    stores: &OpenStores,
    language: String,
    voice: String,
) -> OpenStore<ApiResult<()>> {
    stores.begin_change(Touched::speech(), move |backend| {
        backend
            .set_language_voice(&language, Some(&voice))
            .map_err(setting_not_saved)
    })
}

pub fn begin_add_language(stores: &OpenStores, language: String) -> OpenStore<ApiResult<()>> {
    stores.begin_change(Touched::speech(), move |backend| {
        backend
            .add_speak_language(&language)
            .map_err(not_done(|reason| {
                text!("listen-language-not-added", reason = reason)
            }))
    })
}

/// The read can wait for the libraries of another computer, so it is not a part of the store: the
/// end of the app does not wait for it.
pub fn speak_after(
    backend: &dyn Backend,
    store: &OpenStore<ApiResult<()>>,
    picker_language: Option<&str>,
) -> ApiResult<SpeakSettings> {
    speak_after_store(backend, store, picker_language)?
}

/// The outer error is the one of the store.
pub fn speak_after_store(
    backend: &dyn Backend,
    store: &OpenStore<ApiResult<()>>,
    picker_language: Option<&str>,
) -> ApiResult<ApiResult<SpeakSettings>> {
    store.store(backend)?;
    Ok(load_speak(backend, picker_language))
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
        backend
            .listen_control(&ListenControl::Stop)
            .map_err(not_done(|reason| {
                text!("reader-listen-not-stopped", reason = reason)
            }))?;
    }
    Ok(ListenStart::Stopped)
}

pub fn listen_state(backend: &dyn Backend) -> ApiResult<ListenState> {
    backend.listen_state()
}

pub fn control(backend: &dyn Backend, control: &ListenControl) -> ApiResult<ListenState> {
    backend.listen_control(control)?;
    state_after(backend)
}

/// `failed`: the sentence of each control that fails.
pub fn controls(
    backend: &dyn Backend,
    controls: &[ListenControl],
    failed: fn(&ListenControl) -> fn(&str) -> String,
) -> ApiResult<ListenState> {
    for control in controls {
        backend
            .listen_control(control)
            .map_err(not_done(failed(control)))?;
    }
    state_after(backend)
}

/// The step before it is done, so its error must not have the sentence of that step.
fn state_after(backend: &dyn Backend) -> ApiResult<ListenState> {
    backend.listen_state().map_err(not_done(|reason| {
        text!("reader-listen-not-followed", reason = reason)
    }))
}

pub fn listen_from(
    backend: &dyn Backend,
    place: ReadingPosition,
    paused: bool,
) -> ApiResult<ListenState> {
    backend.listen_control(&ListenControl::Seek(place))?;
    if paused {
        backend
            .listen_control(&ListenControl::Resume)
            .map_err(not_done(|reason| {
                text!("reader-listen-not-started", reason = reason)
            }))?;
    }
    state_after(backend)
}

/// `None`: the narration of the book, because a voice that the user chose for the book wins over it.
pub fn begin_voice_of_book(
    stores: &OpenStores,
    library: LibraryId,
    book: BookId,
    voice: Option<String>,
) -> OpenStore<ApiResult<()>> {
    let touched = Touched::voice(&library, book);
    stores.begin_change_without_limit(touched, move |backend| {
        store_voice_of_book(backend, &library, book, voice)
    })
}

/// It compares the picked voice with the voice that the library has when the store runs: the page
/// can still show an older one.
pub fn begin_voice_of_audiobook(
    stores: &OpenStores,
    library: LibraryId,
    book: BookId,
    picked: String,
) -> OpenStore<ApiResult<()>> {
    let touched = Touched::voice(&library, book);
    stores.begin_change_without_limit(touched, move |backend| {
        let is_stored = is_voice_of_book(backend, &library, book, &picked);
        if is_stored.map_err(setting_not_saved)? {
            return Ok(());
        }
        store_voice_of_book(backend, &library, book, Some(picked)).map_err(setting_not_saved)
    })
}

fn is_voice_of_book(
    backend: &dyn Backend,
    library: &LibraryId,
    book: BookId,
    picked: &str,
) -> ApiResult<bool> {
    let (AudiobookState::None { voice, .. }
    | AudiobookState::Failed { voice, .. }
    | AudiobookState::Creating { voice, .. }
    | AudiobookState::Ready {
        book_voice: voice, ..
    }) = backend.audiobook(library, book)?;
    if voice.is_none_or(|voice| voice.id != picked) {
        return Ok(false);
    }
    let detail = backend.book(library, book)?;
    Ok(!super::model::narration_hides_the_voice(&detail))
}

fn store_voice_of_book(
    backend: &dyn Backend,
    library: &LibraryId,
    book: BookId,
    voice: Option<String>,
) -> ApiResult<()> {
    let edit = ryn_api::BookEdit {
        voice: Some(voice),
        ..ryn_api::BookEdit::default()
    };
    backend.edit_details(library, book, &edit).map(drop)
}

pub struct ListenAfter {
    pub stored: ApiResult<()>,
    pub reply: ApiResult<Option<ListenState>>,
}

pub fn listen_after(
    backend: &dyn Backend,
    voice_of_book: Option<OpenStore<ApiResult<()>>>,
    then: Option<&ListenControl>,
) -> ListenAfter {
    let stored = voice_of_book.map_or(Ok(()), |store| store.store(backend));
    let stored = stored.map_err(setting_not_saved);
    let reply = stored
        .clone()
        .and_then(|()| then.map(|then| control(backend, then)).transpose());
    ListenAfter { stored, reply }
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

fn audiobook_after(
    backend: &dyn Backend,
    library: &LibraryId,
    book: BookId,
) -> ApiResult<AudiobookState> {
    backend.audiobook(library, book).map_err(not_done(|reason| {
        text!("listen-audiobook-not-loaded", reason = reason)
    }))
}

pub fn create_audiobook_in(
    backend: &dyn Backend,
    library: &LibraryId,
    book: BookId,
    voice_of_book: Option<OpenStore<ApiResult<()>>>,
) -> ApiResult<AudiobookState> {
    voice_of_book.map_or(Ok(()), |store| store.store(backend))?;
    backend
        .create_audiobook(library, book)
        .map_err(not_done(|reason| {
            text!("listen-audiobook-not-made", reason = reason)
        }))?;
    audiobook_after(backend, library, book)
}

pub fn stop_audiobook(
    backend: &dyn Backend,
    library: &LibraryId,
    book: BookId,
) -> ApiResult<AudiobookState> {
    backend
        .stop_audiobook(library, book)
        .map_err(not_done(|reason| {
            text!("listen-audiobook-not-stopped", reason = reason)
        }))?;
    audiobook_after(backend, library, book)
}

pub fn begin_remove_audiobook(
    stores: &OpenStores,
    library: LibraryId,
    book: BookId,
) -> OpenStore<ApiResult<AudiobookState>> {
    let touched = Touched::audiobook(&library, book);
    stores.begin_change_without_limit(touched, move |backend| {
        backend
            .remove_audiobook(&library, book)
            .map_err(audiobook_not_removed)?;
        audiobook_after(backend, &library, book)
    })
}

#[cfg(test)]
#[path = "actions_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "actions_voice_of_audiobook_tests.rs"]
mod voice_of_audiobook_tests;
