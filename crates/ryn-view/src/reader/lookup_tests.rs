use std::sync::Arc;

use super::*;
use crate::reader::source::Source;
use ryn_api::{
    ApiError, ErrorKind, FileId, HighlightColor, PlacedHighlight, ReaderBook, ReaderSettings,
    Reading, RenderChapter,
};

fn wordnet(state: DictionaryState) -> DictionaryInfo {
    DictionaryInfo {
        name: "Open English WordNet".into(),
        state,
        downloadable: true,
        download_size: Some(11_400_000),
        disk_size: Some(22_900_000),
        kept: 0,
        installed_at: None,
        language: Some("English".into()),
        attribution: None,
    }
}

#[test]
fn without_a_ready_dictionary_the_popover_offers_the_download() {
    let now = Timestamp::parse_rfc3339("2026-10-22T12:00:00Z").unwrap();
    let offered = no_dictionary(&[wordnet(DictionaryState::NotDownloaded)], "linux", now);
    assert_eq!(offered.title, "No dictionary is ready");
    assert_eq!(
        offered.line,
        Some(DownloadLine::Plain(
            "Linux has no dictionary of its own. Open English WordNet works offline, in English: about 11 MB, once."
                .into()
        ))
    );
    assert_eq!(
        offered.offer,
        Some((Offer::Download, "Open English WordNet".to_owned()))
    );
    assert_eq!(
        offered.label().as_deref(),
        Some("Download Open English WordNet")
    );
    let windows = no_dictionary(&[wordnet(DictionaryState::NotDownloaded)], "windows", now);
    assert_eq!(
        windows.line,
        Some(DownloadLine::Plain(
            "Windows has no dictionary of its own. Open English WordNet works offline, in English: about 11 MB, once."
                .into()
        ))
    );
    let elsewhere = no_dictionary(&[wordnet(DictionaryState::NotDownloaded)], "mac", now);
    assert_eq!(
        elsewhere.line,
        Some(DownloadLine::Plain(
            "Open English WordNet works offline, in English: about 11 MB, once.".into()
        ))
    );
    let downloading = no_dictionary(
        &[wordnet(DictionaryState::Downloading {
            done: 378_000_000,
            total: Some(900_000_000),
            seconds_left: Some(180),
        })],
        "linux",
        now,
    );
    assert_eq!(downloading.title, "Downloading Open English WordNet");
    assert_eq!(
        downloading.line,
        Some(DownloadLine::Progress(
            0.42,
            "378 of 900 MB · about 3 min left".into()
        ))
    );
    assert_eq!(downloading.label().as_deref(), Some("Stop"));
    let finishing = no_dictionary(
        &[wordnet(DictionaryState::Finishing {
            done: 450_000_000,
            total: 900_000_000,
        })],
        "linux",
        now,
    );
    assert_eq!(finishing.title, "Downloading Open English WordNet");
    assert_eq!(finishing.offer, None);
    let failed = no_dictionary(
        &[wordnet(DictionaryState::Failed {
            message: "The download stopped: the server answered 503.".into(),
        })],
        "linux",
        now,
    );
    assert_eq!(failed.title, "No dictionary is ready");
    assert_eq!(
        failed.line,
        Some(DownloadLine::Error(
            "The download stopped: the server answered 503.".into()
        ))
    );
    assert_eq!(failed.label().as_deref(), Some("Try again"));
    let none = no_dictionary(&[], "linux", now);
    assert_eq!(none.title, "No dictionary is ready");
    assert_eq!(
        none.line,
        Some(DownloadLine::Plain(
            "Linux has no dictionary of its own.".into()
        ))
    );
    assert_eq!(none.offer, None);
    assert_eq!(
        no_dictionary(&[], "windows", now).line,
        Some(DownloadLine::Plain(
            "Windows has no dictionary of its own.".into()
        ))
    );
    assert_eq!(no_dictionary(&[], "mac", now).line, None);
}

#[test]
fn only_macos_names_its_dictionary_settings_under_no_entry() {
    assert_eq!(
        turn_on_more(true),
        Some("Turn on more dictionaries in Dictionary › Settings.")
    );
    assert_eq!(turn_on_more(false), None);
}

#[test]
fn the_speech_names_its_voice() {
    assert_eq!(speaking_text(Some("Emma")), "Speaking, Emma");
    assert_eq!(speaking_text(None), "Speaking");
}

