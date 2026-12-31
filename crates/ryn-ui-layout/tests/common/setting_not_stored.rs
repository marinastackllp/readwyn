use super::languages::script_fonts;
use super::*;

pub fn fake() -> Fake {
    let mut fake = middlemarch();
    *fake.script_fonts.lock().unwrap() = script_fonts(false);
    let voices = vec![
        natural_voice("natural-heart", "Heart", "American"),
        natural_voice("natural-emma", "Emma", "British"),
    ];
    let japanese = SpeakLanguage {
        language: "ja".into(),
        voice: voices.first().cloned(),
        chosen: false,
        voices,
        offer: None,
    };
    fake.speak_languages = [("ja".to_owned(), japanese)].into();
    *fake.listening.lock().unwrap() = Some(ListenState {
        status: ListenStatus::Playing,
        end: 10,
        narration: true,
        narrated: true,
        ..ListenState::default()
    });
    fake
}
