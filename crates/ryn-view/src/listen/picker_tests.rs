use ryn_api::{
    DictionaryState, SpeakLanguage, SpeakSettings, VoiceOption, VoicePack, VoiceQuality,
};

use super::*;
use crate::listen::sample::Sample;

fn voice(id: &str, quality: VoiceQuality, pack: &str, ready: bool) -> VoiceOption {
    VoiceOption {
        id: id.to_owned(),
        name: id.to_owned(),
        tag: "en-US".to_owned(),
        accent: "American".to_owned(),
        quality,
        pack: pack.to_owned(),
        ready,
        prepares_ahead: false,
    }
}

fn pack(id: &str, state: DictionaryState) -> VoicePack {
    VoicePack {
        id: id.to_owned(),
        quality: VoiceQuality::Standard,
        languages: vec!["en".into()],
        size: 63_000_000,
        state,
        kept: 0,
    }
}

fn speak(joe: DictionaryState, cori: DictionaryState) -> SpeakSettings {
    let ready = |s: &DictionaryState| *s == DictionaryState::Ready;
    SpeakSettings {
        languages: vec![SpeakLanguage {
            language: "en".into(),
            voice: None,
            chosen: false,
            voices: vec![
                voice(
                    "standard-joe",
                    VoiceQuality::Standard,
                    "standard-joe",
                    ready(&joe),
                ),
                voice(
                    "standard-cori",
                    VoiceQuality::Standard,
                    "standard-cori",
                    ready(&cori),
                ),
            ],
            offer: None,
        }],
        packs: vec![pack("standard-joe", joe), pack("standard-cori", cori)],
        credits: Vec::new(),
    }
}

#[test]
fn a_removal_asks_in_its_row_first() {
    let mut picker = VoicePicker::new("en");
    picker.apply_speak(speak(DictionaryState::Ready, DictionaryState::Ready));
    assert!(!picker.asks_removal("standard-joe"));
    picker.ask_removal("standard-joe");
    assert!(picker.asks_removal("standard-joe"));
    // One row asks at a time.
    picker.ask_removal("standard-cori");
    assert!(!picker.asks_removal("standard-joe"));
    assert!(picker.asks_removal("standard-cori"));
    picker.cancel_removal();
    assert!(!picker.asks_removal("standard-cori"));
    picker.ask_removal("standard-joe");
    assert_eq!(picker.pack_size("standard-joe"), "63 MB");
    assert_eq!(picker.confirm_removal().as_deref(), Some("standard-joe"));
    assert!(!picker.asks_removal("standard-joe"));
    assert_eq!(picker.confirm_removal(), None);
}

#[test]
fn a_question_ends_when_its_voice_is_gone() {
    let mut picker = VoicePicker::new("en");
    picker.apply_speak(speak(DictionaryState::Ready, DictionaryState::Ready));
    picker.ask_removal("standard-joe");
    picker.apply_speak(speak(
        DictionaryState::NotDownloaded,
        DictionaryState::Ready,
    ));
    assert!(!picker.asks_removal("standard-joe"));
}

#[test]
fn the_picker_asks_again_while_a_voice_of_its_language_downloads() {
    let mut picker = VoicePicker::new("en");
    picker.apply_speak(speak(
        DictionaryState::NotDownloaded,
        DictionaryState::NotDownloaded,
    ));
    assert!(!picker.downloads());
    assert!(!picker.has_ready_voice());
    picker.apply_speak(speak(
        DictionaryState::Downloading {
            done: 1,
            total: Some(2),
            seconds_left: None,
        },
        DictionaryState::NotDownloaded,
    ));
    assert!(picker.downloads());
    picker.apply_speak(speak(
        DictionaryState::Ready,
        DictionaryState::NotDownloaded,
    ));
    assert!(!picker.downloads());
    assert!(picker.has_ready_voice());
    assert_eq!(picker.groups("mac").len(), 1);
    assert_eq!(picker.title(), "English voices");
}

#[test]
fn a_sample_plays_and_a_second_click_stops_it() {
    let mut picker = VoicePicker::new("en");
    assert_eq!(
        picker.sample.toggle("standard-joe"),
        Sample::Play("standard-joe".into())
    );
    assert!(picker.sample.plays("standard-joe"));
    assert_eq!(picker.sample.toggle("standard-joe"), Sample::Stop);
    assert!(!picker.sample.plays("standard-joe"));
    picker.sample.toggle("standard-cori");
    // The end of an older sample does not end the new one.
    picker.sample.ended("standard-joe");
    assert!(picker.sample.plays("standard-cori"));
    picker.sample.ended("standard-cori");
    assert!(!picker.sample.plays("standard-cori"));
    // Closing the sheet stops a sample that plays, and only then.
    picker.sample.toggle("standard-joe");
    assert!(picker.sample.stop());
    assert!(!picker.sample.stop());
}

