use crate::common;

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use common::*;
use gpui::{Entity, TestAppContext, VisualTestContext, px, size};
use ryn_api::PageTurn;
use ryn_ui::LibraryWindow;
use ryn_ui::reader::ReaderView;

type Calls = Arc<Mutex<HashMap<u32, u32>>>;

fn open_failing<'a>(
    cx: &'a mut TestAppContext,
    paragraphs: usize,
    chapters: usize,
    failures: &[(u32, u32)],
) -> (Entity<LibraryWindow>, &'a mut VisualTestContext, Calls) {
    let mut fake = middlemarch();
    fake.reader_settings.page_turn = PageTurn::Slide;
    fake.chapter_failures
        .lock()
        .unwrap()
        .extend(failures.iter().copied());
    let calls = fake.chapter_calls.clone();
    let chapter = chapter(PROSE, paragraphs, vec![]);
    let mut book = reader_book("Middlemarch", &chapter, 0);
    book.chapters = (0..chapters).map(|i| format!("c{i}.xhtml")).collect();
    book.chapter_lengths = vec![chapter.length; chapters];
    let (view, vcx) = open_reader(cx, fake, book, chapter, 1280., 800.);
    (view, vcx, calls)
}

fn wait_until(
    view: &Entity<LibraryWindow>,
    vcx: &mut VisualTestContext,
    seconds: u64,
    done: impl Fn(&ReaderView) -> bool,
) -> bool {
    // A long wait looks two times in a second: a message shows for some seconds.
    let step = if seconds > 10 { 500 } else { 50 };
    for _ in 0..seconds * 1000 / step {
        if read_reader(view, vcx, |r| done(r)) {
            return true;
        }
        vcx.executor().advance_clock(Duration::from_millis(step));
        vcx.run_until_parked();
    }
    false
}

fn asked(calls: &Calls, chapter: u32) -> u32 {
    calls.lock().unwrap().get(&chapter).copied().unwrap_or(0)
}

fn shows_error(r: &ReaderView) -> bool {
    r.model.doc.notices.shown().is_some_and(|n| n.error)
}

#[test]
fn a_chapter_that_failed_once_loads_when_the_user_goes_to_it() {
    let mut cx = TestAppContext::single();
    let (view, vcx, calls) = open_failing(&mut cx, 10, 3, &[(1, 1)]);
    assert!(wait_until(&view, vcx, 2, shows_error));
    assert_eq!(asked(&calls, 1), 1);
    update_reader(&view, vcx, |r, _, cx| r.go_to(1, 0, cx));
    assert!(read_reader(&view, vcx, |r| r.layout(1).is_some()));
    assert!(!read_reader(&view, vcx, |r| r.is_loading()));
    assert_eq!(asked(&calls, 1), 2);
}

#[test]
fn a_book_gets_its_page_total_after_the_connection_drops_for_four_chapters() {
    let mut cx = TestAppContext::single();
    let (view, vcx, _) = open_failing(&mut cx, 10, 8, &[(1, 1), (2, 1), (3, 1), (4, 1)]);
    assert!(wait_until(&view, vcx, 30, |r| (0..8)
        .all(|c| r.page_count(c).is_some())));
}

#[test]
fn four_chapters_that_never_load_do_not_stop_the_count_of_the_others() {
    const NEVER: u32 = u32::MAX;
    let mut cx = TestAppContext::single();
    let failures = [(1, NEVER), (2, NEVER), (3, NEVER), (4, NEVER)];
    let (view, vcx, _) = open_failing(&mut cx, 10, 8, &failures);
    assert!(wait_until(&view, vcx, 30, |r| (5..8)
        .all(|c| r.page_count(c).is_some())));
}

#[test]
fn a_turn_to_a_chapter_that_failed_shows_it_after_the_connection_is_back() {
    let mut cx = TestAppContext::single();
    let (view, vcx, _) = open_failing(&mut cx, 2, 2, &[(1, 2)]);
    assert!(wait_until(&view, vcx, 2, shows_error));
    update_reader(&view, vcx, |r, _, cx| r.next_page(cx));
    assert!(read_reader(&view, vcx, |r| r.is_turning()));
    assert!(wait_until(&view, vcx, 30, |r| r.layout(1).is_some()));
}

#[test]
fn a_chapter_that_never_loads_is_asked_for_rarely_and_says_its_error_once() {
    let mut cx = TestAppContext::single();
    let (view, vcx, calls) = open_failing(&mut cx, 10, 3, &[(1, u32::MAX)]);
    update_reader(&view, vcx, |r, _, cx| r.go_to(1, 0, cx));
    assert!(wait_until(&view, vcx, 2, shows_error));
    update_reader(&view, vcx, |r, _, cx| {
        r.model.doc.notices.end();
        cx.notify();
    });
    let before = asked(&calls, 1);
    assert!(!wait_until(&view, vcx, 60, shows_error));
    let asked = asked(&calls, 1) - before;
    assert!((1..=20).contains(&asked), "{asked} loads in a minute");
}

type Act = fn(&Entity<LibraryWindow>, &mut VisualTestContext);

