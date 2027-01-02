use ryn_api::{BookId, LibraryId, VoiceQuality};

use super::*;

fn book() -> ReaderBook {
    ReaderBook {
        opened_from_device: None,
        book: BookId(7),
        title: "Piranesi".into(),
        chapters: vec!["a.xhtml".into(), "b.xhtml".into()],
        chapter_lengths: vec![100, 200],
        toc: Vec::new(),
        position: None,
        language: Some("eng".into()),
        bookmarks: Vec::new(),
    }
}

fn heart() -> VoiceOption {
    VoiceOption {
        id: "natural-heart".into(),
        name: "Heart".into(),
        tag: "en-US".into(),
        accent: "American".into(),
        quality: VoiceQuality::Natural,
        pack: "natural".into(),
        ready: true,
        prepares_ahead: false,
        min_words: 0,
    }
}

fn playing(chapter: u32, start: u32, end: u32) -> ListenState {
    ListenState {
        status: ListenStatus::Playing,
        chapter,
        start,
        end,
        ..ListenState::default()
    }
}

fn pack(state: DictionaryState) -> VoicePack {
    VoicePack {
        id: "natural".into(),
        quality: VoiceQuality::Natural,
        languages: vec!["en".into()],
        size: 92_000_000,
        state,
        kept: 0,
    }
}

#[test]
fn the_request_starts_at_the_place_of_the_spread() {
    let source = Source::Library(LibraryId("lib".into()));
    let r = request(&book(), &source, 1, 42, false);
    assert_eq!(r.from.chapter, "b.xhtml");
    assert_eq!(r.from.offset, 42);
    assert!(!r.word);
    assert!(request(&book(), &source, 1, 42, true).word);
    assert_eq!(r.language.as_deref(), Some("eng"));
    assert!(matches!(
        r.source,
        ListenSource::Book {
            book: BookId(7),
            ..
        }
    ));
}

#[test]
fn the_page_follows_each_new_sentence_once() {
    let mut listen = ReaderListen::default();
    assert!(listen.begin_open());
    assert!(!listen.begin_open());
    listen.apply_start(ListenStart::Started(heart()));
    assert!(listen.bar_shows() && listen.polls() && listen.plays());
    let first = listen.apply_state(playing(0, 10, 40));
    assert_eq!(
        first,
        Some(NewPlace {
            place: (0, 10..40),
            previous: None
        })
    );
    assert_eq!(listen.apply_state(playing(0, 10, 40)), None);
    assert_eq!(listen.spoken(), Some((0, 10..40)));
    assert_eq!(
        listen.apply_state(playing(0, 41, 80)),
        Some(NewPlace {
            place: (0, 41..80),
            previous: Some((0, 10..40))
        })
    );
    listen.restart_follow();
    assert_eq!(
        listen.apply_state(playing(0, 41, 80)).map(|n| n.previous),
        Some(None)
    );
}

#[test]
fn a_pause_keeps_the_sentence_and_off_closes_the_bar() {
    let mut listen = ReaderListen::default();
    listen.begin_open();
    listen.apply_start(ListenStart::Started(heart()));
    listen.apply_state(playing(1, 5, 9));
    let mut paused = playing(1, 5, 9);
    paused.status = ListenStatus::Paused;
    assert_eq!(listen.apply_state(paused), None);
    assert!(!listen.plays());
    assert_eq!(listen.spoken(), Some((1, 5..9)));
    listen.apply_state(ListenState::default());
    assert!(!listen.open);
    assert_eq!(listen.spoken(), None);
}

#[test]
fn without_a_voice_the_offer_shows_and_its_download_starts_listening() {
    let mut listen = ReaderListen::default();
    listen.begin_open();
    listen.apply_start(ListenStart::NoVoice {
        language: "en".into(),
        offer: Some(pack(DictionaryState::NotDownloaded)),
    });
    assert!(!listen.bar_shows());
    assert!(!listen.polls());
    assert!(
        !listen.apply_offer_pack(Some(pack(DictionaryState::Downloading {
            done: 1,
            total: Some(2),
            seconds_left: None,
        })))
    );
    assert!(listen.polls());
    assert!(listen.apply_offer_pack(Some(pack(DictionaryState::Ready))));
    listen.apply_start(ListenStart::Started(heart()));
    assert_eq!(listen.offer, None);
    assert!(listen.bar_shows());
}

