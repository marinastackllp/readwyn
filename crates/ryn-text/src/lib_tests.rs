use super::*;

const SAMPLE: &str = "\
-brand-name = Readwyn
about-title = About { -brand-name }
library-books = { $count ->
    [one] 1 book
   *[other] { $count } books
}
reader-chapter = Chapter { $title }
about-system = { $system ->
    [mac] for the Mac
    [windows] for Windows
   *[other] for Linux
}
";

fn sample() -> Texts {
    Texts::from_sources(&[("en", &[("sample.ftl", SAMPLE)])], &["en"])
}

#[test]
fn a_message_without_arguments_is_its_text() {
    let texts = sample();
    assert_eq!(texts.message("about-title"), "About Readwyn");
}

#[test]
fn a_plural_comes_from_the_selector_of_the_message() {
    let texts = sample();
    let books = |count: usize| texts.message_with("library-books", &[("count", count.into())]);
    assert_eq!(books(1), "1 book");
    assert_eq!(books(0), "0 books");
    assert_eq!(books(3), "3 books");
}

#[test]
fn an_argument_has_no_isolation_marks() {
    let texts = sample();
    let text = texts.message_with("reader-chapter", &[("title", "Ein Tag".into())]);
    assert_eq!(text, "Chapter Ein Tag");
    assert!(!text.contains(['\u{2068}', '\u{2069}']), "{text:?}");
    let books = texts.message_with("library-books", &[("count", 7.into())]);
    assert!(!books.contains(['\u{2068}', '\u{2069}']), "{books:?}");
}

#[test]
fn the_system_argument_is_given_unless_the_caller_gives_it() {
    let texts = sample();
    let expected = if cfg!(target_os = "macos") {
        "for the Mac"
    } else if cfg!(windows) {
        "for Windows"
    } else {
        "for Linux"
    };
    assert_eq!(texts.message("about-system"), expected);
    assert_eq!(
        texts.message_with("about-system", &[("system", "windows".into())]),
        "for Windows"
    );
    assert_eq!(
        texts.message_with("about-system", &[("system", "linux".into())]),
        "for Linux"
    );
    assert_eq!(
        texts.message_with("about-system", &[("system", "mac".into())]),
        "for the Mac"
    );
}

#[test]
fn a_missing_message_shows_its_id() {
    let texts = sample();
    assert_eq!(texts.message("no-such-message"), "no-such-message");
    assert_eq!(
        texts.message_with("no-such-message", &[("count", 1.into())]),
        "no-such-message"
    );
    assert!(!texts.has("no-such-message"));
    assert!(texts.has("about-title"));
}

#[test]
fn a_message_that_needs_an_argument_shows_its_id_without_it() {
    let texts = sample();
    assert_eq!(texts.message("reader-chapter"), "reader-chapter");
}

#[test]
fn a_message_missing_in_a_translation_comes_from_english() {
    let french = "about-title = À propos de Readwyn\n";
    let texts = Texts::from_sources(
        &[
            ("en", &[("sample.ftl", SAMPLE)]),
            ("fr", &[("about.ftl", french)]),
        ],
        &["fr", "en"],
    );
    assert_eq!(texts.message("about-title"), "À propos de Readwyn");
    assert_eq!(
        texts.message_with("library-books", &[("count", 2.into())]),
        "2 books"
    );
}

#[test]
fn a_syntax_error_and_a_duplicate_id_are_errors() {
    let texts = Texts::from_sources(
        &[(
            "en",
            &[
                ("a.ftl", "good = Good\nbad = { $\n"),
                ("b.ftl", "good = Again\n"),
            ],
        )],
        &["en"],
    );
    assert_eq!(texts.message("good"), "Good");
    let errors = texts.errors();
    assert!(errors.iter().any(|e| e.contains("a.ftl")), "{errors:?}");
    assert!(errors.iter().any(|e| e.contains("b.ftl")), "{errors:?}");
}

#[test]
fn the_language_chain_starts_with_the_chosen_language_and_ends_with_english() {
    assert_eq!(language_chain(None, &["de", "en"]), vec!["en"]);
    assert_eq!(language_chain(Some("de"), &["de", "en"]), vec!["de", "en"]);
    assert_eq!(language_chain(Some("xx"), &["de", "en"]), vec!["en"]);
    assert_eq!(language_chain(Some("en"), &["de", "en"]), vec!["en"]);
}

