//! The page of the reader for the keyboard and a screen reader: the caret of the screen
//! reader, page turns, the place that the reader says, the footer, the bars and their
//! buttons, links, tables, and Say All.

use crate::common;

use std::collections::HashMap;
use std::time::Duration;

use common::*;
use gpui::accesskit::{Node, NodeId, Role};
use gpui::{Entity, TestAppContext, VisualTestContext};
use ryn_api::*;
use ryn_ui::LibraryWindow;
use ryn_ui::reader::PLACE_PAUSE;

/// True on the systems whose screen reader says one character for a caret move after → or
/// ←: Orca on AT-SPI (`ryn_ui::reader::bars::FOCUS_SAYS_ITS_DESCRIPTION`).
const ORCA: bool = cfg!(all(unix, not(target_os = "macos")));

/// The reader of a long chapter of Middlemarch, 1280 × 800 px (a spread of two pages), with
/// the tree for screen readers, no animation of a turn, and the chapter laid out in full.
/// The focus is on the page.
fn open_only_middlemarch_laid_out(
    cx: &mut TestAppContext,
) -> (Entity<LibraryWindow>, &mut VisualTestContext) {
    let chapter = chapter(PROSE, 40, vec![]);
    let book = reader_book("Middlemarch", &chapter, 3);
    let mut backend = middlemarch();
    backend.reader_settings.page_turn = PageTurn::None;
    let (view, vcx) = open_reader(cx, backend, book, chapter, 1280., 800.);
    vcx.update(|window, _| window.set_a11y_forced(true));
    for _ in 0..20_000 {
        if read_reader(&view, vcx, |r| r.layout(0).is_some_and(|l| l.complete)) {
            settle(vcx);
            return (view, vcx);
        }
        vcx.executor()
            .advance_clock(std::time::Duration::from_millis(4));
        vcx.run_until_parked();
    }
    panic!("the chapter is not laid out");
}

/// The caret of the document of the page, as the screen reader gets it.
fn document_caret(vcx: &mut VisualTestContext) -> Option<gpui::accesskit::TextSelection> {
    let nodes = tree(vcx);
    let focus = vcx.update(|window, _| window.a11y_focus())?;
    nodes.get(&focus)?.text_selection().copied()
}

/// A turn with → that moves the caret of the document to the start of the spread makes Orca
/// say one character for that caret move: a stray letter after each turn. On Linux the
/// caret stays where it was; on macOS it goes to the start of the new spread, as VoiceOver
/// needs (`docs/ui/accessibility.md`, "Continuous reading").
#[test]
fn a_turn_with_an_arrow_keeps_the_caret_on_linux_and_moves_it_on_macos() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_only_middlemarch_laid_out(&mut cx);
    update_reader(&view, vcx, |r, _, cx| {
        r.model.place.a11y_caret = Some((0, 5));
        cx.notify();
    });
    let before = document_caret(vcx);
    assert!(before.is_some(), "the page has a caret");
    press(vcx, "right");
    assert_eq!(
        read_reader(&view, vcx, |r| r.model.place.spread.page),
        2,
        "→ turns the page"
    );
    if ORCA {
        assert_eq!(caret(&view, vcx), Some((0, 5)), "the caret stays");
        assert_eq!(document_caret(vcx), before, "no caret move for Orca");
    } else {
        let start = page_start(&view, vcx, 2);
        assert_eq!(caret(&view, vcx), Some((0, start)));
    }
    // ← turns back, with the same rule.
    press(vcx, "left");
    assert_eq!(read_reader(&view, vcx, |r| r.model.place.spread.page), 0);
    if ORCA {
        assert_eq!(caret(&view, vcx), Some((0, 5)));
    } else {
        assert_eq!(caret(&view, vcx), Some((0, page_start(&view, vcx, 0))));
    }
}

/// On Linux a caret key after a turn with → goes on from the start of the new spread: the
/// caret that stayed in the spread that left is outside the pages that show.
#[test]
fn a_caret_key_after_a_turn_with_an_arrow_reads_the_new_spread() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_only_middlemarch_laid_out(&mut cx);
    update_reader(&view, vcx, |r, _, cx| {
        r.model.place.a11y_caret = Some((0, 5));
        cx.notify();
    });
    press(vcx, "right");
    press(vcx, "down");
    let start = page_start(&view, vcx, 2);
    assert_eq!(read_reader(&view, vcx, |r| r.model.place.spread.page), 2);
    let moved = caret(&view, vcx).expect("the caret");
    assert!(
        moved.1 > start,
        "the second line of the new spread: {moved:?}, the spread starts at {start}"
    );
}

/// The other page keys (Page Down, Space) move the caret to the start of the new spread on
/// every system: Orca reads the new place for them.
#[test]
fn page_down_moves_the_caret_to_the_start_of_the_new_spread() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_only_middlemarch_laid_out(&mut cx);
    update_reader(&view, vcx, |r, _, cx| {
        r.model.place.a11y_caret = Some((0, 5));
        cx.notify();
    });
    press(vcx, "pagedown");
    let start = page_start(&view, vcx, 2);
    assert_eq!(caret(&view, vcx), Some((0, start)));
}

/// While the player bar shows, the footer line has no pages left; the player bar gives the
/// time of the voice. When the bar closes, the footer shows the pages left of the reading
/// again.
#[test]
fn the_footer_has_no_pages_left_while_the_player_bar_shows() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_only_middlemarch_laid_out(&mut cx);
    let reading = read_reader(&view, vcx, |r| r.model.footer_end_text(false))
        .expect("the footer says the pages left of the reading");
    // The laid-out Middlemarch has one chapter, so its pages left are the pages of the book.
    assert!(
        reading.ends_with("pages left in book"),
        "the pages left: {reading:?}"
    );
    let footer_says = |vcx: &mut VisualTestContext| {
        tree(vcx)
            .values()
            .any(|n| n.label() == Some(&reading) || n.value() == Some(&reading))
    };
    assert!(
        footer_says(vcx),
        "the footer says the pages left of the reading"
    );
    assert!(vcx.debug_bounds("reader-time-left").is_some());
    update_reader(&view, vcx, |r, _, cx| {
        r.model.listen.open = true;
        r.model.listen.state = ListenState {
            status: ListenStatus::Paused,
            chapter: 0,
            start: 0,
            end: 20,
            chapter_seconds_left: Some(720),
            ..ListenState::default()
        };
        cx.notify();
    });
    assert!(
        !footer_says(vcx),
        "the footer has no pages left while the player bar shows"
    );
    // `debug_bounds` keeps the bounds of the pages left from the frames before
    // (`docs/ui/gpui.md`, "Stale debug bounds"): the view state proves that it is gone.
    assert_eq!(
        read_reader(&view, vcx, |r| r.model.footer_end_text(false)),
        None,
        "the end of the footer line is empty while the player bar shows"
    );
    // `bar::footer_line` keeps the percent in the middle of the line while the end is empty
    // (`docs/reading/reader.md`).
    let bar = tree(vcx)
        .values()
        .find(|n| {
            n.role() == Role::Toolbar && n.label().is_some_and(|l| l.starts_with("Listening"))
        })
        .and_then(|n| n.label().map(str::to_owned))
        .unwrap_or_default();
    assert!(
        bar.ends_with("12 min left in chapter"),
        "the player bar gives the time of the voice: {bar:?}"
    );
    update_reader(&view, vcx, |r, _, cx| {
        r.model.listen.open = false;
        cx.notify();
    });
    assert!(footer_says(vcx), "the pages left come back");
}

