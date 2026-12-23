use super::*;

const ALL: &[&str] = &[
    "de", "en", "es", "fr", "it", "ja", "ko", "nl", "pl", "pt-BR", "ta", "zh-Hans", "zh-Hant",
];

fn of(preferred: &[&str]) -> Option<&'static str> {
    language_of_system(preferred, ALL)
}

#[test]
fn each_row_of_the_table_of_system_languages_gives_its_language() {
    // The table of system languages is in the documentation of `language_of_system`.
    let rows: &[(&str, &str)] = &[
        ("ta", "ta"),
        ("ta-IN", "ta"),
        ("ta-LK", "ta"),
        ("ta_IN.UTF-8", "ta"),
        ("de-DE", "de"),
        ("de-CH", "de"),
        ("fr-CA", "fr"),
        ("es-419", "es"),
        ("es-ES", "es"),
        ("ja-JP", "ja"),
        ("nl-BE", "nl"),
        ("it-IT", "it"),
        ("ko-KR", "ko"),
        ("pl-PL", "pl"),
        ("zh-Hans-CN", "zh-Hans"),
        ("zh-Hans", "zh-Hans"),
        ("zh-CN", "zh-Hans"),
        ("zh-SG", "zh-Hans"),
        ("zh_CN.UTF-8", "zh-Hans"),
        ("zh", "zh-Hans"),
        ("zh-Hant-TW", "zh-Hant"),
        ("zh-Hant", "zh-Hant"),
        ("zh-TW", "zh-Hant"),
        ("zh-HK", "zh-Hant"),
        ("zh-MO", "zh-Hant"),
        ("zh-Hant-HK", "zh-Hant"),
        ("pt-BR", "pt-BR"),
        ("pt-PT", "pt-BR"),
        ("pt", "pt-BR"),
        ("en-US", "en"),
        ("en-GB", "en"),
        ("en", "en"),
    ];
    for (system, app) in rows {
        assert_eq!(of(&[system]), Some(*app), "{system}");
    }
}

#[test]
fn the_first_preferred_language_that_the_app_has_wins() {
    assert_eq!(of(&["sv-SE", "de-DE", "fr-FR"]), Some("de"));
    assert_eq!(of(&["en-US", "de-DE"]), Some("en"));
    assert_eq!(of(&["sv-SE", "fi-FI"]), None);
    assert_eq!(of(&[]), None);
    assert_eq!(of(&["C", "POSIX", "ta_IN"]), Some("ta"));
}

#[test]
fn a_language_that_the_app_does_not_have_yet_does_not_choose() {
    // Before a translation exists, its system language gives English.
    assert_eq!(
        language_of_system(&["ta-IN", "de-DE"], &["de", "en"]),
        Some("de")
    );
    assert_eq!(language_of_system(&["ta-IN"], &["en"]), None);
}

#[test]
fn the_variable_wins_over_the_choice_and_the_system() {
    let decision = decide(Some("de"), Some("fr"), &["ja-JP"], ALL, |_| true);
    assert_eq!(decision.language, "de");
}

#[test]
fn the_choice_wins_over_the_system() {
    let decision = decide(None, Some("fr"), &["ja-JP"], ALL, |_| true);
    assert_eq!(decision.language, "fr");
    assert_eq!(decision.wanted, "fr");
}

#[test]
fn without_a_choice_the_system_chooses() {
    let decision = decide(None, None, &["sv", "ja-JP"], ALL, |_| true);
    assert_eq!(decision.language, "ja");
    let english = decide(None, None, &["sv"], ALL, |_| true);
    assert_eq!(english.language, "en");
    assert_eq!(english.wanted, "en");
}

#[test]
fn a_language_that_cannot_draw_gives_english_and_is_still_wanted() {
    let decision = decide(None, None, &["ta-IN", "de-DE"], ALL, |l| l != "ta");
    assert_eq!(decision.language, "en");
    assert_eq!(decision.wanted, "ta");
    let chosen = decide(None, Some("ja"), &["de-DE"], ALL, |l| l != "ja");
    assert_eq!(chosen.language, "en");
    assert_eq!(chosen.wanted, "ja");
}

#[test]
fn a_choice_or_a_variable_that_the_app_does_not_have_is_ignored() {
    assert_eq!(
        decide(Some("xx"), None, &["de"], ALL, |_| true).language,
        "de"
    );
    assert_eq!(
        decide(None, Some("xx"), &["fr"], ALL, |_| true).language,
        "fr"
    );
}