#[test]
fn the_embedded_files_have_english_without_errors() {
    assert!(LOCALES.iter().any(|(language, _)| *language == "en"));
    for (language, _) in LOCALES {
        let texts = Texts::from_sources(LOCALES, &[language, DEFAULT_LANGUAGE]);
        assert_eq!(texts.errors(), Vec::<String>::new(), "{language}");
    }
}

#[test]
fn the_macro_gives_the_text_of_the_app() {
    assert_eq!(
        crate::text!("shared-list-join", list = "A", item = "B"),
        "A, B"
    );
    // A missing message gives its id. The macro takes only the ids of `locales/en/`
    // (`tests/ui_text.rs` scans this crate), so the test calls the functions of the macro.
    assert_eq!(message("no-such-message"), "no-such-message");
    let with = message_with(
        "no-such-message",
        &[("count", 2.into()), ("title", "x".into())],
    );
    assert_eq!(with, "no-such-message");
}

#[test]
fn a_number_argument_has_no_group_separator() {
    let texts = sample();
    assert_eq!(
        texts.message_with("library-books", &[("count", 1234.into())]),
        "1234 books"
    );
    assert_eq!(
        texts.message_with("library-books", &[("count", 1.5.into())]),
        "1.5 books"
    );
}

#[test]
fn the_plural_variants_follow_the_rules_of_each_language() {
    let polish = "pliki = { $count ->\n    [one] jeden\n    [few] kilka\n    [many] wiele\n   *[other] inne\n}\n";
    let japanese = "pliki = { $count ->\n    [one] one\n   *[other] other\n}\n";
    let french = "pliki = { $count ->\n    [one] un\n    [many] beaucoup\n   *[other] autre\n}\n";
    let sources: &[(&str, &[(&str, &str)])] = &[
        ("en", &[("sample.ftl", SAMPLE)]),
        ("pl", &[("a.ftl", polish)]),
        ("ja", &[("a.ftl", japanese)]),
        ("fr", &[("a.ftl", french)]),
    ];
    let plural = |language: &str, count: u64| {
        Texts::from_sources(sources, &[language, "en"])
            .message_with("pliki", &[("count", count.into())])
    };
    assert_eq!(plural("pl", 1), "jeden");
    assert_eq!(plural("pl", 3), "kilka");
    assert_eq!(plural("pl", 22), "kilka");
    assert_eq!(plural("pl", 5), "wiele");
    assert_eq!(plural("pl", 12), "wiele");
    // Japanese has one form for every count.
    assert_eq!(plural("ja", 1), "other");
    assert_eq!(plural("fr", 0), "un");
    assert_eq!(plural("fr", 1), "un");
    assert_eq!(plural("fr", 2), "autre");
    // The plural rules of Fluent (intl_pluralrules) have no `many` of French: a million
    // takes `*[other]` (`docs/ui/text.md`, "Known traps").
    assert_eq!(plural("fr", 1_000_000), "autre");
}

#[test]
fn a_text_of_another_language_comes_from_that_language_then_english() {
    let texts = texts_of("xx-no-such-language");
    assert_eq!(texts.message("no-such-message"), "no-such-message");
    // The same language gives the same texts.
    assert!(std::ptr::eq(texts, texts_of("xx-no-such-language")));
}

