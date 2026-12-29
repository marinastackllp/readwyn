use super::*;

const ALL: &[&str] = &[
    "de", "en", "es", "fr", "it", "ja", "ko", "nl", "pl", "pt-BR", "ta", "zh-Hans", "zh-Hant",
];

fn font(script: Script, ready: bool) -> ScriptFont {
    ScriptFont {
        script,
        size: 9_400_000,
        ready,
        download: DictionaryState::NotDownloaded,
        used: ready.then_some(ScriptFontUse::Readwyn),
        families: vec![format!("Noto Sans {script:?}")],
        serif_families: vec![format!("Noto Serif {script:?}")],
    }
}

fn state(system: &[&str], chosen: Option<&str>) -> LanguagesState {
    let mut state = LanguagesState::default();
    let counter = state.load();
    state.apply_load(
        counter,
        (
            LanguageSetting {
                chosen: chosen.map(str::to_owned),
                system: system.iter().map(|s| (*s).to_owned()).collect(),
                offers_closed: Vec::new(),
            },
            Script::ALL.into_iter().map(|s| font(s, false)).collect(),
        ),
    );
    state.set_system_fonts(Script::ALL.into_iter().map(|s| (s, None)).collect());
    state
}

#[test]
fn the_choice_lists_the_system_then_each_language_in_its_own_name() {
    let state = state(&["en-US"], None);
    let rows = state.choices(ALL);
    let names: Vec<&str> = rows.iter().map(|r| r.name.as_str()).collect();
    let same = if ryn_text::SYSTEM == "mac" {
        "Same as the Mac"
    } else {
        "Same as the system"
    };
    assert_eq!(
        names,
        vec![
            same,
            "English",
            "தமிழ்",
            "Deutsch",
            "Français",
            "Español",
            "日本語",
            "简体中文",
            "繁體中文",
            "Nederlands",
            "Italiano",
            "Português (Brasil)",
            "한국어",
            "Polski",
        ]
    );
    assert!(rows[0].chosen);
    assert_eq!(rows[0].line.as_deref(), Some("Now English"));

    let of = |rows: Vec<LanguageRow>| -> Vec<(Option<String>, bool)> {
        rows.into_iter().map(|r| (r.language, r.chosen)).collect()
    };
    let row = |language: &str, chosen| (Some(language.to_owned()), chosen);
    assert_eq!(
        of(self::state(&["en-US"], Some("de")).choices(&["sv", "de", "en"])),
        [
            (None, false),
            row("en", false),
            row("de", true),
            row("sv", false)
        ],
        "a language without a place in the order is last"
    );
}

#[test]
fn a_language_without_a_font_needs_one() {
    let state = state(&["en-US"], None);
    let rows = state.choices(ALL);
    let tamil = rows
        .iter()
        .find(|r| r.language.as_deref() == Some("ta"))
        .unwrap();
    assert_eq!(tamil.line.as_deref(), Some("Needs a font · 9.4 MB"));
    let german = rows
        .iter()
        .find(|r| r.language.as_deref() == Some("de"))
        .unwrap();
    assert_eq!(german.line, None);
}

#[test]
fn a_font_of_the_system_or_of_readwyn_draws_the_language() {
    let mut state = state(&["en-US"], None);
    assert_eq!(state.font_in_use(Script::Japanese), FontInUse::Missing);
    assert!(!state.drawable("ja"));
    state.system_fonts = vec![(Script::Japanese, Some("Hiragino Sans".to_owned()))];
    assert_eq!(
        state.font_in_use(Script::Japanese),
        FontInUse::System("Hiragino Sans".to_owned())
    );
    assert!(state.drawable("ja"));
    state.fonts[1] = font(Script::Japanese, true);
    assert_eq!(state.font_in_use(Script::Japanese), FontInUse::Readwyn);
    state.fonts[1].used = Some(ScriptFontUse::System);
    assert_eq!(
        state.font_in_use(Script::Japanese),
        FontInUse::System("Hiragino Sans".to_owned())
    );
    state.system_fonts.clear();
    assert_eq!(state.font_in_use(Script::Japanese), FontInUse::Readwyn);
}

