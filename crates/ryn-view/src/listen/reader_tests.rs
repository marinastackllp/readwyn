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
    // Listen from here: the word of the selection.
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
    // After a jump, the page follows the next sentence as at the start.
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
    // The page shows the new sentence: nothing to do.
    assert!(!follows(true, None));
    assert!(!follows(true, Some(false)));
    // The start of listening, or the page showed the sentence before it.
    assert!(follows(false, None));
    assert!(follows(false, Some(true)));
    // The reader turned away from the voice: the page stays.
    assert!(!follows(false, Some(false)));
}

#[test]
fn the_picker_of_the_reader_shows_the_language_of_the_offer_or_of_the_voice_or_of_the_book() {
    let mut listen = ReaderListen::default();
    assert_eq!(listen.picker_language(None), None);
    // The narration plays and no voice reads: the language of the book.
    listen.apply_start(ListenStart::Narration);
    assert_eq!(listen.picker_language(Some("eng")).as_deref(), Some("en"));
    assert_eq!(listen.picker_language(Some("fr-CA")).as_deref(), Some("fr"));
    listen.apply_start(ListenStart::Started(heart()));
    assert_eq!(listen.picker_language(Some("fra")).as_deref(), Some("en"));
    let mut offered = ReaderListen::default();
    offered.apply_start(ListenStart::NoVoice {
        language: "fr".into(),
        offer: None,
    });
    assert_eq!(offered.picker_language(Some("eng")).as_deref(), Some("fr"));
}

#[test]
fn the_highlight_is_the_word_that_plays() {
    let mut listen = ReaderListen::default();
    listen.begin_open();
    listen.apply_start(ListenStart::Started(heart()));
    let mut state = playing(2, 10, 40);
    state.word = Some(14..19);
    listen.apply_state(state);
    assert_eq!(listen.spoken_word(), Some((2, 14..19)));
    // Before the voice names a word, nothing is marked.
    listen.apply_state(playing(2, 10, 40));
    assert_eq!(listen.spoken_word(), None);
    listen.close();
    assert_eq!(listen.spoken_word(), None);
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
    // A word near the end of a long sentence, on the next page: the page can turn
    // before the next sentence starts.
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
    // Without a word, the sentence is the place.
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
}

#[test]
fn the_mark_of_a_narration_is_the_whole_part_and_the_page_follows_each_part() {
    let mut listen = ReaderListen::default();
    listen.begin_open();
    listen.apply_start(ListenStart::Narration);
    // The core gives the whole part as the word that plays.
    let part = |start: u32, end: u32| ListenState {
        word: Some(start..end),
        narration: true,
        narrated: true,
        ..playing(0, start, end)
    };
    let first = listen.apply_state(part(0, 19)).expect("a new place");
    assert_eq!(first.place, (0, 0..19));
    assert_eq!(listen.spoken_word(), Some((0, 0..19)));
    // The same part again: nothing new to follow.
    assert_eq!(listen.apply_state(part(0, 19)), None);
    let next = listen.apply_state(part(20, 88)).expect("the next part");
    assert_eq!(next.place, (0, 20..88));
    assert_eq!(next.previous, Some((0, 0..19)));
}

/// The start of listening names the voice of the narration, not only "pressed", and says
/// how to reach the player bar.
#[test]
fn the_start_of_listening_says_its_voice() {
    let narration = ListenState {
        narration: true,
        ..playing(0, 0, 10)
    };
    assert_eq!(
        spoken_start(&narration),
        "Listening with Narration. The player bar is under the page: Tab reaches it after the \
         page number."
    );
    assert_eq!(
        spoken_start(&ListenState::default()),
        "Listening. The player bar is under the page: Tab reaches it after the page number."
    );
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

/// The name of the player bar says the chapter and the time left: no other control of the
/// bar says them, and only flat review reads the line.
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
    // Before a sentence plays, the bar names no chapter.
    let off = ListenState::default();
    assert_eq!(
        spoken_player(&book, &off, Some("The end of the book")),
        "Listening, The end of the book"
    );
    assert_eq!(spoken_player(&book, &off, None), "Listening");
}

/// Listening starts at the start of the sentence at the top of the spread, and that
/// sentence can start on the page before. The page waits for the voice: it does not turn
/// back to the first word and forward again.
#[test]
fn the_page_waits_for_the_voice_in_a_sentence_that_goes_on_into_the_spread() {
    // The spread shows 100..300 of the chapter. The voice reads the sentence 80..140,
    // and its first words are on the page before.
    assert!(waits_for_voice(&(80..85), &(80..140), &(100..300)));
    assert!(waits_for_voice(&(95..100), &(80..140), &(100..300)));
    // The sentence ends before the spread: the page goes to the voice.
    assert!(!waits_for_voice(&(40..45), &(40..90), &(100..300)));
    assert!(!waits_for_voice(&(40..45), &(40..100), &(100..300)));
    // A word after the spread: the page turns to it.
    assert!(!waits_for_voice(&(310..315), &(280..320), &(100..300)));
    // A word on the spread: nothing to wait for.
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
    }
}

/// The start of listening says the spoken name of the voice, with its accent ("Emma
/// British"), as the voice menu does, not "Emma · Natural".
#[test]
fn the_start_of_listening_says_the_voice_with_its_accent() {
    let state = ListenState {
        voice: Some(emma()),
        automatic: true,
        ..playing(0, 0, 10)
    };
    assert_eq!(
        spoken_start(&state),
        "Listening with Emma, British, Natural. The player bar is under the page: Tab reaches \
         it after the page number."
    );
}

/// Return on a voice of the voice menu closes the menu before the reply of the backend. The
/// choice changes the state at once, and a state that the reader asked for before the reply
/// does not give the old voice back: otherwise the voice chip says the old voice
/// "(Automatic)" first.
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
    // A state asked for before the choice, or while it waits, is stale.
    assert!(!listen.poll_is_current(before));
    assert_eq!(listen.poll_mark(), None);
    assert!(!listen.poll_is_current(listen.poll_mark()));
    // The reply of the choice is taken, and the next requests are current again.
    listen.apply_choice(ListenState {
        voice: Some(emma()),
        ..playing(0, 0, 10)
    });
    let after = listen.poll_mark();
    assert!(after.is_some());
    assert!(listen.poll_is_current(after));
    // A voice that the menu does not offer changes nothing.
    assert!(!listen.choose_voice("natural-george", true));
    assert!(listen.poll_is_current(after));
    // A file is no book: its voice stays automatic.
    assert!(listen.choose_voice("natural-heart", false));
    assert!(listen.state.automatic);
    listen.choice_failed();
    assert!(listen.poll_mark().is_some());
}

/// One entry of the table of contents names no chapter. A book with one entry, "Start", for
/// the whole text would otherwise make the bar say "Listening, Start, 9 h 5 min left in
/// chapter".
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

/// Book › Listen or Pause: it starts listening while the player bar is closed, as its
/// name says; with the bar, it pauses or goes on; while the offer of a voice shows, it
/// does nothing.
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

/// While the book has an audiobook, the voice menu says that it plays only in its voice
/// (`ReaderListeningVoiceAudiobook.dc.html`; finding M15 of the manual).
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