/// The voices are one tab stop: the arrow keys move it, and a choice keeps it on the chosen
/// voice. A choice with Space does not send the focus to the dialog.
#[test]
fn the_arrow_keys_move_the_tab_stop_of_the_voices_and_a_choice_keeps_it() {
    let mut picker = VoicePicker::new("en");
    let mut settings = speak(DictionaryState::Ready, DictionaryState::Ready);
    settings.languages[0].voice = Some(settings.languages[0].voices[1].clone());
    picker.apply_speak(settings);
    assert_eq!(
        picker.stop("mac").as_deref(),
        Some("standard-cori"),
        "the voice with the check"
    );
    assert!(picker.step("mac", -1));
    assert_eq!(picker.stop("mac").as_deref(), Some("standard-joe"));
    assert!(!picker.step("mac", -1), "the first voice stays");
    picker.point_at("standard-cori");
    assert_eq!(picker.stop("mac").as_deref(), Some("standard-cori"));
    assert!(
        picker
            .spoken_note()
            .ends_with(ryn_text::text!("listen-picker-keys-spoken"))
    );
}

/// Until a voice is chosen, the description says that the spelling of a book picks the
/// accent: a book in British spelling is read by Emma (Automatic, from the spelling). A
/// chosen voice reads every book without a voice of its own.
#[test]
fn the_description_says_that_the_spelling_picks_the_accent_until_a_voice_is_chosen() {
    let mut picker = VoicePicker::new("en");
    picker.apply_speak(speak(DictionaryState::Ready, DictionaryState::Ready));
    let automatic = ryn_text::text!("listen-picker-automatic-spoken");
    assert!(automatic.contains("spelling"), "{automatic}");
    assert!(
        picker.spoken_note().contains(automatic),
        "{}",
        picker.spoken_note()
    );
    let mut chosen = speak(DictionaryState::Ready, DictionaryState::Ready);
    chosen.languages[0].chosen = true;
    picker.apply_speak(chosen);
    assert!(!picker.spoken_note().contains(automatic));
}

/// The description of the picker names the voice of the language and its accent, then the
/// shorter rule of the spelling, then the keys. It does not say "the voice with the check",
/// a word of the eyes.
#[test]
fn the_description_names_the_voice_of_the_language_and_its_accent() {
    let mut picker = VoicePicker::new("en");
    let mut settings = speak(DictionaryState::Ready, DictionaryState::Ready);
    settings.languages[0].voice = Some(settings.languages[0].voices[1].clone());
    picker.apply_speak(settings);
    let note = picker.spoken_note();
    assert!(
        note.starts_with("English books use standard-cori, American"),
        "{note}"
    );
    assert!(!note.contains("with the check"), "{note}");
    assert!(note.contains("spelling"), "{note}");
    assert!(
        note.ends_with(ryn_text::text!("listen-picker-keys-spoken")),
        "{note}"
    );
    // No voice of the language is ready yet.
    picker.apply_speak(speak(
        DictionaryState::NotDownloaded,
        DictionaryState::NotDownloaded,
    ));
    let note = picker.spoken_note();
    assert!(note.starts_with("No English voice is ready yet."), "{note}");
    assert!(!note.contains("with the check"), "{note}");
}

/// Over the reader, the note names the open book: the voice with the check reads it too,
/// or the book keeps a ready voice of its own that the check does not change. Before, the
/// note said only "English books", and a click on a voice seemed to do nothing for a book
/// with a voice of its own (finding M16 of the manual).
#[test]
fn over_the_reader_the_note_says_whether_the_check_reads_the_open_book() {
    let mut picker = VoicePicker::new("en");
    picker.apply_speak(speak(DictionaryState::Ready, DictionaryState::Ready));
    assert_eq!(
        picker.note(),
        "English books use the voice with the check. A book can have its own voice in Edit details."
    );
    picker.set_book(PickerBook {
        title: "Middlemarch".into(),
        own_voice: None,
    });
    assert_eq!(
        picker.note(),
        "English books use the voice with the check, “Middlemarch” too. A book can have its own voice in Edit details."
    );
    picker.set_book(PickerBook {
        title: "Middlemarch".into(),
        own_voice: Some("standard-cori".into()),
    });
    assert_eq!(
        picker.note(),
        "English books use the voice with the check. “Middlemarch” has its own voice, standard-cori: change it in the voice menu of the player."
    );
    // A voice of its own that is not ready does not read the book: the check does.
    picker.apply_speak(speak(
        DictionaryState::Ready,
        DictionaryState::NotDownloaded,
    ));
    assert_eq!(
        picker.note(),
        "English books use the voice with the check, “Middlemarch” too. A book can have its own voice in Edit details."
    );
}