#[test]
fn each_speech_asks_again_which_voice_speaks() {
    let mut model = open(vec![reading("wadd")]);
    for (turn, name) in [(1, "Emma"), (3, "Heart")] {
        assert!(matches!(
            model.begin_speech(),
            SpeechStart::Speak(SpeechRequest { turn: t, .. }) if t == turn
        ));
        assert_eq!(model.doc.voice, None, "the line keeps no earlier name");
        assert!(model.doc.voice_request("wadd").is_some());
        model.apply_voice(turn, Some(name.into()));
        model.apply_voice(turn - 1, Some("Bella".into()));
        assert_eq!(model.doc.voice.as_deref(), Some(name));
        assert!(model.marks.begin_stop_speech());
    }
}

fn book() -> ReaderBook {
    ReaderBook {
        opened_from_device: None,
        book: BookId(1),
        title: "Middlemarch".into(),
        chapters: vec!["a.xhtml".into()],
        chapter_lengths: vec![100],
        toc: vec![],
        position: None,
        language: None,
        bookmarks: vec![],
    }
}

fn model() -> ReaderModel {
    ReaderModel::new(
        Source::Library(LibraryId("a".into())),
        book(),
        ReaderSettings::default(),
    )
}

fn reading(text: &str) -> Reading {
    Reading {
        text: text.into(),
        start: 0,
        end: 4,
        entry: None,
        saved: false,
    }
}

fn found(source: &str, readings: Vec<Reading>) -> Lookup {
    Lookup {
        source: source.into(),
        sources: vec![],
        readings,
    }
}

fn context() -> LookupContext {
    LookupContext {
        paragraph: "wadded up".into(),
        position: 0,
        offsets: vec![10, 11, 12, 13],
    }
}

fn popover(readings: Vec<Reading>) -> LookupPopover {
    let ranges = vec![10..14; readings.len()];
    LookupPopover::new(found("Oxford", readings), 0, ranges, context())
}

fn open(readings: Vec<Reading>) -> ReaderModel {
    let mut model = model();
    model.marks.lookup = Some(popover(readings));
    model
}

fn chapter(highlights: Vec<PlacedHighlight>) -> Arc<RenderChapter> {
    Arc::new(RenderChapter {
        index: 0,
        path: "a.xhtml".into(),
        blocks: vec![],
        highlights,
        length: 100,
        ..Default::default()
    })
}

#[test]
fn a_reply_without_a_reading_or_a_place_makes_no_popover() {
    assert_eq!(LookupPopover::from_reply(None, context()), None);
    assert_eq!(
        LookupPopover::from_reply(Some(found("Oxford", vec![])), context()),
        None
    );
    let mut far = reading("wadded");
    far.end = 40;
    assert_eq!(
        LookupPopover::from_reply(Some(found("Oxford", vec![far])), context()),
        None
    );
    let shown = LookupPopover::from_reply(Some(found("Oxford", vec![reading("wadd")])), context());
    assert_eq!(shown, Some(popover(vec![reading("wadd")])));
}

#[test]
fn the_popover_with_the_offer_ends_the_selection_and_asks_for_the_dictionaries() {
    let mut model = model();
    model.marks.selection = Some(1..2);
    let mut offer = popover(vec![reading("wadd")]);
    offer.lookup.source.clear();
    assert!(model.marks.show_lookup(offer));
    assert_eq!(model.marks.selection, None);
    assert!(!model.marks.show_lookup(popover(vec![reading("wadd")])));
}

#[test]
fn a_new_lookup_changes_only_the_popover_that_asked() {
    let mut model = open(vec![reading("wadd")]);
    {
        let popover = model.marks.lookup.as_mut().unwrap();
        popover.speaking = true;
        popover.picking = true;
    }
    let other = LookupContext {
        position: 3,
        ..context()
    };
    let reply = found("Oxford", vec![reading("wadd")]);
    assert!(!model.marks.apply_look_up_again(Some(reply.clone()), other));
    assert!(model.marks.lookup.as_ref().unwrap().speaking);
    assert!(model.marks.apply_look_up_again(Some(reply), context()));
    let popover = model.marks.lookup.as_ref().unwrap();
    assert!(!popover.speaking && !popover.picking);
}