#[test]
fn each_language_has_the_script_that_it_needs() {
    assert_eq!(Script::of_language("ta"), Some(Script::Tamil));
    assert_eq!(Script::of_language("ja"), Some(Script::Japanese));
    assert_eq!(
        Script::of_language("zh-Hans"),
        Some(Script::SimplifiedChinese)
    );
    assert_eq!(
        Script::of_language("zh-Hant"),
        Some(Script::TraditionalChinese)
    );
    assert_eq!(Script::of_language("ko"), Some(Script::Korean));
    for latin in ["en", "de", "fr", "es", "nl", "it", "pt-BR", "pl"] {
        assert_eq!(Script::of_language(latin), None, "{latin}");
    }
    for script in Script::ALL {
        assert_eq!(Script::of_language(script.language()), Some(script));
        assert_eq!(Script::from_id(script.id()), Some(script));
    }
}

#[test]
fn the_grouping_of_digits_follows_the_language() {
    assert_eq!(group_digits_in("en", 1204), "1,204");
    assert_eq!(group_digits_in("ja", 1204), "1,204");
    assert_eq!(group_digits_in("zh-Hans", 1204), "1,204");
    assert_eq!(group_digits_in("ko", 1204), "1,204");
    assert_eq!(group_digits_in("ta", 1204), "1,204");
    assert_eq!(group_digits_in("de", 1204), "1.204");
    assert_eq!(group_digits_in("es", 1204), "1.204");
    assert_eq!(group_digits_in("nl", 1204), "1.204");
    assert_eq!(group_digits_in("it", 1204), "1.204");
    assert_eq!(group_digits_in("pt-BR", 1204), "1.204");
    assert_eq!(group_digits_in("fr", 1204), "1\u{00A0}204");
    assert_eq!(group_digits_in("pl", 1204), "1\u{00A0}204");
    assert_eq!(group_digits_in("en", 1234567), "1,234,567");
    assert_eq!(group_digits_in("en", 999), "999");
    assert_eq!(group_digits_in("en", 0), "0");
    // Tamil groups the digits above the thousands in twos.
    assert_eq!(group_digits_in("ta", 1234567), "12,34,567");
    assert_eq!(group_digits_in("ta", 123456), "1,23,456");
    assert_eq!(group_digits_in("xx", 1204), "1,204");
}

#[test]
fn a_character_belongs_to_the_scripts_that_write_it() {
    let has =
        |c: char| -> Vec<Script> { Script::ALL.into_iter().filter(|s| s.has_char(c)).collect() };
    use Script::*;
    let chinese_and_japanese = vec![Japanese, SimplifiedChinese, TraditionalChinese, Korean];
    // Tamil letters, signs, and digits.
    assert_eq!(has('த'), vec![Tamil]);
    assert_eq!(has('\u{0BCD}'), vec![Tamil]);
    assert_eq!(has('\u{0BE7}'), vec![Tamil]);
    // Kana is Japanese only, Hangul Korean only, Bopomofo Traditional Chinese only.
    assert_eq!(has('あ'), vec![Japanese]);
    assert_eq!(has('ア'), vec![Japanese]);
    assert_eq!(has('ー'), vec![Japanese]);
    assert_eq!(has('한'), vec![Korean]);
    assert_eq!(has('ㄱ'), vec![Korean]);
    assert_eq!(has('ㄅ'), vec![TraditionalChinese]);
    // The ideographs and the punctuation of the CJK scripts belong to each of them: each
    // draws them in its own forms.
    assert_eq!(has('日'), chinese_and_japanese);
    assert_eq!(has('體'), chinese_and_japanese);
    assert_eq!(has('。'), chinese_and_japanese);
    assert_eq!(has('「'), chinese_and_japanese);
    assert_eq!(has('，'), chinese_and_japanese);
    assert_eq!(has('（'), chinese_and_japanese);
    // The faces of the UI draw Latin, digits, and the punctuation of Latin.
    for c in ['a', 'ł', '9', '.', '(', '·', '“', ' ', '\u{00A0}'] {
        assert_eq!(has(c), Vec::<Script>::new(), "{c:?}");
    }
}

/// A language of a script without italic letters keeps its emphasis upright: an italic
/// line in Korean slanted only its full stop beside upright Hangul (story-3, Windows,
/// 2026-12-16). The languages of Latin letters keep their italics.
#[test]
fn only_the_languages_of_latin_letters_write_italics() {
    for language in ["ta", "ja", "zh-Hans", "zh-Hant", "ko"] {
        assert!(!writes_italics(language), "{language}");
    }
    for language in ["en", "de", "fr", "es", "nl", "it", "pt-BR", "pl"] {
        assert!(writes_italics(language), "{language}");
    }
}