#[test]
fn a_turn_past_an_end_of_the_book_says_that_end() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_middlemarch_with(&mut cx, PageTurn::None, Vec::new());
    press(vcx, "pageup");
    assert!(
        live_statuses(vcx).iter().any(|s| s == "Start of the book"),
        "{:?}",
        live_statuses(vcx)
    );
    let end = read_reader(&view, vcx, |r| r.model.doc.chapter_length(0));
    update_reader(&view, vcx, |r, _, cx| r.go_to(0, end, cx));
    assert!(read_reader(&view, vcx, |r| r.at_last_spread()));
    press(vcx, "pagedown");
    assert!(
        live_statuses(vcx).iter().any(|s| s == "End of the book"),
        "{:?}",
        live_statuses(vcx)
    );
}

/// The contents panel narrows the page to one page, and the footer does not say the relaid
/// place ("Page 1, 0%") as news before the panel. A new layout that keeps the place is no
/// news.
#[test]
fn a_new_layout_that_keeps_the_place_is_no_news_of_the_footer() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_middlemarch_with(&mut cx, PageTurn::None, Vec::new());
    // The focus leaves the page: the page then says no place itself.
    press(vcx, "shift-tab");
    update_reader(&view, vcx, |r, _, cx| r.toggle_contents(cx));
    lay_out(&view, vcx);
    let (place, live) = footer_place(vcx).expect("the place of the footer");
    assert!(place.starts_with("Page 1"), "one page shows: {place}");
    assert!(!live, "the footer says no new layout: {place:?}");
}

/// After the contents panel narrows the reader to one page, the caret of the screen reader
/// can be on a page that does not show. A new layout puts a caret that is not on the pages
/// that show at the start of the spread.
#[test]
fn a_new_layout_keeps_the_caret_of_the_screen_reader_on_the_pages_that_show() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_middlemarch_with(&mut cx, PageTurn::None, Vec::new());
    let right = page_start(&view, vcx, 1);
    update_reader(&view, vcx, |r, _, cx| {
        r.model.place.a11y_caret = Some((0, right + 3));
        r.toggle_contents(cx);
    });
    lay_out(&view, vcx);
    let on_shown_page = read_reader(&view, vcx, |r| {
        let layout = r.layout(0)?;
        let (_, caret) = r.model.place.a11y_caret?;
        Some(layout.page_for_offset(caret) == r.model.place.spread.page)
    });
    assert_eq!(on_shown_page, Some(true));
}

/// While the view of one page (the contents panel open) turns, the page that leaves keeps
/// the document. Otherwise the focus goes to the window, and Orca says "blank" and "Readwyn
/// frame".
#[test]
fn a_turn_of_one_page_keeps_the_document_of_the_page() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_middlemarch_with(&mut cx, PageTurn::Curl, Vec::new());
    update_reader(&view, vcx, |r, _, cx| r.toggle_contents(cx));
    lay_out(&view, vcx);
    assert_eq!(read_reader(&view, vcx, |r| r.pages_per_spread()), 1);
    update_reader(&view, vcx, |r, _, _| r.model.place.frozen_turn = Some(0.5));
    press(vcx, "pagedown");
    assert!(read_reader(&view, vcx, |r| r.is_turning()), "a turn runs");
    let focus = focused_label(vcx);
    assert!(
        focus
            .as_ref()
            .is_some_and(|(role, _)| *role == Role::Document),
        "the page keeps the focus while it turns: {focus:?}"
    );
}

/// The reader of a long chapter of Middlemarch, 1280 × 800 px (a spread of two pages),
/// with the tree for screen readers and no animation of a turn. The focus is on the page,
/// and the clock has not moved since the book opened.
fn open_without_turn_animation(
    cx: &mut TestAppContext,
) -> (Entity<LibraryWindow>, &mut VisualTestContext) {
    let chapter = chapter(PROSE, 40, vec![]);
    let book = reader_book("Middlemarch", &chapter, 3);
    let mut backend = two_books();
    backend.reader_settings.page_turn = PageTurn::None;
    let (view, vcx) = open_reader(cx, backend, book, chapter, 1280., 800.);
    vcx.update(|window, _| window.set_a11y_forced(true));
    settle(vcx);
    (view, vcx)
}

/// Lets the clock run until the counting has the total of the pages. It returns how long
/// that took.
fn timed_wait_for_total(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext) -> Duration {
    let mut waited = Duration::ZERO;
    for _ in 0..20_000 {
        if read_reader(view, vcx, |r| r.model.page_total()).is_some() {
            settle(vcx);
            return waited;
        }
        vcx.executor().advance_clock(STEP);
        vcx.run_until_parked();
        waited += STEP;
    }
    panic!("the pages are not counted");
}

/// Lets the clock run for `time`, in steps of [`STEP`].
fn wait(vcx: &mut VisualTestContext, time: Duration) {
    let mut waited = Duration::ZERO;
    while waited <= time {
        vcx.executor().advance_clock(STEP);
        vcx.run_until_parked();
        waited += STEP;
    }
    settle(vcx);
}

/// Presses Shift+Tab until the focus is on a node of `role` whose name starts with `start`,
/// at most `most` times. It returns true if the focus got there.
fn back_tab_to(vcx: &mut VisualTestContext, role: Role, start: &str, most: usize) -> bool {
    for _ in 0..most {
        press(vcx, "shift-tab");
        if focused_label_described(vcx)
            .is_some_and(|(r, name, _)| r == role && name.starts_with(start))
        {
            return true;
        }
    }
    false
}

