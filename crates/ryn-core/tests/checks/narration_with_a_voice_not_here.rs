use std::path::Path;
use std::sync::Arc;

use crate::support::{Env, control, listen};
use ryn_api::calls::*;
use ryn_api::{
    BookEdit, ListenRequest, ListenSource, ListenStart, ListenTurn, ListenVoice, ReadingPosition,
};
use ryn_tts::TtsError;
use ryn_tts::engine::Synth;
use ryn_tts::output::Manual;

struct Silent;

impl Synth for Silent {
    fn speak(&mut self, _text: &str) -> Result<Vec<f32>, TtsError> {
        Ok(vec![0.0; 4800])
    }
}

#[test]
fn a_chosen_voice_that_is_not_here_does_not_stop_the_narration() {
    use ryn_fixtures::narration::{self, Audio, Voice};

    let env = Env::new();
    let lib = env.core.create_library("Books").unwrap().id;
    env.core.set_listening_parts(
        Arc::new(Manual::new(24_000)),
        Arc::new(|_folder: &Path, _spec| Ok(Box::new(Silent) as Box<dyn Synth>)),
    );

    let file = env.file(
        "night-crossing.epub",
        &narration::epub_in(&Voice::Tone, Audio::Aac).unwrap(),
    );
    let book = env.core.add_books(&lib, &[file]).unwrap().added[0];

    env.core
        .edit_details(
            &lib,
            book,
            &BookEdit {
                voice: Some(Some("natural-fable".to_owned())),
                ..BookEdit::default()
            },
        )
        .unwrap();

    let opened = env.core.open_reader(&lib, book).unwrap();
    let request = ListenRequest {
        listening: ListenTurn::begin().listening,
        source: ListenSource::Book {
            library: lib.clone(),
            book,
        },
        from: ReadingPosition {
            chapter: opened.chapters[0].clone(),
            offset: 0,
        },
        word: false,
        chapters: opened.chapters,
        language: opened.language,
        voice: ListenVoice::OfBook,
        paused: false,
    };

    let start = listen(&env.core, &request).unwrap();
    let _ = control(&env.core, &ryn_api::ListenControl::Stop);
    assert_eq!(
        start,
        ListenStart::Narration,
        "a narrated book must play its own narration when the voice chosen for it is not a \
         ready voice of this computer; instead listening gave {start:?} (the reader shows a \
         voice download offer for a book that needs no voice)"
    );
}
