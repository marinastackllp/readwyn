use super::*;

#[test]
fn a_chosen_voice_wins_over_the_automatic_one() {
    let mut voice = BookVoice {
        automatic: Some("en-AU".into()),
        source: Some(VoiceSource::Setting),
        chosen: None,
    };
    assert_eq!(voice.effective(), Some("en-AU"));
    voice.chosen = Some("en".into());
    assert_eq!(voice.effective(), Some("en"));
    assert_eq!(BookVoice::default().effective(), None);
}

#[test]
fn a_language_code_has_its_two_letter_tag() {
    assert_eq!(language_tag("eng"), "en");
    assert_eq!(language_tag("ger"), "de");
    assert_eq!(language_tag("en-GB"), "en-GB");
}
