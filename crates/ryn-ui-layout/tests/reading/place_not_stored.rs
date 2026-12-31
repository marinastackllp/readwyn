use std::time::Duration;

use crate::common;
use crate::common::comic::{comic, comic_detail};

use common::*;
use gpui::accesskit::Role;
use gpui::{Entity, TestAppContext, VisualTestContext};
use ryn_api::*;
use ryn_ui::LibraryWindow;

const AWAY: &str = "Your place was not saved. The drive is away.";

type View = Entity<LibraryWindow>;

fn open_book(
    cx: &mut TestAppContext,
    is_comic: bool,
    mut fake: Fake,
) -> (View, &mut VisualTestContext) {
    if !is_comic {
        // The turn still runs at the close, so the close stores its place.
        fake.reader_settings.page_turn = PageTurn::Slide;
        let chapter = chapter(PROSE, PARAGRAPHS, vec![]);
        let book = reader_book("Middlemarch", &chapter, 1);
        return open_reader(cx, fake, book, chapter, WIDTH, HEIGHT);
    }
    *fake.details.lock().unwrap() = vec![comic_detail()];
    let fake = Fake {
        comic: Some(comic(ReadingDirection::LeftToRight)),
        ..fake
    };
    let (view, vcx) = open(cx, fake, Appearance::default(), WIDTH, HEIGHT);
    update(&view, vcx, |v, w, cx| {
        v.select_book(BookId(1), cx);
        v.open_reader(w, cx);
    });
    settle(vcx);
    (view, vcx)
}

fn turn_page(view: &View, vcx: &mut VisualTestContext) {
    let (reader, comic) = view.read_with(vcx, |v, _| (v.reader.clone(), v.comic.clone()));
    match (reader, comic) {
        (Some(reader), _) => reader.update(vcx, |r, cx| r.next_page(cx)),
        (_, Some(comic)) => comic.update(vcx, |c, cx| c.next_page(cx)),
        _ => panic!("no book is open"),
    }
}

fn close_book(view: &View, vcx: &mut VisualTestContext) {
    let (reader, comic) = view.read_with(vcx, |v, _| (v.reader.clone(), v.comic.clone()));
    match (reader, comic) {
        (Some(reader), _) => reader.update(vcx, |r, cx| r.close_book(cx)),
        (_, Some(comic)) => comic.update(vcx, |c, cx| c.close(cx)),
        _ => panic!("no book is open"),
    }
}

fn alerts(vcx: &mut VisualTestContext) -> Vec<String> {
    vcx.update(|window, _| window.set_a11y_forced(true));
    vcx.executor().advance_clock(Duration::from_secs(20));
    settle(vcx);
    names_of_role(vcx, Role::Alert)
}

fn alerts_after_close(is_comic: bool, place_fails: bool, list_fails: bool) -> Vec<String> {
    let mut cx = TestAppContext::single();
    let fake = middlemarch();
    let (places, lists) = (fake.places_fail.clone(), fake.lists_fail.clone());
    let (view, vcx) = open_book(&mut cx, is_comic, fake);
    *places.lock().unwrap() = place_fails;
    *lists.lock().unwrap() = list_fails;
    turn_page(&view, vcx);
    close_book(&view, vcx);
    settle(vcx);
    assert!(view.read_with(vcx, |v, _| v.reader.is_none() && v.comic.is_none()));
    alerts(vcx)
}

#[test]
fn a_place_that_the_close_could_not_store_says_so_in_the_window() {
    for (is_comic, list_fails) in [(false, false), (false, true), (true, false)] {
        let shown = alerts_after_close(is_comic, true, list_fails);
        let said = if list_fails {
            format!("{AWAY} The list of books was not updated. The disk is full.")
        } else {
            AWAY.to_owned()
        };
        assert_eq!(shown, [said], "comic: {is_comic}, list fails: {list_fails}");
    }
}

#[test]
fn a_close_that_stores_the_place_shows_no_message() {
    for is_comic in [false, true] {
        let shown = alerts_after_close(is_comic, false, false);
        assert_eq!(shown, Vec::<String>::new(), "comic: {is_comic}");
    }
}

#[test]
fn a_place_that_failed_in_the_open_book_and_at_the_close_says_so_again() {
    let mut cx = TestAppContext::single();
    let fake = middlemarch();
    let places = fake.places_fail.clone();
    let (view, vcx) = open_book(&mut cx, true, fake);
    *places.lock().unwrap() = true;
    turn_page(&view, vcx);
    settle(vcx);
    assert_eq!(alerts(vcx), [AWAY], "in the open book");
    close_book(&view, vcx);
    settle(vcx);
    assert_eq!(alerts(vcx), [AWAY], "in the window");
}

fn assert_the_failure_of_the_place_shows(is_comic: bool) {
    let mut cx = TestAppContext::single();
    let mut fake = middlemarch();
    let places = fake.places_fail.clone();
    let text = chapter(PROSE, PARAGRAPHS, vec![]);
    let book = reader_book("Frankenstein", &text, 1);
    *fake.opening.lock().unwrap() = Some(Ok(FileOpening::Outside(Box::new(OpenFile {
        id: FileId(9),
        copy: "/cache/opened-files/9/Frankenstein.epub".into(),
        content: FileContent::Book(book.clone()),
    }))));
    fake.reader = Some((book, text));
    let (view, vcx) = open_book(&mut cx, is_comic, fake);
    *places.lock().unwrap() = true;
    turn_page(&view, vcx);
    update(&view, vcx, |v, _, cx| {
        v.open_book_files(vec!["/Downloads/Frankenstein.epub".into()], cx)
    });
    settle(vcx);
    let title = read_reader(&view, vcx, |r| r.model.doc.book.title.clone());
    assert_eq!(title, "Frankenstein");
    assert_eq!(alerts(vcx), [AWAY], "comic: {is_comic}");
}

#[test]
fn a_file_that_takes_the_place_of_the_book_shows_the_failure_of_its_place() {
    assert_the_failure_of_the_place_shows(false);
}

#[test]
fn a_file_that_takes_the_place_of_a_comic_shows_the_failure_of_its_place() {
    assert_the_failure_of_the_place_shows(true);
}
