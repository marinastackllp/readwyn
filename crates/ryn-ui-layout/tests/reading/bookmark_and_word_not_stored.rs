use std::time::Duration;

use crate::common;
use crate::common::comic::{comic, comic_detail};

use common::*;
use gpui::accesskit::Role;
use gpui::{Entity, TestAppContext, VisualTestContext};
use ryn_api::*;
use ryn_ui::LibraryWindow;

type Step = fn(&mut TestAppContext, Fake, bool) -> (Entity<LibraryWindow>, &mut VisualTestContext);

const NEW_WORD: Step = |cx, fake, close| toggle_word(cx, fake, false, close);

const NO_WORD: Step = |cx, fake, close| toggle_word(cx, fake, true, close);

const NEW_BOOKMARK: Step = |cx, fake, close| toggle_book_bookmark(cx, fake, Vec::new(), close);

const NO_BOOKMARK: Step = |cx, fake, close| {
    let first = ReadingPosition {
        chapter: "c.xhtml".into(),
        offset: 0,
    };
    toggle_book_bookmark(cx, fake, vec![bookmark(first)], close)
};

const NEW_BOOKMARK_OF_A_COMIC: Step =
    |cx, fake, close| toggle_comic_bookmark(cx, fake, comic(ReadingDirection::LeftToRight), close);

const NO_BOOKMARK_OF_A_COMIC: Step = |cx, fake, close| {
    let mut comic = comic(ReadingDirection::LeftToRight);
    comic.set_bookmarks(vec![bookmark(comic.position_of(0))]);
    toggle_comic_bookmark(cx, fake, comic, close)
};

fn bookmark(position: ReadingPosition) -> Bookmark {
    Bookmark {
        id: "first".into(),
        position,
        title: None,
        text: String::new(),
        created: Timestamp::now(),
    }
}

fn toggle_book_bookmark(
    cx: &mut TestAppContext,
    fake: Fake,
    bookmarks: Vec<Bookmark>,
    close: bool,
) -> (Entity<LibraryWindow>, &mut VisualTestContext) {
    let chapter = chapter(PROSE, 4, vec![]);
    let mut book = reader_book("Middlemarch", &chapter, 1);
    book.bookmarks = bookmarks;
    let (view, vcx) = open_reader(cx, fake, book, chapter, WIDTH, HEIGHT);
    update_reader(&view, vcx, |r, _, cx| {
        r.toggle_bookmark(cx);
        if close {
            r.close_book(cx);
        }
    });
    (view, vcx)
}

fn toggle_comic_bookmark(
    cx: &mut TestAppContext,
    mut fake: Fake,
    comic: ComicBook,
    close: bool,
) -> (Entity<LibraryWindow>, &mut VisualTestContext) {
    *fake.details.lock().unwrap() = vec![comic_detail()];
    fake.comic = Some(comic);
    let (view, vcx) = open(cx, fake, Appearance::default(), WIDTH, HEIGHT);
    update(&view, vcx, |v, w, cx| {
        v.select_book(BookId(1), cx);
        v.open_reader(w, cx);
    });
    settle(vcx);
    let comic = view.read_with(vcx, |v, _| v.comic.clone().expect("the comic is open"));
    comic.update(vcx, |c, cx| {
        c.toggle_bookmark(cx);
        if close {
            c.close(cx);
        }
    });
    (view, vcx)
}

pub fn look_up_word(
    cx: &mut TestAppContext,
    mut fake: Fake,
    saved: bool,
) -> (Entity<LibraryWindow>, &mut VisualTestContext) {
    fake.lookup = Some(Lookup {
        source: "Open English WordNet".into(),
        sources: vec!["Open English WordNet".into()],
        readings: vec![Reading {
            text: "discouragement".into(),
            start: 5,
            end: 19,
            entry: Some(Entry {
                headword: "discouragement".into(),
                source: "Open English WordNet".into(),
                ..Entry::default()
            }),
            saved,
        }],
    });
    let (view, vcx) = open_short_with_highlights(cx, fake, Vec::new());
    update_reader(&view, vcx, |r, _, cx| r.look_up_at(5, cx));
    (view, vcx)
}

fn toggle_word(
    cx: &mut TestAppContext,
    fake: Fake,
    saved: bool,
    close: bool,
) -> (Entity<LibraryWindow>, &mut VisualTestContext) {
    let (view, vcx) = look_up_word(cx, fake, saved);
    update_reader(&view, vcx, |r, _, cx| {
        assert!(r.model.saved_word_request().is_some(), "the word is found");
        r.toggle_saved_word(cx);
        if close {
            r.close_book(cx);
        }
    });
    (view, vcx)
}

