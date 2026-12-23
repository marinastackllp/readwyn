//! The delete of a highlight in the reader (`ReaderHighlightDeleted.dc.html`): the toast of
//! the reader says it with the words of the Notebook, and its Undo brings the highlight back.

use std::sync::{Arc, Mutex};
use std::time::Duration;

use crate::common;

use common::*;
use gpui::accesskit::Role;
use gpui::{Entity, TestAppContext, VisualTestContext};
use ryn_api::*;
use ryn_ui::LibraryWindow;
use ryn_ui::reader::MenuItem;

/// The highlight over "discouragement" of the first line, with a note and its dates.
fn noted() -> Annotation {
    let mut annotation = anchored("tea", 5, 19, HighlightColor::Pink);
    annotation.note = Some("Ask about the tea".into());
    annotation.created = Some(Timestamp(1_780_000_000_000));
    annotation.modified = Some(Timestamp(1_790_000_000_000));
    annotation
}

/// The same highlight without a note.
fn plain() -> Annotation {
    Annotation {
        note: None,
        ..noted()
    }
}

type Details = Arc<Mutex<Vec<BookDetail>>>;

/// Middlemarch in the reader with `annotations`, and the books of its library.
fn open_with(
    cx: &mut TestAppContext,
    annotations: Vec<Annotation>,
) -> (Entity<LibraryWindow>, &mut VisualTestContext, Details) {
    let backend = annotated_middlemarch(annotations);
    let details = backend.details.clone();
    let (view, vcx) = open_highlighted(cx, backend);
    (view, vcx, details)
}

fn stored(details: &Details) -> Vec<Annotation> {
    details.lock().unwrap()[0].annotations.clone()
}

/// The highlights that the page draws.
fn drawn(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext) -> Vec<PlacedHighlight> {
    read_reader(view, vcx, |r| r.model.pages.chapters[&0].highlights.clone())
}

fn open_bar(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext) {
    let highlight = drawn(view, vcx)[0].clone();
    update_reader(view, vcx, |r, _, cx| r.open_highlight(&highlight, cx));
}

/// The words of the toast of the reader, if it shows. The tree has its button "Dismiss".
fn toast(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext) -> Option<String> {
    let text = read_reader(view, vcx, |r| {
        r.model.doc.notice.as_ref().map(|n| n.text.clone())
    });
    let drawn = find_node(vcx, Role::Button, "Dismiss").is_some();
    assert_eq!(text.is_some(), drawn);
    text
}

fn undo_shows(vcx: &mut VisualTestContext) -> bool {
    find_node(vcx, Role::Button, "Undo").is_some()
}

/// The bin of the bar: the toast has the words of the Notebook and its Undo, a screen reader
/// hears it, and Undo brings back the same highlight, with its note, its colour, its place,
/// and its dates.
#[test]
fn the_bin_of_the_bar_offers_the_undo_of_the_notebook() {
    let mut cx = TestAppContext::single();
    let (view, vcx, details) = open_with(&mut cx, vec![noted()]);
    let before = drawn(&view, vcx);
    open_bar(&view, vcx);
    click_on(vcx, "delete-highlight");
    assert!(stored(&details).is_empty());
    assert!(drawn(&view, vcx).is_empty(), "the mark goes from the page");
    assert_eq!(
        toast(&view, vcx).as_deref(),
        Some("Highlight and its note deleted.")
    );
    assert!(
        live_statuses(vcx).contains(&"Highlight and its note deleted.".to_owned()),
        "{:?}",
        live_statuses(vcx)
    );
    click_on(vcx, "undo-delete");
    assert_eq!(stored(&details), vec![noted()], "the same highlight");
    assert_eq!(drawn(&view, vcx), before, "at the same place on the page");
    assert_eq!(toast(&view, vcx), None, "the message goes");
}

/// Each other way to delete a highlight of the reader has the message and the Undo: the item
/// of the menu, and each end of the first note of "Add note" without a save.
#[test]
fn each_way_to_delete_offers_the_undo() {
    type Way = fn(
        &mut ryn_ui::reader::ReaderView,
        &mut gpui::Window,
        &mut gpui::Context<ryn_ui::reader::ReaderView>,
    );
    let ways: [(&str, Way); 3] = [
        ("Cancel of the first note", |r, _, cx| r.cancel_note(cx)),
        ("Escape in the first note", |r, _, cx| r.close(cx)),
        ("A press beside the empty first note", |r, window, cx| {
            r.secondary_down(gpui::point(gpui::px(1.), gpui::px(1.)), window, cx)
        }),
    ];
    for (way, end) in ways {
        let mut cx = TestAppContext::single();
        let (view, vcx, _) = open_with(&mut cx, vec![]);
        update_reader(&view, vcx, |r, window, cx| {
            r.select(5..19, cx);
            r.edit_note(window, cx);
        });
        assert_eq!(drawn(&view, vcx).len(), 1, "{way}: Add note highlights");
        update_reader(&view, vcx, end);
        assert!(drawn(&view, vcx).is_empty(), "{way}");
        assert_eq!(
            toast(&view, vcx).as_deref(),
            Some("Highlight deleted."),
            "{way}"
        );
        click_on(vcx, "undo-delete");
        assert_eq!(drawn(&view, vcx).len(), 1, "{way}: Undo");
    }

    let mut cx = TestAppContext::single();
    let (view, vcx, details) = open_with(&mut cx, vec![plain()]);
    update_reader(&view, vcx, |r, _, cx| {
        r.model.place.a11y_caret = Some((0, 5));
        cx.notify();
    });
    press(vcx, "shift-f10");
    update_reader(&view, vcx, |r, window, cx| {
        r.choose_menu_item(MenuItem::DeleteHighlight, window, cx)
    });
    assert!(stored(&details).is_empty());
    assert_eq!(toast(&view, vcx).as_deref(), Some("Highlight deleted."));
    assert!(undo_shows(vcx), "the menu");
    click_on(vcx, "undo-delete");
    assert_eq!(stored(&details), vec![plain()]);
}

