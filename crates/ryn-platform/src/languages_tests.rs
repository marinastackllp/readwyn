use super::*;

fn env(pairs: &'static [(&'static str, &'static str)]) -> impl Fn(&str) -> Option<String> {
    move |name| {
        pairs
            .iter()
            .find(|(n, _)| *n == name)
            .map(|(_, v)| (*v).to_owned())
    }
}

#[test]
fn the_environment_gives_the_languages_of_linux() {
    assert_eq!(
        languages_of_environment(env(&[("LANG", "ta_IN.UTF-8")])),
        vec!["ta_IN.UTF-8"]
    );
    assert_eq!(
        languages_of_environment(env(&[
            ("LANG", "en_US.UTF-8"),
            ("LANGUAGE", "ja:de"),
            ("LC_MESSAGES", "fr_FR.UTF-8"),
        ])),
        vec!["ja", "de", "fr_FR.UTF-8"]
    );
    assert_eq!(
        languages_of_environment(env(&[("LC_ALL", "pl_PL.UTF-8"), ("LANG", "de_DE")])),
        vec!["pl_PL.UTF-8"]
    );
    assert!(languages_of_environment(env(&[("LANGUAGE", "ja")])).is_empty());
    assert!(languages_of_environment(env(&[("LANG", "C"), ("LANGUAGE", "ja")])).is_empty());
    assert!(languages_of_environment(env(&[("LANG", "C.UTF-8")])).is_empty());
    assert!(languages_of_environment(env(&[])).is_empty());
}

#[test]
fn the_choice_and_the_closed_offers_are_kept() {
    let home = tempfile::tempdir().unwrap();
    let paths = Paths::for_home(home.path());
    std::fs::create_dir_all(&paths.app_support).unwrap();
    set(&paths, Some("ta")).unwrap();
    assert_eq!(
        config::Settings::load(&paths).language.as_deref(),
        Some("ta")
    );
    set(&paths, None).unwrap();
    assert_eq!(config::Settings::load(&paths).language, None);
    close_offer(&paths, "ta").unwrap();
    close_offer(&paths, "ta").unwrap();
    assert_eq!(setting(&paths).offers_closed, vec!["ta"]);
}

fn names(list: &[&str]) -> Vec<String> {
    list.iter().map(|l| (*l).to_owned()).collect()
}

#[test]
fn the_language_of_the_process_names_the_installed_languages_of_windows() {
    let installed = names(&[
        "en-US", "de-DE", "ja-JP", "zh-CN", "zh-TW", "pt-PT", "pt-BR",
    ]);
    assert_eq!(
        ui_languages("de", &names(&["en-US"]), &installed),
        names(&["de-DE", "de"])
    );
    assert_eq!(
        ui_languages("de", &names(&["de-AT", "en-US"]), &installed),
        names(&["de-AT", "de-DE", "de"])
    );
    assert_eq!(
        ui_languages("zh-Hans", &[], &installed),
        names(&["zh-CN", "zh-Hans"])
    );
    assert_eq!(
        ui_languages("zh-Hant", &[], &installed),
        names(&["zh-TW", "zh-Hant"])
    );
    assert_eq!(ui_languages("pt-BR", &[], &installed), names(&["pt-BR"]));
    assert_eq!(ui_languages("ko", &[], &installed), names(&["ko"]));
    let four = names(&["en-US", "en-GB", "en-AU", "en-CA"]);
    assert_eq!(
        ui_languages("en", &[], &four),
        names(&["en-US", "en-GB", "en-AU", "en-CA", "en"]),
        "Windows takes five"
    );
    let many = names(&["en-US", "en-GB", "en-AU", "en-CA", "en-IN", "en-NZ"]);
    assert_eq!(ui_languages("en", &[], &many).len(), 5);
}

#[test]
fn a_language_that_system_settings_removed_is_no_choice() {
    let stored = || Some("de".to_owned());
    assert_eq!(choice(stored(), Some(&[])), None);
    assert_eq!(choice(None, Some(&[])), None);
    assert_eq!(
        choice(stored(), Some(&names(&["fr-FR", "en"]))).as_deref(),
        Some("fr")
    );
    assert_eq!(choice(stored(), None), stored(), "without a bundle");
}
