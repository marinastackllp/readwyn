//! The bookmarks of the reader (`docs/reading/reader.md`, "Bookmarks"): the button and ⌘D, the
//! ribbon on the page or at the place of the column, the tabs of the contents panel, and a
//! place that survives a new layout.
//!
//! The keyboard and a screen reader on the bookmark button and the tab Bookmarks.

use crate::common;

use common::*;
use gpui::accesskit::Role;
use gpui::{Entity, TestAppContext, VisualTestContext};
use ryn_api::*;
use ryn_ui::LibraryWindow;
use ryn_ui::reader::ReaderPanel;
use ryn_ui::reader::bookmarks::ContentsTab;
use ryn_view::reader::bookmarks::{RIBBON_HEIGHT, RIBBON_RIGHT, RIBBON_WIDTH};

fn open_with(
    cx: &mut TestAppContext,
    fake: Fake,
    marks: Vec<Bookmark>,
) -> (Entity<LibraryWindow>, &mut VisualTestContext) {
    let chapter = chapter(PROSE, 40, vec![]);
    let mut book = reader_book("Middlemarch", &chapter, 1);
    book.bookmarks = marks;
    open_reader(cx, fake, book, chapter, WIDTH, HEIGHT)
}

fn open_book(cx: &mut TestAppContext) -> (Entity<LibraryWindow>, &mut VisualTestContext) {
    open_with(cx, middlemarch(), Vec::new())
}

fn mark(id: &str, offset: u32) -> Bookmark {
    Bookmark {
        id: id.into(),
        position: ReadingPosition {
            chapter: "c.xhtml".into(),
            offset,
        },
        title: Some("Chapter 1".into()),
        text: "Some discouragement".into(),
        created: Timestamp::now(),
    }
}

fn marks(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext) -> Vec<Bookmark> {
    read_reader(view, vcx, |r| r.model.doc.book.bookmarks.clone())
}

fn shown(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext) -> Vec<String> {
    read_reader(view, vcx, |r| r.shown_bookmarks())
}

#[test]
fn the_button_sets_a_bookmark_and_removes_it() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_book(&mut cx);
    assert!(vcx.debug_bounds("reader-ribbon").is_none());
    click_on(vcx, "reader-bookmark");
    let made = marks(&view, vcx);
    assert_eq!(made.len(), 1);
    assert_eq!(shown(&view, vcx), [made[0].id.clone()]);
    assert!(vcx.debug_bounds("reader-ribbon").is_some());
    click_on(vcx, "reader-bookmark");
    assert!(marks(&view, vcx).is_empty());
    assert!(shown(&view, vcx).is_empty());
}

#[test]
fn command_d_sets_a_bookmark_and_removes_it() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_book(&mut cx);
    vcx.simulate_keystrokes(&shortcut("cmd-d"));
    settle(vcx);
    assert_eq!(marks(&view, vcx).len(), 1);
    vcx.simulate_keystrokes(&shortcut("cmd-d"));
    settle(vcx);
    assert!(marks(&view, vcx).is_empty());
}

/// In a spread, a bookmark marks the left page: the page of the stored reading position
/// and of the footer. Its ribbon stands 56 px from the right edge of that page.
#[test]
fn a_spread_marks_its_left_page() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_book(&mut cx);
    let third = page_start(&view, vcx, 2);
    update_reader(&view, vcx, |r, _, cx| r.go_to(0, third, cx));
    let (pages, first) = read_reader(&view, vcx, |r| {
        (r.pages_per_spread(), r.model.place.spread.page)
    });
    assert_eq!(pages, 2);
    assert_eq!(first, 2);
    click_on(vcx, "reader-bookmark");
    assert_eq!(
        marks(&view, vcx)[0].position.offset,
        page_start(&view, vcx, first)
    );
    let geometry = read_reader(&view, vcx, |r| r.geometry().unwrap());
    let ribbon = bounds(vcx, "reader-ribbon");
    assert_eq!(f(ribbon.size.width), RIBBON_WIDTH);
    assert_eq!(f(ribbon.size.height), RIBBON_HEIGHT);
    let spine = geometry.left + geometry.page_width;
    assert_eq!(f(ribbon.right()), spine - RIBBON_RIGHT);
}

