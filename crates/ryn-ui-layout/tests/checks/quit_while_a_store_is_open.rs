use std::sync::{Arc, Mutex};

use crate::comic::{comic, comic_detail};
use crate::common;
use crate::reader_note_end_of_app::end;

use common::*;
use gpui::{Context, Entity, TestAppContext, VisualTestContext};
use ryn_api::*;
use ryn_ui::LibraryWindow;
use ryn_ui::comic::ComicView;
use ryn_ui::reader::ReaderView;

pub type View = Entity<LibraryWindow>;
pub type Stored = Box<dyn Fn() -> Vec<String>>;
pub type Opened<'a> = (View, &'a mut VisualTestContext, Stored);

type Step = fn(&mut TestAppContext) -> Opened<'_>;

/// A quit and the close of the window end each store with the same call, so the steps take turns with
/// the two ends.
pub fn each_ends_with_its_store_one_time(steps: &[(&str, Step, &str)]) {
    let none: [&str; 0] = [];
    let mut wrong = Vec::new();
    for turn in 0..steps.len().max(2) {
        let (what, step, value) = steps[turn % steps.len()];
        let quit = turn % 2 == 0;
        let mut cx = TestAppContext::single();
        let (view, vcx, stored) = step(&mut cx);
        assert_eq!(stored(), none, "{what}: the store must not have run yet");
        end(quit, view, vcx);
        let stored = stored();
        if stored != [value] {
            wrong.push(format!("{what}, quit: {quit}: {stored:?}, not {value}"));
        }
    }
    assert_eq!(wrong, none);
}

pub fn in_reader(
    view: &View,
    vcx: &mut VisualTestContext,
    act: impl FnOnce(&mut ReaderView, &mut Context<ReaderView>),
) {
    let reader = view.read_with(vcx, |v, _| v.reader.clone().expect("the reader is open"));
    reader.update(vcx, act);
}

fn in_comic(
    view: &View,
    vcx: &mut VisualTestContext,
    act: impl FnOnce(&mut ComicView, &mut Context<ComicView>),
) {
    let comic = view.read_with(vcx, |v, _| v.comic.clone().expect("the comic is open"));
    comic.update(vcx, act);
}

fn of_book(fake: &Fake, show: fn(&BookDetail) -> Vec<String>) -> Stored {
    let details = fake.details.clone();
    Box::new(move || show(&details.lock().unwrap()[0]))
}

fn bookmarks(detail: &BookDetail) -> Vec<String> {
    let marks = detail.bookmarks.iter();
    marks.map(|mark| mark.id.clone()).collect()
}

fn is_first_page(place: &ReadingPosition) -> bool {
    place.chapter == "c.xhtml" && place.offset == 0
}

fn places(fake: &Fake) -> Stored {
    let positions = fake.positions.clone();
    Box::new(move || {
        let stored = positions.lock().unwrap();
        let turned = stored.iter().filter(|place| !is_first_page(place));
        turned.map(|place| place.chapter.clone()).collect()
    })
}

fn highlighted(cx: &mut TestAppContext, fake: Fake) -> (View, &mut VisualTestContext) {
    let (view, vcx) = open_short_highlighted(cx, fake);
    let left = read_reader(&view, vcx, |r| {
        r.model.pages.chapters[&0].highlights[0].clone()
    });
    update_reader(&view, vcx, |r, _, cx| r.open_highlight(&left, cx));
    (view, vcx)
}

fn yellow() -> Fake {
    annotated_middlemarch(vec![anchored("left", 5, 19, HighlightColor::Yellow)])
}

fn open_comic(cx: &mut TestAppContext, book: ComicBook, show: fn(&Fake) -> Stored) -> Opened<'_> {
    let fake = Fake {
        comic: Some(book),
        ..Fake::new(vec![comic_detail()])
    };
    let stored = show(&fake);
    let (view, vcx) = open(cx, fake, Appearance::default(), WIDTH, HEIGHT);
    update(&view, vcx, |v, w, cx| {
        v.select_book(BookId(1), cx);
        v.open_reader(w, cx);
    });
    (view, vcx, stored)
}

