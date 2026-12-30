use crate::common;

use std::collections::HashMap;
use std::time::Duration;

use common::*;
use gpui::accesskit::{Node, NodeId, Role};
use gpui::{Entity, Focusable, Modifiers, MouseButton, TestAppContext, VisualTestContext, point};
use ryn_api::*;
use ryn_ui::LibraryWindow;
use ryn_ui::reader::bookmarks::ContentsTab;
use ryn_ui::reader::{PLACE_PAUSE, ReaderView};
use ryn_view::reader::find::Find;

const ORCA: bool = cfg!(all(unix, not(target_os = "macos")));

fn document_caret(vcx: &mut VisualTestContext) -> Option<gpui::accesskit::TextSelection> {
    let nodes = tree(vcx);
    let focus = vcx.update(|window, _| window.a11y_focus())?;
    nodes.get(&focus)?.text_selection().copied()
}

#[test]
fn a_turn_with_an_arrow_keeps_the_caret_on_linux_and_moves_it_on_macos() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_laid_out(&mut cx);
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
    press(vcx, "left");
    assert_eq!(read_reader(&view, vcx, |r| r.model.place.spread.page), 0);
    if ORCA {
        assert_eq!(caret(&view, vcx), Some((0, 5)));
    } else {
        assert_eq!(caret(&view, vcx), Some((0, page_start(&view, vcx, 0))));
    }
}

#[test]
fn a_caret_key_after_a_turn_with_an_arrow_reads_the_new_spread() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_laid_out(&mut cx);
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

#[test]
fn the_footer_has_no_pages_left_while_the_player_bar_shows() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_laid_out(&mut cx);
    let reading = read_reader(&view, vcx, |r| r.model.footer_end_text(false))
        .expect("the footer says the pages left of the reading");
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
    assert_eq!(
        read_reader(&view, vcx, |r| r.model.footer_end_text(false)),
        None,
        "the end of the footer line is empty while the player bar shows"
    );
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

#[test]
fn a_new_layout_that_keeps_the_place_is_no_news_of_the_footer() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_middlemarch_with(&mut cx, PageTurn::None, Vec::new());
    press(vcx, "shift-tab");
    update_reader(&view, vcx, |r, _, cx| r.toggle_contents(cx));
    lay_out(&view, vcx);
    let (place, live) = footer_place(vcx).expect("the place of the footer");
    assert!(place.starts_with("Page 1"), "one page shows: {place}");
    assert!(!live, "the footer says no new layout: {place:?}");
}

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

#[test]
fn a_screen_reader_that_reads_on_after_a_scroll_and_the_pages_keeps_the_stored_place() {
    assert_the_scrolled_place_stays(false);
}

#[test]
fn a_screen_reader_that_reads_on_after_a_new_size_and_a_scroll_keeps_the_stored_place() {
    assert_the_scrolled_place_stays(true);
}

fn assert_the_scrolled_place_stays(resizes: bool) {
    let mut cx = TestAppContext::single();
    // A short chapter does not show a stored place that the change of the view loses.
    let (view, vcx) = open_paragraphs(&mut cx, 40);
    let set_view = |vcx: &mut VisualTestContext, shown: ReadingView| {
        update_reader(&view, vcx, |r, _, cx| {
            let settings = ReaderSettings {
                view: shown,
                ..r.model.doc.settings
            };
            r.set_settings(settings, cx);
        });
        settle(vcx);
        rest(vcx);
    };
    for _ in 0..2 {
        update_reader(&view, vcx, |r, _, cx| r.next_page(cx));
        settle(vcx);
    }
    let turned_to = caret(&view, vcx).expect("a turn moves the caret");
    if resizes {
        vcx.simulate_resize(gpui::size(gpui::px(1100.), gpui::px(700.)));
        settle(vcx);
    }
    set_view(vcx, ReadingView::Scroll);
    update_reader(&view, vcx, |r, _, cx| r.scroll_by(4000., cx));
    settle(vcx);
    rest(vcx);
    let stored = |vcx: &mut VisualTestContext| {
        read_reader(&view, vcx, |r| r.model.place.saved.clone()).expect("a stored place")
    };
    let scrolled_to = stored(vcx);
    assert!(scrolled_to.offset > turned_to.1 + 1000, "{scrolled_to:?}");
    set_view(vcx, ReadingView::Pages);
    let (chapter, offset) = caret(&view, vcx).expect("a caret");
    update_reader(&view, vcx, |r, _, cx| {
        r.reach(chapter, offset + 1, true, cx)
    });
    settle(vcx);
    rest(vcx);
    assert_eq!(stored(vcx), scrolled_to);
}

