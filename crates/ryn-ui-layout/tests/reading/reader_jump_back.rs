use std::sync::{Arc, Mutex};

use crate::common;

use common::*;
use gpui::accesskit::Role;
use gpui::{Entity, TestAppContext, VisualTestContext, px, size};
use ryn_api::*;
use ryn_ui::LibraryWindow;

type Jump = fn(&Entity<LibraryWindow>, &mut VisualTestContext);

type Stored = Arc<Mutex<Vec<ReadingPosition>>>;

fn bookmark(offset: u32) -> Bookmark {
    Bookmark {
        id: "far".into(),
        position: ReadingPosition::new("c.xhtml".into(), offset),
        title: Some("Chapter 1".into()),
        text: "Some discouragement".into(),
        created: Timestamp::now(),
    }
}

fn open_book(cx: &mut TestAppContext) -> (Entity<LibraryWindow>, &mut VisualTestContext, Stored) {
    let fake = annotated_middlemarch(vec![anchored("far", 12000, 12040, HighlightColor::Pink)]);
    let stored = fake.positions.clone();
    let (view, vcx) = open_highlighted(cx, fake);
    update_reader(&view, vcx, |r, _, _| {
        r.model.doc.book.toc[1].offset = 12000;
        r.model.doc.book.bookmarks = vec![bookmark(12000)];
    });
    redraw(vcx);
    (view, vcx, stored)
}

const JUMPS: [(&str, Jump); 3] = [
    ("a chapter", |view, vcx| {
        update_reader(view, vcx, |r, _, cx| r.open_entry(1, cx))
    }),
    ("a bookmark", |view, vcx| {
        update_reader(view, vcx, |r, _, cx| r.open_bookmark("far", cx))
    }),
    ("a highlight", |view, vcx| {
        update_reader(view, vcx, |r, _, cx| r.toggle_highlights(cx));
        settle(vcx);
        update_reader(view, vcx, |r, _, cx| r.show_highlight("far", cx))
    }),
];

fn page(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext) -> usize {
    read_reader(view, vcx, |r| r.model.place.spread.page)
}

fn way_back(vcx: &mut VisualTestContext) -> Option<String> {
    tree(vcx)
        .values()
        .filter(|n| n.role() == Role::Button)
        .filter_map(|n| n.label())
        .find(|label| label.starts_with("Back to p. "))
        .map(str::to_owned)
}

#[test]
fn a_jump_from_the_contents_panel_offers_the_way_back_and_back_uses_it() {
    let mut cx = TestAppContext::single();
    let (view, vcx, _) = open_book(&mut cx);
    for (what, jump) in JUMPS {
        assert_eq!(way_back(vcx), None, "{what}");
        jump(&view, vcx);
        settle(vcx);
        assert!(page(&view, vcx) > 0, "{what}: the page moves");
        assert_eq!(way_back(vcx).as_deref(), Some("Back to p. 1"), "{what}");
        let key = ryn_ui::keys::label("⌘[");
        assert!(
            live_statuses(vcx)
                .contains(&format!("You were at p. 1. Press {key} to go back there.")),
            "{what}: {:?}",
            live_statuses(vcx)
        );
        press(vcx, &shortcut("cmd-["));
        assert!(
            view.read_with(vcx, |v, _| v.reader.is_some()),
            "{what}: Back keeps the book open"
        );
        assert_eq!(page(&view, vcx), 0, "{what}");
        assert_eq!(way_back(vcx), None, "{what}");
    }
}

#[test]
fn the_reading_position_goes_with_the_line_of_a_jump() {
    let mut cx = TestAppContext::single();
    let (view, vcx, positions) = open_book(&mut cx);
    for (what, jump) in JUMPS {
        positions.lock().unwrap().clear();
        jump(&view, vcx);
        settle(vcx);
        assert!(way_back(vcx).is_some(), "{what}");
        let stored = positions.lock().unwrap().last().map(|p| p.offset);
        let shown = read_reader(&view, vcx, |r| r.current_offset());
        let on_a_later_page = shown.is_some_and(|offset| offset > 0 && offset <= 12000);
        assert!(on_a_later_page, "{what}: {shown:?}");
        assert_eq!(stored, Some(12000), "{what}");
        update_reader(&view, vcx, |r, _, cx| r.back(cx));
    }
}

fn last(positions: &Stored) -> Option<ReadingPosition> {
    positions.lock().unwrap().last().cloned()
}

fn percent(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext) -> u64 {
    read_reader(view, vcx, |r| r.percent())
}

fn next_page(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext) {
    update_reader(view, vcx, |r, _, cx| r.next_page(cx));
    settle(vcx);
}