#[test]
fn a_pick_keeps_the_tab_inside_the_new_readings_and_the_speech() {
    let mut model = open(vec![reading("wadd"), reading("wad")]);
    {
        let popover = model.marks.lookup.as_mut().unwrap();
        popover.reading = 1;
        popover.speaking = true;
        popover.picking = true;
    }
    assert_eq!(model.marks.begin_pick_dictionary("Oxford"), PickStart::Same);
    assert!(!model.marks.lookup.as_ref().unwrap().picking);
    assert_eq!(
        model.marks.begin_pick_dictionary("Second"),
        PickStart::LookUp(context())
    );
    let reply = found("Second", vec![reading("wadd"), reading("wad")]);
    assert!(model.marks.apply_pick_dictionary(Some(reply), context()));
    assert_eq!(model.marks.lookup.as_ref().unwrap().reading, 1);
    let reply = found("Second", vec![reading("wadd")]);
    assert!(model.marks.apply_pick_dictionary(Some(reply), context()));
    let popover = model.marks.lookup.as_ref().unwrap();
    assert_eq!(popover.lookup.source, "Second");
    assert_eq!(popover.reading, 0);
    assert!(popover.speaking);
    assert!(!popover.picking);
    let mut closed = self::model();
    assert_eq!(
        closed.marks.begin_pick_dictionary("Second"),
        PickStart::Closed
    );
    assert!(
        !closed
            .marks
            .apply_pick_dictionary(Some(found("Second", vec![reading("w")])), context())
    );
}

#[test]
fn the_save_button_needs_a_reading_a_library_and_no_private_reading() {
    assert_eq!(model().saved_word_request(), None);
    let mut private = open(vec![reading("wadd")]);
    private.doc.private = true;
    assert_eq!(private.saved_word_request(), None);
    let mut file = open(vec![reading("wadd")]);
    file.doc.source = Source::File(FileId(1));
    assert_eq!(file.saved_word_request(), None);
    assert_eq!(
        open(vec![reading("wadd")]).saved_word_request(),
        Some(SavedWordRequest {
            term: "wadd".into(),
            saved: false,
            library: LibraryId("a".into()),
            book: BookId(1),
        })
    );
}

#[test]
fn a_saved_word_shows_on_every_reading_of_the_term_in_any_case() {
    let mut model = open(vec![reading("Wadd"), reading("wadd"), reading("other")]);
    model.marks.apply_saved_word("wADD", false);
    let readings = &model.marks.lookup.as_ref().unwrap().lookup.readings;
    assert_eq!(
        readings.iter().map(|r| r.saved).collect::<Vec<_>>(),
        [true, true, false]
    );
}

#[test]
fn a_second_press_stops_the_speech_and_its_late_error_does_not_show() {
    assert_eq!(model().begin_speech(), SpeechStart::Closed);
    assert!(!model().marks.begin_stop_speech());
    let mut model = open(vec![reading("wadd")]);
    assert!(!model.marks.begin_stop_speech(), "no word is spoken");
    assert_eq!(
        model.begin_speech(),
        SpeechStart::Speak(SpeechRequest {
            term: "wadd".into(),
            book: Some(WordBook {
                library: LibraryId("a".into()),
                book: BookId(1),
            }),
            turn: 1,
        })
    );
    assert!(model.marks.lookup.as_ref().unwrap().speaking);
    assert_eq!(model.begin_speech(), SpeechStart::Stop);
    assert!(model.marks.begin_stop_speech());
    assert!(!model.marks.lookup.as_ref().unwrap().speaking);
    assert!(!model.apply_speech(1, Err(ApiError::other("late"))));
    assert_eq!(model.doc.notices.shown(), None);
    let mut file = open(vec![reading("wadd")]);
    file.doc.source = Source::File(FileId(1));
    assert!(matches!(
        file.begin_speech(),
        SpeechStart::Speak(SpeechRequest { book: None, .. })
    ));
}

