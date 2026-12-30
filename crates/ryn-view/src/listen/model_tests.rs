use ryn_api::{
    DictionaryState, SpeakLanguage, SpeakSettings, VoiceCredit, VoiceOption, VoicePack,
    VoiceQuality,
};

use super::*;

fn voice(
    id: &str,
    name: &str,
    accent: &str,
    quality: VoiceQuality,
    pack: &str,
    ready: bool,
) -> VoiceOption {
    VoiceOption {
        id: id.to_owned(),
        name: name.to_owned(),
        tag: "en-US".to_owned(),
        accent: accent.to_owned(),
        quality,
        pack: pack.to_owned(),
        ready,
        prepares_ahead: false,
        min_words: 0,
    }
}

fn heart() -> VoiceOption {
    voice(
        "natural-heart",
        "Heart",
        "American",
        VoiceQuality::Natural,
        "natural",
        true,
    )
}

fn emma() -> VoiceOption {
    voice(
        "natural-emma",
        "Emma",
        "British",
        VoiceQuality::Natural,
        "natural",
        true,
    )
}

fn pack(id: &str, quality: VoiceQuality, size: u64, state: DictionaryState) -> VoicePack {
    VoicePack {
        id: id.to_owned(),
        quality,
        languages: vec!["en".into(), "fr".into(), "es".into(), "pt".into()],
        size,
        state,
        kept: 0,
    }
}

fn english(ready: bool) -> SpeakLanguage {
    let heart = voice(
        "natural-heart",
        "Heart",
        "American",
        VoiceQuality::Natural,
        "natural",
        ready,
    );
    SpeakLanguage {
        language: "en".into(),
        voice: ready.then(|| heart.clone()),
        chosen: false,
        voices: vec![
            heart,
            voice(
                "natural-fable",
                "Fable",
                "British",
                VoiceQuality::Natural,
                "natural",
                ready,
            ),
            voice(
                "standard-joe",
                "Joe",
                "American",
                VoiceQuality::Standard,
                "standard-joe",
                false,
            ),
            voice(
                "standard-norman",
                "Norman",
                "American",
                VoiceQuality::Standard,
                "standard-norman",
                false,
            ),
        ],
        offer: (!ready).then(|| {
            pack(
                "natural",
                VoiceQuality::Natural,
                91_781_722,
                DictionaryState::NotDownloaded,
            )
        }),
    }
}

#[test]
fn a_language_with_a_voice_shows_it_with_change() {
    let rows = speak_rows(&SpeakSettings {
        languages: vec![english(true)],
        ..SpeakSettings::default()
    });
    assert_eq!(rows[0].name, "English");
    assert_eq!(rows[0].line, DownloadLine::Plain("Heart · Natural".into()));
    assert_eq!(rows[0].action, RowAction::Change);
    assert_eq!(rows[0].sample.as_deref(), Some("natural-heart"));
}

#[test]
fn a_language_without_a_voice_offers_its_download() {
    let mut german = english(false);
    german.language = "de".into();
    german.voices[0].pack = "natural-de".into();
    german.offer = Some(pack(
        "natural-de",
        VoiceQuality::Natural,
        210_000_000,
        DictionaryState::NotDownloaded,
    ));
    let rows = speak_rows(&SpeakSettings {
        languages: vec![german.clone()],
        ..SpeakSettings::default()
    });
    assert_eq!(rows[0].name, "German");
    assert_eq!(rows[0].line, DownloadLine::Plain("Natural · 210 MB".into()));
    assert_eq!(
        rows[0].action,
        RowAction::Download("natural-de".into(), "Download")
    );
    assert_eq!(rows[0].sample.as_deref(), Some("natural-heart"));

    german.offer = Some(pack(
        "natural-de",
        VoiceQuality::Natural,
        210_000_000,
        DictionaryState::Downloading {
            done: 80_000_000,
            total: Some(210_000_000),
            seconds_left: Some(130),
        },
    ));
    let rows = speak_rows(&SpeakSettings {
        languages: vec![german.clone()],
        ..SpeakSettings::default()
    });
    assert_eq!(
        rows[0].line,
        DownloadLine::Progress(0.38, "Natural · 80 of 210 MB · about 2 min left".into())
    );
    assert_eq!(rows[0].action, RowAction::Stop("natural-de".into()));
    assert_eq!(rows[0].sample, None);

    german.offer = Some(pack(
        "natural-de",
        VoiceQuality::Natural,
        1,
        DictionaryState::Failed {
            message: "The download stopped: the connection was lost.".into(),
        },
    ));
    let rows = speak_rows(&SpeakSettings {
        languages: vec![german],
        ..SpeakSettings::default()
    });
    assert_eq!(
        rows[0].line,
        DownloadLine::Error("The download stopped: the connection was lost.".into())
    );
    assert_eq!(
        rows[0].action,
        RowAction::Download("natural-de".into(), "Try again")
    );
}