fn read_to_the_end(
    view: &Entity<LibraryWindow>,
    vcx: &mut VisualTestContext,
    positions: &Stored,
) -> Option<ReadingPosition> {
    update_reader(view, vcx, |r, _, cx| r.go_to(0, LONG_BOOK_END / 10 * 9, cx));
    settle(vcx);
    let mut turns = 0;
    while !read_reader(view, vcx, |r| r.at_last_spread()) {
        next_page(view, vcx);
        turns += 1;
        assert!(turns < 20, "the book has an end");
    }
    assert_eq!(percent(view, vcx), 100);
    last(positions)
}

fn jump_to_the_first_page(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext) {
    update_reader(view, vcx, |r, _, cx| r.open_entry(0, cx));
    settle(vcx);
    assert!(way_back(vcx).is_some());
}

#[test]
fn back_to_the_last_page_stores_the_end_of_the_book_again() {
    let mut cx = TestAppContext::single();
    let (view, vcx, positions) = open_book(&mut cx);
    let end = read_to_the_end(&view, vcx, &positions);
    let last_page = page(&view, vcx);
    jump_to_the_first_page(&view, vcx);
    assert_ne!(last(&positions), end, "the place goes with the jump");
    press(vcx, &shortcut("cmd-["));
    settle(vcx);
    assert_eq!(page(&view, vcx), last_page, "the last page shows");
    assert_eq!(last(&positions), end);
    assert_eq!(percent(&view, vcx), 100);
}

fn search_match(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext, offset: u32) {
    update_reader(view, vcx, |r, _, cx| {
        r.start_find("faintness", Some((0, offset)), false, cx)
    });
    settle(vcx);
}

fn bookmark_jump(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext, offset: u32) {
    update_reader(view, vcx, |r, _, cx| {
        r.model.doc.book.bookmarks = vec![bookmark(offset)];
        r.open_bookmark("far", cx)
    });
    settle(vcx);
}

type Go = fn(&Entity<LibraryWindow>, &mut VisualTestContext, u32);

#[test]
fn a_wider_window_that_shows_the_last_page_keeps_the_end_after_a_search() {
    assert_a_wider_window_keeps_the_end(search_match, true);
}

#[test]
fn a_wider_window_that_shows_the_last_page_does_not_keep_the_end_after_a_jump() {
    assert_a_wider_window_keeps_the_end(bookmark_jump, false);
}

fn assert_a_wider_window_keeps_the_end(go: Go, reads: bool) {
    let mut cx = TestAppContext::single();
    let (view, vcx, positions) = open_book(&mut cx);
    vcx.simulate_resize(size(px(700.), px(800.)));
    settle(vcx);
    let end = read_to_the_end(&view, vcx, &positions);
    let last_page = read_reader(&view, vcx, |r| r.current_offset()).expect("a page");
    go(&view, vcx, last_page - 1);
    assert!(way_back(vcx).is_some());
    assert!(percent(&view, vcx) < 100);
    assert_eq!(last(&positions) == end, reads);
    vcx.simulate_resize(size(px(1280.), px(800.)));
    settle(vcx);
    assert_eq!(way_back(vcx), None);
    assert_eq!(percent(&view, vcx) == 100, reads);
    assert_eq!(last(&positions) == end, reads);
}

#[test]
fn a_jump_to_the_page_that_shows_offers_no_way_back() {
    let mut cx = TestAppContext::single();
    let (view, vcx, _) = open_book(&mut cx);
    update_reader(&view, vcx, |r, _, cx| r.open_entry(0, cx));
    settle(vcx);
    assert_eq!(way_back(vcx), None);
}

/// The last line ends the chapter, as in a real book, and no screen reader changes the End key.
fn open_long_book(
    cx: &mut TestAppContext,
    settings: ReaderSettings,
    offset: u32,
) -> (Entity<LibraryWindow>, &mut VisualTestContext, Stored) {
    let chapter = chapter(PROSE, 40, vec![]);
    let mut book = reader_book("Middlemarch", &chapter, 0);
    book.chapter_lengths = vec![LONG_BOOK_END];
    book.position = Some(ReadingPosition::new("c.xhtml".into(), offset));
    let mut fake = middlemarch();
    fake.reader_settings = settings;
    let positions = fake.positions.clone();
    let (view, vcx) = open_reader(cx, fake, book, chapter, 1280., 800.);
    rest(vcx);
    (view, vcx, positions)
}

const LONG_BOOK_END: u32 = 12799;

#[test]
fn the_end_key_of_the_pages_keeps_the_end_after_a_search() {
    assert_the_end_key_keeps_the_end(ReadingView::Pages, search_match, true);
}

#[test]
fn the_end_key_of_the_pages_does_not_keep_the_end_after_a_jump() {
    assert_the_end_key_keeps_the_end(ReadingView::Pages, bookmark_jump, false);
}

