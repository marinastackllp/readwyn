use super::page_follows_tests::{
    LAST, LAST_CHAPTER, Listening, in_each_view, in_view, listening_to,
};
use super::without_frames_tests::{PARAGRAPHS, Reads, WORDS, hear, speak};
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

fn the_page_of_a_picture_that_the_user_turned_to_stays(
    cx: &mut gpui::TestAppContext,
    view: ReadingView,
) {
    let after = PARAGRAPHS / 2;
    let book = Reads {
        pictures: Some((1, after, 2)),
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

in_each_view!(the_page_of_a_picture_that_the_user_turned_to_stays);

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

struct Over {
    pictures: (u32, u32, usize),
    height: f32,
}

const HEIGHTS: [f32; 5] = [0.6, 0.9, 1.0, 1.1, 1.5];

impl Over {
    fn each(before: u32, counts: &[usize], test: impl Fn(&Over, &mut Listening<'_>)) {
        let cx = &mut gpui::TestAppContext::single();
        for &count in counts {
            let pictures = (1, before, count);
            let book = Reads {
                pictures: Some(pictures),
                ..Reads::default()
            };
            let overs = HEIGHTS.map(|height| Over { pictures, height });
            let settings = in_view(ReadingView::Scroll);
            listening_to(cx, book, settings, overs[0].start(), |listening| {
                let around = 800.0 - view_height_in_window(listening, 800.0);
                let picture = picture_height(listening);
                for over in overs {
                    let wanted = picture * over.height;
                    let view = view_height_in_window(listening, around + wanted);
                    assert!((view - wanted).abs() < 1.0, "{view}, not {wanted}");
                    listening.without_frames(|listening| test(&over, listening));
                }
            });
        }
    }

    fn what(&self) -> String {
        format!("{:?}, a view of {} pictures", self.pictures, self.height)
    }

    fn first_word_after(&self) -> (u32, u32) {
        let (chapter, before, _) = self.pictures;
        if before == PARAGRAPHS {
            (chapter + 1, 0)
        } else {
            (chapter, before * WORDS)
        }
    }

    fn last_word_before(&self) -> (u32, u32) {
        match self.first_word_after() {
            (chapter, 0) => (chapter - 1, LAST),
            (chapter, word) => (chapter, word - 1),
        }
    }

    fn start(&self) -> (u32, u32) {
        let (chapter, word) = self.last_word_before();
        (chapter, word - 12)
    }

    fn start_again(&self, listening: &mut Listening<'_>) {
        let (chapter, word) = self.start();
        speak(&listening.backend, chapter, word);
        listening.act(|reader, cx| {
            reader.go_to(chapter, word * 5, cx);
            reader.model.listen.restart_follow();
        });
        assert!(listening.shows(chapter, word), "{}", self.what());
    }

    fn reads_on(&self, listening: &mut Listening<'_>, what: &str) {
        let (chapter, first) = self.first_word_after();
        for word in [first, first + 1, first + 12, first + WORDS] {
            listening.hear(chapter, word);
            let what = format!("{}, {what}, word {word}", self.what());
            assert!(listening.shows(chapter, word), "{what}");
            assert!(!listening.is_away(), "{what}");
        }
    }
}

fn picture_height(listening: &mut Listening<'_>) -> f32 {
    listening.reader.read_with(listening.cx, |reader, _| {
        let pages = &reader.model.pages.layouts[&1].pages;
        let mut images = pages.iter().flat_map(|page| &page.images);
        images.next().expect("a picture").rect.height
    })
}

fn view_height_in_window(listening: &mut Listening<'_>, height: f32) -> f32 {
    let window = gpui::size(px(1024.0), px(height));
    listening.without_frames(|listening| listening.cx.simulate_resize(window));
    listening.reader.read_with(listening.cx, |reader, _| {
        reader.model.pages.geometry.unwrap().view_height
    })
}

fn the_column_follows_the_voice_over(before: u32, counts: &[usize]) {
    Over::each(before, counts, |over, listening| {
        for scrolled in [0.0, 20.0, 40.0, 80.0] {
            over.start_again(listening);
            let (chapter, last) = over.last_word_before();
            listening
                .reader
                .update(listening.cx, |reader, cx| reader.scroll_by(scrolled, cx));
            listening.hear(chapter, last);
            if listening.shows(chapter, last) {
                over.reads_on(listening, &format!("scrolled {scrolled}"));
            }
        }
    });
}

fn the_column_shows_the_first_word_of_listen_on(before: u32, counts: &[usize]) {
    Over::each(before, counts, |over, listening| {
        over.start_again(listening);
        let step = picture_height(listening) / 4.0;
        for _ in 0..6 {
            listening.reader.update(listening.cx, |reader, cx| {
                reader.scroll_by(step, cx);
                reader.model.listen.restart_follow();
            });
            let (chapter, word) = over.first_word_after();
            listening.hear(chapter, word);
            assert!(listening.shows(chapter, word), "{}", over.what());
            listening.hear(over.last_word_before().0, over.last_word_before().1);
        }
        over.reads_on(listening, "after Listen");
    });
}

#[test]
fn the_column_follows_the_voice_over_pictures_of_each_height_before_the_text() {
    // Another test that loads a font starts a new layout of each open book.
    ryn_test_rules::own_process!();
    the_column_follows_the_voice_over(0, &[1, 2]);
}

#[test]
fn the_column_follows_the_voice_over_a_picture_of_each_height_in_the_text() {
    ryn_test_rules::own_process!();
    the_column_follows_the_voice_over(PARAGRAPHS / 2, &[1]);
}

#[test]
fn the_column_follows_the_voice_over_two_pictures_of_each_height_in_the_text() {
    ryn_test_rules::own_process!();
    the_column_follows_the_voice_over(PARAGRAPHS / 2, &[2]);
}

#[test]
fn the_column_follows_the_voice_over_pictures_of_each_height_after_the_text() {
    ryn_test_rules::own_process!();
    the_column_follows_the_voice_over(PARAGRAPHS, &[1, 2]);
}

#[test]
fn the_column_shows_the_first_word_of_listen_on_a_picture_before_the_text() {
    ryn_test_rules::own_process!();
    the_column_shows_the_first_word_of_listen_on(0, &[1, 2]);
}

#[test]
fn the_column_shows_the_first_word_of_listen_on_a_picture_in_the_text() {
    ryn_test_rules::own_process!();
    the_column_shows_the_first_word_of_listen_on(PARAGRAPHS / 2, &[1]);
}

#[test]
fn the_column_shows_the_first_word_of_listen_on_two_pictures_in_the_text() {
    ryn_test_rules::own_process!();
    the_column_shows_the_first_word_of_listen_on(PARAGRAPHS / 2, &[2]);
}

#[test]
fn the_column_shows_the_first_word_of_listen_on_a_picture_after_the_text() {
    ryn_test_rules::own_process!();
    the_column_shows_the_first_word_of_listen_on(PARAGRAPHS, &[1, 2]);
}

fn a_word_that_no_page_holds_closes_no_panel(cx: &mut gpui::TestAppContext, view: ReadingView) {
    for chapter in [1, LAST_CHAPTER] {
        let book = Reads {
            hides_last: Some(chapter),
            ..Reads::default()
        };
        let hidden = LAST - WORDS + 1;
        listening_to(
            cx,
            book,
            in_view(view),
            (chapter, hidden - 1),
            |listening| {
                listening.hear(chapter, hidden);
                listening.act(|reader, cx| reader.toggle_panel(ReaderPanel::Settings, cx));
                listening.hear_from_to(chapter, hidden + 1, LAST);
                let what = format!("{view:?}, chapter {chapter}");
                assert!(
                    !listening.shows(chapter, LAST),
                    "{what}: no page holds the word"
                );
                let panel = listening
                    .reader
                    .read_with(listening.cx, |reader, _| reader.panels.panel);
                assert_eq!(panel, Some(ReaderPanel::Settings), "{what}");
            },
        );
    }
}

in_each_view!(a_word_that_no_page_holds_closes_no_panel);
