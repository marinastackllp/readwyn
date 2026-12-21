use ryn_api::{
    DictionaryState, SpeakLanguage, SpeakSettings, VoiceOption, VoicePack, VoiceQuality,
};

use super::*;

fn voice(id: &str, name: &str, pack: &str) -> VoiceOption {
    VoiceOption {
        id: id.to_owned(),
        name: name.to_owned(),
        tag: "en-GB".to_owned(),
        accent: "British".to_owned(),
        quality: VoiceQuality::Natural,
        pack: pack.to_owned(),
        ready: true,
        prepares_ahead: false,
    }
}

fn pack(id: &str, state: DictionaryState) -> VoicePack {
    VoicePack {
        id: id.to_owned(),
        quality: VoiceQuality::Natural,
        languages: vec!["en".into()],
        size: 330_000_000,
        state,
        kept: 0,
    }
}

fn spoken(voice: Option<VoiceOption>, offer: Option<VoicePack>, language: &str) -> String {
    let rows = speak_rows(&SpeakSettings {
        languages: vec![SpeakLanguage {
            language: language.into(),
            voice,
            chosen: false,
            voices: Vec::new(),
            offer,
        }],
        ..SpeakSettings::default()
    });
    rows[0].spoken.clone()
}

/// The chosen voice says its accent, which the drawn line does not name.
#[test]
fn a_row_with_a_voice_says_the_language_and_the_voice_with_its_accent() {
    assert_eq!(
        spoken(Some(voice("george", "George", "natural")), None, "en"),
        "English: George, British, Natural."
    );
}

/// A comma stands for each middle dot of the drawn line, and the sentence has one full stop.
#[test]
fn a_row_without_a_voice_says_the_language_and_its_line() {
    let offer = |state| Some(pack("natural", state));
    assert_eq!(
        spoken(None, offer(DictionaryState::NotDownloaded), "en"),
        "English: Natural, 330 MB."
    );
    let failed = DictionaryState::Failed {
        message: "The download stopped: the connection was lost.".into(),
    };
    assert_eq!(
        spoken(None, offer(failed), "en"),
        "English: The download stopped: the connection was lost."
    );
}

#[test]
fn a_line_that_names_its_language_is_said_alone() {
    assert_eq!(spoken(None, None, "ta"), "No voices for Tamil yet.");
}

/// The alert of "Remove…" names the one voice of a download, or the group.
#[test]
fn the_alert_names_the_voice_of_a_download_of_one_voice() {
    let settings = SpeakSettings {
        languages: vec![SpeakLanguage {
            language: "en".into(),
            voice: None,
            chosen: false,
            voices: vec![
                voice("heart", "Heart", "natural"),
                voice("george", "George", "natural"),
                voice("joe", "Joe", "joe"),
            ],
            offer: None,
        }],
        packs: vec![pack("natural", DictionaryState::NotDownloaded)],
        ..SpeakSettings::default()
    };
    assert_eq!(
        pack_name(&settings, "natural"),
        ("the Natural voices".to_owned(), 330_000_000)
    );
    assert_eq!(pack_name(&settings, "joe"), ("Joe".to_owned(), 0));
}