#[test]
fn the_characters_before_a_font_are_the_names_and_the_offers_in_the_script() {
    let en = "\
-brand-name = Readwyn
languages-name-ta = தமிழ்
languages-name-ja = 日本語
languages-name-zh-hans = 简体中文
languages-name-ko = 한국어
languages-offer = { -brand-name } is available in { $language }.
";
    let ta = "\
## ஒரு குறிப்பு: a comment does not draw.
languages-offer = { -brand-name } { $language } மொழியில் கிடைக்கிறது.
languages-offer-not-now = { $system ->
    [mac] பின்னர்
   *[other] இப்போது வேண்டாம்
}
languages-script-japanese = ஜப்பானிய
library-title = நூலகம்
";
    let ja = "\
languages-offer = { -brand-name }は日本語で使えます。
languages-script-korean = 韓国語
library-title = ライブラリ
";
    let sources: &[(&str, &[(&str, &str)])] = &[
        ("en", &[("languages.ftl", en)]),
        ("ja", &[("languages.ftl", ja)]),
        ("ta", &[("languages.ftl", ta)]),
    ];
    let chars = |script| -> String { chars_before_font_in(sources, script).into_iter().collect() };
    let mut tamil: Vec<char> = "தமிழ்மொழியில்கிடைக்கிறதுபின்னர்இப்போதுவேண்டாம்ஜப்பானிய"
        .chars()
        .collect();
    tamil.sort();
    tamil.dedup();
    assert_eq!(chars(Script::Tamil), tamil.into_iter().collect::<String>());
    let mut japanese: Vec<char> = "日本語は日本語で使えます。韓国語".chars().collect();
    japanese.sort();
    japanese.dedup();
    assert_eq!(
        chars(Script::Japanese),
        japanese.into_iter().collect::<String>()
    );
    // The names of the other CJK languages draw with the fonts of their own scripts.
    assert_eq!(chars(Script::SimplifiedChinese), "中体文简");
    assert_eq!(chars(Script::Korean), "국어한");
    assert_eq!(chars(Script::TraditionalChinese), "");
}

#[test]
fn sentences_join_with_the_separator_of_the_language() {
    // The app is in English: a space after a full stop.
    assert_eq!(sentence_separator(), " ");
    assert_eq!(
        join_sentences(["2 changes.", "Your Kobo keeps the old details."]),
        "2 changes. Your Kobo keeps the old details."
    );
    assert_eq!(join_sentences(["One."]), "One.");
    // Chinese and Japanese write no space after "。".
    for language in ["zh-Hans", "zh-Hant", "ja"] {
        let joined = texts_of(language).message_with(
            "shared-sentence-join",
            &[("text", "A。".into()), ("sentence", "B。".into())],
        );
        assert_eq!(joined, "A。B。", "{language}");
    }
    for language in ["de", "ko", "ta"] {
        let joined = texts_of(language).message_with(
            "shared-sentence-join",
            &[("text", "A.".into()), ("sentence", "B.".into())],
        );
        assert_eq!(joined, "A. B.", "{language}");
    }
}

#[test]
fn a_quote_and_a_percent_take_the_marks_of_the_language() {
    assert_eq!(quoted("Persuasion"), "“Persuasion”");
    assert_eq!(percent(22), "22%");
    assert_eq!(percent("12.5"), "12.5%");
    let quote = |language: &str| {
        texts_of(language).message_with("shared-quoted", &[("text", "Middlemarch".into())])
    };
    assert_eq!(quote("de"), "„Middlemarch“");
    assert_eq!(quote("ja"), "「Middlemarch」");
    assert_eq!(quote("fr"), "«\u{a0}Middlemarch\u{a0}»");
    let percent_in = |language: &str| {
        texts_of(language).message_with("shared-percent", &[("percent", "22".into())])
    };
    for language in ["de", "fr", "es"] {
        assert_eq!(percent_in(language), "22\u{a0}%", "{language}");
    }
    for language in ["ja", "ko", "nl", "it", "pl", "ta", "zh-Hans"] {
        assert_eq!(percent_in(language), "22%", "{language}");
    }
}

#[test]
fn a_list_joins_its_items_with_the_separator_of_the_language() {
    // The app is in English. The separator keeps its space: the message has the space
    // between two arguments, where Fluent does not remove it.
    assert_eq!(list_separator(), ", ");
    assert_eq!(
        join_list(["Kazuo Ishiguro", "Susanna Clarke", "Ted Chiang"]),
        "Kazuo Ishiguro, Susanna Clarke, Ted Chiang"
    );
    assert_eq!(join_list(["May"]), "May");
    assert_eq!(join_list(Vec::<String>::new()), "");
    // Chinese and Japanese join with the enumeration comma, without a space.
    for language in ["zh-Hans", "zh-Hant", "ja"] {
        let joined = texts_of(language).message_with(
            "shared-list-join",
            &[("list", "A".into()), ("item", "B".into())],
        );
        assert_eq!(joined, "A、B", "{language}");
    }
}
