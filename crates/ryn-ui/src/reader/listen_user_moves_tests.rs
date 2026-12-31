use super::page_follows_tests::{
    LAST, LAST_CHAPTER, Listening, VIEWS, in_each_view, in_view, listening, listening_to,
};
use super::without_frames_tests::{Reads, WORDS, hear};
use super::*;

fn read_to_the_next_page(listening: &mut Listening<'_>) -> u32 {
    let first = listening.reader.read_with(listening.cx, |reader, _| {
        let shown = reader.shown_ranges();
        shown.last().unwrap().1.end.div_ceil(5)
    });
    listening.hear(1, first);
    assert_eq!(listening.first_shown(), (1, first), "the next page");
    first
}

fn assert_stays(listening: &mut Listening<'_>, reads: std::ops::Range<u32>, what: &str) {
    let (page, stored) = (listening.first_shown(), listening.stored());
    listening.hear_from_to(1, reads.start, reads.end);
    assert_eq!(listening.first_shown(), page, "{what}");
    assert_eq!(listening.stored(), stored, "{what}");
    assert!(listening.is_away(), "{what}");
}

#[gpui::test]
fn the_page_stays_after_a_scroll_back_from_the_voice(cx: &mut gpui::TestAppContext) {
    let settings = in_view(ReadingView::Scroll);
    listening(cx, settings, (1, 0), |listening| {
        let voice = read_to_the_next_page(listening) + 200;
        listening.hear(1, voice);
        listening.act(|reader, cx| reader.go_to(1, voice * 5, cx));
        listening.hear(1, voice + 1);
        listening.act(|reader, cx| reader.scroll_by(-1500.0, cx));
        assert!(!listening.shows(1, voice + 1));
        assert_stays(listening, voice + 2..LAST, "scrolled back");
    });
}

fn the_page_stays_after_a_smaller_text_shows_what_the_voice_read_before(
    cx: &mut gpui::TestAppContext,
    view: ReadingView,
) {
    let settings = ReaderSettings {
        font_size: Some(30.0),
        ..in_view(view)
    };
    listening(cx, settings, (1, 0), |listening| {
        let left = read_to_the_next_page(listening);
        listening.act(ReaderView::previous_page);
        if view == ReadingView::Scroll {
            listening.act(|reader, cx| reader.scroll_by(-200.0, cx));
        }
        assert!(!listening.shows(1, left), "{view:?}: turned back");
        listening.hear_from_to(1, left + 1, LAST - 60);
        listening.set(|settings| settings.font_size = Some(22.0));
        assert!(listening.shows(1, left), "{view:?}: a larger page");
        assert!(!listening.shows(1, LAST - 60), "{view:?}: not the voice");
        assert_stays(listening, LAST - 59..LAST, &format!("{view:?}"));
    });
}

in_each_view!(the_page_stays_after_a_smaller_text_shows_what_the_voice_read_before);

#[gpui::test]
fn the_page_follows_after_a_move_on_the_page_of_the_voice_and_a_larger_text(
    cx: &mut gpui::TestAppContext,
) {
    let settings = in_view(ReadingView::Scroll);
    listening(cx, settings, (1, 100), |listening| {
        listening.act(|reader, cx| reader.scroll_by(40.0, cx));
        let last = listening.reader.read_with(listening.cx, |reader, _| {
            let shown = reader.shown_ranges();
            shown.last().unwrap().1.end / 5 - 2
        });
        listening.hear(1, last);
        listening.act(|reader, cx| reader.scroll_by(-20.0, cx));
        assert!(listening.shows(1, last), "the voice still shows");
        listening.set(|settings| settings.font_size = Some(30.0));
        assert!(!listening.shows(1, last), "a smaller page");
        assert!(!listening.is_away());
        listening.hear_from_to(1, last + 1, LAST);
        assert!(listening.shows(1, LAST));
    });
}

fn the_page_follows_the_voice_that_read_over_the_place_of_a_jump_during_the_load(
    cx: &mut gpui::TestAppContext,
    view: ReadingView,
) {
    listening(cx, in_view(view), (1, LAST - 60), |listening| {
        listening.start_load(2);
        listening.act(|reader, cx| reader.go_to(2, 0, cx));
        listening.hear(1, LAST);
        listening.hear_from_to(2, 0, LAST - 60);
        listening.end_load(2);
        assert!(!listening.shows(2, 0), "{view:?}: more than one page");
        assert!(listening.shows(2, LAST - 60), "{view:?}");
    });
}

in_each_view!(the_page_follows_the_voice_that_read_over_the_place_of_a_jump_during_the_load);

#[gpui::test]
fn the_player_bar_offers_the_way_back_from_a_slow_place_that_the_voice_did_not_reach(
    cx: &mut gpui::TestAppContext,
) {
    for view in VIEWS {
        listening(cx, in_view(view), (1, LAST - 60), |listening| {
            listening.start_load(2);
            listening.act(|reader, cx| reader.go_to(2, 300 * 5, cx));
            assert!(listening.is_away(), "{view:?}: the chapter before");
            listening.hear(1, LAST);
            listening.hear(2, 0);
            assert!(listening.is_away(), "{view:?}: the start of the chapter");
        });
    }
}

#[gpui::test]
fn the_player_bar_offers_no_way_back_right_after_back_to_voice(cx: &mut gpui::TestAppContext) {
    for view in VIEWS {
        listening(cx, in_view(view), (1, 0), |listening| {
            listening.act(|reader, cx| reader.go_to(3, 0, cx));
            listening.start_load(1);
            assert!(listening.is_away(), "{view:?}");
            listening
                .reader
                .update(listening.cx, ReaderView::back_to_voice);
            assert!(!listening.is_away(), "{view:?}");
        });
    }
}

