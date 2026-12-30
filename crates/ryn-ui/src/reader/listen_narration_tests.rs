use super::finished_book_tests::{place_stored_at_quit, use_larger_text, use_lower_window};
use super::page_follows_tests::{
    LAST, LAST_CHAPTER, Listening, VIEWS, in_each_view, in_view, listening_to,
};
use super::without_frames_tests::{Reads, WORDS, hear, pass, path_of};
use super::*;

const PASSAGE: std::ops::Range<u32> = LAST + 1 - WORDS..LAST + 1;
const END: u32 = (LAST + 1) * 5;

fn is_finished(listening: &mut Listening<'_>) -> bool {
    let percent = listening.percent();
    let stored = place_stored_at_quit(listening);
    let at_end = stored == Some((path_of(LAST_CHAPTER), END));
    assert_eq!(percent == 100, at_end, "{percent} %, {stored:?}");
    at_end
}

fn in_the_last_passage(
    cx: &mut gpui::TestAppContext,
    view: ReadingView,
    page_turn: PageTurn,
    test: impl FnOnce(&mut Listening<'_>),
) {
    let settings = ReaderSettings {
        page_turn,
        font_size: Some(30.0),
        ..in_view(view)
    };
    let before = PASSAGE.start - WORDS;
    let start = (LAST_CHAPTER, before);
    listening_to(cx, Reads::default(), settings, start, |listening| {
        use_lower_window(listening);
        listening.hear_passage(LAST_CHAPTER, before..PASSAGE.start);
        listening.hear_passage(LAST_CHAPTER, PASSAGE);
        assert!(listening.shows(LAST_CHAPTER, PASSAGE.start), "{view:?}");
        assert!(!listening.shows(LAST_CHAPTER, LAST), "{view:?}");
        test(listening);
    });
}

fn the_start_of_the_last_passage_does_not_finish_the_book(
    cx: &mut gpui::TestAppContext,
    view: ReadingView,
) {
    in_the_last_passage(cx, view, PageTurn::None, |listening| {
        assert!(!is_finished(listening), "{view:?}");
        for status in [
            ListenStatus::Paused,
            ListenStatus::Playing,
            ListenStatus::Failed("no audio".into()),
        ] {
            listening.voice_is(status.clone());
            assert!(!is_finished(listening), "{view:?}, {status:?}");
        }
    });
}

in_each_view!(the_start_of_the_last_passage_does_not_finish_the_book);

#[gpui::test]
fn a_stop_in_the_last_passage_keeps_its_place(cx: &mut gpui::TestAppContext) {
    let start = (LAST_CHAPTER, PASSAGE.start - WORDS);
    for view in VIEWS {
        listening_to(cx, Reads::default(), in_view(view), start, |listening| {
            let window = gpui::size(px(700.0), px(400.0));
            listening.cx.simulate_resize(window);
            use_larger_text(listening);
            listening.hear_passage(LAST_CHAPTER, PASSAGE);
            assert!(!listening.shows(LAST_CHAPTER, LAST), "{view:?}");
            listening.act(ReaderView::stop_listening);
            assert!(!is_finished(listening), "{view:?}");
            let (_, stored) = listening.stored().unwrap();
            assert!(stored <= PASSAGE.start * 5, "{view:?}: {stored}");
        });
    }
}

fn a_jump_to_a_last_page_of_one_passage_and_its_start_do_not_finish_the_book(
    cx: &mut gpui::TestAppContext,
    view: ReadingView,
) {
    for words in [WORDS, 5] {
        let settings = in_view(view);
        listening_to(cx, Reads::default(), settings, (1, 0), |listening| {
            listening.act(|reader, cx| reader.go_to_end_of_book(true, cx));
            listening.reader.update(listening.cx, |reader, _| {
                reader.model.listen.restart_follow();
            });
            let passage = LAST + 1 - words..LAST + 1;
            listening.hear_passage(LAST_CHAPTER, passage);
            assert!(listening.shows(LAST_CHAPTER, LAST), "{view:?}");
            assert!(!is_finished(listening), "{view:?}, {words} words");
            listening.act(ReaderView::stop_listening);
            assert!(!is_finished(listening), "{view:?}, {words} words: the stop");
        });
    }
}

in_each_view!(a_jump_to_a_last_page_of_one_passage_and_its_start_do_not_finish_the_book);

fn finishes_the_book_at_the_end(cx: &mut gpui::TestAppContext, view: ReadingView, stops: bool) {
    for page_turn in [PageTurn::None, PageTurn::Slide] {
        in_the_last_passage(cx, view, page_turn, |listening| {
            listening.backend.voice.lock().unwrap().status = ListenStatus::Ended;
            pass(listening.cx, POLL);
            if stops {
                let stop = ReaderView::stop_listening;
                listening.reader.update(listening.cx, stop);
            }
            let what = format!("{view:?}, {page_turn:?}, a stop: {stops}");
            assert!(is_finished(listening), "{what}");
            hear(&listening.reader, listening.cx);
            assert!(is_finished(listening), "{what}: later");
            assert!(listening.shows(LAST_CHAPTER, LAST), "{what}");
        });
    }
}

fn the_end_of_the_last_passage_finishes_the_book(cx: &mut gpui::TestAppContext, view: ReadingView) {
    finishes_the_book_at_the_end(cx, view, false);
}

in_each_view!(the_end_of_the_last_passage_finishes_the_book);

fn a_stop_right_after_the_last_passage_finishes_the_book(
    cx: &mut gpui::TestAppContext,
    view: ReadingView,
) {
    finishes_the_book_at_the_end(cx, view, true);
}

in_each_view!(a_stop_right_after_the_last_passage_finishes_the_book);

fn the_end_of_a_passage_in_a_chapter_that_loads_finishes_the_book(
    cx: &mut gpui::TestAppContext,
    view: ReadingView,
) {
    let start = (LAST_CHAPTER - 1, LAST - 60);
    for ends in [false, true] {
        listening_to(cx, Reads::default(), in_view(view), start, |listening| {
            listening.start_load(LAST_CHAPTER);
            listening.hear_passage(LAST_CHAPTER, 0..LAST + 1);
            if ends {
                listening.voice_is(ListenStatus::Ended);
            }
            listening.end_load(LAST_CHAPTER);
            assert_eq!(is_finished(listening), ends, "{view:?}");
        });
    }
}

in_each_view!(the_end_of_a_passage_in_a_chapter_that_loads_finishes_the_book);

fn the_end_of_the_narration_moves_no_page_of_a_user_who_turned_away(
    cx: &mut gpui::TestAppContext,
    view: ReadingView,
) {
    in_the_last_passage(cx, view, PageTurn::None, |listening| {
        listening.act(|reader, cx| reader.go_to(1, 0, cx));
        let page = listening.first_shown();
        listening.voice_is(ListenStatus::Ended);
        assert_eq!(listening.first_shown(), page, "{view:?}");
        assert!(!is_finished(listening), "{view:?}");
    });
}

in_each_view!(the_end_of_the_narration_moves_no_page_of_a_user_who_turned_away);

#[gpui::test]
fn the_end_of_the_narration_on_the_last_page_moves_nothing(cx: &mut gpui::TestAppContext) {
    let start = (LAST_CHAPTER, LAST - 120);
    for view in VIEWS {
        listening_to(cx, Reads::default(), in_view(view), start, |listening| {
            listening.act(|reader, cx| reader.go_to_end_of_book(true, cx));
            listening.reader.update(listening.cx, |reader, _| {
                reader.model.listen.restart_follow();
            });
            listening.hear_passage(LAST_CHAPTER, PASSAGE);
            // The space after the last word is in the element, and on no page.
            listening.backend.voice.lock().unwrap().end = (LAST + 1) * 5;
            listening.backend.voice.lock().unwrap().word = Some(PASSAGE.start * 5..(LAST + 1) * 5);
            let page = listening.scroll_place();
            listening.act(|reader, cx| reader.toggle_panel(ReaderPanel::Settings, cx));
            listening.voice_is(ListenStatus::Ended);
            assert_eq!(listening.scroll_place(), page, "{view:?}");
            let panel = listening
                .reader
                .read_with(listening.cx, |reader, _| reader.panels.panel);
            assert_eq!(panel, Some(ReaderPanel::Settings), "{view:?}");
            assert!(is_finished(listening), "{view:?}");
        });
    }
}

#[gpui::test]
fn the_start_of_a_passage_on_the_last_line_does_not_scroll_to_the_end(
    cx: &mut gpui::TestAppContext,
) {
    let settings = in_view(ReadingView::Scroll);
    let start = (LAST_CHAPTER, LAST - 60);
    listening_to(cx, Reads::default(), settings, start, |listening| {
        listening.act(|reader, cx| reader.go_to_end_of_book(true, cx));
        listening.act(|reader, cx| reader.scroll_by(-10.0, cx));
        let place = listening.scroll_place();
        listening.hear_passage(LAST_CHAPTER, LAST - 4..LAST + 1);
        assert_eq!(listening.scroll_place(), place);
        assert!(!is_finished(listening));
        listening.voice_is(ListenStatus::Ended);
        assert!(is_finished(listening));
    });
}

#[gpui::test]
fn a_skip_back_after_the_end_during_the_load_does_not_finish_the_book(
    cx: &mut gpui::TestAppContext,
) {
    let start = (LAST_CHAPTER - 1, LAST - 60);
    for view in VIEWS {
        listening_to(cx, Reads::default(), in_view(view), start, |listening| {
            listening.start_load(LAST_CHAPTER);
            listening.hear_passage(LAST_CHAPTER, PASSAGE);
            listening.voice_is(ListenStatus::Ended);
            listening.hear_passage(LAST_CHAPTER, 0..WORDS);
            listening.end_load(LAST_CHAPTER);
            assert!(listening.shows(LAST_CHAPTER, 0), "{view:?}");
            assert!(!is_finished(listening), "{view:?}");
        });
    }
}