#[test]
fn a_bookmark_on_the_right_page_shows_on_that_page() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_book(&mut cx);
    let second = page_start(&view, vcx, 1);
    update_reader(&view, vcx, |r, _, _| {
        r.model.doc.book.bookmarks = vec![mark("right", second + 3)];
    });
    assert_eq!(shown(&view, vcx), ["right"]);
    let geometry = read_reader(&view, vcx, |r| r.geometry().unwrap());
    assert_eq!(
        f(bounds(vcx, "reader-ribbon").right()),
        geometry.left + 2. * geometry.page_width - RIBBON_RIGHT
    );
    click_on(vcx, "reader-bookmark");
    assert!(marks(&view, vcx).is_empty());
}

#[test]
fn the_panel_lists_the_bookmarks_and_a_click_goes_to_one() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_book(&mut cx);
    let far = page_start(&view, vcx, 3);
    update_reader(&view, vcx, |r, _, cx| {
        r.model.doc.book.bookmarks = vec![mark("start", 0), mark("far", far)];
        r.toggle_contents(cx);
    });
    click_on(vcx, "contents-tab 1");
    assert_eq!(
        read_reader(&view, vcx, |r| r.panels.contents_tab),
        ContentsTab::Bookmarks
    );
    assert!(vcx.debug_bounds("bookmark-row 0").is_some());
    assert!(vcx.debug_bounds("bookmark-row 1").is_some());
    click_on(vcx, "bookmark-row 1");
    let (panel, page) = read_reader(&view, vcx, |r| (r.panels.panel, r.model.place.spread.page));
    assert_eq!(panel, None);
    assert_eq!(page, 2, "the spread of page 4");
    assert_eq!(shown(&view, vcx), ["far"]);
    update_reader(&view, vcx, |r, _, cx| r.toggle_contents(cx));
    assert_eq!(
        read_reader(&view, vcx, |r| r.panels.panel),
        Some(ReaderPanel::Contents)
    );
    assert!(vcx.debug_bounds("bookmark-list").is_some());
}

/// Each row has its quiet × at all times, inside the row at its bottom right
/// (`ReaderBookmarks.dc.html`, `.bmk .x`), without the pointer over it.
#[test]
fn each_row_has_its_remove_button_at_all_times() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_with(
        &mut cx,
        middlemarch(),
        vec![mark("one", 0), mark("two", 400)],
    );
    update_reader(&view, vcx, |r, _, cx| {
        r.toggle_contents(cx);
        r.show_contents_tab(ContentsTab::Bookmarks, cx);
    });
    assert_eq!(
        read_reader(&view, vcx, |r| r.panels.bookmark_hover.clone()),
        None
    );
    for (row, remove) in [
        ("bookmark-row 0", "bookmark-remove 0"),
        ("bookmark-row 1", "bookmark-remove 1"),
    ] {
        let (row, remove) = (bounds(vcx, row), bounds(vcx, remove));
        assert!(
            remove.left() > row.left()
                && remove.right() <= row.right()
                && remove.top() > row.top()
                && remove.bottom() <= row.bottom(),
            "the × {remove:?} is inside its row {row:?}"
        );
    }
}

#[test]
fn the_remove_button_of_a_row_removes_its_bookmark() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_with(
        &mut cx,
        middlemarch(),
        vec![mark("one", 0), mark("two", 400)],
    );
    update_reader(&view, vcx, |r, _, cx| {
        r.toggle_contents(cx);
        r.show_contents_tab(ContentsTab::Bookmarks, cx);
    });
    click_on(vcx, "bookmark-remove 1");
    let left: Vec<String> = marks(&view, vcx).into_iter().map(|b| b.id).collect();
    assert_eq!(left, ["one"], "the click removes and goes nowhere");
    assert_eq!(read_reader(&view, vcx, |r| r.model.place.spread.page), 0);
}

#[test]
fn the_empty_list_says_how_to_mark_a_page() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_book(&mut cx);
    update_reader(&view, vcx, |r, _, cx| {
        r.toggle_contents(cx);
        r.show_contents_tab(ContentsTab::Bookmarks, cx);
    });
    assert!(vcx.debug_bounds("bookmark-none").is_some());
    vcx.simulate_keystrokes(&shortcut("cmd-d"));
    settle(vcx);
    update_reader(&view, vcx, |_, _, cx| cx.notify());
    assert!(vcx.debug_bounds("bookmark-row 0").is_some());
}