/// When a book opens, the page takes the focus without the total of the pages, and the
/// counting finds it one frame later. Orca handles the focus after that frame: it says the
/// new description with the focus, and then again as a change ("Pages 1 to 2 of 32, 0%"
/// twice). The description of the page waits a moment after the focus, also when the total
/// comes sooner, and then says the place once with the total.
#[test]
fn the_place_of_a_book_that_opens_comes_once_after_the_focus() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_without_turn_animation(&mut cx);
    let waited = timed_wait_for_total(&view, vcx);
    assert!(
        waited < PLACE_PAUSE,
        "the total of the pages comes soon after the focus: {waited:?}"
    );
    let total = read_reader(&view, vcx, |r| r.model.page_total()).expect("the total");
    let place = format!("Pages 1 to 2 of {total}, ");
    let (role, name, description) = focused_label_described(vcx).expect("a focus");
    assert_eq!((role, name.as_str()), (Role::Document, "Page"));
    if FOCUS_SAYS_ITS_DESCRIPTION {
        assert_eq!(
            description, None,
            "the page says its place after Orca handled the focus, not with it"
        );
        wait(vcx, PLACE_PAUSE);
    }
    let description = focused_label_described(vcx).and_then(|(_, _, description)| description);
    assert!(
        description
            .as_deref()
            .is_some_and(|d| d.starts_with(&place)),
        "{description:?}"
    );
}

/// Escape in the field of the contents panel closes the panel, and the page takes the focus
/// with the layout of its full width. A change of the text of the page in that frame gives
/// Orca the page as its focus without a word, while the field is gone, so Escape says
/// nothing. The description of the page waits a moment after the focus, and then says the
/// place where the panel opened, once.
#[test]
fn the_place_after_the_contents_panel_closes_comes_once_after_the_focus() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_without_turn_animation(&mut cx);
    timed_wait_for_total(&view, vcx);
    wait(vcx, PLACE_PAUSE);
    let before = focused_label_described(vcx)
        .and_then(|(_, _, description)| description)
        .expect("the place of the page");
    assert!(before.starts_with("Pages 1 to 2 of "), "{before}");
    assert!(
        back_tab_to(vcx, Role::Button, "Contents", 12),
        "the button Contents"
    );
    press(vcx, "enter");
    assert_eq!(
        focused_label_described(vcx).map(|(role, name, _)| (role, name)),
        Some((Role::TextInput, "Find a chapter".to_owned()))
    );
    // The panel narrows the reader to one page, laid out again.
    wait(vcx, PLACE_PAUSE);
    assert!(
        read_reader(&view, vcx, |r| r
            .model
            .pages()
            .is_some_and(|p| p.first == p.last)),
        "one page shows beside the panel"
    );
    press(vcx, "escape");
    assert!(
        !read_reader(&view, vcx, |r| r.panels.panel.is_some()),
        "Escape closes the panel"
    );
    let (role, _, description) = focused_label_described(vcx).expect("a focus");
    assert_eq!(role, Role::Document);
    if FOCUS_SAYS_ITS_DESCRIPTION {
        assert_eq!(
            description, None,
            "the page says its place after Orca handled the focus, not with it"
        );
        wait(vcx, PLACE_PAUSE);
    }
    assert_eq!(
        focused_label_described(vcx).and_then(|(_, _, description)| description),
        Some(before),
        "the place where the panel opened, said once"
    );
}

/// The pause of the place ends when the place moves: a turn during the pause says the new
/// place at once.
#[test]
fn a_turn_during_the_pause_says_the_new_place() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_without_turn_animation(&mut cx);
    timed_wait_for_total(&view, vcx);
    press(vcx, "pagedown");
    let total = read_reader(&view, vcx, |r| r.model.page_total()).expect("the total");
    let description = focused_label_described(vcx).and_then(|(_, _, description)| description);
    assert!(
        description
            .as_deref()
            .is_some_and(|d| d.starts_with(&format!("Pages 3 to 4 of {total}, "))),
        "{description:?}"
    );
}

/// The runs of the document that has the focus, in the order of the tree, with the left
/// and the top of their box in the window: the translations of the nodes above them move
/// their boxes.
fn placed_runs(vcx: &mut VisualTestContext) -> Vec<(String, f64, f64)> {
    let nodes = tree(vcx);
    let Some(document) = vcx
        .update(|window, _| window.a11y_focus())
        .filter(|id| nodes.get(id).is_some_and(|n| n.role() == Role::Document))
    else {
        return Vec::new();
    };
    placed_runs_under(&nodes, document)
        .into_iter()
        .map(|(_, text, b)| (text, b.x0, b.y0))
        .collect()
}

/// The caret of the document that has the focus: its run and its character.
fn page_caret(vcx: &mut VisualTestContext) -> Option<(NodeId, usize)> {
    let nodes = tree(vcx);
    let focus = vcx.update(|window, _| window.a11y_focus())?;
    let selection = nodes.get(&focus)?.text_selection()?;
    Some((selection.focus.node, selection.focus.character_index))
}

/// A spread of two pages says both pages. Otherwise a turn seems to skip a page.
#[test]
fn a_spread_of_two_pages_says_both_pages() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_middlemarch(&mut cx);
    let said = spoken_place(vcx);
    assert!(
        said.as_deref()
            .is_some_and(|s| s.starts_with("Pages 1 to 2")),
        "{said:?}"
    );
}

/// Tab and Shift-Tab go through the page as well as the bars. Otherwise only Escape gives
/// the focus back to the page.
#[test]
fn the_page_is_a_tab_stop() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_middlemarch(&mut cx);
    assert_eq!(focused(vcx).map(|(role, _)| role), Some(Role::Document));
    let stops = tab_stops(vcx, 80);
    assert!(
        stops.iter().any(|(role, _)| *role == Role::Document),
        "Tab comes back to the page: {stops:?}"
    );
    // The page comes after the controls of the top bar.
    let bookmark = stops
        .iter()
        .position(|(role, name)| *role == Role::Button && name == "Add bookmark");
    let page = stops.iter().position(|(role, _)| *role == Role::Document);
    assert!(bookmark.is_some() && bookmark < page, "{stops:?}");
}

/// The back button says that it closes the book, not only the title of the book.
#[test]
fn the_back_button_says_what_it_does() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_middlemarch(&mut cx);
    let nodes = tree(vcx);
    assert!(
        labeled(&nodes, Role::Button, "Back to Middlemarch").is_some(),
        "{:?}",
        nodes
            .values()
            .filter(|n| n.role() == Role::Button)
            .map(|n| name(&nodes, n))
            .collect::<Vec<_>>()
    );
}

#[test]
fn the_selection_of_the_keyboard_starts_at_the_caret_of_the_screen_reader() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_middlemarch(&mut cx);
    // The caret of the screen reader at "discouragement," (offset 5 of "Some
    // discouragement, …").
    update_reader(&view, vcx, |r, _, cx| {
        r.model.place.a11y_caret = Some((0, 5));
        cx.notify();
    });
    press(vcx, "shift-right");
    let selection = update_reader(&view, vcx, |r, _, _| r.model.marks.selection.clone());
    assert_eq!(selection.map(|s| s.start), Some(5), "the word at the caret");
}