#[test]
fn a_language_without_voices_says_so_until_the_user_closes_the_offer() {
    let mut none = ReaderListen::default();
    none.begin_open();
    none.apply_start(ListenStart::NoVoice {
        language: "ja".into(),
        offer: None,
    });
    assert_eq!(none.offer, Some(ListenOffer::NoVoices));
    none.close();
    assert!(!none.open && none.offer.is_none());
}

#[test]
fn the_page_follows_a_new_sentence_only_if_the_reader_stayed_with_the_voice() {
    let mut listen = ReaderListen::default();
    listen.begin_open();
    listen.apply_state(playing(1, 10, 40));
    assert!(!listen.user_moved() && !listen.is_answered());
    listen.answer();
    assert!(!listen.user_moved() && listen.is_answered());
    listen.page_moved();
    assert!(listen.user_moved(), "only a move of the user ends it");
    listen.apply_state(playing(1, 41, 80));
    assert!(listen.user_moved(), "the voice alone does not start it");
    listen.page_follows();
    assert!(!listen.user_moved());
    listen.page_moved();
    listen.restart_follow();
    assert!(!listen.user_moved(), "a new start of the voice");
}

#[test]
fn the_voice_reaches_a_page_that_holds_a_part_of_what_it_read() {
    let heard = |previous: Option<(u32, Range<u32>)>, place| NewPlace { place, previous };
    let on = |heard: &NewPlace, shown: Range<u32>| heard.read_some_of(&[(1, shown)]);
    let word = heard(Some((1, 10..14)), (1, 40..44));
    assert!(on(&word, 0..11), "the last word before");
    assert!(on(&word, 20..30), "a page that the voice read over");
    assert!(on(&word, 43..90), "the new word");
    assert!(!on(&word, 0..10) && !on(&word, 44..90));
    assert!(word.read_past((1, 20)));
    assert!(!word.read_past((1, 9)) && !word.read_past((1, 45)) && !word.read_past((2, 20)));
    let next_chapter = heard(Some((0, 90..94)), (1, 5..9));
    assert!(next_chapter.read_past((1, 0)), "the start of the chapter");
    assert!(
        next_chapter.read_past((0, 100)),
        "the end of the chapter before"
    );
    let back = heard(Some((1, 40..44)), (1, 10..14));
    assert!(on(&back, 12..30) && on(&back, 20..41));
    assert!(!on(&back, 20..30), "the voice read nothing between");
    let to = |heard: &NewPlace, shown: Range<u32>| heard.comes_to(&[(1, shown)]);
    assert!(to(&word, 44..90) && to(&word, 60..90));
    assert!(!to(&word, 20..90) && !to(&word, 0..20));
    assert!(!to(&back, 60..90), "the voice went back");
    let first = heard(None, (1, 40..44));
    assert!(!to(&first, 60..90), "the start of listening");
    assert!(on(&first, 43..90) && !on(&first, 0..40));
}

#[test]
fn the_picker_of_the_reader_shows_the_language_of_the_offer_or_of_the_voice_or_of_the_book() {
    let mut listen = ReaderListen::default();
    listen.apply_start(ListenStart::Narration);
    let without_language = ReaderBook {
        language: None,
        ..book()
    };
    let language = listening_language(&without_language);
    assert_eq!(listen.picker_language(&language), "en");
    assert_eq!(listen.picker_language("eng"), "en");
    assert_eq!(listen.picker_language("fr-CA"), "fr");
    listen.apply_start(ListenStart::Started(heart()));
    assert_eq!(listen.picker_language("fra"), "en");
    let mut offered = ReaderListen::default();
    offered.apply_start(ListenStart::NoVoice {
        language: "fr".into(),
        offer: None,
    });
    assert_eq!(offered.picker_language("eng"), "fr");
}