#[test]
fn a_choice_of_a_language_without_a_font_downloads_it() {
    let mut state = state(&["en-US"], None);
    let request = state.choose(Some("ta".to_owned()), ALL);
    assert_eq!(
        request,
        ChooseRequest {
            language: Some("ta".to_owned()),
            download: Some(Script::Tamil)
        }
    );
    let request = state.choose(Some("de".to_owned()), ALL);
    assert_eq!(request.download, None, "German needs no other font");
    state.fonts[0] = font(Script::Tamil, true);
    let request = state.choose(Some("ta".to_owned()), ALL);
    assert_eq!(request.download, None, "the font is there");
}

#[test]
fn the_restart_shows_only_for_another_language_that_draws() {
    for (system, chosen, tamil_font, app, shown) in [
        ("en-US", Some("ta"), false, "en", false),
        ("en-US", Some("ta"), true, "en", true),
        ("en-US", Some("de"), true, "en", true),
        ("en-US", Some("de"), true, "de", false),
        ("en-US", None, true, "en", false),
        ("ta-IN", None, false, "en", false),
        ("ta-IN", None, true, "en", true),
    ] {
        let mut state = state(&[system], chosen);
        state.fonts[0] = font(Script::Tamil, tamil_font);
        assert_eq!(
            state.restart_shown(app, ALL),
            shown,
            "system {system}, chosen {chosen:?}, Tamil font {tamil_font}, app in {app}"
        );
    }
}

#[test]
fn same_as_the_system_downloads_the_font_that_the_language_of_the_system_needs() {
    let mut state = state(&["ta-IN"], Some("de"));
    assert_eq!(
        state.choices(ALL)[0].line.as_deref(),
        Some("Needs a font · 9.4 MB")
    );
    let request = state.choose(None, ALL);
    assert_eq!(request.language, None);
    assert_eq!(request.download, Some(Script::Tamil));
    assert!(
        !state.restart_shown("de", ALL),
        "a start now would not give Tamil"
    );
    state.fonts[0].download = DictionaryState::Downloading {
        done: 3_100_000,
        total: Some(9_400_000),
        seconds_left: None,
    };
    let system = &state.choices(ALL)[0];
    assert_eq!(
        system.line.as_deref(),
        Some("Downloading the font · 3.1 of 9.4 MB")
    );
    assert_eq!(system.progress, Some(0.33));
    assert_eq!(state.choose(None, ALL).download, None, "it downloads");
    state.fonts[0] = font(Script::Tamil, true);
    let system = &state.choices(ALL)[0];
    assert_eq!(system.line.as_deref(), Some("Now தமிழ்"));
    assert_eq!(system.progress, None);
    assert_eq!(state.choose(None, ALL).download, None);
    assert!(state.restart_shown("de", ALL));
}

fn load_fonts(state: &mut LanguagesState, fonts: [(Script, bool, bool); 2]) {
    let counter = state.load();
    let fonts = fonts
        .into_iter()
        .map(|(script, ready, downloading)| ScriptFont {
            download: if downloading {
                DictionaryState::Downloading {
                    done: 4_000_000,
                    total: Some(9_400_000),
                    seconds_left: None,
                }
            } else {
                DictionaryState::NotDownloaded
            },
            ..font(script, ready)
        })
        .collect();
    state.apply_load(counter, (LanguageSetting::default(), fonts));
}

#[test]
fn a_screen_reader_hears_only_the_font_that_just_became_ready() {
    let mut state = LanguagesState::default();
    let mut spoken = |tamil: (bool, bool), japanese: (bool, bool)| {
        load_fonts(
            &mut state,
            [
                (Script::Tamil, tamil.0, tamil.1),
                (Script::Japanese, japanese.0, japanese.1),
            ],
        );
        state.spoken()
    };
    let (missing, downloading, ready) = ((false, false), (false, true), (true, false));
    let tamil_is_ready = Some("The Tamil font is downloaded.".to_owned());
    let japanese_is_ready = Some("The Japanese font is downloaded.".to_owned());

    assert_eq!(spoken(missing, missing), None);
    spoken(downloading, missing);
    assert_eq!(spoken(ready, missing), tamil_is_ready);
    assert_eq!(spoken(ready, missing), tamil_is_ready, "it stays");
    assert_eq!(
        spoken(ready, downloading).as_deref(),
        Some("Japanese font, 40 percent")
    );
    assert_eq!(spoken(ready, missing), None, "the download was cancelled");
    spoken(ready, downloading);
    assert_eq!(spoken(ready, ready), japanese_is_ready);
    assert_eq!(spoken(missing, ready), japanese_is_ready);
    spoken(downloading, ready);
    assert_eq!(spoken(ready, ready), tamil_is_ready);
    assert_eq!(spoken(missing, ready), None, "the font was removed");
}

