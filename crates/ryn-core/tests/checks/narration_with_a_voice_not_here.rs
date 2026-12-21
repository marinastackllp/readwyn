//! A voice that the book names but that is not on this computer (chosen on another Mac, or
//! its pack removed) does not stop the narration of a book with read-along audio, and the
//! reader offers no voice download.
//!
//! `docs/features.md` row 37: "The narration is the default and needs no voice."
//! `docs/reading/reader.md`, "Listening to the narration": "A book with a narration needs no
//! voice: listening starts with no voice downloaded, and the reader offers no download."
//! `docs/reading/listening.md` section 6: the voice chosen for the book counts only "if it is a
//! ready voice of the book's language".

#[path = "../support/mod.rs"]
mod support;

use std::path::Path;
use std::sync::Arc;

use ryn_api::calls::*;
use ryn_api::{BookEdit, ListenRequest, ListenSource, ListenStart, ReadingPosition};
use ryn_tts::TtsError;
use ryn_tts::engine::Synth;
use ryn_tts::output::Manual;
use support::Env;

struct Silent;

impl Synth for Silent {
    fn speak(&mut self, _text: &str) -> Result<Vec<f32>, TtsError> {
        Ok(vec![0.0; 4800])
    }
}

#[test]
fn a_chosen_voice_that_is_not_here_does_not_stop_the_narration() {
    use ryn_fixtures::narration::{self, Voice};

    let env = Env::new();
    let lib = env.imported();
    env.core.set_listening_parts(
        Arc::new(Manual::new(24_000)),
        Arc::new(|_folder: &Path, _spec| Ok(Box::new(Silent) as Box<dyn Synth>)),
    );

    // The sample book of read-along audio. No voice pack is downloaded on this computer.
    let file = env.file(
        "night-crossing.epub",
        &narration::epub(&Voice::Tone).unwrap(),
    );
    let book = env.core.add_books(&lib, &[file]).unwrap().added[0];

    // On another Mac of the library, the user chose a Natural voice for the book (the
    // voice chip or Edit details). The record `voice_chosen` belongs to the library, so
    // this Mac sees it too, but this Mac has no Natural voice.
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
    };

    let start = env.core.listen(&request).unwrap();
    let _ = env.core.listen_control(&ryn_api::ListenControl::Stop);
    assert_eq!(
        start,
        ListenStart::Narration,
        "a narrated book must play its own narration when the voice chosen for it is not a \
         ready voice of this computer; instead listening gave {start:?} (the reader shows a \
         voice download offer for a book that needs no voice)"
    );
}