#[test]
fn every_row_with_voices_opens_the_voice_picker() {
    let mut german = english(false);
    german.language = "de".into();
    let states = [
        DictionaryState::NotDownloaded,
        DictionaryState::Downloading {
            done: 1,
            total: Some(2),
            seconds_left: None,
        },
        DictionaryState::Finishing { done: 1, total: 2 },
        DictionaryState::Failed {
            message: "The download stopped.".into(),
        },
    ];
    for state in states {
        german.offer = Some(pack("natural", VoiceQuality::Natural, 2, state.clone()));
        let rows = speak_rows(&SpeakSettings {
            languages: vec![german.clone()],
            ..SpeakSettings::default()
        });
        assert!(rows[0].voices, "{state:?}");
    }

    let japanese = SpeakLanguage {
        language: "ja".into(),
        voice: None,
        chosen: false,
        voices: Vec::new(),
        offer: None,
    };
    let rows = speak_rows(&SpeakSettings {
        languages: vec![english(true), japanese],
        ..SpeakSettings::default()
    });
    assert_eq!(rows[0].action, RowAction::Change);
    assert!(!rows[0].voices);
    assert!(!rows[1].voices);
}

#[test]
fn a_language_without_voices_says_so() {
    let rows = speak_rows(&SpeakSettings {
        languages: vec![SpeakLanguage {
            language: "ja".into(),
            voice: None,
            chosen: false,
            voices: Vec::new(),
            offer: None,
        }],
        ..SpeakSettings::default()
    });
    assert_eq!(
        rows[0].line,
        DownloadLine::Plain("No voices for Japanese yet.".into())
    );
    assert_eq!(rows[0].action, RowAction::Nothing);
}

#[test]
fn a_credit_names_its_voices_and_links_its_licence() {
    let credit = VoiceCredit {
        voices: vec!["Cori".into(), "Alba".into()],
        source: "Hi-Fi TTS by Cori Samuel and others".into(),
        licence: "CC BY 4.0".into(),
        licence_url: "https://creativecommons.org/licenses/by/4.0/".into(),
    };
    let line = credit_line(&credit);
    assert_eq!(
        line.text,
        "Cori and Alba: Hi-Fi TTS by Cori Samuel and others, under "
    );
    assert_eq!(line.licence, "CC BY 4.0");
    assert_eq!(line.url, "https://creativecommons.org/licenses/by/4.0/");
    assert_eq!(line.end, ".");
    assert_eq!(and_list(&["A", "B", "C"]), "A, B and C");
}

#[test]
fn the_picker_groups_natural_then_standard_with_their_states() {
    let mut row = english(true);
    row.voices[3] = VoiceOption {
        prepares_ahead: false,
        min_words: 0,
        ..row.voices[3].clone()
    };
    row.voices[1].prepares_ahead = true;
    let packs = vec![
        pack(
            "natural",
            VoiceQuality::Natural,
            91_781_722,
            DictionaryState::Ready,
        ),
        pack(
            "standard-joe",
            VoiceQuality::Standard,
            63_221_984,
            DictionaryState::NotDownloaded,
        ),
        pack(
            "standard-norman",
            VoiceQuality::Standard,
            63_000_000,
            DictionaryState::Downloading {
                done: 20_000_000,
                total: Some(63_000_000),
                seconds_left: Some(30),
            },
        ),
    ];
    let groups = picker_groups(&row, &packs, "mac");
    assert_eq!(groups.len(), 2);
    let natural = &groups[0];
    assert_eq!(natural.title, "Natural");
    assert_eq!(
        natural.note,
        "92 MB · also adds French, Spanish and Portuguese"
    );
    assert_eq!(natural.action, RowAction::Remove("natural".into()));
    assert!(natural.rows[0].checked);
    assert_eq!(
        natural.rows[1].line,
        Some(DownloadLine::Plain(
            "Slower on this Mac: can pause while it prepares".into()
        ))
    );
    let standard = &groups[1];
    assert_eq!(standard.title, "Standard");
    assert_eq!(standard.note, "63 MB for each voice");
    assert_eq!(
        standard.rows[0].action,
        RowAction::Download("standard-joe".into(), "Download")
    );
    assert_eq!(standard.rows[0].size.as_deref(), Some("63 MB"));
    assert_eq!(
        standard.rows[1].action,
        RowAction::Stop("standard-norman".into())
    );
    assert!(matches!(
        standard.rows[1].line,
        Some(DownloadLine::Progress(..))
    ));
    assert!(!standard.rows[0].choosable);
    assert!(natural.rows[1].choosable);
    assert_eq!(picker_title("en"), "English voices");
    assert_eq!(
        picker_note("en"),
        "English books use the voice with the check. A book can have its own voice in Edit details."
    );
}