#[test]
fn the_last_page_that_loads_late_reads_the_book_also_in_a_narrower_window() {
    assert_the_late_page_reads_the_book(2, |_, vcx| {
        vcx.simulate_resize(size(px(1200.), px(800.)));
    });
}

#[test]
fn the_last_page_that_loads_late_reads_the_book_also_beside_the_contents() {
    assert_the_late_page_reads_the_book(2, |view, vcx| {
        update_reader(view, vcx, |r, _, cx| r.toggle_contents(cx));
    });
}

#[test]
fn the_last_page_that_loads_late_reads_the_book_also_in_a_larger_text() {
    assert_the_late_page_reads_the_book(1, |view, vcx| {
        update_reader(view, vcx, |r, _, cx| {
            let settings = ryn_api::ReaderSettings {
                font_size: Some(19.),
                ..r.model.doc.settings
            };
            r.set_settings(settings, cx);
        });
    });
}

fn assert_the_late_page_reads_the_book(chapters: u32, act: Act) {
    let last = chapters - 1;
    let mut fake = middlemarch();
    fake.reader_settings.page_turn = ryn_api::PageTurn::None;
    fake.chapter_failures.lock().unwrap().insert(last, 3);
    let positions = fake.positions.clone();
    let chapter = chapter(PROSE, 2, vec![]);
    let mut book = reader_book("Middlemarch", &chapter, 0);
    book.chapters = (0..chapters).map(|i| format!("c{i}.xhtml")).collect();
    book.chapter_lengths = vec![chapter.length - 1; chapters as usize];
    let mut cx = TestAppContext::single();
    fake.reader = Some((book, chapter));
    let (view, vcx) = open(&mut cx, fake, ryn_api::Appearance::default(), 1280., 800.);
    update(&view, vcx, |v, w, cx| {
        v.select_book(ryn_api::BookId(1), cx);
        v.open_reader(w, cx);
    });
    settle(vcx);
    if last > 0 {
        update_reader(&view, vcx, |r, _, cx| r.next_page(cx));
        settle(vcx);
    }
    let loaded = |r: &ReaderView| r.layout(last).is_some();
    assert!(!read_reader(&view, vcx, loaded), "loads late");
    act(&view, vcx);
    settle(vcx);
    assert!(wait_until(&view, vcx, 60, loaded), "loads");
    settle(vcx);
    assert_eq!(read_reader(&view, vcx, |r| r.percent()), 100);
    let stored = positions.lock().unwrap().last().cloned();
    let stored = stored.expect("a stored place");
    assert_eq!(stored.chapter, format!("c{last}.xhtml"));
    let end = read_reader(&view, vcx, |r| {
        r.layout(last).unwrap().pages.last().unwrap().end
    });
    assert_eq!(stored.offset, end);
}

#[test]
fn a_turn_back_and_then_the_view_scroll_show_the_end_of_a_chapter_that_loads_late() {
    let (place, last) = ryn_test_rules::cpu::within(
        Duration::from_secs(2),
        "the view Scroll before the chapter loads",
        || {
            let mut fake = middlemarch();
            fake.reader_settings.page_turn = PageTurn::None;
            fake.chapter_failures.lock().unwrap().insert(0, 3);
            let chapter = chapter(PROSE, 40, vec![]);
            let mut book = reader_book("Middlemarch", &chapter, 0);
            book.chapters = vec!["c0.xhtml".into(), "c1.xhtml".into()];
            book.chapter_lengths = vec![chapter.length; 2];
            book.position = Some(ryn_api::ReadingPosition {
                chapter: "c1.xhtml".into(),
                offset: 0,
            });
            let mut cx = TestAppContext::single();
            fake.reader = Some((book, chapter));
            let (view, vcx) = open(&mut cx, fake, ryn_api::Appearance::default(), 1280., 800.);
            update(&view, vcx, |v, w, cx| {
                v.select_book(ryn_api::BookId(1), cx);
                v.open_reader(w, cx);
            });
            settle(vcx);
            update_reader(&view, vcx, |r, _, cx| r.previous_page(cx));
            settle(vcx);
            let chapter = read_reader(&view, vcx, |r| r.model.place.spread.chapter);
            assert_eq!(chapter, 0, "setup: the turn back");
            let loaded = |r: &ReaderView| r.layout(0).is_some();
            assert!(!read_reader(&view, vcx, loaded), "setup: loads late");
            update_reader(&view, vcx, |r, _, cx| r.set_settings(scroll_settings(), cx));
            settle(vcx);
            assert!(!read_reader(&view, vcx, loaded), "setup: loads later");
            assert!(wait_until(&view, vcx, 60, loaded), "the chapter loads");
            settle(vcx);
            read_reader(&view, vcx, |r| {
                let place = r.model.column_place();
                let last = r.layout(0).unwrap().pages.len() - 1;
                ((place.chapter, place.page, place.y), last)
            })
        },
    );
    assert!(last > 1, "setup: the chapter has {} pages", last + 1);
    assert_eq!(place, (0, last, 0.0), "the top of the last page");
}