fn messages(step: Step, fails: bool, close: bool) -> Vec<String> {
    let mut cx = TestAppContext::single();
    let fake = middlemarch();
    *fake.bookmarks_and_words_fail.lock().unwrap() = fails;
    let (view, vcx) = step(&mut cx, fake, close);
    vcx.update(|window, _| window.set_a11y_forced(true));
    vcx.executor().advance_clock(Duration::from_secs(20));
    settle(vcx);
    let open = view.read_with(vcx, |v, _| v.reader.is_some() || v.comic.is_some());
    assert_eq!(open, !close);
    names_of_role(vcx, Role::Alert)
}

fn assert_says(shown: Vec<String>, not_done: &str) {
    assert_eq!(
        shown,
        [format!("{not_done} The other computer is offline.")]
    );
}

#[test]
fn a_new_bookmark_that_is_not_stored_after_the_book_closed_says_so_in_the_window() {
    assert_says(
        messages(NEW_BOOKMARK, true, true),
        "The bookmark was not saved.",
    );
}

#[test]
fn the_remove_of_a_bookmark_that_is_not_stored_after_the_book_closed_says_so_in_the_window() {
    assert_says(
        messages(NO_BOOKMARK, true, true),
        "The bookmark was not removed.",
    );
}

#[test]
fn a_new_bookmark_of_a_comic_that_is_not_stored_after_the_book_closed_says_so_in_the_window() {
    assert_says(
        messages(NEW_BOOKMARK_OF_A_COMIC, true, true),
        "The bookmark was not saved.",
    );
}

#[test]
fn the_remove_of_a_bookmark_of_a_comic_that_is_not_stored_after_the_book_closed_says_so_in_the_window()
 {
    assert_says(
        messages(NO_BOOKMARK_OF_A_COMIC, true, true),
        "The bookmark was not removed.",
    );
}

#[test]
fn a_saved_word_that_is_not_stored_after_the_book_closed_says_so_in_the_window() {
    assert_says(messages(NEW_WORD, true, true), "The word was not saved.");
}

#[test]
fn a_new_bookmark_that_is_not_stored_in_the_open_book_says_so_in_the_book() {
    assert_says(
        messages(NEW_BOOKMARK, true, false),
        "The bookmark was not saved.",
    );
}

#[test]
fn the_remove_of_a_bookmark_that_is_not_stored_in_the_open_book_says_so_in_the_book() {
    assert_says(
        messages(NO_BOOKMARK, true, false),
        "The bookmark was not removed.",
    );
}

#[test]
fn a_new_bookmark_of_a_comic_that_is_not_stored_in_the_open_book_says_so_in_the_book() {
    assert_says(
        messages(NEW_BOOKMARK_OF_A_COMIC, true, false),
        "The bookmark was not saved.",
    );
}

#[test]
fn the_remove_of_a_bookmark_of_a_comic_that_is_not_stored_in_the_open_book_says_so_in_the_book() {
    assert_says(
        messages(NO_BOOKMARK_OF_A_COMIC, true, false),
        "The bookmark was not removed.",
    );
}

#[test]
fn a_saved_word_that_is_not_stored_in_the_open_book_says_so_in_the_book() {
    assert_says(messages(NEW_WORD, true, false), "The word was not saved.");
}

fn assert_silent(shown: Vec<String>) {
    assert!(shown.is_empty(), "{shown:?}");
}

#[test]
fn a_new_bookmark_that_is_stored_after_the_book_closed_shows_no_message() {
    assert_silent(messages(NEW_BOOKMARK, false, true));
}

#[test]
fn the_remove_of_a_bookmark_that_is_stored_after_the_book_closed_shows_no_message() {
    assert_silent(messages(NO_BOOKMARK, false, true));
}

#[test]
fn a_new_bookmark_of_a_comic_that_is_stored_after_the_book_closed_shows_no_message() {
    assert_silent(messages(NEW_BOOKMARK_OF_A_COMIC, false, true));
}

#[test]
fn the_remove_of_a_bookmark_of_a_comic_that_is_stored_after_the_book_closed_shows_no_message() {
    assert_silent(messages(NO_BOOKMARK_OF_A_COMIC, false, true));
}

#[test]
fn a_saved_word_that_is_stored_after_the_book_closed_shows_no_message() {
    assert_silent(messages(NEW_WORD, false, true));
}

#[test]
fn the_remove_of_a_saved_word_that_is_not_stored_after_the_book_closed_says_so_in_the_window() {
    assert_says(messages(NO_WORD, true, true), "The word was not removed.");
}

#[test]
fn the_remove_of_a_saved_word_that_is_not_stored_in_the_open_book_says_so_in_the_book() {
    assert_says(messages(NO_WORD, true, false), "The word was not removed.");
}

#[test]
fn the_remove_of_a_saved_word_that_is_stored_after_the_book_closed_shows_no_message() {
    assert_silent(messages(NO_WORD, false, true));
}