#[test]
fn private_reading_saves_no_bookmark_and_shows_the_ones_that_exist() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_with(&mut cx, middlemarch(), vec![mark("kept", 0)]);
    update_reader(&view, vcx, |r, _, _| r.model.doc.private = true);
    assert_eq!(shown(&view, vcx), ["kept"]);
    assert!(vcx.debug_bounds("reader-ribbon").is_some());
    click_on(vcx, "reader-bookmark");
    vcx.simulate_keystrokes(&shortcut("cmd-d"));
    settle(vcx);
    assert_eq!(marks(&view, vcx).len(), 1);
    update_reader(&view, vcx, |r, _, cx| {
        r.next_page(cx);
    });
    settle(vcx);
    vcx.simulate_keystrokes(&shortcut("cmd-d"));
    settle(vcx);
    assert_eq!(marks(&view, vcx).len(), 1, "private reading sets none");
    update_reader(&view, vcx, |r, _, cx| {
        r.toggle_contents(cx);
        r.show_contents_tab(ContentsTab::Bookmarks, cx);
        r.panels.bookmark_hover = Some("kept".into());
        cx.notify();
    });
    assert!(vcx.debug_bounds("bookmark-row 0").is_some());
    assert!(
        vcx.debug_bounds("bookmark-remove 0").is_none(),
        "private reading removes none"
    );
}

#[test]
fn a_bookmark_keeps_its_place_through_a_new_layout_and_the_view_scroll() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_book(&mut cx);
    let place = page_start(&view, vcx, 2);
    update_reader(&view, vcx, |r, _, cx| {
        r.model.doc.book.bookmarks = vec![mark("kept", place)];
        r.go_to(0, place, cx);
    });
    assert_eq!(shown(&view, vcx), ["kept"]);
    update_reader(&view, vcx, |r, _, cx| {
        let settings = ReaderSettings {
            font_size: Some(r.font_size() + 4.0),
            ..r.model.doc.settings
        };
        r.set_settings(settings, cx);
    });
    settle(vcx);
    assert_eq!(
        shown(&view, vcx),
        ["kept"],
        "the larger text keeps the place"
    );
    update_reader(&view, vcx, |r, _, cx| r.go_to(0, 0, cx));
    assert!(shown(&view, vcx).is_empty());
    update_reader(&view, vcx, |r, _, cx| r.set_settings(scroll_settings(), cx));
    update_reader(&view, vcx, |r, _, cx| r.go_to(0, place, cx));
    settle(vcx);
    assert_eq!(
        shown(&view, vcx),
        ["kept"],
        "the column shows the same place"
    );
    let marked = marks(&view, vcx);
    assert_eq!(
        marked[0].position.offset, place,
        "the record does not change"
    );
}

#[test]
fn the_column_marks_the_top_of_the_view_and_the_ribbon_moves_with_its_line() {
    let mut cx = TestAppContext::single();
    let mut fake = middlemarch();
    fake.reader_settings = scroll_settings();
    let (view, vcx) = open_with(&mut cx, fake, Vec::new());
    update_reader(&view, vcx, |r, _, cx| r.scroll_by(900.0, cx));
    settle(vcx);
    let top = read_reader(&view, vcx, |r| r.current_offset().unwrap());
    click_on(vcx, "reader-bookmark");
    assert_eq!(marks(&view, vcx)[0].position.offset, top);
    let at = bounds(vcx, "reader-ribbon");
    let geometry = read_reader(&view, vcx, |r| r.geometry().unwrap());
    let sheet_right = geometry.left + geometry.spread_width();
    assert_eq!(f(at.right()), sheet_right - RIBBON_RIGHT);
    assert!(
        f(at.right()) > sheet_right - geometry.margin_x,
        "in the padding"
    );
    update_reader(&view, vcx, |r, _, cx| r.scroll_by(100.0, cx));
    settle(vcx);
    assert!(
        shown(&view, vcx).is_empty(),
        "the ribbon left the view, and the button is off"
    );
    update_reader(&view, vcx, |r, _, cx| r.scroll_by(-80.0, cx));
    settle(vcx);
    assert_eq!(
        shown(&view, vcx).len(),
        1,
        "a line under the top shows its ribbon"
    );
    let moved = bounds(vcx, "reader-ribbon");
    assert!(
        f(moved.top()) < f(at.top()) && f(moved.top()) >= f(at.top()) - 21.,
        "{moved:?} and {at:?}"
    );
}