#[test]
fn the_highlight_is_the_word_that_plays() {
    let mut listen = ReaderListen::default();
    listen.begin_open();
    listen.apply_start(ListenStart::Started(heart()));
    let mut state = playing(2, 10, 40);
    state.word = Some(14..19);
    listen.apply_state(state.clone());
    assert_eq!(listen.spoken_word(), Some((2, 14..19)));
    listen.apply_state(playing(2, 10, 40));
    assert_eq!(listen.spoken_word(), None);
    listen.apply_state(state);
    listen.close();
    assert_eq!(listen.spoken_word(), None);
    assert!(listen.begin_open());
    assert_eq!(listen.spoken_word(), None, "the word of the last listening");
}

#[test]
fn the_page_follows_each_new_word_of_a_sentence() {
    let mut listen = ReaderListen::default();
    listen.begin_open();
    listen.apply_start(ListenStart::Started(heart()));
    let mut first = playing(2, 10, 400);
    first.word = Some(10..14);
    assert_eq!(
        listen.apply_state(first.clone()),
        Some(NewPlace {
            place: (2, 10..14),
            previous: None
        })
    );
    assert_eq!(listen.apply_state(first), None);
    let mut later = playing(2, 10, 400);
    later.word = Some(380..386);
    assert_eq!(
        listen.apply_state(later),
        Some(NewPlace {
            place: (2, 380..386),
            previous: Some((2, 10..14))
        })
    );
    assert_eq!(listen.spoken_place(), Some((2, 380..386)));
    listen.apply_state(playing(2, 401, 420));
    assert_eq!(listen.spoken_place(), Some((2, 401..420)));
}

#[test]
fn a_narration_starts_with_the_player_bar_and_no_voice() {
    let mut listen = ReaderListen::default();
    listen.begin_open();
    listen.apply_start(ListenStart::Narration);
    assert!(listen.bar_shows());
    assert!(listen.plays());
    assert!(listen.state.narration && listen.state.narrated);
    assert_eq!(listen.state.voice, None);
    assert_eq!(listen.state.status, ListenStatus::Preparing);
    assert_eq!(
        listen.picker_book("Piranesi").reads,
        Some(BookReads::Narration)
    );
}

#[test]
fn the_mark_of_a_narration_is_the_whole_part_and_the_page_follows_each_part() {
    let mut listen = ReaderListen::default();
    listen.begin_open();
    listen.apply_start(ListenStart::Narration);
    let part = |start: u32, end: u32| ListenState {
        word: Some(start..end),
        narration: true,
        narrated: true,
        ..playing(0, start, end)
    };
    let first = listen.apply_state(part(0, 19)).expect("a new place");
    assert_eq!(first.place, (0, 0..19));
    assert_eq!(listen.spoken_word(), Some((0, 0..19)));
    assert_eq!(listen.apply_state(part(0, 19)), None);
    let next = listen.apply_state(part(20, 88)).expect("the next part");
    assert_eq!(next.place, (0, 20..88));
    assert_eq!(next.previous, Some((0, 0..19)));
}

#[test]
fn the_start_of_listening_says_its_voice() {
    let bar = "The player bar is under the page: Tab reaches it after the page number.";
    let narration = ListenState {
        narration: true,
        ..playing(0, 0, 10)
    };
    let voice = ListenState {
        voice: Some(emma()),
        automatic: true,
        ..playing(0, 0, 10)
    };
    for (state, started) in [
        (narration, "Listening with Narration."),
        (voice, "Listening with Emma, British, Natural."),
        (ListenState::default(), "Listening."),
    ] {
        assert_eq!(spoken_start(&state), format!("{started} {bar}"));
    }
}

#[test]
fn a_new_chapter_of_the_voice_says_its_title() {
    let mut book = book();
    book.toc = vec![
        ryn_api::TocEntry {
            title: "The Harbour at Dusk".into(),
            depth: 0,
            chapter: 0,
            offset: 0,
        },
        ryn_api::TocEntry {
            title: "The Island Light".into(),
            depth: 0,
            chapter: 1,
            offset: 0,
        },
    ];
    let new = NewPlace {
        place: (1, 0..5),
        previous: Some((0, 90..99)),
    };
    assert_eq!(
        spoken_chapter(&book, &new).as_deref(),
        Some("Chapter: The Island Light")
    );
    let same = NewPlace {
        place: (1, 6..9),
        previous: Some((1, 0..5)),
    };
    assert_eq!(spoken_chapter(&book, &same), None);
    let start = NewPlace {
        place: (1, 0..5),
        previous: None,
    };
    assert_eq!(spoken_chapter(&book, &start), None);
}