#[test]
fn a_group_of_the_picker_says_its_voices_and_its_download() {
    let row = english(true);
    let packs = vec![
        pack(
            "natural",
            VoiceQuality::Natural,
            91_781_722,
            DictionaryState::Ready,
        ),
        pack(
            "standard-joe",
            VoiceQuality::Standard,
            63_221_984,
            DictionaryState::NotDownloaded,
        ),
    ];
    let groups = picker_groups(&row, &packs, "mac");
    assert_eq!(groups[0].spoken, "Natural voices: ready");
    assert_eq!(
        groups[0].note, "92 MB · also adds French, Spanish and Portuguese",
        "the drawn note stays"
    );
    assert_eq!(groups[1].spoken, "Standard voices: 63 MB for each voice");
    let mut packs = packs;
    packs[0].state = DictionaryState::NotDownloaded;
    let groups = picker_groups(&english(false), &packs, "mac");
    assert_eq!(
        groups[0].spoken,
        "Natural voices: one download of 92 MB that also adds French, Spanish and Portuguese"
    );
}

#[test]
fn the_player_bar_says_the_time_left_and_the_speed() {
    for (seconds, left) in [
        (Some(59), Some("Under 1 min left in chapter")),
        (Some(60), Some("1 min left in chapter")),
        (Some(14 * 60 + 20), Some("14 min left in chapter")),
        (Some(3599), Some("59 min left in chapter")),
        (Some(3600), Some("1 h 0 min left in chapter")),
        (Some(9 * 3600 + 5 * 60), Some("9 h 5 min left in chapter")),
        (None, None),
    ] {
        assert_eq!(chapter_left(seconds).as_deref(), left, "{seconds:?}");
    }
    assert_eq!(speed_label(1.0), "1×");
    assert_eq!(speed_label(0.75), "0.75×");
    assert_eq!(speed_label(1.5), "1.5×");
}

#[test]
fn the_offer_names_the_quality_the_language_and_the_size() {
    let offer = pack(
        "natural",
        VoiceQuality::Natural,
        91_781_722,
        DictionaryState::NotDownloaded,
    );
    assert_eq!(
        offer_title("en", &offer),
        "Listen with a natural English voice?"
    );
    assert_eq!(offer_size(&offer), "92 MB");
    assert_eq!(
        offer_note("en", &offer, "mac"),
        "It reads on this Mac with no network, and adds French, Spanish and Portuguese."
    );
    assert_eq!(
        offer_note("en", &offer, "linux"),
        "It reads on this computer with no network, and adds French, Spanish and Portuguese."
    );
    assert_eq!(
        offer_note("en", &offer, "windows"),
        "It reads on this computer with no network, and adds French, Spanish and Portuguese."
    );
    assert_eq!(
        downloading_title("en", &offer),
        "Downloading a natural English voice"
    );
}