#[test]
fn the_end_of_the_app_stores_a_change_of_a_highlight_that_did_not_run() {
    each_ends_with_its_store_one_time(&[
        (
            "a new highlight",
            |cx| {
                let fake = annotated_middlemarch(Vec::new());
                let made = fake.new_highlights.clone();
                let (view, vcx) = open_short_highlighted(cx, fake);
                in_reader(&view, vcx, |r, cx| {
                    r.select(5..19, cx);
                    r.pick_color(HighlightColor::Green, cx);
                });
                let stored = move || {
                    let made = made.lock().unwrap();
                    made.iter().map(|h| format!("{:?}", h.color)).collect()
                };
                (view, vcx, Box::new(stored))
            },
            "Green",
        ),
        (
            "a new colour",
            |cx| {
                let fake = yellow();
                let stored = of_book(&fake, |detail| {
                    let colours = detail.annotations.iter().map(|a| a.color);
                    let changed = colours.filter(|colour| *colour != HighlightColor::Yellow);
                    changed.map(|colour| format!("{colour:?}")).collect()
                });
                let (view, vcx) = highlighted(cx, fake);
                in_reader(&view, vcx, |r, cx| r.pick_color(HighlightColor::Pink, cx));
                (view, vcx, stored)
            },
            "Pink",
        ),
        (
            "the delete of a highlight",
            |cx| {
                let fake = yellow();
                let deleted = fake.deleted_highlights.clone();
                let (view, vcx) = highlighted(cx, fake);
                in_reader(&view, vcx, |r, cx| r.delete_highlight(cx));
                let stored = move || deleted.lock().unwrap().clone();
                (view, vcx, Box::new(stored))
            },
            "left",
        ),
    ]);
}

#[test]
fn the_end_of_the_app_stores_a_bookmark_whose_store_did_not_run() {
    each_ends_with_its_store_one_time(&[
        (
            "a bookmark of a book",
            |cx| {
                let fake = annotated_middlemarch(Vec::new());
                let stored = of_book(&fake, bookmarks);
                let (view, vcx) = open_short_highlighted(cx, fake);
                in_reader(&view, vcx, |r, cx| r.toggle_bookmark(cx));
                (view, vcx, stored)
            },
            "c.xhtml:0",
        ),
        (
            "a bookmark of a comic",
            |cx| {
                let book = comic(ReadingDirection::LeftToRight);
                let (view, vcx, stored) = open_comic(cx, book, |fake| of_book(fake, bookmarks));
                in_comic(&view, vcx, |c, cx| c.toggle_bookmark(cx));
                (view, vcx, stored)
            },
            "p01.jpg:0",
        ),
    ]);
}

#[test]
fn the_end_of_the_app_stores_the_remove_of_a_bookmark_that_did_not_run() {
    fn mark(position: ReadingPosition) -> Bookmark {
        Bookmark {
            id: "first".into(),
            position,
            title: None,
            text: String::new(),
            created: Timestamp::now(),
        }
    }
    fn removed(fake: &Fake) -> Stored {
        fake.details.lock().unwrap()[0].bookmarks = vec![mark(ReadingPosition {
            chapter: "any".into(),
            offset: 0,
        })];
        of_book(fake, |detail| match detail.bookmarks.is_empty() {
            true => vec!["removed".into()],
            false => Vec::new(),
        })
    }
    each_ends_with_its_store_one_time(&[
        (
            "a book",
            |cx| {
                let fake = middlemarch();
                let stored = removed(&fake);
                let chapter = chapter(PROSE, PARAGRAPHS, vec![]);
                let mut book = reader_book("Middlemarch", &chapter, 1);
                book.bookmarks = vec![mark(ReadingPosition {
                    chapter: "c.xhtml".into(),
                    offset: 0,
                })];
                let (view, vcx) = open_reader(cx, fake, book, chapter, WIDTH, HEIGHT);
                in_reader(&view, vcx, |r, cx| r.toggle_bookmark(cx));
                (view, vcx, stored)
            },
            "removed",
        ),
        (
            "a comic",
            |cx| {
                let mut book = comic(ReadingDirection::LeftToRight);
                book.set_bookmarks(vec![mark(book.position_of(0))]);
                let (view, vcx, stored) = open_comic(cx, book, removed);
                in_comic(&view, vcx, |c, cx| c.toggle_bookmark(cx));
                (view, vcx, stored)
            },
            "removed",
        ),
    ]);
}