fn open_short(cx: &mut TestAppContext) -> (Entity<LibraryWindow>, &mut VisualTestContext) {
    open_paragraphs(cx, 16)
}

fn open_paragraphs(
    cx: &mut TestAppContext,
    paragraphs: usize,
) -> (Entity<LibraryWindow>, &mut VisualTestContext) {
    let mut backend = two_books();
    backend.reader_settings.page_turn = PageTurn::None;
    let chapter = chapter(PROSE, paragraphs, vec![]);
    let book = reader_book("Middlemarch", &chapter, 3);
    let (view, vcx) = open_reader_a11y(cx, backend, book, chapter, 1280., 800.);
    lay_out(&view, vcx);
    (view, vcx)
}

/// A screen reader starts to read at the place that the document names: `flow_to` for Orca, else
/// the caret. `vendor/accesskit_atspi_common` answers Orca in this order.
fn read_on(vcx: &mut VisualTestContext) {
    let nodes = tree(vcx);
    let focus = vcx.update(|window, _| window.a11y_focus());
    let document = nodes.get(&focus.expect("a focus")).expect("the document");
    let caret = document.text_selection().map(|caret| caret.focus.node);
    let from = document.flow_to().first().copied().filter(|_| ORCA);
    scroll_into_view(vcx, from.or(caret).expect("the document has a caret"));
}

fn scroll_into_view(vcx: &mut VisualTestContext, line: NodeId) {
    vcx.update(|window, cx| {
        window.a11y_perform(
            gpui::accesskit::ActionRequest {
                action: gpui::accesskit::Action::ScrollIntoView,
                target_tree: gpui::accesskit::TreeId::ROOT,
                target_node: line,
                data: None,
            },
            cx,
        )
    });
    settle(vcx);
    rest(vcx);
}

/// VoiceOver asks the reader to show each line that it reads, and it puts no caret.
fn voiceover_reads(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext, offset: u32) {
    update_reader(view, vcx, |r, _, cx| r.reach(0, offset, false, cx));
    settle(vcx);
    rest(vcx);
}

fn asked_cursor(vcx: &mut VisualTestContext) -> Option<NodeId> {
    let nodes = tree(vcx);
    let focus = vcx.update(|window, _| window.a11y_focus())?;
    nodes.get(&focus)?.details().first().copied()
}

/// A new reading of VoiceOver starts at its cursor, not at the caret.
fn cursor_of_voiceover_comes_along(shown: ReadingView, key: &str) {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_middlemarch_with(&mut cx, PageTurn::None, Vec::new());
    use_view(&view, vcx, shown);
    voiceover_reads(&view, vcx, 5);
    let read = asked_cursor(vcx).expect("the line that VoiceOver read");
    press(vcx, key);
    press(vcx, key);
    rest(vcx);
    let moved_to = stored(&view, vcx);
    assert!(moved_to > 500, "{moved_to}");
    let line = asked_cursor(vcx).expect("a line that shows");
    assert_ne!(line, read);
    scroll_into_view(vcx, line);
    assert_eq!(stored(&view, vcx), moved_to);
    assert_eq!(asked_cursor(vcx), Some(line), "it came");
}

#[test]
fn the_cursor_of_voiceover_comes_along_with_a_turn_with_an_arrow() {
    cursor_of_voiceover_comes_along(ReadingView::Pages, "right");
}

#[test]
fn the_cursor_of_voiceover_comes_along_with_a_turn_with_page_down() {
    cursor_of_voiceover_comes_along(ReadingView::Pages, "pagedown");
}

#[test]
fn the_cursor_of_voiceover_comes_along_with_a_scroll_with_page_down() {
    cursor_of_voiceover_comes_along(ReadingView::Scroll, "pagedown");
}