/// After a link or "Go to the note", the caret of the screen reader is on the target, so
/// that Orca reads the target and not the top of the page.
#[test]
fn a_followed_link_puts_the_caret_of_the_screen_reader_on_its_target() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_middlemarch(&mut cx);
    // "discouragement," of the eleventh paragraph: 5 characters into its first line.
    let length = PROSE.chars().count() as u32 + 1;
    let target = 10 * length + 5;
    update_reader(&view, vcx, |r, _, cx| {
        r.follow_link(
            &LinkTarget {
                chapter: 0,
                offset: target,
                footnote: None,
                web: None,
            },
            cx,
        )
    });
    settle(vcx);
    let caret = update_reader(&view, vcx, |r, _, _| r.model.place.a11y_caret);
    assert_eq!(caret, Some((0, target)));
    // The document gives the screen reader that caret.
    let nodes = tree(vcx);
    let focus = vcx
        .update(|window, _| window.a11y_focus())
        .expect("a focus");
    let page = nodes.get(&focus).expect("the focused page");
    assert_eq!(page.role(), Role::Document);
    let selection = page.text_selection().expect("the caret of the page");
    assert_eq!(selection.focus.character_index, 5, "{selection:?}");
}

/// The flat review of Orca looks for the lines in the window by the top of the text. If the
/// pages outside the window stand beside it at the same height, it takes every line of the
/// chapter as a line in the window, and Orca is silent for minutes.
#[test]
fn the_pages_outside_the_window_stand_above_and_under_it() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_laid_out(&mut cx);
    let runs = placed_runs(vcx);
    let after: Vec<_> = runs.iter().filter(|r| r.1 >= 1280.0).collect();
    assert!(!after.is_empty(), "the chapter goes on after the spread");
    assert!(
        after.iter().all(|r| r.2 >= 800.0),
        "the later pages are under the window: {:?}",
        after.iter().find(|r| r.2 < 800.0)
    );
    let inside: Vec<_> = runs.iter().filter(|r| r.1 >= 0.0 && r.1 < 1280.0).collect();
    assert!(inside.iter().all(|r| r.2 >= 0.0 && r.2 < 800.0));
    // From a later spread, the pages before it are above the window.
    press(vcx, "right");
    press(vcx, "right");
    let spread = read_reader(&view, vcx, |r| r.model.place.spread.page);
    assert_eq!(spread, 4);
    let runs = placed_runs(vcx);
    let before: Vec<_> = runs.iter().filter(|r| r.1 < 0.0).collect();
    assert!(
        !before.is_empty(),
        "the chapter has pages before the spread"
    );
    assert!(
        before.iter().all(|r| r.2 < 0.0),
        "the earlier pages are above the window: {:?}",
        before.iter().find(|r| r.2 >= 0.0)
    );
}

#[test]
fn space_on_a_button_of_the_bar_presses_it_and_keeps_the_page() {
    let mut cx = TestAppContext::single();
    // The pages turn without an animation: a turn shows in the spread at once. An
    // animated turn changes the spread only at its end, which a test frame does not reach.
    let (view, vcx) = open_laid_out(&mut cx);
    let spread = read_reader(&view, vcx, |r| r.model.place.spread);
    assert!(tab_to_node(vcx, (Role::Button, "Text"), 40));
    press(vcx, "space");
    let (after, panel) = read_reader(&view, vcx, |r| (r.model.place.spread, r.panels.panel));
    assert_eq!(after, spread, "Space did not turn the page");
    assert_eq!(panel, Some(ryn_ui::reader::ReaderPanel::Settings));
    // On the page, Space still turns the page.
    press(vcx, "escape");
    assert_eq!(focused(vcx).map(|(role, _)| role), Some(Role::Document));
    press(vcx, "space");
    let turned = read_reader(&view, vcx, |r| r.model.place.spread);
    assert_ne!(turned, spread, "Space on the page turns it");
}

/// Escape on a button of the bar gives the focus to the page. It does not close the book.
#[test]
fn escape_on_a_button_of_the_bar_gives_the_focus_to_the_page() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_middlemarch(&mut cx);
    assert!(tab_to_node(vcx, (Role::Button, "Add bookmark"), 40));
    press(vcx, "escape");
    assert!(
        view.read_with(vcx, |v, _| v.reader.is_some()),
        "the book stays open"
    );
    assert_eq!(focused(vcx).map(|(role, _)| role), Some(Role::Document));
    // Escape on the page closes the book.
    press(vcx, "escape");
    assert!(
        view.read_with(vcx, |v, _| v.reader.is_none()),
        "Escape on the page closes the book"
    );
}

/// ↓ and ↑ move the caret of the screen reader on the page, so that Orca reads the line and
/// a selection can start in the middle of the page.
#[test]
fn down_moves_the_caret_of_the_screen_reader_to_the_next_line() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_laid_out(&mut cx);
    let spread = read_reader(&view, vcx, |r| r.model.place.spread);
    let before = page_caret(vcx);
    assert!(before.is_some(), "the page has a caret");
    press(vcx, "down");
    let caret = read_reader(&view, vcx, |r| r.model.place.a11y_caret);
    assert!(
        caret.is_some_and(|(chapter, offset)| chapter == 0 && offset > 0),
        "{caret:?}"
    );
    let after = page_caret(vcx);
    assert!(
        after.is_some() && after != before,
        "{before:?} then {after:?}"
    );
    assert_eq!(read_reader(&view, vcx, |r| r.model.place.spread), spread);
    // The word key moves it by a word, and Shift with → selects from it.
    press(vcx, &shortcut("alt-right"));
    let word = read_reader(&view, vcx, |r| r.model.place.a11y_caret);
    assert!(
        word.zip(caret).is_some_and(|(w, c)| w.1 > c.1),
        "{caret:?} then {word:?}"
    );
    press(vcx, "shift-right");
    let selection = read_reader(&view, vcx, |r| r.model.marks.selection.clone());
    assert_eq!(selection.map(|s| s.start), word.map(|w| w.1));
    // ↓ past the last line of the spread turns the page.
    for _ in 0..200 {
        if read_reader(&view, vcx, |r| r.model.place.spread) != spread {
            break;
        }
        press(vcx, "down");
    }
    let turned = read_reader(&view, vcx, |r| r.model.place.spread);
    assert_eq!(turned.page, 2, "the next spread shows");
}

#[test]
fn the_keys_of_the_end_and_the_start_of_a_document_go_there() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_laid_out(&mut cx);
    press(vcx, &shortcut("cmd-down"));
    let (page, pages) = read_reader(&view, vcx, |r| {
        (
            r.model.place.spread.page,
            r.layout(0).map_or(0, |l| l.pages.len()),
        )
    });
    assert!(page + 2 >= pages, "the last spread: {page} of {pages}");
    press(vcx, &shortcut("cmd-up"));
    assert_eq!(read_reader(&view, vcx, |r| r.model.place.spread.page), 0);
}

