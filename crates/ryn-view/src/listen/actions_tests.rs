use parking_lot::Mutex;
use ryn_api::{ApiResult, AudiobookState, BookEdit, BookId, EditReport, LibraryId, PartialBackend};

use super::*;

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
            voice: None,
            automatic: false,
        })
    }
}

#[test]
fn a_picked_voice_becomes_the_voice_of_the_book_before_the_audiobook_starts() {
    let library = LibraryId("home".into());
    let backend = Recorded::default();
    let voice = Some("standard-cori".to_owned());
    let voice = begin_voice_of_book(&OpenStores::default(), library.clone(), BookId(7), voice);
    let state = create_audiobook_in(&backend, &library, BookId(7), Some(voice));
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
    let voice = begin_voice_of_book(&OpenStores::default(), library, BookId(7), None);
    listen_after(&backend, Some(voice), &ListenControl::Narration).unwrap();
    assert_eq!(*backend.0.lock(), ["voice Some(None)", "Narration"]);
    let backend = Chip::default();
    listen_after(&backend, None, &ListenControl::Narration).unwrap();
    assert_eq!(*backend.0.lock(), ["Narration"]);
}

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

#[test]
fn the_reader_knows_the_voice_of_the_book_and_of_its_audiobook() {
    let library = LibraryId("home".into());
    let backend = Voiced {
        chosen: Some("natural-emma".into()),
        audiobook: AudiobookState::Ready {
            bytes: 290_000_000,
            voice: "Heart".into(),
            voice_id: "natural-heart".into(),
            book_voice: None,
            automatic: false,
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
            voice: None,
            automatic: false,
        },
    };
    assert_eq!(
        book_voices(&backend, Some((&library, BookId(7)))).unwrap(),
        BookVoices::default()
    );
    assert_eq!(book_voices(&backend, None).unwrap(), BookVoices::default());
}