#[test]
fn the_cursor_of_voiceover_comes_along_with_a_scroll_with_an_arrow() {
    cursor_of_voiceover_comes_along(ReadingView::Scroll, "right");
}

fn use_view(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext, shown: ReadingView) {
    change_settings(view, vcx, |s| s.view = shown);
}

fn change_settings(
    view: &Entity<LibraryWindow>,
    vcx: &mut VisualTestContext,
    change: impl FnOnce(&mut ReaderSettings),
) {
    update_reader(view, vcx, |r, _, cx| {
        let mut settings = r.model.doc.settings;
        change(&mut settings);
        r.set_settings(settings, cx);
    });
    settle(vcx);
    rest(vcx);
}

fn stored(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext) -> u32 {
    let saved = read_reader(view, vcx, |r| r.model.place.saved.clone());
    saved.expect("a stored place").offset
}

fn put_caret(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext, offset: u32) {
    update_reader(view, vcx, |r, _, cx| r.reach(0, offset, true, cx));
    settle(vcx);
    assert_eq!(caret(view, vcx), Some((0, offset)));
}

#[test]
fn a_screen_reader_that_reads_on_after_page_down_keeps_the_stored_place() {
    assert_the_place_of_the_key_stays("pagedown");
}

#[test]
fn a_screen_reader_that_reads_on_after_the_right_key_keeps_the_stored_place() {
    assert_the_place_of_the_key_stays("right");
}

fn assert_the_place_of_the_key_stays(key: &str) {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_short(&mut cx);
    use_view(&view, vcx, ReadingView::Scroll);
    put_caret(&view, vcx, 5);
    press(vcx, key);
    press(vcx, key);
    rest(vcx);
    let scrolled_to = stored(&view, vcx);
    assert!(scrolled_to > 500);
    read_on(vcx);
    assert_eq!(stored(&view, vcx), scrolled_to);
}

#[test]
fn a_screen_reader_that_reads_on_after_a_turn_with_an_arrow_keeps_the_stored_place() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_laid_out(&mut cx);
    put_caret(&view, vcx, 5);
    press(vcx, "right");
    rest(vcx);
    let turned_to = page_start(&view, vcx, 2);
    assert_eq!(stored(&view, vcx), turned_to);
    read_on(vcx);
    assert_eq!(stored(&view, vcx), turned_to);
}

/// Page Down shows the place of the reading again, so the view goes back to it.
#[test]
fn a_screen_reader_that_reads_on_after_a_look_at_a_match_keeps_the_stored_place() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_short(&mut cx);
    use_view(&view, vcx, ReadingView::Scroll);
    for _ in 0..3 {
        press(vcx, "pagedown");
    }
    rest(vcx);
    let read_to = stored(&view, vcx);
    let start = read_to - 1700;
    update_reader(&view, vcx, |r, _, cx| {
        let mut find = Find::new();
        find.matches = vec![BookMatch {
            chapter: 0,
            start,
            end: start + 14,
        }];
        r.model.find = Some(find);
        r.show_match(0, cx);
    });
    settle(vcx);
    update_reader(&view, vcx, |r, _, cx| r.close_find(cx));
    settle(vcx);
    assert!(read_reader(&view, vcx, |r| r.back_place()).is_some());
    press(vcx, "pagedown");
    rest(vcx);
    assert_eq!(read_reader(&view, vcx, |r| r.back_place()), None);
    assert_eq!(stored(&view, vcx), read_to);
    read_on(vcx);
    assert_eq!(stored(&view, vcx), read_to);
}

/// The reading of VoiceOver puts no caret. The page that shows starts before the stored place.
#[test]
fn a_screen_reader_that_reads_on_after_a_larger_text_keeps_the_stored_place() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_short(&mut cx);
    use_view(&view, vcx, ReadingView::Scroll);
    update_reader(&view, vcx, |r, _, cx| r.scroll_by(1500., cx));
    settle(vcx);
    rest(vcx);
    let scrolled_to = stored(&view, vcx);
    use_view(&view, vcx, ReadingView::Pages);
    let page = read_reader(&view, vcx, |r| r.model.current_offset());
    assert!(page.is_some_and(|start| start < scrolled_to), "{page:?}");
    update_reader(&view, vcx, |r, _, cx| r.reach(0, scrolled_to, false, cx));
    settle(vcx);
    change_settings(&view, vcx, |s| s.font_size = Some(30.0));
    read_on(vcx);
    assert_eq!(stored(&view, vcx), scrolled_to);
}