#[test]
fn the_rows_of_the_fonts_show_each_state() {
    let mut state = state(&["en-US"], None);
    state.system_fonts = vec![(Script::Korean, Some("Apple SD Gothic Neo".to_owned()))];
    state.fonts[0].download = DictionaryState::Downloading {
        done: 3_100_000,
        total: Some(9_400_000),
        seconds_left: None,
    };
    state.fonts[1].download = DictionaryState::Failed {
        message: "No connection.".to_owned(),
    };
    state.fonts[2] = font(Script::SimplifiedChinese, true);
    state.fonts[4] = font(Script::Korean, true);
    let rows = state.font_rows("linux");
    assert_eq!(rows[0].own_name, "தமிழ்");
    assert_eq!(rows[0].name, "Tamil");
    assert_eq!(rows[0].in_use, "No font on this computer");
    assert_eq!(
        rows[0].action,
        FontAction::Progress(0.33, "3.1 of 9.4 MB".to_owned())
    );
    assert_eq!(
        rows[1].action,
        FontAction::Failed("No connection.".to_owned())
    );
    assert_eq!(rows[2].in_use, "Readwyn font");
    assert_eq!(rows[2].action, FontAction::Downloaded { choice: None });
    assert_eq!(
        rows[3].action,
        FontAction::Download("Download · 9.4 MB".to_owned())
    );
    assert_eq!(
        rows[4].action,
        FontAction::Downloaded {
            choice: Some(ScriptFontUse::Readwyn)
        }
    );
    assert_eq!(state.font_rows("mac")[3].in_use, "No font on this Mac");
}

#[test]
fn remove_asks_first_only_for_the_font_that_the_app_needs() {
    let mut state = state(&["ta-IN"], None);
    state.fonts[0] = font(Script::Tamil, true);
    let question = state.ask_remove(Script::Tamil, "ta", ALL, "linux").unwrap();
    assert_eq!(question.title, "Remove the Tamil font?");
    assert_eq!(state.question.take(), Some(question.clone()));
    assert!(
        question.message.contains("starts in English next time"),
        "{}",
        question.message
    );
    assert!(
        state
            .ask_remove(Script::Japanese, "ta", ALL, "linux")
            .is_none()
    );
    assert!(
        state
            .ask_remove(Script::Tamil, "en", ALL, "linux")
            .is_none()
    );
    state.system_fonts = vec![(Script::Tamil, Some("Noto Sans Tamil".to_owned()))];
    assert!(
        state
            .ask_remove(Script::Tamil, "ta", ALL, "linux")
            .is_none()
    );
    assert_eq!(state.question, None);
}

#[test]
fn the_question_before_a_remove_names_the_language_of_the_next_start() {
    let mut state = state(&["ta-IN"], None);
    state.fonts[0] = font(Script::Tamil, true);
    let mut message = |chosen: Option<&str>| {
        state.choose(chosen.map(str::to_owned), ALL);
        let question = state.ask_remove(Script::Tamil, "ta", ALL, "linux");
        question.unwrap().message
    };
    let german = message(Some("de"));
    assert!(german.contains("starts in Deutsch next time"), "{german}");
    for chosen in [Some("ta"), Some("ja"), Some("en"), None] {
        let english = message(chosen);
        assert!(
            english.contains("starts in English next time"),
            "{chosen:?}: {english}"
        );
    }
}

#[test]
fn not_now_hides_an_offer_whose_download_failed() {
    let mut state = state(&["ta-IN"], None);
    state.fonts[0].download = DictionaryState::Failed {
        message: ryn_text::text!("core-download-lost").to_owned(),
    };
    assert!(state.offer("en", "ta").unwrap().not_now.is_some());
    state.close_offer("ta");
    assert!(state.offer("en", "ta").is_none());
}

