use crate::common;

use std::time::Duration;

use common::*;
use gpui::{Entity, TestAppContext, VisualTestContext};
use ryn_api::*;
use ryn_ui::LibraryWindow;

fn finds_a_hundred() -> Fake {
    let mut fake = middlemarch();
    let length = PROSE.chars().count() as u32 + 1;
    fake.book_matches = (0..100)
        .map(|i| BookMatch {
            chapter: 0,
            start: i * length,
            end: i * length + 4,
        })
        .collect();
    fake.book_context = Some(MatchContext {
        before: String::new(),
        text: "Some".into(),
        after: " discouragement".into(),
        chapter_title: None,
        percent: 1.0,
    });
    fake
}

fn open_found(
    cx: &mut TestAppContext,
    fake: Fake,
) -> (Entity<LibraryWindow>, &mut VisualTestContext) {
    let chapter = chapter(PROSE, 100, vec![]);
    let book = reader_book("Middlemarch", &chapter, 0);
    let (view, vcx) = open_reader(cx, fake, book, chapter, 1280., 800.);
    update_reader(&view, vcx, |r, _, cx| r.start_find("some", None, true, cx));
    assert!(read_reader(&view, vcx, |r| r.find_done("some")));
    (view, vcx)
}

fn scroll_to_row_40(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext) {
    update_reader(view, vcx, |r, _, cx| {
        r.show_match(40, cx);
        r.model.find.as_mut().unwrap().list_open = true;
        cx.notify();
    });
}

fn row_40_has_its_text(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext) -> bool {
    read_reader(view, vcx, |r| {
        r.model.find.as_ref().unwrap().contexts.contains_key(&40)
    })
}

#[test]
fn a_row_whose_text_failed_once_gets_it_after_the_connection_is_back() {
    let mut cx = TestAppContext::single();
    let fake = finds_a_hundred();
    let (failures, calls) = (fake.book_find_failures.clone(), fake.context_calls.clone());
    let (view, vcx) = open_found(&mut cx, fake);
    *failures.lock().unwrap() = 1;
    let before = calls.lock().unwrap().len();
    scroll_to_row_40(&view, vcx);
    assert_eq!(calls.lock().unwrap().len(), before + 1);
    assert!(!row_40_has_its_text(&view, vcx));
    assert!(read_reader(&view, vcx, |r| r
        .model
        .doc
        .notices
        .shown()
        .is_some_and(|n| n.error)));
    vcx.executor().advance_clock(Duration::from_secs(10));
    settle(vcx);
    assert!(row_40_has_its_text(&view, vcx));
    assert_eq!(calls.lock().unwrap().len(), before + 2);
}

#[test]
fn a_search_that_fails_leaves_no_matches_of_the_word_before() {
    let mut cx = TestAppContext::single();
    let fake = finds_a_hundred();
    let failures = fake.book_find_failures.clone();
    let (view, vcx) = open_found(&mut cx, fake);
    *failures.lock().unwrap() = 1;
    press(vcx, "x");
    assert_eq!(*failures.lock().unwrap(), 0, "the letter started a search");
    read_reader(&view, vcx, |r| {
        let find = r.model.find.as_ref().unwrap();
        assert!(!find.searching);
        assert_eq!(find.matches, vec![]);
        assert_eq!(find.position_text(), None);
    });
}