#[test]
fn the_page_keeps_the_focus_while_it_curls() {
    let mut cx = TestAppContext::single();
    let chapter = chapter(PROSE, 10, vec![]);
    let book = reader_book("Middlemarch", &chapter, 3);
    let (view, vcx) = open_reader_a11y(&mut cx, two_books(), book, chapter, 700., 440.);
    assert_eq!(read_reader(&view, vcx, |r| r.pages_per_spread()), 1);
    let reader = view.read_with(vcx, |v, _| v.reader.clone().expect("the reader is open"));
    reader.update_in(vcx, |r, _, cx| r.next_page(cx));
    // The painting of the two sides takes longer than the turn.
    reader.update_in(vcx, |r, _, _| {
        let turn = r.model.place.turn.as_mut().expect("a turn runs");
        turn.duration = Duration::from_secs(60);
        turn.started -= turn.duration;
    });
    settle(vcx);
    assert!(
        read_reader(&view, vcx, |r| r.is_turning()),
        "the curl starts when its sides are painted"
    );
    let focus = focused_label(vcx);
    assert!(
        focus
            .as_ref()
            .is_some_and(|(role, _)| *role == Role::Document),
        "the page keeps the focus while it turns: {focus:?}"
    );
}

fn open_without_turn_animation(
    cx: &mut TestAppContext,
) -> (Entity<LibraryWindow>, &mut VisualTestContext) {
    let chapter = chapter(PROSE, PARAGRAPHS, vec![]);
    let book = reader_book("Middlemarch", &chapter, 3);
    let mut backend = two_books();
    backend.reader_settings.page_turn = PageTurn::None;
    let (view, vcx) = open_reader_a11y(cx, backend, book, chapter, 1280., 800.);
    (view, vcx)
}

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

fn wait(vcx: &mut VisualTestContext, time: Duration) {
    let mut waited = Duration::ZERO;
    while waited <= time {
        vcx.executor().advance_clock(STEP);
        vcx.run_until_parked();
        waited += STEP;
    }
    settle(vcx);
}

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

#[test]
fn the_place_of_a_book_that_opens_is_said_once_after_the_focus() {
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
    let said = assert_place_said_once(vcx);
    assert!(said.starts_with(&place) && said.ends_with('%'), "{said}");
}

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

fn page_caret(vcx: &mut VisualTestContext) -> Option<(NodeId, usize)> {
    let nodes = tree(vcx);
    let focus = vcx.update(|window, _| window.a11y_focus())?;
    let selection = nodes.get(&focus)?.text_selection()?;
    Some((selection.focus.node, selection.focus.character_index))
}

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
    let bookmark = stops
        .iter()
        .position(|(role, name)| *role == Role::Button && name == "Add bookmark");
    let page = stops.iter().position(|(role, _)| *role == Role::Document);
    assert!(bookmark.is_some() && bookmark < page, "{stops:?}");
}

#[test]
fn the_selection_of_the_keyboard_starts_at_the_caret_of_the_screen_reader() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_middlemarch(&mut cx);
    update_reader(&view, vcx, |r, _, cx| {
        r.model.place.a11y_caret = Some((0, 5));
        cx.notify();
    });
    press(vcx, "shift-right");
    let selection = update_reader(&view, vcx, |r, _, _| r.model.marks.selection.clone());
    assert_eq!(selection.map(|s| s.start), Some(5), "the word at the caret");
}