#[test]
fn the_offer_shows_in_each_step_until_not_now() {
    let script = "தமிழ்";
    let mut state = state(&["ta-IN"], None);
    let offer = state.offer("en", "ta").unwrap();
    assert_eq!(offer.step, OfferStep::Offer);
    assert_eq!(
        offer.text,
        ryn_text::text_in!(
            "ta",
            "languages-offer",
            language = "தமிழ்",
            script = script,
            size = "9.4 MB"
        )
    );
    assert_ne!(
        offer.text,
        ryn_text::text_in!(
            "en",
            "languages-offer",
            language = "தமிழ்",
            script = "Tamil",
            size = "9.4 MB"
        ),
        "the offer is in Tamil"
    );
    assert_eq!(
        offer.main,
        Some(ryn_text::text_in!("ta", "languages-offer-download"))
    );
    assert_eq!(
        offer.not_now,
        Some(ryn_text::text_in!("ta", "languages-offer-not-now"))
    );
    assert!(state.offer("ta", "ta").is_none());
    assert!(
        self::state(&["ta-IN"], Some("de"))
            .offer("en", "ta")
            .is_none()
    );

    state.fonts[0].download = DictionaryState::Downloading {
        done: 200_000,
        total: Some(400_000),
        seconds_left: None,
    };
    let offer = state.offer("en", "ta").unwrap();
    assert_eq!(offer.step, OfferStep::Downloading(0.5));
    assert_eq!(
        offer.text,
        ryn_text::text_in!(
            "ta",
            "languages-offer-downloading",
            script = script,
            progress = "0.2 of 0.4 MB"
        )
    );

    let mut failed = |message: String| {
        state.fonts[0].download = DictionaryState::Failed { message };
        state.offer("en", "ta").unwrap().text
    };
    assert_eq!(
        failed(ryn_text::text!(
            "core-download-stopped",
            reason = ryn_text::text!("core-download-unreachable")
        )),
        ryn_text::text_in!(
            "ta",
            "core-download-stopped",
            reason = ryn_text::text_in!("ta", "core-download-unreachable")
        )
    );
    assert_eq!(
        failed(ryn_text::text!("core-script-font-gone").to_owned()),
        ryn_text::text_in!("ta", "core-script-font-gone")
    );
    assert_eq!(
        failed("Another text.".to_owned()),
        "Another text.",
        "a text of no message stays"
    );

    state.fonts[0] = font(Script::Tamil, true);
    let offer = state.offer("en", "ta").unwrap();
    assert_eq!(offer.step, OfferStep::Ready);
    assert_eq!(
        offer.main,
        Some(ryn_text::text_in!("ta", "languages-offer-restart", language = "தமிழ்").as_str())
    );

    let mut closed = self::state(&["ta-IN"], None);
    closed.close_offer("ta");
    assert!(closed.offer("en", "ta").is_none());
}

#[test]
fn a_fault_of_the_computer_shows_in_the_language_of_the_offer() {
    let mut state = state(&["ta-IN"], None);
    for fault in ryn_api::fault::Fault::ALL {
        state.fonts[0].download = DictionaryState::Failed {
            message: fault.message(),
        };
        let shown = state.offer("en", "ta").unwrap().text;
        let tamil = shown.chars().any(|c| Script::Tamil.has_char(c));
        assert!(tamil, "{fault:?}: {shown}");
    }
    state.fonts[0].download = DictionaryState::Failed {
        message: ryn_api::fault::Fault::DiskFull.message(),
    };
    assert_eq!(
        state.offer("en", "ta").unwrap().text,
        ryn_text::text_in!("ta", "fault-disk-full")
    );
}

#[test]
fn the_reader_offers_a_font_once_for_a_book_in_a_script_without_one() {
    let mut state = state(&["ja-JP"], None);
    let offer = state.reader_offer(Some("ja-JP"), false).unwrap();
    assert_eq!(
        offer.text,
        "This book is in Japanese. Download the Japanese font (9.4 MB) to read it."
    );
    assert!(
        state.reader_offer(Some("ja"), true).is_none(),
        "the book has a font"
    );
    assert!(state.reader_offer(Some("de"), false).is_none());
    assert!(state.reader_offer(None, false).is_none());
    assert!(state.offer("en", "ja").is_some());
    state.close_reader_offer(Script::Japanese);
    assert!(state.reader_offer(Some("ja"), false).is_none());
    assert!(state.offer("en", "ja").is_none(), "the window asks no more");
    state.system_fonts = vec![(Script::Korean, Some("Malgun Gothic".to_owned()))];
    assert!(state.reader_offer(Some("ko"), false).is_none());

    let mut window = self::state(&["ja-JP"], None);
    window.close_offer("ja");
    assert!(window.reader_offer(Some("ja"), false).is_none());
    assert!(window.reader_offer(Some("ko"), false).is_some());
}