/// On a spread of two pages, Add bookmark marks the page of the caret line, which the app
/// says, not the start of the first page.
#[test]
fn a_bookmark_marks_the_page_of_the_caret_of_the_screen_reader() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_middlemarch_with(&mut cx, PageTurn::None, Vec::new());
    let right = page_start(&view, vcx, 1);
    update_reader(&view, vcx, |r, _, cx| {
        r.model.place.a11y_caret = Some((0, right + 3));
        cx.notify();
    });
    press(vcx, &shortcut("cmd-d"));
    let marks = read_reader(&view, vcx, |r| r.model.doc.book.bookmarks.clone());
    assert_eq!(
        marks.first().map(|b| b.position.offset),
        Some(right),
        "the start of the right page"
    );
    assert!(
        live_statuses(vcx)
            .iter()
            .any(|s| s == "Bookmark added on page 2"),
        "{:?}",
        live_statuses(vcx)
    );
}

/// The drawn texts of a bookmark row (the chapter, the page, the passage, the date) are
/// hidden, and the row names them. As loose labels, Orca reads them all before the focused
/// row.
#[test]
fn the_drawn_texts_of_a_bookmark_row_are_no_loose_labels() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_middlemarch_with(&mut cx, PageTurn::None, vec![mark("one", 0)]);
    update_reader(&view, vcx, |r, _, cx| {
        r.toggle_contents(cx);
        r.show_contents_tab(ContentsTab::Bookmarks, cx);
    });
    let nodes = tree(vcx);
    let row = nodes.values().find(|n| {
        n.role() == Role::Button && n.label().is_some_and(|l| l.starts_with("Chapter 1, "))
    });
    assert!(row.is_some(), "the row names its bookmark");
    let loose: Vec<String> = nodes
        .values()
        .filter(|n| n.role() == Role::Label)
        .filter_map(|n| n.label().or(n.value()).map(str::to_owned))
        .filter(|words| words.contains("discouragement") || words == "Today")
        .collect();
    assert!(loose.is_empty(), "{loose:?}");
}

/// The next row takes the place of a removed one: the second click of a double click on
/// its × does not remove that bookmark too, and it does not open it.
#[test]
fn a_double_click_on_the_remove_of_a_bookmark_removes_only_that_one() {
    let mut cx = TestAppContext::single();
    let list = vec![mark("one", 0), mark("two", 400), mark("three", 800)];
    let (view, vcx) = open_with(&mut cx, middlemarch(), list);
    update_reader(&view, vcx, |r, _, cx| {
        r.toggle_contents(cx);
        r.show_contents_tab(ContentsTab::Bookmarks, cx);
    });
    let at = bounds(vcx, "bookmark-remove 0").center();
    double_click_at(vcx, at);
    let left: Vec<_> = marks(&view, vcx).into_iter().map(|m| m.id).collect();
    assert_eq!(left, ["two", "three"]);
    assert_eq!(
        read_reader(&view, vcx, |r| r.panels.panel),
        Some(ReaderPanel::Contents),
        "the list stays open"
    );
}