#[test]
fn a_followed_link_puts_the_caret_of_the_screen_reader_on_its_target() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_middlemarch(&mut cx);
    let length = PROSE.chars().count() as u32 + 1;
    let target = 10 * length + 5;
    update_reader(&view, vcx, |r, _, cx| {
        r.follow_link(
            &LinkTarget {
                chapter: 0,
                offset: target,
                footnote: None,
                web: None,
                ..LinkTarget::default()
            },
            cx,
        )
    });
    settle(vcx);
    let caret = update_reader(&view, vcx, |r, _, _| r.model.place.a11y_caret);
    assert_eq!(caret, Some((0, target)));
    let nodes = tree(vcx);
    let focus = vcx
        .update(|window, _| window.a11y_focus())
        .expect("a focus");
    let page = nodes.get(&focus).expect("the focused page");
    assert_eq!(page.role(), Role::Document);
    let selection = page.text_selection().expect("the caret of the page");
    assert_eq!(selection.focus.character_index, 5, "{selection:?}");
}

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
    // No animated turn: it changes the spread only at its end, which a test frame does not reach.
    let (view, vcx) = open_laid_out(&mut cx);
    let spread = read_reader(&view, vcx, |r| r.model.place.spread);
    assert!(tab_to_node(vcx, (Role::Button, "Text"), 40));
    press(vcx, "space");
    let (after, panel) = read_reader(&view, vcx, |r| (r.model.place.spread, r.panels.panel));
    assert_eq!(after, spread, "Space did not turn the page");
    assert_eq!(panel, Some(ryn_ui::reader::ReaderPanel::Settings));
    press(vcx, "escape");
    assert_eq!(focused(vcx).map(|(role, _)| role), Some(Role::Document));
    press(vcx, "space");
    let turned = read_reader(&view, vcx, |r| r.model.place.spread);
    assert_ne!(turned, spread, "Space on the page turns it");
}

#[test]
fn space_presses_a_control_over_the_page_and_keeps_the_page() {
    type Open = fn(&mut ReaderView, &mut gpui::Window, &mut gpui::Context<ReaderView>);
    type Pressed = fn(&ReaderView) -> bool;
    let mark = Bookmark {
        id: "one".into(),
        position: ReadingPosition {
            chapter: "c.xhtml".into(),
            offset: 0,
        },
        title: Some("Chapter 1".into()),
        text: "Some discouragement".into(),
        created: Timestamp::now(),
    };
    let ways: [(&str, Open, &str, Pressed); 4] = [
        (
            "the panel Contents",
            |r, _, cx| r.toggle_contents(cx),
            "Close the contents panel",
            |r| r.panels.panel.is_none(),
        ),
        (
            "a bookmark",
            |r, _, cx| {
                r.toggle_contents(cx);
                r.show_contents_tab(ContentsTab::Bookmarks, cx);
            },
            "Remove bookmark",
            |r| r.model.doc.book.bookmarks.is_empty(),
        ),
        (
            "the matches of the find",
            |r, _, cx| {
                let mut find = Find::new();
                find.matches = vec![BookMatch {
                    chapter: 0,
                    start: 5,
                    end: 19,
                }];
                find.contexts.insert(
                    0,
                    MatchContext {
                        before: "Some ".into(),
                        text: "discouragement".into(),
                        after: ", some".into(),
                        chapter_title: Some("Chapter 1".into()),
                        percent: 0.,
                    },
                );
                find.list_open = true;
                r.model.find = Some(find);
                cx.notify();
            },
            "Chapter 1",
            |r| r.model.find.as_ref().is_some_and(|f| f.current == Some(0)),
        ),
        (
            "the bar of a selection",
            |r, _, cx| r.select(5..19, cx),
            "Add note",
            |r| r.model.marks.popover.as_ref().is_some_and(|p| p.editing),
        ),
    ];
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_middlemarch_marked(&mut cx, vec![mark]);
    for (place, open, control, pressed) in ways {
        update_reader(&view, vcx, |r, window, cx| {
            r.panels.panel = None;
            r.model.find = None;
            window.focus(&r.focus_handle(cx));
            open(r, window, cx);
        });
        let page = read_reader(&view, vcx, |r| r.model.place.spread.page);
        assert!(
            press_until(vcx, "tab", 60, |role, name| role == Role::Button
                && name.starts_with(control)),
            "{place}: Tab reaches {control}: {:?}",
            focused(vcx)
        );
        assert!(!read_reader(&view, vcx, pressed), "{place}");
        press(vcx, "space");
        assert!(read_reader(&view, vcx, pressed), "{place}: Space presses");
        assert_eq!(
            read_reader(&view, vcx, |r| r.model.place.spread.page),
            page,
            "{place}: the page stays"
        );
    }
}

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
    press(vcx, "escape");
    assert!(
        view.read_with(vcx, |v, _| v.reader.is_none()),
        "Escape on the page closes the book"
    );
}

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
    press(vcx, &shortcut("alt-right"));
    let word = read_reader(&view, vcx, |r| r.model.place.a11y_caret);
    assert!(
        word.zip(caret).is_some_and(|(w, c)| w.1 > c.1),
        "{caret:?} then {word:?}"
    );
    press(vcx, "shift-right");
    let selection = read_reader(&view, vcx, |r| r.model.marks.selection.clone());
    assert_eq!(selection.map(|s| s.start), word.map(|w| w.1));
    let next = page_start(&view, vcx, 2);
    update_reader(&view, vcx, |r, _, _| {
        r.model.place.a11y_caret = Some((0, next - 1));
    });
    redraw(vcx);
    press(vcx, "down");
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