#[test]
fn the_reader_gives_the_reason_of_a_failed_download_until_not_now() {
    let mut state = state(&["en-US"], None);
    let offer = state.reader_offer(Some("ja"), false).unwrap();
    assert_eq!(offer.failed, None);
    let reason = "The download stopped: this computer could not reach the server.";
    state.fonts[1].download = DictionaryState::Failed {
        message: reason.to_owned(),
    };
    let failed = state.reader_offer(Some("ja"), false).unwrap();
    assert_eq!(failed.failed.as_deref(), Some(reason));
    assert_eq!(failed.text, offer.text);
    state.close_reader_offer(Script::Japanese);
    assert_eq!(state.reader_offer(Some("ja"), false), None);
}

#[test]
fn the_script_of_a_book_follows_its_language_tag() {
    assert_eq!(script_of_book("ja"), Some(Script::Japanese));
    assert_eq!(script_of_book("jpn"), Some(Script::Japanese));
    assert_eq!(script_of_book("zh-TW"), Some(Script::TraditionalChinese));
    assert_eq!(script_of_book("zh-Hant"), Some(Script::TraditionalChinese));
    assert_eq!(
        script_of_book("zh-Hans-HK"),
        Some(Script::SimplifiedChinese)
    );
    assert_eq!(script_of_book("zh"), Some(Script::SimplifiedChinese));
    assert_eq!(script_of_book("zh_CN"), Some(Script::SimplifiedChinese));
    assert_eq!(script_of_book("ko-KR"), Some(Script::Korean));
    assert_eq!(script_of_book("ta"), Some(Script::Tamil));
    assert_eq!(script_of_book("en"), None);
}

#[test]
fn the_fallbacks_put_the_script_of_the_app_first() {
    let mut state = state(&["en-US"], None);
    state.system_fonts = vec![
        (Script::Japanese, Some("Hiragino Sans".to_owned())),
        (Script::SimplifiedChinese, Some("PingFang SC".to_owned())),
    ];
    state.fonts[4] = font(Script::Korean, true);
    let names = |script: Script| match script {
        Script::Tamil => "Readwyn Names Tamil",
        Script::Japanese => "Readwyn Names Japanese",
        Script::SimplifiedChinese => "Readwyn Names Simplified Chinese",
        Script::TraditionalChinese => "Readwyn Names Traditional Chinese",
        Script::Korean => "Readwyn Names Korean",
    };
    let english = state.fallbacks("en", false, names);
    assert_eq!(
        english,
        [
            "Hiragino Sans",
            "PingFang SC",
            "Noto Sans Korean",
            "Readwyn Names Tamil",
            "Readwyn Names Japanese",
            "Readwyn Names Simplified Chinese",
            "Readwyn Names Traditional Chinese",
            "Readwyn Names Korean",
        ]
    );
    let chinese = state.fallbacks("zh-Hans", false, names);
    assert_eq!(&chinese[..2], &["PingFang SC", "Hiragino Sans"]);
    let serif = state.fallbacks("ko", true, names);
    assert_eq!(serif[0], "Noto Serif Korean");
}

#[test]
fn a_stale_load_changes_nothing() {
    let mut state = LanguagesState::default();
    let old = state.load();
    let new = state.load();
    let reply = |chosen: &str| {
        (
            LanguageSetting {
                chosen: Some(chosen.to_owned()),
                ..LanguageSetting::default()
            },
            Vec::new(),
        )
    };
    state.apply_load(old, reply("de"));
    assert!(state.setting.is_none());
    state.apply_load(new, reply("fr"));
    assert_eq!(state.setting.unwrap().chosen.as_deref(), Some("fr"));
}