#[test]
fn the_player_bar_says_its_chapter_and_the_time_left() {
    let mut book = book();
    book.toc = vec![
        ryn_api::TocEntry {
            title: "The Harbour at Dusk".into(),
            depth: 0,
            chapter: 0,
            offset: 0,
        },
        ryn_api::TocEntry {
            title: "The Island Light".into(),
            depth: 0,
            chapter: 1,
            offset: 0,
        },
    ];
    let state = playing(1, 10, 40);
    assert_eq!(
        spoken_player(&book, &state, Some("12 min left in chapter")),
        "Listening, The Island Light, 12 min left in chapter"
    );
    assert_eq!(
        spoken_player(&book, &state, None),
        "Listening, The Island Light"
    );
    let off = ListenState::default();
    assert_eq!(
        spoken_player(&book, &off, Some("The end of the book")),
        "Listening, The end of the book"
    );
    assert_eq!(spoken_player(&book, &off, None), "Listening");
}

#[test]
fn the_page_waits_for_the_voice_in_a_sentence_that_goes_on_into_the_spread() {
    assert!(waits_for_voice(&(80..85), &(80..140), &(100..300)));
    assert!(waits_for_voice(&(95..100), &(80..140), &(100..300)));
    assert!(!waits_for_voice(&(40..45), &(40..90), &(100..300)));
    assert!(!waits_for_voice(&(40..45), &(40..100), &(100..300)));
    assert!(!waits_for_voice(&(310..315), &(280..320), &(100..300)));
    assert!(!waits_for_voice(&(120..125), &(80..140), &(100..300)));
}

fn emma() -> VoiceOption {
    VoiceOption {
        id: "natural-emma".into(),
        name: "Emma".into(),
        tag: "en-GB".into(),
        accent: "British".into(),
        quality: VoiceQuality::Natural,
        pack: "natural".into(),
        ready: true,
        prepares_ahead: false,
        min_words: 0,
    }
}

#[test]
fn a_choice_of_the_voice_menu_names_the_new_voice_at_once() {
    let mut listen = ReaderListen {
        open: true,
        voices: vec![heart(), emma()],
        state: ListenState {
            voice: Some(heart()),
            automatic: true,
            ..playing(0, 0, 10)
        },
        ..ReaderListen::default()
    };
    let before = listen.poll_mark();
    assert!(before.is_some());
    listen.state.narration = true;
    assert!(listen.choose_voice("natural-emma", true));
    assert_eq!(
        listen.state.voice.as_ref().map(|v| v.id.as_str()),
        Some("natural-emma")
    );
    assert!(
        !listen.state.automatic,
        "the choice is the voice of the book"
    );
    assert_eq!(
        crate::listen::model::spoken_chip_label(&listen.state),
        "Emma, British, Natural"
    );
    let choice = listen.begin_call();
    assert!(!listen.poll_is_current(before));
    assert_eq!(listen.poll_mark(), None);
    assert!(!listen.poll_is_current(listen.poll_mark()));
    let state = ListenState {
        voice: Some(emma()),
        ..playing(0, 0, 10)
    };
    assert!(listen.end_call(choice));
    listen.apply_state(state);
    let after = listen.poll_mark();
    assert!(after.is_some());
    assert!(listen.poll_is_current(after));
    assert!(!listen.choose_voice("natural-george", true));
    assert!(listen.poll_is_current(after));
    assert!(listen.choose_voice("natural-heart", false));
    assert!(listen.state.automatic);
    let failed = listen.begin_call();
    listen.choice_failed(failed);
    assert!(listen.end_call(failed));
    assert_eq!(listen.voice, ListenVoice::OfBook, "the library has it");
    assert!(listen.poll_mark().is_some());
}

#[test]
fn a_choice_of_the_narration_shows_at_once() {
    let mut listen = ReaderListen {
        open: true,
        state: ListenState {
            voice: Some(heart()),
            ..playing(0, 0, 10)
        },
        ..ReaderListen::default()
    };
    let before = listen.poll_mark();
    listen.choose_narration();
    listen.begin_call();
    assert_eq!(crate::listen::model::chip_label(&listen.state), "Narration");
    assert!(
        !listen.poll_is_current(before),
        "a poll from before the choice gives the chip the old voice again"
    );
    assert_eq!(listen.poll_mark(), None);
    listen.close();
    assert!(
        listen.poll_mark().is_some(),
        "the next listening does not wait for the choice"
    );
}