/// The menu key without a selection opens the menu of the word at the caret. With a
/// sentence selected, the first item names the text that the menu acts on, not only its
/// first word.
#[test]
fn the_menu_key_opens_the_menu_of_the_word_at_the_caret_and_the_menu_names_its_text() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_middlemarch(&mut cx);
    // The caret of the screen reader at "discouragement," (offset 5).
    update_reader(&view, vcx, |r, _, cx| {
        r.model.place.a11y_caret = Some((0, 5));
        cx.notify();
    });
    press(vcx, "shift-f10");
    assert!(
        read_reader(&view, vcx, |r| r.popovers.word_menu.is_some()),
        "the menu of the word opens"
    );
    let nodes = tree(vcx);
    let menu = nodes.values().find(|n| n.role() == Role::Menu);
    let label = menu.and_then(|n| n.label()).unwrap_or_default().to_owned();
    assert!(
        label.starts_with("Selection: “discouragement"),
        "the menu says its text: {label:?}"
    );
}

#[test]
fn up_from_the_top_of_a_spread_goes_to_the_last_line_of_the_spread_before() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_laid_out(&mut cx);
    press(vcx, "right");
    press(vcx, "right");
    assert_eq!(read_reader(&view, vcx, |r| r.model.place.spread.page), 4);
    press(vcx, "up");
    assert_eq!(read_reader(&view, vcx, |r| r.model.place.spread.page), 2);
    let (caret, second) = read_reader(&view, vcx, |r| {
        (
            r.model.place.a11y_caret,
            r.layout(0).and_then(|l| l.pages.get(3).map(|p| p.start)),
        )
    });
    assert!(
        caret
            .zip(second)
            .is_some_and(|((_, at), start)| at >= start),
        "the caret is on the last page of the spread: {caret:?}, {second:?}"
    );
    press(vcx, "up");
    assert_eq!(
        read_reader(&view, vcx, |r| r.model.place.spread.page),
        2,
        "the next ↑ moves the caret up a line"
    );
}

/// ↓ on the last line of the book says that the book ends. It does not say the same line
/// again.
#[test]
fn down_at_the_end_of_the_book_says_so() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_laid_out(&mut cx);
    press(vcx, &shortcut("cmd-down"));
    let mut ended = false;
    for _ in 0..200 {
        press(vcx, "down");
        if live_statuses(vcx).iter().any(|s| s == "End of the book") {
            ended = true;
            break;
        }
    }
    assert!(ended, "{:?}", live_statuses(vcx));
}

#[test]
fn the_word_keys_with_shift_select_by_a_word() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_middlemarch(&mut cx);
    press(vcx, &shortcut("alt-shift-right"));
    let selection = read_reader(&view, vcx, |r| r.model.marks.selection.clone());
    assert_eq!(selection.map(|s| s.start), Some(0), "the first word");
}

#[test]
fn the_opening_and_f1_say_the_keys_of_the_page() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_middlemarch(&mut cx);
    let keys = |vcx: &mut VisualTestContext| {
        live_statuses(vcx)
            .into_iter()
            .find(|s| s.starts_with("Up and Down read a line."))
    };
    let said = keys(vcx);
    // The keys are those of this system: Shift+F10 on Linux, ⇧F10 on macOS.
    let menu = ryn_ui::keys::label("⇧F10");
    assert!(
        said.as_deref().is_some_and(|s| s.contains(menu.as_str())),
        "{:?}",
        live_statuses(vcx)
    );
    update_reader(&view, vcx, |r, _, cx| {
        r.model.say("Bookmark added");
        cx.notify();
    });
    assert_eq!(keys(vcx), None);
    press(vcx, "f1");
    assert!(keys(vcx).is_some(), "{:?}", live_statuses(vcx));
}

/// The way back of Customize says where it goes, and is not named "Text" as the button of
/// the top bar. The buttons Text and Contents say that they hold the page colour and the
/// bookmarks.
#[test]
fn the_buttons_of_the_panels_say_what_they_hold_and_where_they_go() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_middlemarch(&mut cx);
    let nodes = tree(vcx);
    let contents = labeled(&nodes, Role::Button, "Contents").and_then(|n| n.description());
    assert_eq!(contents, Some("The chapters and the bookmarks"));
    let text = labeled(&nodes, Role::Button, "Text").and_then(|n| n.description());
    assert!(text.is_some_and(|d| d.contains("page colour")), "{text:?}");
    update_reader(&view, vcx, |r, _, cx| {
        r.toggle_panel(ryn_ui::reader::ReaderPanel::Settings, cx);
        r.open_customize(Some(ryn_ui::reader::text::TextRow::Font), cx);
    });
    settle(vcx);
    assert_eq!(
        focused(vcx),
        Some((Role::Button, "Back to Text and layout".to_owned()))
    );
    // The contents panel says where its tabs are.
    update_reader(&view, vcx, |r, _, cx| {
        r.panels.panel = None;
        r.toggle_contents(cx);
    });
    let nodes = tree(vcx);
    let panel = nodes.values().find(|n| {
        n.role() == Role::Group && n.label() == Some("Contents, bookmarks, and highlights")
    });
    assert!(
        panel
            .and_then(|n| n.description())
            .is_some_and(|d| d.contains("Bookmarks")),
        "{:?}",
        panel.and_then(|n| n.description())
    );
}

/// The document of the page that holds the focus of the reader: its name and its
/// description.
fn page_document(vcx: &mut VisualTestContext) -> Option<(String, Option<String>)> {
    let nodes = tree(vcx);
    let mut documents: Vec<&Node> = nodes
        .values()
        .filter(|n| n.role() == Role::Document)
        .collect();
    documents.sort_by_key(|n| n.description().is_none());
    documents.first().map(|n| {
        (
            n.label().unwrap_or_default().to_owned(),
            n.description().map(str::to_owned),
        )
    })
}

/// After a find jump the footer shows Back in place of the page button, so the keys of the
/// page name the key of Go to page.
#[test]
fn the_keys_of_the_page_name_go_to_page() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_middlemarch_in(&mut cx, ReaderSettings::default());
    vcx.simulate_keystrokes("f1");
    settle(vcx);
    let said = live_statuses(vcx)
        .into_iter()
        .find(|s| s.starts_with("Up and Down read a line."));
    let wanted = format!(
        "{} goes to a page by its number.",
        ryn_ui::keys::label("⌥⌘G")
    );
    assert!(
        said.as_deref().is_some_and(|s| s.contains(&wanted)),
        "{said:?}"
    );
}