#[test]
fn the_end_of_the_app_stores_a_change_of_the_selected_books_that_did_not_run() {
    fn change(
        cx: &mut TestAppContext,
        change: fn(&mut LibraryWindow, &mut Context<LibraryWindow>),
    ) -> Opened<'_> {
        let fake = two_books_counted();
        let stored = fake.stored_for_many.clone();
        let (view, vcx) = open(cx, fake, Appearance::default(), WIDTH, HEIGHT);
        update(&view, vcx, |v, _, cx| v.select_all_books(cx));
        view.update(vcx, change);
        (view, vcx, Box::new(move || stored.lock().unwrap().clone()))
    }
    each_ends_with_its_store_one_time(&[
        (
            "the status",
            |cx| {
                change(cx, |v, cx| {
                    v.set_selection_status(Some(ReadingStatus::Read), cx)
                })
            },
            "2 books: Some(Read)",
        ),
        (
            "the shelf",
            |cx| {
                change(cx, |v, cx| {
                    v.set_selection_shelf("Victorian".into(), true, None, cx)
                })
            },
            "2 books: Victorian true",
        ),
    ]);
}

#[test]
fn the_end_of_the_app_stores_the_place_of_a_page_turn_that_did_not_run() {
    each_ends_with_its_store_one_time(&[
        (
            "a book",
            |cx| {
                let fake = middlemarch();
                let stored = places(&fake);
                let (view, vcx) = open_short_with_highlights(cx, fake, Vec::new());
                in_reader(&view, vcx, |r, cx| r.next_page(cx));
                (view, vcx, stored)
            },
            "c.xhtml",
        ),
        (
            "a book that closed",
            |cx| {
                let fake = middlemarch();
                let stored = places(&fake);
                let (view, vcx) = open_short_with_highlights(cx, fake, Vec::new());
                in_reader(&view, vcx, |r, cx| {
                    r.next_page(cx);
                    r.close_book(cx);
                });
                (view, vcx, stored)
            },
            "c.xhtml",
        ),
        (
            "a book with a link followed soon after a jump",
            |cx| {
                let fake = middlemarch();
                let stored = places(&fake);
                let (view, vcx) = open_short_with_highlights(cx, fake, Vec::new());
                in_reader(&view, vcx, |r, cx| {
                    r.go_to(0, 2000, cx);
                    r.follow_link(&LinkTarget::default(), cx);
                });
                (view, vcx, stored)
            },
            "c.xhtml",
        ),
    ]);
}

#[test]
fn the_end_of_the_app_stores_the_place_of_a_page_turn_of_a_comic_that_did_not_run() {
    each_ends_with_its_store_one_time(&[
        (
            "a comic",
            |cx| {
                let book = comic(ReadingDirection::LeftToRight);
                let (view, vcx, stored) = open_comic(cx, book, places);
                in_comic(&view, vcx, |c, cx| c.next_page(cx));
                (view, vcx, stored)
            },
            "p03.jpg",
        ),
        (
            "a comic that closed",
            |cx| {
                let book = comic(ReadingDirection::LeftToRight);
                let (view, vcx, stored) = open_comic(cx, book, places);
                in_comic(&view, vcx, |c, cx| {
                    c.next_page(cx);
                    c.close(cx);
                });
                (view, vcx, stored)
            },
            "p03.jpg",
        ),
    ]);
}

#[test]
fn the_end_of_the_app_stores_a_place_again_whose_store_failed() {
    fn again(places_fail: &Arc<Mutex<bool>>, vcx: &mut VisualTestContext) {
        settle(vcx);
        *places_fail.lock().unwrap() = false;
    }
    each_ends_with_its_store_one_time(&[
        (
            "a comic",
            |cx| {
                let fake = Fake {
                    comic: Some(comic(ReadingDirection::LeftToRight)),
                    ..Fake::new(vec![comic_detail()])
                };
                let (stored, fails) = (places(&fake), fake.places_fail.clone());
                let (view, vcx) = open(cx, fake, Appearance::default(), WIDTH, HEIGHT);
                update(&view, vcx, |v, w, cx| {
                    v.select_book(BookId(1), cx);
                    v.open_reader(w, cx);
                });
                *fails.lock().unwrap() = true;
                in_comic(&view, vcx, |c, cx| c.next_page(cx));
                again(&fails, vcx);
                (view, vcx, stored)
            },
            "p03.jpg",
        ),
        (
            "a book",
            |cx| {
                let fake = middlemarch();
                let (stored, fails) = (places(&fake), fake.places_fail.clone());
                let (view, vcx) = open_short_with_highlights(cx, fake, Vec::new());
                *fails.lock().unwrap() = true;
                in_reader(&view, vcx, |r, cx| r.next_page(cx));
                again(&fails, vcx);
                (view, vcx, stored)
            },
            "c.xhtml",
        ),
    ]);
}