/// A row of the bookmarks keeps the passage and the date apart. After a removal, the focus
/// goes to the next bookmark, and a status says that the bookmark went.
#[test]
fn a_removed_bookmark_gives_the_focus_to_the_next_one_and_says_that_it_went() {
    let mut cx = TestAppContext::single();
    let chapter = chapter(PROSE, 40, vec![]);
    let mut book = reader_book("Middlemarch", &chapter, 1);
    book.bookmarks = vec![mark("one", 0), mark("two", 2000)];
    let (view, vcx) = open_reader(&mut cx, two_books(), book, chapter, 1280., 800.);
    vcx.update(|window, _| window.set_a11y_forced(true));
    update_reader(&view, vcx, |r, _, cx| {
        r.toggle_contents(cx);
        r.show_contents_tab(ryn_ui::reader::bookmarks::ContentsTab::Bookmarks, cx);
    });
    let nodes = tree(vcx);
    let row = nodes.values().find(|n| {
        n.role() == Role::Button && n.label().is_some_and(|l| l.starts_with("Chapter 1, "))
    });
    // The passage ends with the keys that reach the remove button of the row.
    let description = row.and_then(|n| n.description()).unwrap_or_default();
    assert!(
        description.starts_with("Some discouragement. ")
            && description.ends_with(" goes to Remove."),
        "the row says its title, its page, and its date, and then its passage: {description:?}"
    );
    update_reader(&view, vcx, |r, _, cx| r.remove_bookmark("one".into(), cx));
    settle(vcx);
    let focus = focused(vcx);
    assert!(
        focus
            .as_ref()
            .is_some_and(|(role, name)| *role == Role::Button && name.starts_with("Chapter 1, ")),
        "the next bookmark has the focus: {focus:?}"
    );
    assert!(live_statuses(vcx).iter().any(|s| s == "Bookmark removed"));
    // The remove button of the row with the focus names its bookmark. It shows while the
    // focus or the pointer is in the row.
    update_reader(&view, vcx, |r, _, cx| {
        r.panels.bookmark_hover = Some("two".into());
        cx.notify();
    });
    let nodes = tree(vcx);
    let remove = nodes.values().find(|n| {
        n.role() == Role::Button
            && n.label()
                .is_some_and(|l| l.starts_with("Remove bookmark: Chapter 1"))
    });
    assert!(
        remove.is_some(),
        "{:?}",
        nodes
            .values()
            .filter(|n| n.role() == Role::Button)
            .map(|n| name(&nodes, n))
            .collect::<Vec<_>>()
    );
    update_reader(&view, vcx, |r, _, cx| r.remove_bookmark("two".into(), cx));
    settle(vcx);
    assert_eq!(focused(vcx), Some((Role::Tab, "Bookmarks".to_owned())));
    // The tab says that the list is empty, and the status does not say it again.
    let said = live_statuses(vcx);
    assert!(said.iter().any(|s| s == "Bookmark removed"), "{said:?}");
    assert!(
        !said.iter().any(|s| s.contains("No bookmarks yet")),
        "{said:?}"
    );
}

/// The tab Bookmarks of an empty list says in its description that the list is empty.
#[test]
fn the_empty_tab_of_the_bookmarks_says_that_it_is_empty() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_middlemarch(&mut cx);
    update_reader(&view, vcx, |r, _, cx| {
        r.toggle_contents(cx);
        r.show_contents_tab(ryn_ui::reader::bookmarks::ContentsTab::Bookmarks, cx);
    });
    let nodes = tree(vcx);
    let tab = labeled(&nodes, Role::Tab, "Bookmarks");
    assert!(
        tab.and_then(|n| n.description())
            .is_some_and(|d| d.starts_with("No bookmarks yet.")),
        "{:?}",
        tab.and_then(|n| n.description())
    );
}

/// On a spread of two pages, "Add bookmark" says the page that it marks: the page of the
/// caret, else the first page of the spread.
#[test]
fn the_button_that_adds_a_bookmark_says_its_page() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_middlemarch_marked(&mut cx, Vec::new());
    wait_for_total(&view, vcx);
    let button = node_named(vcx, Role::Button, "Add bookmark").expect("the bookmark button");
    assert_eq!(button.description(), Some("Marks page 1"));
    let right = page_start(&view, vcx, 1);
    update_reader(&view, vcx, |r, _, cx| {
        r.model.place.a11y_caret = Some((0, right + 3));
        cx.notify();
    });
    let button = node_named(vcx, Role::Button, "Add bookmark").expect("the bookmark button");
    assert_eq!(button.description(), Some("Marks page 2"));
}

/// A bookmark row says the keys that reach Remove after it, and the menu key goes to
/// Remove.
#[test]
fn a_bookmark_row_says_how_to_reach_remove_and_the_menu_key_goes_there() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_middlemarch_marked(&mut cx, vec![mark("one", 0)]);
    update_reader(&view, vcx, |r, _, cx| {
        r.toggle_contents(cx);
        r.show_contents_tab(ryn_ui::reader::bookmarks::ContentsTab::Bookmarks, cx);
    });
    assert!(
        press_to_node(vcx, "tab", Role::Button, "Chapter 1, ", 40),
        "the row of the bookmark"
    );
    let menu = ryn_ui::keys::label("⇧F10");
    let description = focused_label_described(vcx).and_then(|(_, _, description)| description);
    assert!(
        description
            .as_deref()
            .is_some_and(|d| d.starts_with("Some discouragement")
                && d.ends_with(&format!("Tab or {menu} goes to Remove."))),
        "{description:?}"
    );
    press(vcx, "shift-f10");
    let focus = focused_label_described(vcx);
    assert!(
        focus.as_ref().is_some_and(
            |(role, name, _)| *role == Role::Button && name.starts_with("Remove bookmark")
        ),
        "{focus:?}"
    );
}