/// Where Am I on the page says more than "Page document frame" and the line: the document
/// has the place of the footer as its description. The description of the place where the
/// book opened waits for the total of the pages, and then says the place once, with the
/// total.
#[test]
fn the_document_of_the_page_says_its_place() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_middlemarch_in(&mut cx, ReaderSettings::default());
    lay_out(&view, vcx);
    // The description of the page says the place a moment after the focus came
    // (`ryn_ui::reader::PLACE_PAUSE`).
    vcx.executor().advance_clock(ryn_ui::reader::PLACE_PAUSE);
    settle(vcx);
    let document = page_document(vcx);
    let (name, description) = document.clone().expect("the document of the page");
    assert_eq!(name, "Page");
    assert!(
        description
            .as_deref()
            .is_some_and(|d| d.starts_with("Pages 1 to 2 of ") && d.ends_with('%')),
        "{document:?}"
    );
}

#[test]
fn the_document_of_the_view_scroll_says_its_view() {
    let mut cx = TestAppContext::single();
    let settings = ReaderSettings {
        view: ReadingView::Scroll,
        ..ReaderSettings::default()
    };
    let (_view, vcx) = open_middlemarch_in(&mut cx, settings);
    let document = page_document(vcx);
    assert_eq!(
        document.as_ref().map(|(name, _)| name.as_str()),
        Some("Scroll view"),
        "{document:?}"
    );
}

/// Checks that the place is said once: the focused page says the place of the footer as
/// its description, and the footer is live news only where the screen reader does not say
/// that description. It returns the place.
fn assert_place_said_once(vcx: &mut VisualTestContext) -> String {
    let (place, live) = footer_place(vcx).expect("the place of the footer");
    let focus = focused_label_described(vcx);
    assert_eq!(
        focus,
        Some((Role::Document, "Page".to_owned(), Some(place.clone()))),
        "the focused page says the place"
    );
    assert_eq!(
        live, !FOCUS_SAYS_ITS_DESCRIPTION,
        "the footer is live news of {place:?} only if the page does not say it"
    );
    place
}

/// When a book opens, Orca says the place once. The live status of the footer does not say
/// it before the description of the page says it again.
#[test]
fn the_place_of_a_book_that_opens_is_said_once() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_laid_out(&mut cx);
    // The description of the page says the place a moment after the focus came
    // (`ryn_ui::reader::PLACE_PAUSE`).
    vcx.executor().advance_clock(ryn_ui::reader::PLACE_PAUSE);
    settle(vcx);
    let place = assert_place_said_once(vcx);
    assert!(place.starts_with("Pages 1 to 2"), "{place}");
}

/// After Ctrl+End, Orca says "Page 773 of 773, 100%" once: from the change of the
/// description of the page, and not again from the live status of the footer.
#[test]
fn the_place_after_the_key_of_the_end_is_said_once() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_laid_out(&mut cx);
    press(vcx, &shortcut("cmd-down"));
    let place = assert_place_said_once(vcx);
    assert!(
        !place.starts_with("Pages 1 to 2"),
        "the place of the end: {place}"
    );
}

/// A place that changes while the focus is off the page is said by the footer alone: it
/// stays live news.
#[test]
fn a_place_that_changes_off_the_page_is_live_news() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_laid_out(&mut cx);
    press(vcx, "shift-tab");
    let focus = focused_label_described(vcx);
    assert!(
        focus
            .as_ref()
            .is_some_and(|(role, _, _)| *role != Role::Document),
        "the focus left the page: {focus:?}"
    );
    update_reader(&view, vcx, |r, _, cx| r.next_page(cx));
    let (place, live) = footer_place(vcx).expect("the place of the footer");
    assert!(
        !place.starts_with("Pages 1 to 2"),
        "the next spread: {place}"
    );
    assert!(live, "the footer says {place:?}");
}

/// The reader of a long chapter of Middlemarch, 1280 × 800 px (a spread of two pages),
/// with the tree for screen readers, the chapter laid out in full, and the turn `turn`.
/// The focus is on the page.
fn open_laid_out_with_turn(
    cx: &mut TestAppContext,
    turn: PageTurn,
) -> (Entity<LibraryWindow>, &mut VisualTestContext) {
    let chapter = chapter(PROSE, 40, vec![]);
    let book = reader_book("Middlemarch", &chapter, 3);
    let mut backend = two_books();
    backend.reader_settings.page_turn = turn;
    let (view, vcx) = open_reader(cx, backend, book, chapter, 1280., 800.);
    vcx.update(|window, _| window.set_a11y_forced(true));
    for _ in 0..20_000 {
        if read_reader(&view, vcx, |r| r.layout(0).is_some_and(|l| l.complete)) {
            settle(vcx);
            return (view, vcx);
        }
        vcx.executor()
            .advance_clock(std::time::Duration::from_millis(4));
        vcx.run_until_parked();
    }
    panic!("the chapter is not laid out");
}

/// The description of the focused document of the page: the place that Where Am I says.
fn page_place(vcx: &mut VisualTestContext) -> Option<String> {
    match focused_label_described(vcx) {
        Some((Role::Document, _, description)) => description,
        _ => None,
    }
}

/// The description of the page says the place where the book opened with its total. Without
/// the total, Orca drops "Page 1, 0%" as too like the name "Page", and Where Am I keeps
/// these words.
#[test]
fn the_place_where_the_book_opens_has_the_total_of_the_pages() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_laid_out_with_turn(&mut cx, PageTurn::None);
    // The description of the page says the place a moment after the focus came
    // (`ryn_ui::reader::PLACE_PAUSE`).
    vcx.executor().advance_clock(ryn_ui::reader::PLACE_PAUSE);
    settle(vcx);
    let total = read_reader(&view, vcx, |r| r.model.page_total()).expect("the total");
    let place = page_place(vcx);
    assert!(
        place
            .as_deref()
            .is_some_and(|p| p.starts_with(&format!("Pages 1 to 2 of {total}, "))),
        "{place:?}"
    );
}

/// Go to page to the right page of a spread puts the caret of the screen reader on that
/// page, not at the start of the left page, and the description of the page names the page
/// of the spread.
#[test]
fn go_to_page_puts_the_caret_on_the_page_and_the_description_names_it() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_laid_out_with_turn(&mut cx, PageTurn::None);
    let wanted = read_reader(&view, vcx, |r| r.model.page_place(2)).expect("page 2");
    press(vcx, &shortcut("alt-cmd-g"));
    assert!(read_reader(&view, vcx, |r| r.go_to_page_open()));
    vcx.simulate_input("2");
    settle(vcx);
    press(vcx, "enter");
    assert!(!read_reader(&view, vcx, |r| r.go_to_page_open()));
    assert_eq!(caret(&view, vcx), Some(wanted));
    let place = page_place(vcx);
    assert!(
        place.as_deref().is_some_and(
            |p| p.starts_with("Pages 1 to 2 of ") && p.ends_with("This line is on page 2.")
        ),
        "{place:?}"
    );
}