#[gpui::test]
fn the_page_that_the_user_turned_back_to_during_the_load_stays_also_with_a_word_of_the_voice(
    cx: &mut gpui::TestAppContext,
) {
    let settings = in_view(ReadingView::Pages);
    listening(cx, settings, (1, LAST - 60), |listening| {
        listening.hear(1, LAST);
        listening.start_load(2);
        listening.act(ReaderView::next_page);
        listening.hear_from_to(2, 0, 200);
        listening.act(ReaderView::previous_page);
        assert!(listening.shows(1, LAST), "the page that the voice left");
        listening.hear_from_to(2, 201, 300);
        assert!(listening.shows(1, LAST), "the page of the user");
        assert!(listening.is_away());
    });
}

fn start_in_a_sentence_of_two_pages(listening: &mut Listening<'_>) -> u32 {
    let first = read_to_the_next_page(listening);
    listening.reader.update(listening.cx, |reader, _| {
        reader.model.listen.restart_follow();
    });
    for word in [first - 6, first - 1] {
        listening.hear_in(1, first - 6..first + 10, word);
        let shown = listening.first_shown();
        assert_eq!(shown, (1, first), "the page waits for the voice");
        assert!(!listening.is_away());
    }
    first
}

#[gpui::test]
fn the_page_waits_for_the_end_of_a_sentence_that_starts_before_it(cx: &mut gpui::TestAppContext) {
    for view in VIEWS {
        listening(cx, in_view(view), (1, 0), |listening| {
            let first = start_in_a_sentence_of_two_pages(listening);
            listening.hear_in(1, first - 6..first + 10, first);
            assert_eq!(listening.first_shown(), (1, first), "{view:?}");
        });
    }
}

#[gpui::test]
fn the_player_bar_offers_no_way_back_in_a_sentence_that_ends_on_the_page_of_the_user(
    cx: &mut gpui::TestAppContext,
) {
    listening(cx, in_view(ReadingView::Pages), (1, 0), |listening| {
        let first = start_in_a_sentence_of_two_pages(listening);
        listening.act(ReaderView::previous_page);
        listening.act(ReaderView::next_page);
        assert_eq!(listening.first_shown(), (1, first));
        assert!(!listening.is_away(), "the voice comes to this page");
        listening.act(ReaderView::next_page);
        assert!(listening.is_away(), "the sentence ends before this page");
    });
}

#[gpui::test]
fn skip_back_takes_the_page_along_from_a_sentence_that_starts_before_it(
    cx: &mut gpui::TestAppContext,
) {
    for view in VIEWS {
        listening(cx, in_view(view), (1, 0), |listening| {
            let first = start_in_a_sentence_of_two_pages(listening);
            let before = first - WORDS;
            listening.hear_in(1, before..first - 6, before);
            assert!(listening.shows(1, before), "{view:?}");
            assert!(!listening.is_away(), "{view:?}");
        });
    }
}

#[gpui::test]
fn the_last_line_takes_the_column_to_its_end_also_if_it_shows(cx: &mut gpui::TestAppContext) {
    let settings = in_view(ReadingView::Scroll);
    listening(cx, settings, (LAST_CHAPTER, LAST - 60), |listening| {
        listening.act(|reader, cx| reader.go_to_end_of_book(true, cx));
        let end = listening.scroll_place();
        listening.act(|reader, cx| reader.scroll_by(-20.0, cx));
        assert!(listening.scroll_place() != end && listening.shows(LAST_CHAPTER, LAST));
        listening.reader.update(listening.cx, |reader, _| {
            reader.model.listen.restart_follow();
        });
        listening.hear(LAST_CHAPTER, LAST - 5);
        assert_eq!(listening.scroll_place(), end);
    });
}

#[gpui::test]
fn a_scroll_back_from_the_last_line_stays(cx: &mut gpui::TestAppContext) {
    let settings = in_view(ReadingView::Scroll);
    listening(cx, settings, (LAST_CHAPTER, LAST - 60), |listening| {
        listening.hear(LAST_CHAPTER, LAST - 5);
        let end = listening.scroll_place();
        listening.act(|reader, cx| reader.scroll_by(-20.0, cx));
        let user = listening.scroll_place();
        assert!(user != end && listening.shows(LAST_CHAPTER, LAST));
        listening.hear(LAST_CHAPTER, LAST - 4);
        listening.hear(LAST_CHAPTER, LAST);
        assert_eq!(listening.scroll_place(), user, "the place of the user");
        assert_eq!(listening.percent(), 100, "the voice read the last word");
    });
}

#[gpui::test]
fn a_turn_to_a_slow_last_page_reads_the_book_also_with_the_voice_on_it(
    cx: &mut gpui::TestAppContext,
) {
    for is_slow in [false, true] {
        let book = Reads {
            short: Some((LAST_CHAPTER, 1)),
            ..Reads::default()
        };
        let settings = in_view(ReadingView::Pages);
        let start = (LAST_CHAPTER - 1, LAST);
        listening_to(cx, book, settings, start, |listening| {
            if is_slow {
                listening.start_load(LAST_CHAPTER);
            }
            listening.act(ReaderView::next_page);
            listening.reader.update(listening.cx, |reader, _| {
                reader.model.listen.restart_follow();
            });
            listening.hear(LAST_CHAPTER, 0);
            listening.hear(LAST_CHAPTER, 3);
            if is_slow {
                listening.end_load(LAST_CHAPTER);
            }
            hear(&listening.reader, listening.cx);
            assert_eq!(listening.percent(), 100, "slow: {is_slow}");
        });
    }
}