#[test]
fn the_audiobook_line_follows_its_state() {
    use ryn_api::AudiobookState;
    assert_eq!(
        audiobook_line(&AudiobookState::Creating {
            percent: 34,
            seconds_left: None,
            voice_id: String::new(),
            voice: None,
            automatic: false
        }),
        Some(("Creating audiobook · 34%".into(), Some(0.34)))
    );
    assert_eq!(
        audiobook_line(&AudiobookState::Ready {
            bytes: 290_000_000,
            voice: "Heart".into(),
            voice_id: "natural-heart".into(),
            book_voice: None,
            automatic: false
        }),
        Some(("Audiobook ready · 290 MB".into(), None))
    );
    assert_eq!(
        audiobook_line(&AudiobookState::None {
            voice: None,
            voices: Vec::new(),
            automatic: false,
            kept: None,
        }),
        None
    );
    assert_eq!(
        audiobook_line(&AudiobookState::Failed {
            message: "The disk is full.".into(),
            voice: None,
            voices: Vec::new(),
            automatic: false,
            kept: None,
        }),
        Some(("The audiobook was not made. The disk is full.".into(), None))
    );
}

#[test]
fn the_removal_of_an_audiobook_says_what_leaves_this_computer() {
    assert_eq!(
        audiobook_remove_alert("Middlemarch", 290_000_000, "mac"),
        (
            "Remove the audiobook of “Middlemarch”?".to_owned(),
            "Its 290 MB leave this Mac. You can create it again.".to_owned()
        )
    );
    assert_eq!(
        audiobook_remove_alert("Middlemarch", 290_000_000, "linux").1,
        "Its 290 MB leave this computer. You can create it again."
    );
    assert_eq!(
        audiobook_remove_alert("Middlemarch", 290_000_000, "windows").1,
        "Its 290 MB leave this computer. You can create it again."
    );
}

#[test]
fn the_languages_of_speak_come_by_their_number_of_books() {
    use ryn_api::FacetValue;
    let value = |value: &str, count| FacetValue {
        value: value.into(),
        count,
    };
    let libraries = vec![
        vec![value("deu", 1), value("eng", 2)],
        vec![value("eng", 40), value("spa", 3)],
    ];
    assert_eq!(languages_by_books(libraries), ["eng", "spa", "deu"]);
}

#[test]
fn the_standard_note_gives_the_range_of_the_sizes() {
    for (joe, norman, note) in [
        (63_221_984, 63_536_875, "63–64 MB for each voice"),
        (63_536_875, 63_221_984, "63–64 MB for each voice"),
        (63_221_984, 1_100_000_000, "63 MB–1.1 GB for each voice"),
    ] {
        let voice = |id, size| {
            pack(
                id,
                VoiceQuality::Standard,
                size,
                DictionaryState::NotDownloaded,
            )
        };
        let packs = [voice("standard-joe", joe), voice("standard-norman", norman)];
        let groups = picker_groups(&english(true), &packs, "mac");
        let standard = groups.iter().find(|g| g.title == "Standard");
        assert_eq!(standard.expect("standard").note, note);
    }
}

#[test]
fn the_offer_is_the_voice_that_is_ready_then_the_one_that_downloads_then_the_offered_one() {
    let downloads = DictionaryState::Downloading {
        done: 1,
        total: None,
        seconds_left: None,
    };
    let offer = |states: [(&str, &str, DictionaryState); 3]| {
        let packs = states.map(|(id, language, state)| VoicePack {
            languages: vec![language.into()],
            ..pack(id, VoiceQuality::Standard, 1, state)
        });
        let settings = SpeakSettings {
            packs: packs.to_vec(),
            ..SpeakSettings::default()
        };
        offer_pack(settings, "en", "offered").map(|pack| pack.id)
    };
    let not = DictionaryState::NotDownloaded;
    let ready = DictionaryState::Ready;
    for (joe, cori, chosen) in [
        (("en", not.clone()), ("en", not.clone()), "offered"),
        (("en", downloads.clone()), ("en", not.clone()), "joe"),
        (("en", downloads.clone()), ("en", ready.clone()), "cori"),
        (("fr", ready), ("fr", downloads), "offered"),
    ] {
        let states = [
            ("joe", joe.0, joe.1),
            ("cori", cori.0, cori.1),
            ("offered", "en", not.clone()),
        ];
        assert_eq!(offer(states.clone()).as_deref(), Some(chosen), "{states:?}");
    }
}