#[test]
fn the_keys_of_the_page_name_the_keys_that_select() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_laid_out_with_turn(&mut cx, PageTurn::None);
    press(vcx, "f1");
    let said = live_statuses(vcx)
        .into_iter()
        .find(|s| s.starts_with("Up and Down read a line."));
    assert!(
        said.as_deref()
            .is_some_and(|s| s.contains("Shift with an arrow key selects text")),
        "{said:?}"
    );
}

/// Home and End move the caret of the screen reader on its line, and Shift+End selects to
/// the end of the line.
#[test]
fn home_and_end_move_the_caret_on_its_line() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_laid_out_with_turn(&mut cx, PageTurn::None);
    press(vcx, "down");
    let start = caret(&view, vcx).expect("the caret on the second line");
    press(vcx, "end");
    let end = caret(&view, vcx).expect("the caret at the end of the line");
    assert_eq!(end.0, start.0);
    assert!(end.1 > start.1, "{start:?} {end:?}");
    press(vcx, "home");
    assert_eq!(caret(&view, vcx), Some(start));
    press(vcx, "shift-end");
    let selection = read_reader(&view, vcx, |r| r.model.marks.selection.clone());
    assert_eq!(selection, Some(start.1..end.1 + 1));
}

/// A caret key during a turn ends the turn first, and goes on from the spread that the turn
/// went to: ↑ does not turn back once more, and ↓ does not move the caret in the spread
/// that leaves.
#[test]
fn a_caret_key_during_a_turn_goes_on_from_the_new_spread() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_laid_out_with_turn(&mut cx, PageTurn::Slide);
    update_reader(&view, vcx, |r, _, _| r.model.place.frozen_turn = Some(0.5));
    press(vcx, "pagedown");
    let target = read_reader(&view, vcx, |r| r.turn_target()).expect("a turn runs");
    let start = read_reader(&view, vcx, |r| {
        r.layout(0)
            .and_then(|l| l.pages.get(target.page).map(|p| p.start))
    })
    .expect("the page of the new spread");
    assert_eq!(
        caret(&view, vcx),
        Some((0, start)),
        "the caret of the new spread"
    );
    press(vcx, "down");
    assert_eq!(read_reader(&view, vcx, |r| r.model.place.spread), target);
    let moved = caret(&view, vcx).expect("the caret");
    assert!(
        moved.1 > start,
        "the second line of the new spread: {moved:?}"
    );
}

/// While listening, the footer does not say each turn of the voice as news, also while the
/// focus is in the player bar or the menu of the voice.
#[test]
fn the_turns_of_listening_are_no_news_of_the_footer() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_laid_out_with_turn(&mut cx, PageTurn::None);
    update_reader(&view, vcx, |r, _, cx| {
        r.model.listen.open = true;
        cx.notify();
    });
    press(vcx, "shift-tab");
    let focus = focused_label_described(vcx);
    assert!(
        focus
            .as_ref()
            .is_some_and(|(role, _, _)| *role != Role::Document),
        "the focus left the page: {focus:?}"
    );
    update_reader(&view, vcx, |r, _, cx| r.next_page(cx));
    let (place, live) = footer_place(vcx).expect("the place of the footer");
    assert!(
        !place.starts_with("Pages 1 to 2"),
        "the next spread: {place}"
    );
    assert!(!live, "the footer says no turn of listening: {place:?}");
}

/// The text runs under node `id`, in the order of the tree.
fn runs_under(nodes: &HashMap<NodeId, Node>, id: NodeId, out: &mut Vec<NodeId>) {
    let Some(node) = nodes.get(&id) else {
        return;
    };
    if node.role() == Role::TextRun {
        out.push(id);
    }
    for child in node.children() {
        runs_under(nodes, *child, out);
    }
}

/// In the book itself, the name of the back button is "Back to" and the title of the book,
/// which does not tell that it closes the book. Its description says it.
#[test]
fn the_back_button_says_that_it_closes_the_book() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_middlemarch_marked(&mut cx, Vec::new());
    let back = node_named(vcx, Role::Button, "Back to Middlemarch").expect("the back button");
    assert_eq!(
        back.description(),
        Some("Closes this book and goes back to where you opened it")
    );
}

#[test]
fn the_keys_of_the_page_name_the_links_and_the_start_of_the_book() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_middlemarch_marked(&mut cx, Vec::new());
    press(vcx, "f1");
    let said = live_statuses(vcx)
        .into_iter()
        .find(|s| s.starts_with("Up and Down read a line."))
        .expect("the keys of the page");
    let start = if cfg!(target_os = "macos") {
        "⌘↑".to_owned()
    } else {
        ryn_ui::keys::linux_label("⌘Home")
    };
    assert!(
        said.contains("Tab goes to the next link or note, and Return follows it."),
        "{said}"
    );
    assert!(
        said.contains(&format!("{start} goes to the start of the book")),
        "{said}"
    );
    assert!(said.contains("goes to the end of the book"), "{said}");
}

/// Say All of Orca ends at the end of the chapter and puts its caret after the last
/// character. The spread stays, the caret stays at the end of the chapter, and the place is
/// no longer quiet. If the reader jumped to the start of the spread and moved the caret
/// there, Where Am I and ↓ would go on from the wrong place.
#[test]
fn the_end_of_say_all_keeps_the_caret_at_the_end_of_the_chapter() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_middlemarch_marked(&mut cx, Vec::new());
    let end = read_reader(&view, vcx, |r| r.model.chapter_end(0)).expect("the end");
    update_reader(&view, vcx, |r, _, cx| r.go_to(0, end, cx));
    lay_out(&view, vcx);
    assert!(read_reader(&view, vcx, |r| r.at_last_spread()));
    // Say All reads the last line, and puts its caret past the end of the text.
    update_reader(&view, vcx, |r, _, cx| {
        r.reach(0, end.saturating_sub(10), false, cx)
    });
    update_reader(&view, vcx, |r, _, cx| r.reach(0, end + 2, true, cx));
    assert!(read_reader(&view, vcx, |r| r.at_last_spread()), "no jump");
    assert_eq!(
        read_reader(&view, vcx, |r| r.model.place.a11y_caret),
        Some((0, end))
    );
    assert_eq!(
        read_reader(&view, vcx, |r| r.model.place.quiet_place.clone()),
        None,
        "Where Am I says the place where Say All ended"
    );
    let nodes = tree(vcx);
    let focus = vcx
        .update(|window, _| window.a11y_focus())
        .expect("a focus");
    let caret = nodes
        .get(&focus)
        .filter(|n| n.role() == Role::Document)
        .and_then(|n| n.text_selection())
        .copied()
        .expect("the caret of the page");
    let mut runs = Vec::new();
    runs_under(&nodes, focus, &mut runs);
    let last = *runs.last().expect("the runs of the page");
    let length = nodes
        .get(&last)
        .and_then(|n| n.value())
        .map(|v| v.chars().count());
    assert_eq!(
        (caret.focus.node, Some(caret.focus.character_index)),
        (last, length),
        "the caret is at the end of the last run"
    );
}