#[test]
fn the_menu_key_opens_the_menu_of_the_word_at_the_caret_and_the_menu_names_its_text() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_middlemarch(&mut cx);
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

#[test]
fn down_at_the_end_of_the_book_says_so() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_laid_out(&mut cx);
    let end = read_reader(&view, vcx, |r| r.model.doc.chapter_length(0));
    update_reader(&view, vcx, |r, _, cx| {
        r.go_to(0, end, cx);
        r.model.place.a11y_caret = Some((0, end - 2));
    });
    press(vcx, "down");
    let said = live_statuses(vcx);
    assert!(said.iter().any(|s| s == "End of the book"), "{said:?}");
}

#[test]
fn the_word_keys_with_shift_select_by_a_word() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_middlemarch(&mut cx);
    press(vcx, &shortcut("alt-shift-right"));
    let selection = read_reader(&view, vcx, |r| r.model.marks.selection.clone());
    assert_eq!(selection, Some(0..4), "the word “Some”");
}

#[test]
fn the_opening_and_f1_say_the_keys_of_the_page() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_laid_out(&mut cx);
    let keys = |vcx: &mut VisualTestContext| {
        live_statuses(vcx)
            .into_iter()
            .find(|s| s.starts_with("Up and Down read a line."))
    };
    let said = keys(vcx).unwrap_or_else(|| panic!("{:?}", live_statuses(vcx)));
    let (start, page, menu) = if cfg!(target_os = "macos") {
        ("⌘↑", "⌥⌘G", "⇧F10")
    } else {
        ("Ctrl+Home", "Ctrl+Alt+G", "Shift+F10")
    };
    for part in [
        "Tab goes to the next link or note, and Return follows it.",
        "Shift with an arrow key selects text",
        &format!("{start} goes to the start of the book"),
        "goes to the end of the book",
        &format!("{page} goes to a page by its number."),
        &format!("{menu} opens the menu of the text"),
    ] {
        assert!(said.contains(part), "{part:?} in {said:?}");
    }
    update_reader(&view, vcx, |r, _, cx| {
        r.model.say("Bookmark added");
        cx.notify();
    });
    assert_eq!(keys(vcx), None);
    press(vcx, "f1");
    assert_eq!(keys(vcx), Some(said), "{:?}", live_statuses(vcx));
}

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

fn page_place(vcx: &mut VisualTestContext) -> Option<String> {
    match focused_label_described(vcx) {
        Some((Role::Document, _, description)) => description,
        _ => None,
    }
}

#[test]
fn go_to_page_puts_the_caret_on_the_page_and_the_description_names_it() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_laid_out(&mut cx);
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
fn a_press_on_the_page_closes_go_to_page_and_turns_no_page() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_laid_out(&mut cx);
    let place = read_reader(&view, vcx, |r| r.model.place.spread);
    for (button, share) in [
        (MouseButton::Left, 0.5),
        (MouseButton::Left, 0.95),
        (MouseButton::Right, 0.5),
    ] {
        press(vcx, &shortcut("alt-cmd-g"));
        assert!(read_reader(&view, vcx, |r| r.go_to_page_open()));
        let page = bounds(vcx, "reader-spread");
        let at = point(
            page.left() + page.size.width * share,
            page.top() + page.size.height * 0.4,
        );
        vcx.simulate_mouse_down(at, button, Modifiers::none());
        vcx.simulate_mouse_up(at, button, Modifiers::none());
        settle(vcx);
        assert!(
            !read_reader(&view, vcx, |r| r.go_to_page_open()),
            "{button:?} at {share}"
        );
        assert_eq!(
            read_reader(&view, vcx, |r| r.model.place.spread),
            place,
            "{button:?} at {share}: the press only closes the popover"
        );
    }
}

