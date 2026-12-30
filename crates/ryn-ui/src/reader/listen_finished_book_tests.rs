use super::page_follows_tests::{LAST, LAST_CHAPTER, Listening, VIEWS, in_view, listening_to};
use super::without_frames_tests::{Reads, WORDS, hear, path_of};
use super::*;

pub(super) fn use_lower_window(listening: &mut Listening<'_>) {
    let window = gpui::size(px(1024.0), px(420.0));
    listening.cx.simulate_resize(window);
    hear(&listening.reader, listening.cx);
}

pub(super) fn use_larger_text(listening: &mut Listening<'_>) {
    listening.set(|settings| settings.font_size = Some(30.0));
}

const NEW_LAYOUTS: [fn(&mut Listening<'_>); 2] = [use_lower_window, use_larger_text];

fn turn_to_the_end(listening: &mut Listening<'_>) {
    listening.act(|reader, cx| reader.go_to_end_of_book(true, cx));
    listening.act(ReaderView::previous_page);
    listening.act(ReaderView::next_page);
}

pub(super) fn place_stored_at_quit(listening: &mut Listening<'_>) -> Option<(String, u32)> {
    let place = |reader: &mut ReaderView, _: &mut Context<ReaderView>| reader.model.place_at_end();
    if let Some(last) = listening.reader.update(listening.cx, place) {
        last.store(&*listening.backend).unwrap();
    }
    listening.stored()
}

fn assert_read(listening: &mut Listening<'_>, end: u32, what: &str) {
    assert_eq!(listening.percent(), 100, "{what}");
    let stored = Some((path_of(LAST_CHAPTER), end));
    assert_eq!(place_stored_at_quit(listening), stored, "{what}: the quit");
}

#[gpui::test]
fn a_new_layout_does_not_unread_a_book_that_the_voice_turned_to_its_end(
    cx: &mut gpui::TestAppContext,
) {
    for turn in [PageTurn::None, PageTurn::Slide] {
        for new_layout in NEW_LAYOUTS {
            let settings = ReaderSettings {
                page_turn: turn,
                ..in_view(ReadingView::Pages)
            };
            let start = (LAST_CHAPTER, 360);
            listening_to(cx, Reads::default(), settings, start, |listening| {
                listening.hear(LAST_CHAPTER, 600);
                assert_read(
                    listening,
                    (LAST + 1) * 5,
                    "the voice turned to the last page",
                );
                new_layout(listening);
                for word in (601..LAST).step_by(20) {
                    listening.hear(LAST_CHAPTER, word);
                    assert!(listening.shows(LAST_CHAPTER, word), "the page follows");
                    assert_read(listening, (LAST + 1) * 5, "the voice reads on");
                }
            });
        }
    }
}

fn a_new_layout_does_not_unread_a_book_that_the_user_finished(
    cx: &mut gpui::TestAppContext,
    view: ReadingView,
) {
    for new_layout in NEW_LAYOUTS {
        let start = (LAST_CHAPTER, 360);
        listening_to(cx, Reads::default(), in_view(view), start, |listening| {
            turn_to_the_end(listening);
            assert_eq!(
                listening.percent(),
                100,
                "{view:?}: the user turned to the end"
            );
            let start = listening.reader.update(listening.cx, |reader, _| {
                reader.model.listen.restart_follow();
                reader.shown_ranges()[0].1.start.div_ceil(5)
            });
            listening.hear(LAST_CHAPTER, start);
            new_layout(listening);
            for word in (start + 1..LAST).step_by(20) {
                listening.hear(LAST_CHAPTER, word);
                assert!(listening.shows(LAST_CHAPTER, word), "{view:?}: {word}");
                assert_read(listening, (LAST + 1) * 5, "the voice reads on");
            }
        });
    }
}

#[gpui::test]
fn a_new_layout_does_not_unread_a_book_that_the_user_finished_before_listen_in_the_view_pages(
    cx: &mut gpui::TestAppContext,
) {
    a_new_layout_does_not_unread_a_book_that_the_user_finished(cx, ReadingView::Pages);
}

#[gpui::test]
fn a_new_layout_does_not_unread_a_book_that_the_user_finished_before_listen_in_the_view_scroll(
    cx: &mut gpui::TestAppContext,
) {
    a_new_layout_does_not_unread_a_book_that_the_user_finished(cx, ReadingView::Scroll);
}

#[gpui::test]
fn a_new_layout_does_not_unread_a_book_with_a_short_last_chapter_in_the_view_scroll(
    cx: &mut gpui::TestAppContext,
) {
    let last = 2 * WORDS - 1;
    for new_layout in NEW_LAYOUTS {
        let book = Reads {
            short: Some((LAST_CHAPTER, 2)),
            ..Reads::default()
        };
        let settings = in_view(ReadingView::Scroll);
        let start = (LAST_CHAPTER - 1, LAST - 60);
        listening_to(cx, book, settings, start, |listening| {
            turn_to_the_end(listening);
            assert_eq!(listening.percent(), 100, "the user scrolled to the end");
            listening.reader.update(listening.cx, |reader, _| {
                reader.model.listen.restart_follow();
            });
            listening.hear(LAST_CHAPTER - 1, LAST);
            new_layout(listening);
            for word in (0..=last).step_by(7) {
                listening.hear(LAST_CHAPTER, word);
                assert!(listening.shows(LAST_CHAPTER, word), "the page follows");
                assert_read(listening, (last + 1) * 5, "the voice reads on");
            }
        });
    }
}

#[gpui::test]
fn a_move_back_of_the_user_lowers_the_place_of_a_finished_book(cx: &mut gpui::TestAppContext) {
    let start = (LAST_CHAPTER, 360);
    let moves: [fn(&mut Listening<'_>); 3] = [
        |listening| listening.act(ReaderView::previous_page),
        |listening| listening.act(|reader, cx| reader.go_to(1, 0, cx)),
        |listening| listening.hear(LAST_CHAPTER, 0),
    ];
    for view in VIEWS {
        for (index, move_back) in moves.into_iter().enumerate() {
            listening_to(cx, Reads::default(), in_view(view), start, |listening| {
                listening.hear(LAST_CHAPTER, 600);
                listening.hear(LAST_CHAPTER, LAST);
                assert_eq!(listening.percent(), 100, "{view:?}");
                use_lower_window(listening);
                move_back(listening);
                assert!(listening.percent() < 100, "{view:?}: move {index}");
            });
        }
    }
}

#[gpui::test]
fn back_to_a_voice_far_before_the_end_lowers_the_place(cx: &mut gpui::TestAppContext) {
    for view in VIEWS {
        listening_to(cx, Reads::default(), in_view(view), (1, 0), |listening| {
            turn_to_the_end(listening);
            assert_eq!(listening.percent(), 100, "{view:?}");
            listening.hear(1, 10);
            assert!(
                listening.is_away() && listening.percent() == 100,
                "{view:?}"
            );
            listening.act(ReaderView::back_to_voice);
            assert!(
                listening.shows(1, 10) && listening.percent() < 50,
                "{view:?}"
            );
        });
    }
}

#[gpui::test]
fn each_animated_turn_of_the_voice_keeps_a_finished_book(cx: &mut gpui::TestAppContext) {
    let settings = ReaderSettings {
        page_turn: PageTurn::Slide,
        ..in_view(ReadingView::Pages)
    };
    let start = (LAST_CHAPTER, 360);
    listening_to(cx, Reads::default(), settings, start, |listening| {
        listening.hear(LAST_CHAPTER, 440);
        use_lower_window(listening);
        let page = |listening: &mut Listening<'_>| {
            listening.reader.read_with(listening.cx, |reader, _| {
                let next = reader.model.next_spread().map(|next| next.page);
                (reader.model.place.spread.page, next)
            })
        };
        let mut turns = 0;
        for word in (441..LAST).step_by(5) {
            let (_, next) = page(listening);
            listening.hear(LAST_CHAPTER, word);
            turns += u32::from(Some(page(listening).0) == next);
            assert_read(listening, (LAST + 1) * 5, "the voice reads on");
        }
        assert!(turns > 2, "{turns} turns");
    });
}

#[gpui::test]
fn a_move_forward_of_the_user_keeps_a_finished_book(cx: &mut gpui::TestAppContext) {
    let start = (LAST_CHAPTER, 360);
    for view in VIEWS {
        for turn in [PageTurn::None, PageTurn::Slide] {
            let settings = ReaderSettings {
                page_turn: turn,
                ..in_view(view)
            };
            listening_to(cx, Reads::default(), settings, start, |listening| {
                turn_to_the_end(listening);
                listening.act(ReaderView::stop_listening);
                use_lower_window(listening);
                use_larger_text(listening);
                let what = format!("{view:?}, {turn:?}");
                assert!(!listening.shows(LAST_CHAPTER, LAST), "{what}: more pages");
                listening.act(ReaderView::next_page);
                assert!(
                    !listening.shows(LAST_CHAPTER, LAST),
                    "{what}: before the end"
                );
                assert_read(listening, (LAST + 1) * 5, &what);
            });
        }
    }
}

#[gpui::test]
fn a_new_start_of_the_sentence_keeps_a_finished_book(cx: &mut gpui::TestAppContext) {
    let sentence = LAST - 79..LAST + 1;
    let start = (LAST_CHAPTER, 360);
    for view in VIEWS {
        listening_to(cx, Reads::default(), in_view(view), start, |listening| {
            listening.hear_from_to(LAST_CHAPTER, 360, sentence.start);
            listening.hear_in(LAST_CHAPTER, sentence.clone(), LAST);
            assert_eq!(listening.percent(), 100, "{view:?}: the last word");
            use_lower_window(listening);
            use_larger_text(listening);
            let first = sentence.start;
            assert!(listening.first_shown() < (LAST_CHAPTER, first), "{view:?}");
            assert!(!listening.shows(LAST_CHAPTER, first), "{view:?}");
            listening.hear_in(LAST_CHAPTER, sentence.clone(), first);
            assert!(listening.shows(LAST_CHAPTER, first), "{view:?}");
            assert_read(listening, (LAST + 1) * 5, "the sentence starts again");
        });
    }
}

#[gpui::test]
fn back_to_a_voice_on_the_last_word_finishes_the_book(cx: &mut gpui::TestAppContext) {
    let start = (LAST_CHAPTER, 360);
    for view in VIEWS {
        listening_to(cx, Reads::default(), in_view(view), start, |listening| {
            listening.hear_from_to(LAST_CHAPTER, 360, LAST);
            listening.act(|reader, cx| reader.go_to(1, 0, cx));
            assert!(listening.percent() < 100, "{view:?}: the user moved back");
            listening.act(ReaderView::back_to_voice);
            assert_read(listening, (LAST + 1) * 5, "the voice reads the last word");
        });
    }
}

#[gpui::test]
fn only_the_word_that_finishes_the_book_settles_the_page_again(cx: &mut gpui::TestAppContext) {
    let start = (LAST_CHAPTER, 360);
    for view in VIEWS {
        listening_to(cx, Reads::default(), in_view(view), start, |listening| {
            listening.hear_from_to(LAST_CHAPTER, 360, LAST - 1);
            assert_eq!(listening.percent(), 100, "{view:?}");
            let settles = listening.reader.update(listening.cx, |reader, _| {
                reader.model.hear(LAST_CHAPTER, Some(LAST * 5));
                reader.model.place.settled_page.is_none()
            });
            assert!(!settles, "{view:?}");
        });
    }
}