#[test]
fn one_entry_of_the_contents_names_no_chapter() {
    let mut book = book();
    book.toc = vec![ryn_api::TocEntry {
        title: "Start".into(),
        depth: 0,
        chapter: 0,
        offset: 0,
    }];
    let state = playing(0, 10, 40);
    assert_eq!(
        spoken_player(&book, &state, Some("9 h 5 min left in chapter")),
        "Listening, 9 h 5 min left in chapter"
    );
}

#[test]
fn listen_or_pause_starts_listening_while_the_bar_is_closed() {
    let mut listen = ReaderListen::default();
    assert_eq!(listen.play_pause(), PlayPause::Start);
    listen.begin_open();
    listen.apply_start(ListenStart::Started(heart()));
    assert_eq!(listen.play_pause(), PlayPause::Pause);
    let mut paused = playing(1, 5, 9);
    paused.status = ListenStatus::Paused;
    listen.apply_state(paused);
    assert_eq!(listen.play_pause(), PlayPause::Resume);

    let mut offered = ReaderListen::default();
    offered.begin_open();
    offered.apply_start(ListenStart::NoVoice {
        language: "en".into(),
        offer: Some(pack(DictionaryState::NotDownloaded)),
    });
    assert_eq!(offered.play_pause(), PlayPause::Nothing);
}

#[test]
fn listen_or_pause_starts_listening_again_after_an_error_and_after_the_end_of_the_book() {
    for stopped in [
        ListenStatus::Failed("The chapter could not be read.".into()),
        ListenStatus::Ended,
    ] {
        let mut listen = ReaderListen::default();
        listen.begin_open();
        listen.apply_start(ListenStart::Started(heart()));
        let mut state = playing(1, 5, 9);
        state.status = stopped.clone();
        listen.apply_state(state);
        assert_eq!(listen.play_pause(), PlayPause::Start, "{stopped:?}");
    }
}

#[test]
fn the_voice_menu_says_that_the_audiobook_plays_only_in_its_voice() {
    let mut listen = ReaderListen::default();
    assert_eq!(listen.audiobook_note(), None);
    listen.book_voices.audiobook = Some("Heart".into());
    assert_eq!(
        listen.audiobook_note().as_deref(),
        Some("The audiobook plays only in Heart. Another voice reads without it.")
    );
}

#[test]
fn only_the_reply_of_the_last_seek_moves_the_page() {
    let mut listen = ReaderListen::default();
    listen.begin_open();
    listen.apply_start(ListenStart::Started(heart()));
    listen.apply_state(playing(0, 10, 40));
    let first = listen.begin_call();
    assert_eq!(listen.poll_mark(), None);
    let last = listen.begin_call();
    assert!(!listen.end_call(first), "the state of an older place");
    assert_eq!(listen.poll_mark(), None);
    listen.end_seek(last);
    assert!(listen.end_call(last));
    assert_eq!(
        listen.apply_state(playing(2, 0, 9)),
        Some(NewPlace {
            place: (2, 0..9),
            previous: None
        })
    );
    assert!(listen.poll_mark().is_some());
    let failed = listen.begin_call();
    assert!(listen.end_call(failed));
    assert!(listen.poll_mark().is_some());
}

#[test]
fn the_voice_read_a_passage_without_word_times_only_when_the_narration_ends() {
    let passage = |status, start, end| ListenState {
        status,
        word: Some(start..end),
        passage: true,
        ..playing(3, start, end)
    };
    let mut listen = ReaderListen::default();
    listen.begin_open();
    let old = passage(ListenStatus::Ended, 40, 80);
    assert_eq!(listen.apply_state(old), None, "the narrator before");
    listen.apply_state(passage(ListenStatus::Playing, 40, 80));
    assert_eq!(listen.read_to(), None);
    listen.answer();
    for status in [ListenStatus::Paused, ListenStatus::Failed(String::new())] {
        assert_eq!(listen.apply_state(passage(status, 40, 80)), None);
        assert_eq!(listen.read_to(), None);
    }
    let end = listen.apply_state(passage(ListenStatus::Ended, 40, 80));
    assert_eq!(end.map(|new| new.place), Some((3, 79..80)));
    assert_eq!(listen.read_to(), Some(79));
    let again = passage(ListenStatus::Ended, 40, 80);
    assert_eq!(listen.apply_state(again), None);
    let mut word = playing(3, 0, 40);
    word.word = Some(4..9);
    listen.apply_state(word.clone());
    assert_eq!(listen.read_to(), Some(8), "a voice with word times");
    word.status = ListenStatus::Ended;
    assert_eq!(listen.apply_state(word), None, "it read its last word");
}