/// Tab reaches Undo, and Return presses it. The page then has the focus.
#[test]
fn the_keyboard_reaches_undo() {
    let mut cx = TestAppContext::single();
    let (view, vcx, details) = open_with(&mut cx, vec![plain()]);
    open_bar(&view, vcx);
    update_reader(&view, vcx, |r, _, cx| r.delete_highlight(cx));
    assert!(key_to(vcx, "tab", "Undo", 12), "{:?}", focused(vcx));
    press(vcx, "enter");
    assert_eq!(stored(&details), vec![plain()]);
    assert!(
        focused(vcx).is_some_and(|(role, _)| role == Role::Document),
        "{:?}",
        focused(vcx)
    );
}

/// The message goes after 5 seconds, as in the Notebook, but not while the pointer is on it
/// or the focus is in it.
#[test]
fn the_message_goes_by_itself_but_not_under_the_pointer() {
    let mut cx = TestAppContext::single();
    let (view, vcx, _) = open_with(&mut cx, vec![plain()]);
    open_bar(&view, vcx);
    update_reader(&view, vcx, |r, _, cx| r.delete_highlight(cx));
    let at = bounds(vcx, "reader-toast").center();
    vcx.simulate_mouse_move(at, None, gpui::Modifiers::none());
    settle(vcx);
    vcx.executor().advance_clock(Duration::from_secs(6));
    settle(vcx);
    assert!(toast(&view, vcx).is_some(), "under the pointer it stays");
    vcx.simulate_mouse_move(
        gpui::point(gpui::px(20.), gpui::px(400.)),
        None,
        gpui::Modifiers::none(),
    );
    assert!(key_to(vcx, "tab", "Undo", 12), "{:?}", focused(vcx));
    vcx.executor().advance_clock(Duration::from_secs(6));
    settle(vcx);
    assert!(toast(&view, vcx).is_some(), "with the focus it stays");
    press(vcx, "shift-tab");
    press(vcx, "shift-tab");
    vcx.executor().advance_clock(Duration::from_secs(6));
    settle(vcx);
    assert_eq!(toast(&view, vcx), None);
}

/// An Undo that fails says why and keeps Undo: "try again" works. It waits for the user.
#[test]
fn an_undo_that_fails_stays_in_the_message() {
    let mut cx = TestAppContext::single();
    let backend = annotated_middlemarch(vec![noted()]);
    let (details, fails) = (backend.details.clone(), backend.restore_fails.clone());
    let (view, vcx) = open_highlighted(&mut cx, backend);
    open_bar(&view, vcx);
    update_reader(&view, vcx, |r, _, cx| r.delete_highlight(cx));
    *fails.lock().unwrap() = true;
    click_on(vcx, "undo-delete");
    vcx.executor().advance_clock(Duration::from_secs(20));
    settle(vcx);
    assert_eq!(
        toast(&view, vcx).as_deref(),
        Some("The other computer is offline.")
    );
    *fails.lock().unwrap() = false;
    click_on(vcx, "undo-delete");
    assert_eq!(stored(&details), vec![noted()]);
    assert_eq!(toast(&view, vcx), None);
}

/// The book closes while the message shows: the window shows it, with its Undo.
#[test]
fn the_undo_goes_with_the_reader_to_the_window() {
    let mut cx = TestAppContext::single();
    let (view, vcx, details) = open_with(&mut cx, vec![noted()]);
    open_bar(&view, vcx);
    update_reader(&view, vcx, |r, _, cx| r.delete_highlight(cx));
    update_reader_and_close(&view, vcx);
    assert!(vcx.debug_bounds("toast").is_some());
    click_on(vcx, "undo-delete");
    assert_eq!(stored(&details), vec![noted()]);
}

fn update_reader_and_close(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext) {
    update_reader(view, vcx, |r, _, cx| r.close_book(cx));
    assert!(view.read_with(vcx, |v, _| v.reader.is_none()));
}

/// The docked panel, its count, and the page agree after a delete and after its Undo.
#[test]
fn the_panel_its_count_and_the_page_agree() {
    let mut cx = TestAppContext::single();
    let (view, vcx, _) = open_with(
        &mut cx,
        vec![
            noted(),
            anchored("gulls", 12000, 12040, HighlightColor::Pink),
        ],
    );
    update_reader(&view, vcx, |r, _, cx| r.toggle_highlights(cx));
    let count = |view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext| {
        let rows = read_reader(view, vcx, |r| r.highlight_rows().len());
        let tab = find_node(vcx, Role::Tab, "Highlights").expect("the tab");
        (rows, drawn(view, vcx).len(), tab.label().map(str::to_owned))
    };
    let before = count(&view, vcx);
    assert_eq!((before.0, before.1), (2, 2));
    open_bar(&view, vcx);
    click_on(vcx, "delete-highlight");
    let after = count(&view, vcx);
    assert_eq!((after.0, after.1), (1, 1));
    click_on(vcx, "undo-delete");
    assert_eq!(count(&view, vcx), before);
}
