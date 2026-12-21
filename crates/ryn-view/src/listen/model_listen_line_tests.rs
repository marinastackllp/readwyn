//! The second line of "Listen" in the menu of a book (`BookMenu.dc.html`): the recorded
//! narration of the book, else the voice that reads.

use ryn_api::{AudiobookState, VoiceOption, VoiceQuality};

use super::*;

fn heart() -> VoiceOption {
    VoiceOption {
        id: "natural-heart".to_owned(),
        name: "Heart".to_owned(),
        tag: "en-US".to_owned(),
        accent: "American".to_owned(),
        quality: VoiceQuality::Natural,
        pack: "natural-en".to_owned(),
        ready: true,
        prepares_ahead: false,
    }
}

fn no_audiobook(automatic: bool) -> AudiobookState {
    AudiobookState::None {
        voice: Some(heart()),
        voices: vec![heart()],
        automatic,
        kept: None,
    }
}

/// A book with a recorded narration plays it in place of the automatic voice: the line says
/// so, as the voice menu of the reader does.
#[test]
fn a_narrated_book_says_narration_from_the_book() {
    let line = listen_item_line(true, Some(&no_audiobook(true)));
    assert_eq!(
        line,
        Some((
            "Narration · From the book".to_owned(),
            "Listen, Narration, from the book".to_owned()
        ))
    );
}

/// The narration needs no voice, and no audiobook state: the line shows before the state
/// loads, and without a ready voice.
#[test]
fn a_narrated_book_says_its_narration_without_a_voice() {
    let line = Some((
        "Narration · From the book".to_owned(),
        "Listen, Narration, from the book".to_owned(),
    ));
    assert_eq!(listen_item_line(true, None), line);
    let none = AudiobookState::None {
        voice: None,
        voices: Vec::new(),
        automatic: true,
        kept: None,
    };
    assert_eq!(listen_item_line(true, Some(&none)), line);
}

/// A voice that the user chose for the book reads in place of the narration
/// (`docs/reading/listening.md`): the line names the voice.
#[test]
fn a_voice_chosen_for_a_narrated_book_wins_over_the_narration() {
    let line = listen_item_line(true, Some(&no_audiobook(false)));
    assert_eq!(
        line,
        Some((
            "Heart · Natural".to_owned(),
            "Listen, voice: Heart, American, Natural".to_owned()
        ))
    );
}

/// Without a narration, the line is the voice that reads, as before.
#[test]
fn a_book_without_a_narration_names_its_voice() {
    assert_eq!(
        listen_item_line(false, Some(&no_audiobook(true))),
        Some((
            "Heart · Natural".to_owned(),
            "Listen, voice: Heart, American, Natural (Automatic)".to_owned()
        ))
    );
    assert_eq!(listen_item_line(false, None), None);
}
