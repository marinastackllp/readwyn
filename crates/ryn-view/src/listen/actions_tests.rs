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
            voice_id: String::new(),
            voice: None,
            automatic: false,
        })
    }
}

#[test]
fn a_picked_voice_becomes_the_voice_of_the_book_before_the_audiobook_starts() {
    let library = LibraryId("home".into());
    for (picked, calls) in [
        (
            Some("standard-cori"),
            &["voice standard-cori", "create"][..],
        ),
        (None, &["create"]),
    ] {
        let backend = Recorded::default();
        let voice = picked.map(|voice| {
            let voice = Some(voice.to_owned());
            begin_voice_of_book(&OpenStores::default(), library.clone(), BookId(7), voice)
        });
        let state = create_audiobook_in(&backend, &library, BookId(7), voice);
        assert!(
            matches!(state, Ok(AudiobookState::Creating { percent: 0, .. })),
            "{picked:?}: {state:?}"
        );
        assert_eq!(*backend.0.lock(), calls, "{picked:?}");
    }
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
    listen_after(&backend, Some(voice), Some(&ListenControl::Narration))
        .reply
        .unwrap();
    assert_eq!(*backend.0.lock(), ["voice Some(None)", "Narration"]);
    let backend = Chip::default();
    listen_after(&backend, None, Some(&ListenControl::Narration))
        .reply
        .unwrap();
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
            voice_id: String::new(),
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

struct Shelves(Mutex<Vec<Vec<String>>>);

impl PartialBackend for Shelves {
    fn libraries(&self) -> ApiResult<Vec<ryn_api::LibraryInfo>> {
        Ok(vec![ryn_api::LibraryInfo {
            id: LibraryId("home".into()),
            name: "Home".into(),
            data_folder: std::path::PathBuf::new(),
        }])
    }

    fn facets(&self, _library: &LibraryId) -> ApiResult<ryn_api::Facets> {
        let language = |value: &str, count| ryn_api::FacetValue {
            value: value.into(),
            count,
        };
        Ok(ryn_api::Facets {
            languages: vec![language("fr", 1), language("en", 40)],
            ..ryn_api::Facets::default()
        })
    }

    fn speak_settings(&self, languages: &[String]) -> ApiResult<SpeakSettings> {
        self.0.lock().push(languages.to_vec());
        Ok(SpeakSettings::default())
    }
}

#[test]
fn the_picker_gets_its_language_also_when_no_book_has_it() {
    for (picker, asked) in [
        (None, &["en", "fr"][..]),
        (Some("fr"), &["en", "fr"]),
        (Some("de"), &["en", "fr", "de"]),
    ] {
        let backend = Shelves(Mutex::default());
        load_speak(&backend, picker).unwrap();
        assert_eq!(*backend.0.lock(), [asked], "{picker:?}");
    }
}

struct ClosesDuringTheStart {
    start: ListenStart,
    stopped: AtomicBool,
    controls: Controls,
}

impl PartialBackend for ClosesDuringTheStart {
    fn listen(&self, _request: &ListenRequest) -> ApiResult<ListenStart> {
        self.stopped.store(true, Ordering::SeqCst);
        Ok(self.start.clone())
    }

    fn listen_control(&self, control: &ListenControl) -> ApiResult<()> {
        self.controls.listen_control(control)
    }
}

#[test]
fn a_voice_that_starts_after_the_user_closed_the_player_stops() {
    let request = ListenRequest {
        source: ryn_api::ListenSource::Book {
            library: LibraryId("home".into()),
            book: BookId(7),
        },
        from: ReadingPosition {
            chapter: "c.xhtml".into(),
            offset: 0,
        },
        chapters: vec!["c.xhtml".into()],
        language: None,
        word: false,
        voice: None,
    };
    let no_voice = ListenStart::NoVoice {
        language: "ja".into(),
        offer: None,
    };
    for (start, controls) in [
        (ListenStart::Narration, &[ListenControl::Stop][..]),
        (no_voice, &[]),
    ] {
        let backend = ClosesDuringTheStart {
            start,
            stopped: AtomicBool::new(false),
            controls: Controls::default(),
        };
        let end = listen(&backend, &request, &backend.stopped);
        assert_eq!(end, Ok(ListenStart::Stopped));
        assert_eq!(*backend.controls.0.lock(), controls);
    }
}
