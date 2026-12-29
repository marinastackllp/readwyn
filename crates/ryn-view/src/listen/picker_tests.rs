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
        min_words: 0,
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
    let mut settings = speak(DictionaryState::Ready, DictionaryState::Ready);
    settings.packs[1].size = 114_000_000;
    picker.apply_speak(settings);
    assert!(!picker.asks_removal("standard-joe"));
    picker.ask_removal("standard-joe");
    assert!(picker.asks_removal("standard-joe"));
    picker.ask_removal("standard-cori");
    assert!(!picker.asks_removal("standard-joe"));
    assert!(picker.asks_removal("standard-cori"));
    picker.cancel_removal();
    assert!(!picker.asks_removal("standard-cori"));
    picker.ask_removal("standard-joe");
    assert_eq!(picker.pack_size("standard-joe"), "63 MB");
    assert_eq!(picker.pack_size("standard-cori"), "114 MB");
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

    let mut settings = speak(DictionaryState::Ready, DictionaryState::NotDownloaded);
    settings.packs.push(pack(
        "standard-thorsten",
        DictionaryState::Finishing { done: 1, total: 2 },
    ));
    picker.apply_speak(settings);
    assert!(!picker.downloads(), "a voice of another language downloads");
}

#[test]
fn a_sample_plays_and_a_second_click_stops_it() {
    let mut picker = VoicePicker::new("en");
    let Sample::Play(joe) = picker.sample.toggle("standard-joe") else {
        panic!("the first click plays");
    };
    assert!(picker.sample.plays("standard-joe"));
    assert_eq!(picker.sample.toggle("standard-joe"), Sample::Stop);
    assert!(!picker.sample.plays("standard-joe"));
    let Sample::Play(cori) = picker.sample.toggle("standard-cori") else {
        panic!("a click on another voice plays");
    };
    picker.sample.ended(joe);
    assert!(picker.sample.plays("standard-cori"));
    picker.sample.ended(cori);
    assert!(!picker.sample.plays("standard-cori"));
    picker.sample.toggle("standard-joe");
    assert!(picker.sample.stop());
    assert!(!picker.sample.stop());
}

#[test]
fn the_end_of_a_stopped_sample_leaves_the_new_sample_of_the_same_voice() {
    let mut sample = VoiceSample::default();
    let Sample::Play(stopped) = sample.toggle("natural-emma") else {
        panic!("the first click plays");
    };
    assert_eq!(sample.toggle("natural-emma"), Sample::Stop);
    let Sample::Play(playing) = sample.toggle("natural-emma") else {
        panic!("the third click plays");
    };
    sample.ended(stopped);
    assert!(sample.plays("natural-emma"));
    sample.ended(playing);
    assert!(!sample.plays("natural-emma"));
}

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
    assert!(!picker.step("mac", 1), "the last voice stays");
    assert_eq!(picker.stop("mac").as_deref(), Some("standard-cori"));
}

#[test]
fn the_description_names_the_voice_of_the_language_and_its_accent() {
    let ready = || speak(DictionaryState::Ready, DictionaryState::Ready);
    let mut automatic = ready();
    automatic.languages[0].voice = Some(automatic.languages[0].voices[1].clone());
    let mut chosen = automatic.clone();
    chosen.languages[0].chosen = true;
    let none = speak(
        DictionaryState::NotDownloaded,
        DictionaryState::NotDownloaded,
    );
    let keys = "Up and Down move from voice to voice, and Space chooses one. The button before a \
                voice plays its sample.";
    let spelling = "Until you choose a voice here, a book in another spelling gets the voice of \
                    its accent.";
    let reads = "English books use standard-cori, American, unless a book has its own voice.";
    for (settings, spoken) in [
        (automatic, format!("{reads} {spelling} {keys}")),
        (chosen, format!("{reads} {keys}")),
        (
            none,
            format!("No English voice is ready yet. {spelling} {keys}"),
        ),
    ] {
        let mut picker = VoicePicker::new("en");
        picker.apply_speak(settings);
        assert_eq!(picker.title(), "English voices");
        assert_eq!(picker.spoken_note(), spoken);
    }
}

#[test]
fn over_the_reader_the_note_says_whether_the_check_reads_the_open_book() {
    let voices = |chosen: bool, cori: DictionaryState| {
        let mut settings = speak(DictionaryState::Ready, cori);
        let row = &mut settings.languages[0];
        row.voice = Some(row.voices[0].clone());
        row.chosen = chosen;
        settings
    };
    let joe = voice("standard-joe", VoiceQuality::Standard, "standard-joe", true);
    let cori = voice(
        "standard-cori",
        VoiceQuality::Standard,
        "standard-cori",
        true,
    );
    let mut picker = VoicePicker::new("en");
    picker.apply_speak(voices(false, DictionaryState::Ready));
    let plain = "English books use the voice with the check. A book can have its own voice in Edit details.";
    let too = "English books use the voice with the check, “Middlemarch” too. A book can have its own voice in Edit details.";
    assert_eq!(picker.note(), plain);
    let note = |picker: &mut VoicePicker, own: Option<&str>, reads: Option<BookReads>| {
        picker.set_book(PickerBook {
            title: "Middlemarch".into(),
            own_voice: own.map(str::to_owned),
            reads,
        });
        picker.note()
    };
    let read_by = |voice: &VoiceOption| Some(BookReads::Voice(voice.clone()));
    assert_eq!(note(&mut picker, None, read_by(&joe)), too);
    assert_eq!(
        note(&mut picker, None, read_by(&cori)),
        format!("{plain} standard-cori reads “Middlemarch” now.")
    );
    assert!(
        picker
            .spoken_note()
            .contains(" standard-cori reads “Middlemarch” now.")
    );
    assert_eq!(
        note(&mut picker, None, Some(BookReads::Narration)),
        format!("{plain} “Middlemarch” plays its own narration.")
    );
    assert_eq!(
        note(&mut picker, None, None),
        plain,
        "Automatic can take another voice for this book"
    );
    let own = "English books use the voice with the check. “Middlemarch” has its own voice, standard-cori: change it in the voice menu of the player.";
    for reads in [None, read_by(&cori)] {
        assert_eq!(note(&mut picker, Some("standard-cori"), reads), own);
    }
    picker.apply_speak(voices(true, DictionaryState::NotDownloaded));
    assert_eq!(note(&mut picker, Some("standard-cori"), None), too);
}