#[test]
fn escape_on_the_page_closes_go_to_page_before_the_book() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_laid_out(&mut cx);
    press(vcx, &shortcut("alt-cmd-g"));
    update_reader(&view, vcx, |r, window, cx| {
        window.focus(&r.focus_handle(cx))
    });
    assert!(read_reader(&view, vcx, |r| r.go_to_page_open()));
    press(vcx, "escape");
    assert!(
        view.read_with(vcx, |v, _| v.reader.is_some()),
        "the book stays open"
    );
    assert!(!read_reader(&view, vcx, |r| r.go_to_page_open()));
}

#[test]
fn home_and_end_move_the_caret_on_its_line() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_laid_out(&mut cx);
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

#[test]
fn a_caret_key_during_a_turn_goes_on_from_the_new_spread() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_middlemarch_with(&mut cx, PageTurn::Slide, Vec::new());
    update_reader(&view, vcx, |r, _, _| {
        r.model.place.a11y_caret = Some((0, 5));
        r.model.place.frozen_turn = Some(0.5);
    });
    redraw(vcx);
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

#[test]
fn the_menu_key_during_a_turn_opens_the_menu_of_a_word_of_the_new_spread() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_middlemarch_with(&mut cx, PageTurn::Slide, Vec::new());
    update_reader(&view, vcx, |r, _, _| r.model.place.frozen_turn = Some(0.5));
    redraw(vcx);
    press(vcx, "space");
    let target = read_reader(&view, vcx, |r| r.turn_target()).expect("a turn runs");
    press(vcx, "shift-f10");
    let menu = read_reader(&view, vcx, |r| {
        let menu = r.popovers.word_menu.as_ref().expect("the menu opens");
        menu.target.range()
    });
    let start = page_start(&view, vcx, target.page);
    assert_eq!(menu, start..start + 4, "the first word of the new spread");
    assert_eq!(read_reader(&view, vcx, |r| r.model.place.spread), target);
}

#[test]
fn the_turns_of_listening_are_no_news_of_the_footer() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_laid_out(&mut cx);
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
fn the_end_of_say_all_keeps_the_caret_at_the_end_of_the_chapter() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_middlemarch_marked(&mut cx, Vec::new());
    let end = read_reader(&view, vcx, |r| r.model.chapter_end(0)).expect("the end");
    update_reader(&view, vcx, |r, _, cx| r.go_to(0, end, cx));
    lay_out(&view, vcx);
    assert!(read_reader(&view, vcx, |r| r.at_last_spread()));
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

#[test]
fn a_modifier_key_ends_the_quiet_place_of_say_all() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_middlemarch_marked(&mut cx, Vec::new());
    wait_for_total(&view, vcx);
    wait(vcx, PLACE_PAUSE);
    let third = page_start(&view, vcx, 2);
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