#[test]
fn only_the_last_speech_ends_the_button_and_shows_its_error() {
    let mut model = open(vec![reading("wadd")]);
    model.begin_speech();
    let error = ApiError::new(ErrorKind::NotFound, "No voice.");
    assert!(!model.apply_speech(0, Err(error.clone())));
    assert!(model.marks.lookup.as_ref().unwrap().speaking);
    assert_eq!(model.doc.notices.shown(), None);
    assert!(model.apply_speech(1, Err(error)));
    assert!(!model.marks.lookup.as_ref().unwrap().speaking);
    assert_eq!(
        model.doc.notices.shown(),
        Some(&crate::reader::source::Notice::failure("No voice."))
    );
}

#[test]
fn the_menu_of_the_dictionaries_toggles_only_on_a_popover() {
    assert!(!model().marks.toggle_dictionaries());
    let mut model = open(vec![reading("wadd")]);
    assert!(model.marks.toggle_dictionaries());
    assert!(model.marks.lookup.as_ref().unwrap().picking);
    assert!(model.marks.toggle_dictionaries());
    assert!(!model.marks.lookup.as_ref().unwrap().picking);
}

#[test]
fn a_tab_shows_its_reading_and_closes_the_menu_of_the_dictionaries() {
    let mut model = open(vec![reading("wadd"), reading("wad")]);
    assert!(model.marks.is_other_reading(1));
    assert!(!model.marks.is_other_reading(0));
    let popover = model.marks.lookup.as_mut().unwrap();
    popover.picking = true;
    popover.ranges = vec![10..14, 10..12];
    assert_eq!(popover.marked(), Some(10..14));
    assert_eq!(model.marks.choose_reading(2), ChosenReading::Missing);
    assert!(model.marks.lookup.as_ref().unwrap().picking);
    assert_eq!(model.marks.choose_reading(1), ChosenReading::Other);
    let popover = model.marks.lookup.as_ref().unwrap();
    assert_eq!(popover.reading, 1);
    assert_eq!(popover.marked(), Some(10..12), "the page marks its word");
    assert!(!popover.picking);
    assert_eq!(model.marks.choose_reading(1), ChosenReading::Same);
    assert_eq!(
        self::model().marks.choose_reading(0),
        ChosenReading::Missing
    );
}

#[test]
fn the_offer_is_followed_only_on_a_popover_without_a_dictionary() {
    let busy = wordnet(DictionaryState::Finishing { done: 1, total: 2 });
    let mut model = open(vec![reading("wadd")]);
    model.doc.dictionaries = vec![busy];
    assert_eq!(model.offer_progress(), OfferProgress::Idle);
    model.marks.lookup.as_mut().unwrap().lookup.source.clear();
    assert_eq!(model.offer_progress(), OfferProgress::Waits);
    model.doc.dictionaries = vec![wordnet(DictionaryState::NotDownloaded)];
    assert_eq!(
        model.offer_progress(),
        OfferProgress::Waits,
        "a download can start in Settings"
    );
    model.doc.dictionaries = vec![wordnet(DictionaryState::Ready)];
    assert_eq!(model.offer_progress(), OfferProgress::Ready);
}

#[test]
fn try_again_says_that_it_tries_again() {
    let failed = || {
        vec![wordnet(DictionaryState::Failed {
            message: "The download stopped: this computer could not reach the server.".into(),
        })]
    };
    let name = "Open English WordNet";
    let mut model = open(vec![reading("wadd")]);
    model.marks.lookup.as_mut().unwrap().lookup.source.clear();
    model.doc.dictionaries = failed();
    assert_eq!(model.offer_progress(), OfferProgress::Waits);

    model.offer_acted(Offer::TryAgain, name);
    assert_eq!(model.said.words.as_deref(), Some("Trying again…"));
    model.doc.apply_dictionaries(failed());
    let view = model.no_dictionary("linux", Timestamp::now());
    assert_eq!(view.title, "Trying again…");
    assert_eq!(view.line, None);
    assert_eq!(view.offer, Some((Offer::Stop, name.to_owned())));
    assert_eq!(
        model.offer_progress(),
        OfferProgress::Waits,
        "the poll finds the end of the try"
    );

    model
        .doc
        .apply_dictionaries(vec![wordnet(DictionaryState::Downloading {
            done: 0,
            total: Some(11_400_000),
            seconds_left: None,
        })]);
    let view = model.no_dictionary("linux", Timestamp::now());
    assert_eq!(view.title, "Downloading Open English WordNet");

    model.offer_acted(Offer::TryAgain, name);
    model.offer_acted(Offer::Stop, name);
    assert!(!model.doc.retry.goes_on());
    model.offer_acted(Offer::Download, name);
    assert!(!model.doc.retry.goes_on());
}

