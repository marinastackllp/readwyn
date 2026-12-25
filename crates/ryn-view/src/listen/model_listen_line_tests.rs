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
        min_words: 0,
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

#[test]
fn the_line_names_the_voice_of_the_book_while_an_audiobook_is_made_and_when_it_is_ready() {
    let creating = |automatic| AudiobookState::Creating {
        percent: 34,
        seconds_left: None,
        voice: Some(heart()),
        automatic,
    };
    let ready = |automatic| AudiobookState::Ready {
        bytes: 290_000_000,
        voice: "Emma".to_owned(),
        voice_id: "natural-emma".into(),
        book_voice: Some(heart()),
        automatic,
    };
    for (chosen, automatic) in [
        (creating(false), creating(true)),
        (ready(false), ready(true)),
    ] {
        let line = |narrated, state| listen_item_line(narrated, Some(state)).unwrap().0;
        assert_eq!(line(true, &chosen), "Heart · Natural");
        assert_eq!(line(true, &automatic), "Narration · From the book");
        assert_eq!(line(false, &automatic), "Heart · Natural");
    }
}