/// Ctrl stops Say All of Orca, and it never reaches a key of the app. A key of the reader,
/// a bare modifier too, ends the quiet place of Say All, so that Where Am I no longer says
/// the place where Say All began.
#[test]
fn a_modifier_key_ends_the_quiet_place_of_say_all() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_middlemarch_marked(&mut cx, Vec::new());
    wait_for_total(&view, vcx);
    wait(vcx, PLACE_PAUSE);
    let third = page_start(&view, vcx, 2);
    // Say All reads a line of the next spread: the reader turns, and the place stays quiet.
    update_reader(&view, vcx, |r, _, cx| r.reach(0, third + 3, false, cx));
    let quiet = focused_label_described(vcx).and_then(|(_, _, description)| description);
    assert!(
        quiet
            .as_deref()
            .is_some_and(|d| d.starts_with("Pages 1 to 2")),
        "{quiet:?}"
    );
    vcx.simulate_modifiers_change(gpui::Modifiers::control());
    settle(vcx);
    let after = focused_label_described(vcx).and_then(|(_, _, description)| description);
    assert!(
        after
            .as_deref()
            .is_some_and(|d| d.starts_with("Pages 3 to 4")),
        "{after:?}"
    );
}

/// Presses Tab until the focus is on the node of `role` named `wanted`, at most `most`
/// times. It returns true if the focus got there.
fn tab_to_role_named_within(
    vcx: &mut VisualTestContext,
    role: Role,
    wanted: &str,
    most: usize,
) -> bool {
    for _ in 0..most {
        press(vcx, "tab");
        if focused(vcx).is_some_and(|(r, name)| r == role && name == wanted) {
            return true;
        }
    }
    false
}

/// On a control of a bar, for example the button Listen of the top bar, the menu key opens
/// no menu of the page, and the focus stays.
#[test]
fn the_menu_key_on_a_control_of_a_bar_opens_no_menu_of_the_page() {
    let mut cx = TestAppContext::single();
    let chapter = chapter(PROSE, 40, vec![]);
    let book = reader_book("Middlemarch", &chapter, 3);
    let (view, vcx) = open_reader(&mut cx, middlemarch(), book, chapter, 1280., 800.);
    vcx.update(|window, _| window.set_a11y_forced(true));
    settle(vcx);
    // The caret of the screen reader at "discouragement," (offset 5): on the page, the
    // menu key opens the menu of that word.
    update_reader(&view, vcx, |r, _, cx| {
        r.model.place.a11y_caret = Some((0, 5));
        cx.notify();
    });
    assert!(
        tab_to_role_named_within(vcx, Role::Button, "Add bookmark", 40),
        "Tab reaches Add bookmark"
    );
    press(vcx, "shift-f10");
    assert!(
        read_reader(&view, vcx, |r| r.popovers.word_menu.is_none()),
        "no menu of the page opens"
    );
    assert_eq!(
        focused(vcx),
        Some((Role::Button, "Add bookmark".to_owned()))
    );
}

/// A chapter of the sample book of the structure of a page (`ryn_fixtures::structure`), as
/// the reader renders it, and the offset of the first text block of a cell of its table
/// whose text is `text`.
fn sample_table(index: usize, cells: &[&str]) -> (RenderChapter, Vec<u32>) {
    let dir = tempfile::tempdir().expect("a folder");
    let path = dir.path().join("structure.epub");
    std::fs::write(&path, ryn_fixtures::structure::epub()).expect("the book");
    let doc = ryn_reader::ReaderDoc::open(&path, &dir.path().join("images")).expect("the doc");
    let mut chapter = doc.chapter(index).expect("the chapter");
    // The fake backend serves one chapter, at index 0.
    chapter.index = 0;
    let text_of = |block: &TextBlock| -> String {
        block
            .inlines
            .iter()
            .filter_map(|i| match i {
                Inline::Text(run) => Some(run.text.as_str()),
                Inline::LineBreak => None,
            })
            .collect()
    };
    let offsets = cells
        .iter()
        .map(|text| {
            chapter
                .blocks
                .iter()
                .find_map(|block| match block {
                    RenderBlock::Table { rows, .. } => rows
                        .iter()
                        .flatten()
                        .flatten()
                        .find(|t| text_of(t).trim() == *text)
                        .and_then(TextBlock::start),
                    _ => None,
                })
                .unwrap_or_else(|| panic!("no cell {text:?}"))
        })
        .collect();
    // The images of the chapter stay in a folder that the test keeps.
    std::mem::forget(dir);
    (chapter, offsets)
}

/// Say All of Orca reads the cells of a table as loose lines. A caret that the screen
/// reader puts in another cell says "Row 2, column 1, Day" as a live status. The reach of a
/// line by Say All, which moves no caret, says nothing.
#[test]
fn a_caret_that_the_screen_reader_puts_in_a_cell_says_the_row_and_the_column() {
    let mut cx = TestAppContext::single();
    let (chapter, cells) = sample_table(1, &["Day", "Monday", "06:12"]);
    let (day, monday, time) = (cells[0], cells[1], cells[2]);
    let mut book = reader_book(ryn_fixtures::structure::TITLE, &chapter, 3);
    book.language = Some("en".to_owned());
    book.position = Some(ReadingPosition {
        chapter: chapter.path.clone(),
        offset: day,
    });
    let (view, vcx) = open_reader(&mut cx, middlemarch(), book, chapter, 1280., 800.);
    vcx.update(|window, _| window.set_a11y_forced(true));
    lay_out_or_stop(&view, vcx);
    update_reader(&view, vcx, |r, _, _| {
        r.model.place.a11y_caret = Some((0, day))
    });
    // Say All reads the line of a cell: nothing is said.
    let serial = read_reader(&view, vcx, |r| r.model.said.serial);
    update_reader(&view, vcx, |r, _, cx| r.reach(0, time, false, cx));
    assert_eq!(read_reader(&view, vcx, |r| r.model.said.serial), serial);
    // Ctrl stops Say All with its caret in the cell "Monday".
    update_reader(&view, vcx, |r, _, cx| r.reach(0, monday + 1, true, cx));
    let statuses = live_statuses(vcx);
    assert!(
        statuses.iter().any(|s| s == "Row 2, column 1, Day"),
        "{statuses:?}"
    );
    // A caret that stays in the cell says nothing more.
    let serial = read_reader(&view, vcx, |r| r.model.said.serial);
    update_reader(&view, vcx, |r, _, cx| r.reach(0, monday + 2, true, cx));
    assert_eq!(read_reader(&view, vcx, |r| r.model.said.serial), serial);
}