#[test]
fn the_end_key_of_the_scroll_keeps_the_end_after_a_search() {
    assert_the_end_key_keeps_the_end(ReadingView::Scroll, search_match, true);
}

#[test]
fn the_end_key_of_the_scroll_does_not_keep_the_end_after_a_jump() {
    assert_the_end_key_keeps_the_end(ReadingView::Scroll, bookmark_jump, false);
}

fn assert_the_end_key_keeps_the_end(view_of_pages: ReadingView, go: Go, reads: bool) {
    let settings = ReaderSettings {
        view: view_of_pages,
        page_turn: PageTurn::None,
        ..Default::default()
    };
    let mut cx = TestAppContext::single();
    let (view, vcx, positions) = open_long_book(&mut cx, settings, LONG_BOOK_END / 10 * 9);
    assert!(percent(&view, vcx) < 100);
    read_to_the_end(&view, vcx, &positions);
    rest(vcx);
    let stored = |place: &Stored| last(place).map(|place| place.offset);
    assert_eq!(stored(&positions), Some(LONG_BOOK_END));
    go(&view, vcx, 27);
    assert!(percent(&view, vcx) < 100);
    update_reader(&view, vcx, |r, _, cx| r.close_find(cx));
    settle(vcx);
    press(vcx, "end");
    rest(vcx);
    let back = read_reader(&view, vcx, |r| r.back_place());
    assert_eq!(back, None);
    assert_eq!(percent(&view, vcx) == 100, reads);
    let at_end = stored(&positions) == Some(LONG_BOOK_END);
    assert_eq!(at_end, reads);
}

#[test]
fn a_finished_book_opens_again_at_its_end_in_each_view_and_text_size() {
    for (view_of_pages, font_size) in [
        (ReadingView::Pages, None),
        (ReadingView::Pages, Some(26.)),
        (ReadingView::Scroll, Some(14.)),
    ] {
        let what = format!("{view_of_pages:?}, {font_size:?}");
        let settings = ReaderSettings {
            view: view_of_pages,
            font_size,
            ..Default::default()
        };
        let mut cx = TestAppContext::single();
        let (view, vcx, positions) = open_long_book(&mut cx, settings, LONG_BOOK_END);
        assert_eq!(percent(&view, vcx), 100, "{what}");
        let stored = last(&positions).map_or(LONG_BOOK_END, |place| place.offset);
        assert_eq!(stored, LONG_BOOK_END, "{what}");
    }
}

fn page_role(vcx: &mut VisualTestContext) -> Option<Role> {
    let nodes = tree(vcx);
    let shows = |role| {
        with_role(&nodes, role)
            .iter()
            .any(|(_, name)| name.starts_with("p. ") && name.contains(" of "))
    };
    [Role::Button, Role::Label].into_iter().find(|r| shows(*r))
}

/// The journey `tools/journeys/journeys/navigate.json` reads the footer in both states: change it
/// too.
#[test]
fn the_page_of_the_footer_is_text_while_the_way_back_shows() {
    let mut cx = TestAppContext::single();
    let (view, vcx, _) = open_book(&mut cx);
    assert_eq!(page_role(vcx), Some(Role::Button));
    update_reader(&view, vcx, |r, _, cx| r.open_entry(1, cx));
    settle(vcx);
    assert!(way_back(vcx).is_some());
    assert_eq!(page_role(vcx), Some(Role::Label));
    update_reader(&view, vcx, |r, _, cx| r.stay_here(cx));
    settle(vcx);
    assert_eq!(way_back(vcx), None);
    assert_eq!(page_role(vcx), Some(Role::Button));
}

#[test]
fn go_to_page_by_its_key_shows_in_its_place_while_the_way_back_shows() {
    let mut cx = TestAppContext::single();
    let (view, vcx, _) = open_book(&mut cx);
    press(vcx, &shortcut("alt-cmd-g"));
    let place = bounds(vcx, "reader-go-to-page-popover");
    press(vcx, "escape");
    update_reader(&view, vcx, |r, _, cx| r.open_entry(1, cx));
    settle(vcx);
    let back = way_back(vcx);
    assert!(back.is_some());

    press(vcx, &shortcut("alt-cmd-g"));
    assert_eq!(bounds(vcx, "reader-go-to-page-popover"), place);
    let field = Some((Role::TextInput, "Page".to_owned()));
    assert_eq!(focused_label(vcx), field);
    press(vcx, "escape");
    assert!(vcx.debug_bounds("reader-go-to-page-popover").is_none());
    assert_eq!(way_back(vcx), back);

    press(vcx, &shortcut("alt-cmd-g"));
    vcx.simulate_input("2");
    press(vcx, "enter");
    settle(vcx);
    let wanted = read_reader(&view, vcx, |r| r.model.page_place(2)).expect("page 2");
    assert_eq!(caret(&view, vcx), Some(wanted.text_place()));
}
