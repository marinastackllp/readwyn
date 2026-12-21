//! The languages of the speech settings, over a `ryn_host::TestHost`: a language that the
//! user adds stays in the settings file, once for each two-letter code.

use super::*;

use ryn_host::TestHost;

#[test]
fn each_form_of_a_language_that_the_user_adds_gives_one_row() {
    let host = TestHost::new();
    let listening = Listening::default();
    for language in ["deu", "de-DE", "ger"] {
        listening
            .add_language_to_speak(&host, language)
            .expect("the language is added");
    }
    let stored = config::Settings::load(&host.paths).speak_languages;
    assert_eq!(stored, ["de"]);
    let settings = listening.speak_settings_of(&host, &[]);
    let rows: Vec<&str> = settings
        .languages
        .iter()
        .map(|row| row.language.as_str())
        .collect();
    assert_eq!(rows, ["de"]);
    assert!(
        host.http.requests().is_empty(),
        "the settings asked the network"
    );
}

#[test]
fn a_language_without_a_code_is_refused() {
    let host = TestHost::new();
    let listening = Listening::default();
    assert!(listening.add_language_to_speak(&host, "").is_err());
    assert!(
        config::Settings::load(&host.paths)
            .speak_languages
            .is_empty()
    );
}