#[test]
fn a_close_ends_the_wait_for_a_page() {
    let mut listen = ReaderListen::default();
    listen.await_page();
    assert!(listen.awaits_page() && listen.polls());
    listen.close();
    assert!(!listen.awaits_page());
}

#[test]
fn a_failed_start_ends_only_the_status_of_its_own_wait() {
    let mut listen = ReaderListen::default();
    listen.await_page();
    let first = listen.begin_start();
    listen.close();
    listen.await_page();
    assert!(!listen.end_start(first));
    assert_eq!(listen.state.status, ListenStatus::Preparing);

    let second = listen.begin_start();
    assert!(listen.end_start(second));
    listen.start_failed();
    assert_eq!(listen.state.status, ListenStatus::Off);
    let refused = ListenState {
        listening: second.listening,
        ..ListenState::default()
    };
    listen.apply_state(refused);
    assert!(listen.open, "Play tries again");
    assert_eq!(listen.play_pause(), PlayPause::Start);
}

#[test]
fn the_wait_keeps_no_place_of_the_old_voice() {
    let mut listen = ReaderListen {
        state: ListenState {
            status: ListenStatus::Ended,
            speed: 1.5,
            ..playing(2, 10, 50)
        },
        ..ReaderListen::default()
    };
    let old = listen.begin_start();
    listen.await_page();
    assert!(!listen.end_start(old));
    let fresh = ListenState {
        status: ListenStatus::Preparing,
        speed: 1.5,
        ..ListenState::default()
    };
    assert_eq!(listen.state, fresh);
}

#[test]
fn a_state_of_another_listening_never_changes_the_player() {
    let of = |turn: ListenTurn, state| ListenState {
        listening: turn.listening,
        ..state
    };
    let mut listen = ReaderListen::default();
    listen.begin_open();
    let old = listen.begin_start();
    let mark = listen.poll_mark();
    assert_eq!(mark, None, "the start has no reply");
    let now = listen.begin_start();
    assert!(!listen.end_start(old));
    assert!(listen.end_start(now));
    listen.apply_start(ListenStart::Started(heart()));
    let started = listen.state.clone();
    for state in [ListenState::default(), playing(0, 10, 40)] {
        assert_eq!(listen.apply_state(of(old, state)), None);
        assert!(listen.open);
        assert_eq!(listen.state, started);
    }
    assert!(listen.apply_state(of(now, playing(0, 10, 40))).is_some());

    let before_the_close = listen.poll_mark();
    let pause = listen.begin_call();
    listen.close();
    assert!(!listen.poll_is_current(before_the_close));
    assert!(!listen.end_call(pause));
    assert!(listen.poll_mark().is_some(), "no call of the closed player");

    listen.begin_open();
    let mine = listen.begin_start();
    listen.end_start(mine);
    listen.apply_start(ListenStart::Started(heart()));
    listen.apply_state(of(ListenTurn::begin(), playing(0, 10, 40)));
    assert!(!listen.open, "another window has the voice");
}

