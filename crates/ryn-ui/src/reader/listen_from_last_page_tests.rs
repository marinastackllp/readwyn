use super::finished_book_tests::{book_that_opens_at, turn_to_the_end};
use super::page_follows_tests::{
    LAST, LAST_CHAPTER, Listening, VIEWS, in_each_view, in_view, listening_to,
};
use super::without_frames_tests::{Reads, WORDS, path_of, speak};
use super::*;

fn starts_at_the_top(
    listening: &mut Listening<'_>,
    listen: fn(&mut ReaderView, &mut Context<ReaderView>),
    what: &str,
) -> (u32, u32) {
    let top = listening.reader.read_with(listening.cx, |reader, _| {
        reader.model.first_line_in_view().expect("a line")
    });
    speak(&listening.backend, top.0, top.1.div_ceil(5));
    listening.act(listen);
    let asked = listening.backend.asked.lock().unwrap().clone();
    let asked = asked.map(|place| (place.chapter, place.offset));
    assert_eq!(asked, Some((path_of(top.0), top.1)), "{what}");
    (top.0, top.1.div_ceil(5))
}

fn listen_on_the_last_page(listening: &mut Listening<'_>, last: (u32, u32), end: u32, what: &str) {
    assert_eq!(listening.percent(), 100, "{what}");
    let (chapter, word) = starts_at_the_top(listening, ReaderView::toggle_listen, what);
    assert!(
        (chapter, word + 20) < last,
        "{what}: more than the last words"
    );
    listening.hear(chapter, word + 10);
    assert_eq!(listening.percent(), 100, "{what}: the voice reads");
    listening.act(ReaderView::stop_listening);
    let stored = Some((path_of(LAST_CHAPTER), end));
    assert_eq!(listening.stored(), stored, "{what}: a stop in the middle");

    let (chapter, word) = starts_at_the_top(listening, ReaderView::toggle_listen, what);
    listening.hear(chapter, word + 10);
    listening.hear(last.0, last.1);
    assert_eq!(listening.percent(), 100, "{what}: the last word");
    listening.act(ReaderView::close_book);
    assert_eq!(listening.stored(), stored, "{what}: the close");
}

fn listen_starts_at_the_top_of_the_last_page_of_a_finished_book(
    cx: &mut gpui::TestAppContext,
    view: ReadingView,
) {
    let start = (LAST_CHAPTER, 360);
    listening_to(cx, Reads::default(), in_view(view), start, |listening| {
        listening.act(ReaderView::stop_listening);
        turn_to_the_end(listening);
        let end = (LAST + 1) * 5;
        listen_on_the_last_page(listening, (LAST_CHAPTER, LAST), end, "a turn to the end");
    });
}

in_each_view!(listen_starts_at_the_top_of_the_last_page_of_a_finished_book);

#[gpui::test]
fn listen_starts_at_the_top_of_the_last_page_of_a_finished_book_that_opens_again(
    cx: &mut gpui::TestAppContext,
) {
    for view in VIEWS {
        let end = (LAST + 1) * 5;
        let book = Reads::default();
        book_that_opens_at(cx, book, view, (LAST_CHAPTER, end), |listening| {
            listen_on_the_last_page(listening, (LAST_CHAPTER, LAST), end, "opened again");
        });
    }
}

#[gpui::test]
fn listen_starts_in_the_chapter_at_the_top_if_the_last_chapter_is_lower_than_the_view(
    cx: &mut gpui::TestAppContext,
) {
    let book = Reads {
        short: Some((LAST_CHAPTER, 2)),
        ..Reads::default()
    };
    let settings = in_view(ReadingView::Scroll);
    let start = (LAST_CHAPTER - 1, LAST - 60);
    listening_to(cx, book, settings, start, |listening| {
        listening.act(ReaderView::stop_listening);
        turn_to_the_end(listening);
        let (chapter, _) = listening.first_shown();
        assert_eq!(chapter, LAST_CHAPTER - 1, "the chapter before shows");
        let words = 2 * WORDS;
        let last = (LAST_CHAPTER, words - 1);
        listen_on_the_last_page(listening, last, words * 5, "a low last chapter");
    });
}

#[gpui::test]
fn listen_here_starts_at_the_top_of_the_last_page(cx: &mut gpui::TestAppContext) {
    let settings = in_view(ReadingView::Scroll);
    listening_to(cx, Reads::default(), settings, (1, 0), |listening| {
        turn_to_the_end(listening);
        assert!(listening.is_away());
        starts_at_the_top(listening, ReaderView::listen_from_page, "Listen here");
    });
}
