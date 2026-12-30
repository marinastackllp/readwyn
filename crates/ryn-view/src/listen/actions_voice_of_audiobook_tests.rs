use parking_lot::Mutex;
use ryn_api::{
    ApiResult, AudiobookState, BookDetail, BookEdit, BookId, EditReport, LibraryId, PartialBackend,
    VoiceOption,
};

use super::*;
use crate::state::ViewState;

const HEART: &str = "natural-heart";
const CORI: &str = "standard-cori";
const BOOK: BookId = BookId(7);

/// The automatic voice of its book is Heart.
#[derive(Default)]
struct Library {
    narrated: bool,
    chosen: Mutex<Option<String>>,
    written: Mutex<Vec<String>>,
}

fn voice(id: &str) -> VoiceOption {
    VoiceOption {
        id: id.to_owned(),
        name: id.to_owned(),
        tag: "en-US".to_owned(),
        accent: "American".to_owned(),
        quality: ryn_api::VoiceQuality::Natural,
        pack: "natural".to_owned(),
        ready: true,
        prepares_ahead: false,
        min_words: 0,
    }
}

impl PartialBackend for Library {
    fn edit_details(&self, _: &LibraryId, _: BookId, edit: &BookEdit) -> ApiResult<EditReport> {
        let chosen = edit.voice.clone().expect("an edit of the voice");
        self.written.lock().extend(chosen.clone());
        *self.chosen.lock() = chosen;
        Ok(EditReport::default())
    }

    fn book(&self, _: &LibraryId, _: BookId) -> ApiResult<BookDetail> {
        let mut detail = crate::book::tests::middlemarch();
        detail.row.id = BOOK;
        detail.narrated = self.narrated;
        detail.voice.chosen = self.chosen.lock().clone();
        Ok(detail)
    }

    fn audiobook(&self, _: &LibraryId, _: BookId) -> ApiResult<AudiobookState> {
        let chosen = self.chosen.lock().clone();
        Ok(AudiobookState::None {
            voice: Some(voice(chosen.as_deref().unwrap_or(HEART))),
            voices: vec![voice(HEART), voice(CORI)],
            automatic: chosen.is_none(),
            kept: None,
        })
    }
}

fn page_of(library: &Library) -> ViewState {
    let id = LibraryId("home".into());
    let mut state = ViewState::default();
    state.library.current = Some(id.clone());
    state.book.selected = Some(BOOK);
    state.book.detail = Some(PartialBackend::book(library, &id, BOOK).unwrap());
    let target = state.book_target().unwrap();
    state.apply_audiobook(
        &target,
        PartialBackend::audiobook(library, &id, BOOK).unwrap(),
    );
    state
}

fn create_in(page: &mut ViewState, stores: &OpenStores, picked: &str) -> OpenStore<ApiResult<()>> {
    assert!(page.book.ask_audiobook_voice(BOOK));
    page.book.pick_audiobook_voice(picked);
    let library = page.library.current.clone().unwrap();
    let voice = page.book.take_audiobook_voice().unwrap();
    begin_voice_of_audiobook(stores, library, BOOK, voice)
}

#[test]
fn the_last_picked_voice_is_stored_also_if_the_page_still_shows_it() {
    for first_is_stored in [false, true] {
        let library = Library::default();
        let stores = OpenStores::default();
        let mut page = page_of(&library);
        let cori = create_in(&mut page, &stores, CORI);
        if first_is_stored {
            cori.store(&library).unwrap();
        }
        let heart = create_in(&mut page, &stores, HEART);
        heart.store(&library).unwrap();
        cori.store(&library).unwrap();
        let written = library.written.lock().clone();
        assert_eq!(written, [CORI, HEART], "{first_is_stored}");
    }
}

#[test]
fn the_voice_of_the_book_is_written_only_if_a_narration_hides_it() {
    for (narrated, chosen, picked, written) in [
        (false, None, HEART, &[][..]),
        (false, None, CORI, &[CORI]),
        (false, Some(CORI), CORI, &[]),
        (false, Some(CORI), HEART, &[HEART]),
        (true, None, HEART, &[HEART]),
        (true, Some(HEART), HEART, &[]),
        (true, Some(CORI), CORI, &[]),
    ] {
        let library = Library {
            narrated,
            chosen: Mutex::new(chosen.map(str::to_owned)),
            ..Library::default()
        };
        let mut page = page_of(&library);
        let store = create_in(&mut page, &OpenStores::default(), picked);
        store.store(&library).unwrap();
        let case = format!("narrated: {narrated}, {chosen:?}, {picked}");
        assert_eq!(*library.written.lock(), written, "{case}");
    }
}