#[test]
fn the_selection_popover_looks_up_a_selection_of_one_to_four_words() {
    use crate::reader::layout::tests::paragraph;
    use ryn_api::RenderBlock;
    let mut model = model();
    model.pages.chapters.insert(
        0,
        Arc::new(RenderChapter {
            index: 0,
            path: "a.xhtml".into(),
            blocks: vec![
                RenderBlock::Text(paragraph("left to find their feet among them", 0)),
                RenderBlock::Text(paragraph("while their elders", 35)),
            ],
            length: 100,
            ..Default::default()
        }),
    );
    assert_eq!(model.selection_look_up(0), None);
    model.marks.selection = Some(8..23);
    assert_eq!(model.selection_look_up(0), Some(8));
    model.marks.selection = Some(19..23);
    assert_eq!(model.selection_look_up(0), Some(19));
    model.doc.private = true;
    assert_eq!(model.selection_look_up(0), Some(19));
    model.marks.selection = Some(0..34);
    assert_eq!(model.selection_look_up(0), None);
    model.marks.selection = Some(30..40);
    assert_eq!(model.selection_look_up(0), None);
}

#[test]
fn the_selection_popover_looks_up_the_first_word_after_marks_and_spaces() {
    use crate::reader::layout::tests::paragraph;
    use ryn_api::RenderBlock;
    let mut model = model();
    model.pages.chapters.insert(
        0,
        Arc::new(RenderChapter {
            blocks: vec![
                RenderBlock::Text(paragraph("he said “Hello,” twice —", 0)),
                RenderBlock::Text(paragraph("(and left)", 25)),
            ],
            length: 35,
            ..Default::default()
        }),
    );
    let mut looked_up = |selection: Range<u32>| {
        model.marks.selection = Some(selection);
        model.selection_look_up(0)
    };
    assert_eq!(looked_up(8..16), Some(9), "a quote");
    assert_eq!(looked_up(7..16), Some(9), "the space before the word");
    assert_eq!(looked_up(24..29), Some(26), "a bracket after a paragraph");
    assert_eq!(looked_up(23..24), None, "only a dash");
}

#[test]
fn a_word_after_the_first_line_break_of_a_chapter_is_looked_up() {
    use ryn_api::{Inline, RenderBlock};
    let mut block = crate::reader::layout::tests::paragraph("Second verse", 0);
    block.inlines.insert(0, Inline::LineBreak);
    let mut model = model();
    model.pages.chapters.insert(
        0,
        Arc::new(RenderChapter {
            blocks: vec![RenderBlock::Text(block)],
            length: 12,
            ..Default::default()
        }),
    );
    let context = model.lookup_context(0, 0).unwrap();
    let shown = context.paragraph.chars().nth(context.position as usize);
    assert_eq!(shown, Some('S'));
}

#[test]
fn a_right_click_acts_on_the_kept_selection_the_highlight_or_the_word() {
    let mut model = model();
    model.pages.chapters.insert(
        0,
        chapter(vec![PlacedHighlight {
            id: "h".into(),
            start: 5,
            end: 9,
            color: HighlightColor::Yellow,
            note: Some("n".into()),
        }]),
    );
    model.marks.selection = Some(1..8);
    assert_eq!(model.kept_selection(6, false), Some(1..8));
    assert_eq!(model.kept_selection(8, false), None, "beside the selection");
    assert_eq!(
        model.kept_selection(6, true),
        None,
        "during a new selection"
    );
    let word = |range: Range<u32>| range.start - 1..range.end + 1;
    assert_eq!(
        model.menu_target(0, 6, Some(1..8), word),
        MenuTarget::Selection(1..8)
    );
    let on_highlight = model.menu_target(0, 6, None, word);
    assert_eq!(
        on_highlight,
        MenuTarget::Highlight {
            id: "h".into(),
            range: 5..9,
            has_note: true,
        }
    );
    assert_eq!(
        model.menu_target(0, 20, None, word),
        MenuTarget::Selection(19..22)
    );
    model.marks.selection = Some(1..2);
    model.marks.select_menu_target(&on_highlight);
    assert_eq!(model.marks.selection, None);
    model.marks.select_menu_target(&MenuTarget::Selection(3..4));
    assert_eq!(model.marks.selection, Some(3..4));
}