#[test]
fn another_language_offers_each_language_of_a_download_that_has_no_row() {
    let mut natural = pack("natural", VoiceQuality::Natural, 1, DictionaryState::Ready);
    natural.languages = vec!["en".into(), "es".into(), "fr".into()];
    let mut czech = pack(
        "standard-jirka",
        VoiceQuality::Standard,
        1,
        DictionaryState::NotDownloaded,
    );
    czech.languages = vec!["cs".into()];
    let mut chinese = pack(
        "standard-chaowen",
        VoiceQuality::Standard,
        1,
        DictionaryState::NotDownloaded,
    );
    chinese.languages = vec!["zh".into()];
    let settings = SpeakSettings {
        languages: vec![english(true)],
        packs: vec![natural, czech, chinese],
        credits: Vec::new(),
    };
    assert_eq!(other_languages(&settings), ["zh", "cs", "fr", "es"]);
}

#[test]
fn create_audiobook_has_an_ellipsis_only_when_it_asks_for_the_voice() {
    let cori = voice(
        "standard-cori",
        "Cori",
        "British",
        VoiceQuality::Standard,
        "standard-cori",
        true,
    );
    let one = AudiobookState::None {
        voice: Some(heart()),
        voices: vec![heart()],
        automatic: false,
        kept: None,
    };
    assert_eq!(create_audiobook_label(&one, true), "Create audiobook");
    let two = AudiobookState::None {
        voice: Some(heart()),
        voices: vec![heart(), cori],
        automatic: false,
        kept: None,
    };
    assert_eq!(create_audiobook_label(&two, true), "Create audiobook…");
    assert_eq!(create_audiobook_label(&two, false), "Create audiobook");
    assert_eq!(
        create_audiobook_label(
            &AudiobookState::Creating {
                percent: 3,
                seconds_left: None,
                voice_id: String::new(),
                voice: None,
                automatic: false
            },
            true
        ),
        "Create audiobook"
    );
}

#[test]
fn the_voice_chip_names_the_voice_or_the_narration_of_the_book() {
    let mut state = ryn_api::ListenState {
        voice: Some(heart()),
        ..ryn_api::ListenState::default()
    };
    assert_eq!(chip_label(&state), "Heart · Natural");
    state.narration = true;
    assert_eq!(chip_label(&state), "Narration", "a voice of the book waits");
    state.voice = None;
    assert_eq!(chip_label(&state), "Narration");
}

#[test]
fn a_screen_reader_hears_that_the_voice_is_only_the_automatic_one() {
    for (automatic, spoken) in [
        (true, "Emma, British, Natural (Automatic)"),
        (false, "Emma, British, Natural"),
    ] {
        assert_eq!(spoken_voice_choice(&emma(), automatic), spoken);
        assert_eq!(
            spoken_create_audiobook_line(Some(&emma()), automatic),
            format!("voice: {spoken}")
        );
        let mut state = ryn_api::ListenState {
            voice: Some(emma()),
            automatic,
            ..ryn_api::ListenState::default()
        };
        assert_eq!(spoken_chip_label(&state), spoken);
        assert_eq!(
            spoken_voice_of(&state),
            "Emma, British, Natural",
            "the start of listening does not say Automatic"
        );
        state.narration = true;
        assert_eq!(spoken_chip_label(&state), "Narration");
        assert_eq!(spoken_voice_of(&state), "Narration");
    }
}

#[test]
fn create_audiobook_says_its_voice_or_the_missing_step() {
    assert_eq!(
        create_audiobook_line(Some(&emma())),
        "Read by Emma · Natural"
    );
    let missing = "First download a voice in Settings";
    assert_eq!(create_audiobook_line(None), missing);
    assert_eq!(spoken_create_audiobook_line(None, true), missing);
}

#[test]
fn a_screen_reader_hears_the_start_and_the_end_of_an_audiobook() {
    use ryn_api::AudiobookState;
    let creating = spoken_audiobook(&AudiobookState::Creating {
        percent: 34,
        seconds_left: None,
        voice_id: String::new(),
        voice: None,
        automatic: false,
    });
    assert_eq!(creating.as_deref(), Some("Creating the audiobook"));
    assert_eq!(
        spoken_audiobook(&AudiobookState::Creating {
            percent: 88,
            seconds_left: None,
            voice_id: String::new(),
            voice: None,
            automatic: false
        }),
        creating,
        "the status stays while the percent changes"
    );
    assert_eq!(
        spoken_audiobook(&AudiobookState::Ready {
            bytes: 290_000_000,
            voice: "Heart".into(),
            voice_id: "natural-heart".into(),
            book_voice: None,
            automatic: false
        })
        .as_deref(),
        Some(
            "The audiobook of the whole book is ready: 290 MB. The button Listen in the \
             reader plays it."
        )
    );
}

