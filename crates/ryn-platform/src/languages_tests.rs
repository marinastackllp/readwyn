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
    // `LANGUAGE` counts only with a locale; `C` is no language.
    assert!(languages_of_environment(env(&[("LANGUAGE", "ja")])).is_empty());
    assert!(languages_of_environment(env(&[("LANG", "C"), ("LANGUAGE", "ja")])).is_empty());
    assert!(languages_of_environment(env(&[("LANG", "C.UTF-8")])).is_empty());
    assert!(languages_of_environment(env(&[])).is_empty());
}

#[test]
fn the_choice_and_the_closed_offers_are_kept() {
    let home = tempfile::tempdir().unwrap();
    let paths = Paths::for_home(home.path());
    // The start of the core makes the app folder; a save never makes it
    // (`config::replace_file`).
    std::fs::create_dir_all(&paths.app_support).unwrap();
    // A process outside a bundle keeps the choice in settings.json only.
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
    // Windows takes `de-DE` for the open dialog, not `de` (check of 2026-11-26).
    let installed = names(&[
        "en-US", "de-DE", "ja-JP", "zh-CN", "zh-TW", "pt-PT", "pt-BR",
    ]);
    assert_eq!(
        ui_languages("de", &names(&["en-US"]), &installed),
        names(&["de-DE", "de"])
    );
    // A language of the user comes before the installed ones.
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
    // Windows takes at most five languages.
    let many = names(&["en-US", "en-GB", "en-AU", "en-CA", "en-IN", "en-NZ"]);
    assert_eq!(ui_languages("en", &[], &many).len(), 5);
}