fn entry(headword: &str) -> ryn_api::Entry {
    ryn_api::Entry {
        headword: headword.into(),
        source: "Oxford".into(),
        ..ryn_api::Entry::default()
    }
}

fn with_entry(text: &str, headword: &str) -> Reading {
    Reading {
        entry: Some(entry(headword)),
        ..reading(text)
    }
}

#[test]
fn another_form_names_the_text_that_was_looked_up_without_tabs() {
    let one = popover(vec![with_entry("wadded", "wad")]);
    assert!(!one.has_tabs());
    assert_eq!(one.looked_up_from().as_deref(), Some("wadded"));
    assert_eq!(
        popover(vec![with_entry("Wad", "wad")]).looked_up_from(),
        None
    );
    assert_eq!(popover(vec![reading("wadded")]).looked_up_from(), None);
    let two = popover(vec![
        with_entry("wadded up", "wad up"),
        with_entry("wadded", "wad"),
    ]);
    assert!(two.has_tabs());
    assert_eq!(two.looked_up_from(), None);
    let mut none = popover(vec![reading("a"), reading("b")]);
    none.lookup.source = String::new();
    assert!(!none.has_tabs());
}

#[test]
fn the_headword_comes_from_the_entry_else_from_the_text() {
    assert_eq!(
        popover(vec![with_entry("wadded", "wad")])
            .headword()
            .as_deref(),
        Some("wad")
    );
    assert_eq!(
        popover(vec![reading("wadded")]).headword().as_deref(),
        Some("wadded")
    );
    let mut gone = popover(vec![reading("wadded")]);
    gone.reading = 3;
    assert_eq!(gone.headword(), None);
}

#[test]
fn a_term_can_be_saved_with_an_entry_without_a_dictionary_or_once_saved_but_not_in_private() {
    let with = popover(vec![with_entry("wadded", "wad")]);
    assert!(with.can_save(false));
    assert!(!with.can_save(true));
    let without = popover(vec![reading("wadded")]);
    assert!(!without.can_save(false));
    let mut none = popover(vec![reading("wadded")]);
    none.lookup.source = String::new();
    assert!(none.can_save(false));
    assert!(!none.can_save(true));
    let saved = popover(vec![Reading {
        saved: true,
        ..reading("partickler")
    }]);
    assert!(saved.can_save(false));
    assert!(!saved.can_save(true));
}

#[test]
fn the_origin_falls_back_to_the_parent_and_the_derivatives_share_a_line() {
    let mut phrase = entry("give up");
    assert_eq!(entry_origin(&phrase), None);
    assert_eq!(derivatives_text(&phrase), None);
    phrase.parent = Some(Box::new(ryn_api::Entry {
        origin: Some("Old English".into()),
        ..entry("give")
    }));
    assert_eq!(entry_origin(&phrase).as_deref(), Some("Old English"));
    phrase.origin = Some("Middle English".into());
    assert_eq!(entry_origin(&phrase).as_deref(), Some("Middle English"));
    phrase.derivatives = vec![
        ryn_api::Derivative {
            word: "giver".into(),
            part_of_speech: "noun".into(),
        },
        ryn_api::Derivative {
            word: "giving".into(),
            part_of_speech: "adjective".into(),
        },
    ];
    assert_eq!(
        derivatives_text(&phrase).as_deref(),
        Some("giver noun · giving adjective")
    );
}

#[test]
fn a_sense_ends_with_a_full_stop() {
    assert_eq!(with_stop("lost hope"), "lost hope.");
    assert_eq!(with_stop("lost hope."), "lost hope.");
    assert_eq!(with_stop("alas!"), "alas!");
    assert_eq!(with_stop("why?"), "why?");
}

#[test]
fn a_sense_is_marked_by_its_number_or_a_bullet() {
    assert_eq!(sense_mark(false, Some(2)).as_deref(), Some("2"));
    assert_eq!(sense_mark(true, Some(2)).as_deref(), Some("•"));
    assert_eq!(sense_mark(true, None).as_deref(), Some("•"));
    assert_eq!(sense_mark(false, None), None);
    assert_eq!(phrase_mark(false, Some(12)), " 12 ");
    assert_eq!(phrase_mark(true, Some(1)), " • ");
    assert_eq!(phrase_mark(false, None), " ");
}