#[test]
fn the_menu_key_on_a_control_of_a_bar_opens_no_menu_of_the_page() {
    let mut cx = TestAppContext::single();
    let chapter = chapter(PROSE, PARAGRAPHS, vec![]);
    let book = reader_book("Middlemarch", &chapter, 3);
    let (view, vcx) = open_reader_a11y(&mut cx, middlemarch(), book, chapter, 1280., 800.);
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

fn sample_table(index: usize, cells: &[&str]) -> (RenderChapter, Vec<u32>) {
    let dir = tempfile::tempdir().expect("a folder");
    let path = dir.path().join("structure.epub");
    std::fs::write(&path, ryn_fixtures::structure::epub()).expect("the book");
    let doc = ryn_reader::ReaderDoc::open(&path, &dir.path().join("images")).expect("the doc");
    let mut chapter = doc.chapter(index).expect("the chapter");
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
    // The images of the chapter stay in this folder, so the test keeps it.
    std::mem::forget(dir);
    (chapter, offsets)
}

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
    let (view, vcx) = open_reader_a11y(&mut cx, middlemarch(), book, chapter, 1280., 800.);
    lay_out_or_stop(&view, vcx);
    update_reader(&view, vcx, |r, _, _| {
        r.model.place.a11y_caret = Some((0, day))
    });
    let serial = read_reader(&view, vcx, |r| r.model.said.serial);
    update_reader(&view, vcx, |r, _, cx| r.reach(0, time, false, cx));
    assert_eq!(read_reader(&view, vcx, |r| r.model.said.serial), serial);
    update_reader(&view, vcx, |r, _, cx| r.reach(0, monday + 1, true, cx));
    let statuses = live_statuses(vcx);
    assert!(
        statuses.iter().any(|s| s == "Row 2, column 1, Day"),
        "{statuses:?}"
    );
    let serial = read_reader(&view, vcx, |r| r.model.said.serial);
    update_reader(&view, vcx, |r, _, cx| r.reach(0, monday + 2, true, cx));
    assert_eq!(read_reader(&view, vcx, |r| r.model.said.serial), serial);
}

#[test]
fn the_document_of_the_view_scroll_is_the_chapter_that_shows() {
    let mut cx = TestAppContext::single();
    let chapter = chapter(PROSE, 20, vec![]);
    let mut book = reader_book("Middlemarch", &chapter, 0);
    book.chapters = vec!["c0.xhtml".into(), "c1.xhtml".into()];
    book.chapter_lengths = vec![chapter.length; 2];
    let mut fake = middlemarch();
    fake.reader_settings = scroll_settings();
    let (view, vcx) = open_reader_a11y(&mut cx, fake, book, chapter, WIDTH, HEIGHT);
    rest(vcx);
    update_reader(&view, vcx, |r, _, cx| r.go_to(1, 0, cx));
    rest(vcx);
    let mut first_lines = Vec::new();
    for further in [0., 150.] {
        swipe(vcx, -further);
        rest(vcx);
        let place = read_reader(&view, vcx, |r| r.model.place.spread);
        assert_eq!((place.chapter, place.page), (1, 0));
        let caret = document_caret(vcx).expect("a caret").focus.node;
        let nodes = tree(vcx);
        let document = vcx
            .update(|window, _| window.a11y_focus())
            .expect("the document");
        let runs = placed_runs_under(&nodes, document);
        let line = runs.iter().position(|(id, _, _)| *id == caret);
        let line = line.expect("the line of the caret");
        first_lines.push(line);
    }
    assert_eq!(first_lines[0], 0, "the caret is on the first line");
    assert!(first_lines[1] > 0, "{first_lines:?}");
}

#[test]
fn a_read_through_a_book_of_pictures_keeps_only_the_pictures_near_the_page() {
    let mut cx = TestAppContext::single();
    let dir = tempfile::tempdir().expect("a folder");
    let mut chapter = chapter("Plates.", 1, vec![]);
    for n in 0..36u8 {
        let path = dir.path().join(format!("{n}.png"));
        image::RgbaImage::from_pixel(10, 16, image::Rgba([n, 80, 120, 255]))
            .save(&path)
            .expect("a picture");
        chapter.blocks.push(RenderBlock::Image(ImageBlock {
            path,
            width: Some(1000),
            height: Some(1600),
            offset: 8,
            ..ImageBlock::default()
        }));
    }
    let book = reader_book("Plates", &chapter, 0);
    let mut fake = middlemarch();
    fake.reader_settings.page_turn = PageTurn::None;
    let (view, vcx) = open_reader(&mut cx, fake, book, chapter, 700., 440.);
    rest(vcx);
    let mut most = 0;
    for _ in 0..36 {
        update_reader(&view, vcx, |r, _, cx| r.next_page(cx));
        vcx.simulate_next_frame();
        settle(vcx);
        let kept = view.read_with(vcx, |v, cx| {
            v.reader
                .as_ref()
                .expect("a reader")
                .read(cx)
                .kept_images(cx)
        });
        most = most.max(kept);
    }
    let last = read_reader(&view, vcx, |r| r.model.place.spread.page);
    assert_eq!(last, 36, "the last picture shows");
    assert!((1..=26).contains(&most), "{most} pictures in memory");
}
