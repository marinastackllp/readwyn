use super::*;

#[test]
fn a_state_goes_over_the_wire_and_back() {
    let state = ListenState {
        status: ListenStatus::Playing,
        source: Some(ListenSource::Book {
            library: LibraryId("lib".to_owned()),
            book: BookId(7),
        }),
        chapter: 3,
        start: 10,
        end: 42,
        word: Some(14..18),
        voice: None,
        speed: 1.25,
        chapter_seconds_left: Some(840),
        narration: true,
        narrated: true,
        automatic: true,
    };
    let json = serde_json::to_string(&state).expect("json");
    assert_eq!(
        serde_json::from_str::<ListenState>(&json).expect("back"),
        state
    );
}

#[test]
fn listening_is_off_by_default() {
    let state = ListenState::default();
    assert_eq!(state.status, ListenStatus::Off);
    assert_eq!(state.speed, 1.0);
    assert_eq!(state.word, None);
    // A state without a word (an older app) reads.
    let mut json = serde_json::to_value(ListenState::default()).expect("json");
    json.as_object_mut().expect("object").remove("word");
    // A state without the narration (an older app) reads as a voice.
    json.as_object_mut().expect("object").remove("narration");
    json.as_object_mut().expect("object").remove("narrated");
    let back: ListenState = serde_json::from_value(json).expect("back");
    assert_eq!(back.word, None);
    assert!(!back.narration && !back.narrated);
}

/// The states say whether the voice is only the automatic one: otherwise the book menu and
/// the voice chip say "Read by Emma" as if Emma were the voice of the book.
#[test]
fn the_states_say_whether_the_voice_is_automatic_and_an_older_peer_reads_them() {
    let none = AudiobookState::None {
        voice: None,
        voices: Vec::new(),
        automatic: true,
        kept: None,
    };
    let json = serde_json::to_value(&none).expect("json");
    assert_eq!(
        serde_json::from_value::<AudiobookState>(json.clone()).expect("back"),
        none
    );
    // An older peer sends no flag: the voice is not said to be automatic.
    let mut older = json;
    older["none"]
        .as_object_mut()
        .expect("object")
        .remove("automatic");
    match serde_json::from_value::<AudiobookState>(older).expect("older") {
        AudiobookState::None { automatic, .. } => assert!(!automatic),
        other => panic!("{other:?}"),
    }
    // A voice that the user chose sends no flag: an older peer reads the same state.
    let chosen = serde_json::to_value(AudiobookState::None {
        voice: None,
        voices: Vec::new(),
        automatic: false,
        kept: None,
    })
    .expect("json");
    assert!(chosen["None"].get("automatic").is_none());
    let mut json = serde_json::to_value(ListenState::default()).expect("json");
    assert!(json.get("automatic").is_none());
    json.as_object_mut().expect("object").remove("automatic");
    assert!(
        !serde_json::from_value::<ListenState>(json)
            .expect("back")
            .automatic
    );
}

#[test]
fn only_a_voice_that_the_user_chose_for_the_book_is_not_automatic() {
    use crate::BookVoice;
    assert!(crate::voice::picked_automatically(None, "natural-emma"));
    let automatic = BookVoice {
        automatic: Some("en-GB".into()),
        ..BookVoice::default()
    };
    assert!(crate::voice::picked_automatically(
        Some(&automatic),
        "natural-emma"
    ));
    let chosen = BookVoice {
        chosen: Some("natural-emma".into()),
        ..BookVoice::default()
    };
    assert!(!crate::voice::picked_automatically(
        Some(&chosen),
        "natural-emma"
    ));
    // A chosen voice that is not ready: another voice reads, picked for the book.
    assert!(crate::voice::picked_automatically(
        Some(&chosen),
        "natural-heart"
    ));
}

#[test]
fn each_quality_has_its_label() {
    assert_eq!(VoiceQuality::Natural.label(), "Natural");
    assert_eq!(VoiceQuality::Standard.label(), "Standard");
    assert!(VoiceQuality::Natural < VoiceQuality::Standard);
}

fn ready(id: &str, tag: &str, quality: VoiceQuality, prepares_ahead: bool) -> VoiceOption {
    VoiceOption {
        id: id.into(),
        name: id.into(),
        tag: tag.into(),
        accent: String::new(),
        quality,
        pack: String::new(),
        ready: true,
        prepares_ahead,
    }
}

#[test]
fn automatic_picks_the_nearest_accent_of_the_natural_voices() {
    let voices = vec![
        ready("heart", "en-US", VoiceQuality::Natural, false),
        ready("fable", "en-GB", VoiceQuality::Natural, false),
        ready("joe", "en-US", VoiceQuality::Standard, false),
    ];
    let pick = |variety| automatic_voice(&voices, variety).map(|v| v.id.as_str());
    assert_eq!(pick(None), Some("heart"));
    assert_eq!(pick(Some("en-GB")), Some("fable"));
    assert_eq!(pick(Some("en_au")), Some("fable"));
    assert_eq!(pick(Some("en-CA")), Some("heart"));
    assert_eq!(automatic_voice(&[], None), None);
}

#[test]
fn automatic_picks_a_standard_voice_where_natural_voices_prepare_ahead() {
    let slow = vec![
        ready("heart", "en-US", VoiceQuality::Natural, true),
        ready("cori", "en-GB", VoiceQuality::Standard, false),
    ];
    assert_eq!(
        automatic_voice(&slow, Some("en-US")).map(|v| v.id.as_str()),
        Some("cori")
    );
    let only_natural = &slow[..1];
    assert_eq!(
        automatic_voice(only_natural, None).map(|v| v.id.as_str()),
        Some("heart")
    );
}