#[test]
fn the_label_of_the_part_of_speech_comes_first() {
    assert_eq!(
        sense_label(Some("[with object]"), Some("informal")).as_deref(),
        Some("[with object] informal")
    );
    assert_eq!(
        sense_label(Some("archaic"), None).as_deref(),
        Some("archaic")
    );
    assert_eq!(
        sense_label(None, Some("informal")).as_deref(),
        Some("informal")
    );
    assert_eq!(sense_label(None, None), None);
}

#[test]
fn a_word_menu_without_a_paragraph_has_no_reading() {
    let menu = WordMenu::without_readings(MenuTarget::Selection(10..14), false);
    assert_eq!(menu.lookup, Lookup::default());
    assert!(menu.ranges.is_empty());
    assert_eq!(menu.context, LookupContext::default());
    assert_eq!(
        menu.items(),
        [
            Some(MenuItem::Highlight),
            Some(MenuItem::AddNote),
            None,
            Some(MenuItem::Copy),
            Some(MenuItem::Find),
        ]
    );
    assert_eq!(menu.marked(), None);
    assert_eq!(menu.into_popover(0), None);
}

#[test]
fn a_word_menu_looks_up_each_reading_of_its_reply() {
    let reply = found("Oxford", vec![reading("wadd")]);
    let target = MenuTarget::Highlight {
        id: "h".into(),
        range: 10..14,
        has_note: false,
    };
    let menu = WordMenu::from_reply(Some(reply.clone()), context(), target, true);
    assert_eq!(menu.lookup, reply);
    assert_eq!(menu.ranges, vec![10..14]);
    assert_eq!(
        menu.items(),
        [
            Some(MenuItem::LookUp(0)),
            None,
            Some(MenuItem::Copy),
            Some(MenuItem::Find),
        ],
        "in private reading"
    );
    assert_eq!(menu.marked(), Some(10..14));
    assert_eq!(menu.clone().into_popover(1), None);
    assert_eq!(
        menu.into_popover(0),
        Some(LookupPopover::new(
            reply,
            0,
            std::iter::once(10..14).collect(),
            context()
        ))
    );
    let mut far = reading("wadd");
    far.end = 40;
    for unusable in [None, Some(found("Oxford", vec![far]))] {
        let target = MenuTarget::Selection(10..14);
        let menu = WordMenu::from_reply(unusable, context(), target.clone(), false);
        assert_eq!(menu.lookup, Lookup::default());
        assert_eq!(
            menu.items(),
            WordMenu::without_readings(target, false).items()
        );
    }
}

#[test]
fn a_right_click_in_japanese_selects_the_word_that_the_dictionary_found() {
    let context = LookupContext {
        paragraph: "天気は".into(),
        position: 0,
        offsets: vec![10, 11, 12],
    };
    let word = Reading {
        end: 2,
        ..with_entry("天気", "天気")
    };
    for (kept, selection) in [(false, 10..12), (true, 10..13)] {
        let mut model = model();
        model.marks.selection = Some(10..13);
        let menu = model.word_menu(
            Some(found("JMdict", vec![word.clone()])),
            context.clone(),
            MenuTarget::Selection(10..13),
            kept,
        );
        assert_eq!(menu.target, MenuTarget::Selection(selection.clone()));
        assert_eq!(
            model.marks.selection,
            Some(selection),
            "the user made the selection: {kept}"
        );
    }
}

#[test]
fn a_selection_inside_a_highlight_has_the_menu_of_the_highlight() {
    let mut model = model();
    model.pages.chapters.insert(
        0,
        chapter(vec![PlacedHighlight {
            id: "h".into(),
            start: 5,
            end: 9,
            color: HighlightColor::Yellow,
            note: None,
        }]),
    );
    let word = |range: Range<u32>| range;
    assert_eq!(
        model.menu_target(0, 6, Some(6..8), word),
        MenuTarget::Highlight {
            id: "h".into(),
            range: 5..9,
            has_note: false,
        }
    );
    assert_eq!(
        model.menu_target(0, 5, Some(5..9), word),
        MenuTarget::Highlight {
            id: "h".into(),
            range: 5..9,
            has_note: false,
        }
    );
}