#[test]
fn a_voice_that_prepares_ahead_says_that_it_can_pause() {
    assert_eq!(
        prepares_ahead("mac"),
        "Slower on this Mac: can pause while it prepares"
    );
    assert_eq!(
        prepares_ahead("linux"),
        "Slower on this computer: can pause while it prepares"
    );
    assert_eq!(
        prepares_ahead("windows"),
        "Slower on this computer: can pause while it prepares"
    );
}

#[test]
fn the_slot_of_the_time_left_says_that_the_voice_prepares() {
    use ryn_api::{ListenState, ListenStatus};
    let state = |status| ListenState {
        status,
        chapter_seconds_left: Some(14 * 60 + 20),
        ..ListenState::default()
    };
    assert_eq!(
        player_left(&state(ListenStatus::Playing)).as_deref(),
        Some("14 min left in chapter")
    );
    assert_eq!(
        player_left(&state(ListenStatus::Paused)).as_deref(),
        Some("14 min left in chapter")
    );
    assert_eq!(
        player_left(&state(ListenStatus::Preparing)).as_deref(),
        Some("Preparing the voice…")
    );
    assert_eq!(
        player_left(&state(ListenStatus::Ended)).as_deref(),
        Some("The end of the book")
    );
    assert_eq!(
        player_left(&state(ListenStatus::Failed("No sound.".into()))).as_deref(),
        Some("No sound.")
    );
}

#[test]
fn creating_an_audiobook_says_that_it_starts_then_the_time_left() {
    use ryn_api::AudiobookState;
    let creating = |percent, seconds_left| AudiobookState::Creating {
        percent,
        seconds_left,
        voice_id: String::new(),
        voice: None,
        automatic: false,
    };
    assert_eq!(
        audiobook_detail(&creating(0, None)).as_deref(),
        Some("Starting…")
    );
    assert_eq!(audiobook_detail(&creating(34, None)), None);
    assert_eq!(
        audiobook_detail(&creating(0, Some(6 * 3600 + 12 * 60))).as_deref(),
        Some("About 6 h left")
    );
    assert_eq!(
        audiobook_detail(&creating(0, Some(3600))).as_deref(),
        Some("About 1 h left")
    );
    assert_eq!(
        audiobook_detail(&creating(34, Some(12 * 60 + 5))).as_deref(),
        Some("About 13 min left")
    );
    assert_eq!(
        audiobook_detail(&creating(99, Some(20))).as_deref(),
        Some("About 1 min left")
    );
}

#[test]
fn a_ready_audiobook_says_that_it_plays_only_in_readwyn() {
    use ryn_api::AudiobookState;
    let ready = AudiobookState::Ready {
        bytes: 290_000_000,
        voice: "Heart".into(),
        voice_id: "natural-heart".into(),
        book_voice: None,
        automatic: false,
    };
    assert_eq!(
        audiobook_detail(&ready).as_deref(),
        Some("It plays only in Readwyn, not in other apps.")
    );
    let note = voice_sheet_note(None);
    assert!(note.contains("The audiobook plays only in Readwyn."));
}

#[test]
fn the_sheet_of_the_voice_says_that_another_voice_removes_the_kept_audio() {
    let note = voice_sheet_note(Some((12, "Heart")));
    assert!(note.starts_with(&voice_sheet_note(None)), "{note}");
    assert!(
        note.ends_with(
            " Another voice starts the audiobook again, and the 12% made in Heart goes."
        ),
        "{note}"
    );
}

#[test]
fn a_stopped_audiobook_says_what_stays_and_continues() {
    use ryn_api::AudiobookState;
    let stopped = |kept| AudiobookState::None {
        voice: None,
        voices: Vec::new(),
        automatic: false,
        kept,
    };
    assert_eq!(
        audiobook_line(&stopped(Some(12))),
        Some(("Audiobook stopped at 12%".into(), None))
    );
    assert_eq!(
        audiobook_line(&stopped(Some(0))),
        Some(("Audiobook stopped near the start".into(), None))
    );
    assert_eq!(audiobook_line(&stopped(None)), None);
    assert_eq!(
        audiobook_detail(&stopped(Some(12))).as_deref(),
        Some("The audio so far is kept.")
    );
    assert_eq!(audiobook_detail(&stopped(None)), None);
}
