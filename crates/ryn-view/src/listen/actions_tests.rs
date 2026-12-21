use parking_lot::Mutex;
use ryn_api::{ApiResult, AudiobookState, BookEdit, BookId, EditReport, LibraryId, PartialBackend};

use super::*;

/// A backend that records the voice that Edit details writes and the start of an
/// audiobook, in their order.
#[derive(Default)]
struct Recorded(Mutex<Vec<String>>);

impl PartialBackend for Recorded {
    fn edit_details(
        &self,
        _library: &LibraryId,
        _book: BookId,
        edit: &BookEdit,
    ) -> ApiResult<EditReport> {
        if let Some(Some(voice)) = &edit.voice {
            self.0.lock().push(format!("voice {voice}"));
        }
        Ok(EditReport::default())
    }

    fn create_audiobook(&self, _library: &LibraryId, _book: BookId) -> ApiResult<()> {
        self.0.lock().push("create".to_owned());
        Ok(())
    }

    fn audiobook(&self, _library: &LibraryId, _book: BookId) -> ApiResult<AudiobookState> {
        Ok(AudiobookState::Creating {
            percent: 0,
            seconds_left: None,
        })
    }
}

#[test]
fn a_picked_voice_becomes_the_voice_of_the_book_before_the_audiobook_starts() {
    let library = LibraryId("home".into());
    let backend = Recorded::default();
    let state = create_audiobook_in(&backend, &library, BookId(7), Some("standard-cori"));
    assert!(matches!(
        state,
        Ok(AudiobookState::Creating { percent: 0, .. })
    ));
    assert_eq!(*backend.0.lock(), ["voice standard-cori", "create"]);
}

#[test]
fn without_a_picked_voice_the_audiobook_starts_in_the_voice_of_the_book() {
    let library = LibraryId("home".into());
    let backend = Recorded::default();
    create_audiobook_in(&backend, &library, BookId(7), None).unwrap();
    assert_eq!(*backend.0.lock(), ["create"]);
}

/// A backend that records the buttons of the player bar.
#[derive(Default)]
struct Controls(Mutex<Vec<ListenControl>>);

impl PartialBackend for Controls {
    fn listen_control(&self, control: &ListenControl) -> ApiResult<()> {
        self.0.lock().push(control.clone());
        Ok(())
    }

    fn listen_state(&self) -> ApiResult<ListenState> {
        Ok(ListenState::default())
    }
}

#[test]
fn listen_from_here_jumps_and_plays_a_paused_voice() {
    let place = ReadingPosition {
        chapter: "c.xhtml".into(),
        offset: 120,
    };
    let backend = Controls::default();
    listen_from(&backend, place.clone(), true).unwrap();
    assert_eq!(
        *backend.0.lock(),
        [ListenControl::Seek(place.clone()), ListenControl::Resume]
    );
    let backend = Controls::default();
    listen_from(&backend, place.clone(), false).unwrap();
    assert_eq!(*backend.0.lock(), [ListenControl::Seek(place)]);
}

/// A backend that records what the voice chip writes and sends, in order.
#[derive(Default)]
struct Chip(Mutex<Vec<String>>);

impl PartialBackend for Chip {
    fn edit_details(
        &self,
        _library: &LibraryId,
        _book: BookId,
        edit: &BookEdit,
    ) -> ApiResult<EditReport> {
        self.0.lock().push(format!("voice {:?}", edit.voice));
        Ok(EditReport::default())
    }

    fn listen_control(&self, control: &ListenControl) -> ApiResult<()> {
        self.0.lock().push(format!("{control:?}"));
        Ok(())
    }

    fn listen_state(&self) -> ApiResult<ListenState> {
        Ok(ListenState::default())
    }
}

#[test]
fn narration_of_the_voice_chip_sets_the_voice_of_the_book_to_automatic_first() {
    let library = LibraryId("home".into());
    let backend = Chip::default();
    listen_in_narration(&backend, Some((&library, BookId(7)))).unwrap();
    assert_eq!(*backend.0.lock(), ["voice Some(None)", "Narration"]);
    // In private reading, or for a file outside the libraries, nothing is written.
    let backend = Chip::default();
    listen_in_narration(&backend, None).unwrap();
    assert_eq!(*backend.0.lock(), ["Narration"]);
}

/// A backend with a voice of the book and an audiobook.
struct Voiced {
    chosen: Option<String>,
    audiobook: AudiobookState,
}

impl PartialBackend for Voiced {
    fn book_voice(&self, _library: &LibraryId, _book: BookId) -> ApiResult<ryn_api::BookVoice> {
        Ok(ryn_api::BookVoice {
            chosen: self.chosen.clone(),
            ..ryn_api::BookVoice::default()
        })
    }

    fn audiobook(&self, _library: &LibraryId, _book: BookId) -> ApiResult<AudiobookState> {
        Ok(self.audiobook.clone())
    }
}

/// The reader knows the voice of its own of the book and the voice of its audiobook: the
/// picker and the voice menu name them (findings M15 and M16 of the manual). The system
/// voice of looked-up words ("en-GB") does not read the book, and a book file outside every
/// library has neither.
#[test]
fn the_reader_knows_the_voice_of_the_book_and_of_its_audiobook() {
    let library = LibraryId("home".into());
    let backend = Voiced {
        chosen: Some("natural-emma".into()),
        audiobook: AudiobookState::Ready {
            bytes: 290_000_000,
            voice: "Heart".into(),
        },
    };
    assert_eq!(
        book_voices(&backend, Some((&library, BookId(7)))).unwrap(),
        BookVoices {
            own: Some("natural-emma".into()),
            audiobook: Some("Heart".into()),
        }
    );
    let backend = Voiced {
        chosen: Some("en-GB".into()),
        audiobook: AudiobookState::Creating {
            percent: 12,
            seconds_left: None,
        },
    };
    assert_eq!(
        book_voices(&backend, Some((&library, BookId(7)))).unwrap(),
        BookVoices::default()
    );
    assert_eq!(book_voices(&backend, None).unwrap(), BookVoices::default());
}
