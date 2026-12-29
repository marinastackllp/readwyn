use super::page_follows_tests::{LAST, Listening, VIEWS, in_view, listening_to};
use super::without_frames_tests::{PARAGRAPHS, Reads, WORDS, hear};
use super::*;

fn use_one_page(listening: &mut Listening<'_>) {
    let window = gpui::size(px(700.0), px(800.0));
    listening.cx.simulate_resize(window);
    hear(&listening.reader, listening.cx);
}

fn turn_to_the_picture(listening: &mut Listening<'_>, view: ReadingView) {
    if view == ReadingView::Pages {
        use_one_page(listening);
        listening.act(ReaderView::next_page);
        return;
    }
    let is_text = |listening: &mut Listening<'_>| {
        listening.reader.read_with(listening.cx, |reader, _| {
            !reader.model.text_in_view().is_empty()
        })
    };
    for _ in 0..200 {
        if !is_text(listening) {
            return;
        }
        listening.act(|reader, cx| reader.scroll_by(20.0, cx));
    }
}

fn page_that_shows(listening: &mut Listening<'_>) -> (ryn_view::reader::model::SpreadRef, f32) {
    listening.reader.read_with(listening.cx, |reader, _| {
        let place = &reader.model.place;
        (place.spread, place.scroll_y)
    })
}

fn assert_stays(listening: &mut Listening<'_>, what: &str, reads: impl Fn(&mut Listening<'_>)) {
    let text = |reader: &ReaderView| reader.model.text_in_view();
    let shown = listening
        .reader
        .read_with(listening.cx, |reader, _| text(reader));
    assert_eq!(shown, [], "{what}: only a picture");
    let (page, stored) = (page_that_shows(listening), listening.stored());
    reads(listening);
    assert_eq!(page_that_shows(listening), page, "{what}");
    assert_eq!(listening.stored(), stored, "{what}");
    assert!(listening.is_away(), "{what}: the way back to the voice");
}

#[gpui::test]
fn the_page_of_a_picture_that_the_user_turned_to_stays(cx: &mut gpui::TestAppContext) {
    let after = PARAGRAPHS / 2;
    for view in VIEWS {
        let book = Reads {
            pictures: Some((1, after)),
            ..Reads::default()
        };
        let before = after * WORDS - 12;
        listening_to(cx, book, in_view(view), (1, before), |listening| {
            turn_to_the_picture(listening, view);
            assert_stays(listening, &format!("{view:?}"), |listening| {
                listening.hear_from_to(1, before, after * WORDS + 60);
            });
            listening.act(ReaderView::back_to_voice);
            listening.hear_from_to(1, after * WORDS + 60, LAST);
            assert!(listening.shows(1, LAST), "{view:?}: the page follows again");
        });
    }
}

#[gpui::test]
fn a_chapter_of_a_picture_that_the_user_turned_to_stays(cx: &mut gpui::TestAppContext) {
    let settings = in_view(ReadingView::Pages);
    for is_slow in [false, true] {
        let book = Reads {
            short: Some((2, 0)),
            ..Reads::default()
        };
        listening_to(cx, book, settings, (1, LAST - 1), |listening| {
            use_one_page(listening);
            if is_slow {
                listening.start_load(2);
            }
            listening.act(ReaderView::next_page);
            listening.hear(1, LAST);
            listening.hear(3, 0);
            if is_slow {
                listening.end_load(2);
            }
            assert_stays(listening, &format!("slow: {is_slow}"), |listening| {
                listening.hear_from_to(3, 1, 120);
            });
        });
    }
}