#[test]
fn a_close_stops_only_the_voice_of_its_own_window() {
    type Show = fn(&mut ReaderListen) -> Option<ListenTurn>;
    let cases: [(&str, Show); 5] = [
        ("the offer of a voice", |listen| {
            let start = listen.begin_start();
            listen.end_start(start);
            listen.apply_start(ListenStart::NoVoice {
                language: "en".into(),
                offer: None,
            });
            None
        }),
        ("a refused start", |listen| {
            let start = listen.begin_start();
            listen.end_start(start);
            listen.start_failed();
            None
        }),
        ("the wait for a page", |listen| Some(listen.await_page())),
        ("a start without a reply", |listen| {
            Some(listen.begin_start())
        }),
        ("a voice", |listen| {
            let start = listen.begin_start();
            listen.end_start(start);
            listen.apply_start(ListenStart::Started(heart()));
            Some(start)
        }),
    ];
    for (what, show) in cases {
        let mut listen = ReaderListen::default();
        listen.begin_open();
        let own = show(&mut listen).map(|turn| turn.listening);
        let stopped = listen.close().map(|stop| stop.listening);
        assert_eq!(stopped, own, "{what}: the listening that the close stops");
        assert!(!listen.open, "{what}");
    }
}

#[test]
fn the_player_keeps_each_choice_when_the_start_replies() {
    let mut listen = ReaderListen {
        voices: vec![heart(), emma()],
        ..ReaderListen::default()
    };
    listen.begin_open();
    listen.apply_state(ListenState {
        status: ListenStatus::Ended,
        ..playing(0, 10, 40)
    });
    let start = listen.begin_start();
    assert_eq!(listen.spoken_place(), None, "the old place");
    assert_eq!(listen.play_pause(), PlayPause::Pause);
    let emma_reads = ListenControl::Voice("natural-emma".into());
    assert!(listen.choose_voice("natural-emma", true));
    for (control, needs_the_voice) in [
        (ListenControl::Pause, true),
        (ListenControl::Speed(1.5), true),
        (emma_reads, true),
        (ListenControl::Back, false),
    ] {
        assert_eq!(listen.show_control(&control), needs_the_voice);
    }
    assert!(!listen.can_seek(), "a new place needs a new start");
    assert!(listen.end_start(start));
    listen.apply_start(ListenStart::Started(heart()));
    let chosen = ListenState {
        status: ListenStatus::Paused,
        speed: 1.5,
        voice: Some(emma()),
        ..ListenState::default()
    };
    assert_eq!(listen.state, chosen);
    assert_eq!(listen.voice, ListenVoice::Voice("natural-emma".into()));
    assert!(listen.can_seek());

    listen.close();
    assert_eq!(listen.voice, ListenVoice::OfBook);
    assert!(!listen.is_paused());
    let no_voice = ListenStart::NoVoice {
        language: "en".into(),
        offer: None,
    };
    for (nothing_sounds, open) in [(no_voice, true), (ListenStart::Stopped, false)] {
        listen.begin_open();
        let start = listen.begin_start();
        listen.end_start(start);
        listen.apply_start(nothing_sounds);
        assert_eq!((listen.open, listen.plays()), (open, false));
    }
}

#[test]
fn each_end_of_a_listening_forgets_all_that_is_not_of_the_book() {
    type End = fn(&mut ReaderListen);
    let ends: [(&str, End); 4] = [
        ("a close", |listen| {
            listen.close();
        }),
        ("a start that came too late", |listen| {
            listen.apply_start(ListenStart::Stopped);
        }),
        ("the voice stopped", |listen| {
            listen.apply_state(ListenState {
                listening: listen.turn.listening,
                ..ListenState::default()
            });
        }),
        ("another window has the voice", |listen| {
            listen.apply_state(ListenState {
                listening: ListenTurn::begin().listening,
                ..playing(1, 0, 20)
            });
        }),
    ];
    for (what, end) in ends {
        let mut listen = ReaderListen {
            voices: vec![heart(), emma()],
            read_only: true,
            ..ReaderListen::default()
        };
        listen.begin_open();
        listen.start_word = Some((0, 10));
        let start = listen.begin_start();
        listen.end_start(start);
        listen.apply_start(ListenStart::Started(heart()));
        listen.apply_state(ListenState {
            listening: start.listening,
            speed: 1.5,
            ..playing(0, 10, 40)
        });
        listen.page_moved();
        listen.choose_voice("natural-emma", false);
        listen.begin_call();
        end(&mut listen);
        assert_ne!(listen.turn.listening, start.listening, "{what}");
        let ended = ReaderListen {
            voices: vec![heart(), emma()],
            read_only: true,
            turn: listen.turn,
            ..ReaderListen::default()
        };
        assert_eq!(format!("{listen:?}"), format!("{ended:?}"), "{what}");
    }
}
