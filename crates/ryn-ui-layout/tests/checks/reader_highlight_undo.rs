//! The delete of a highlight in the reader (`ReaderHighlightDeleted.dc.html`): the toast of
//! the reader says it with the words of the Notebook, and its Undo brings the highlight back.

use std::collections::HashSet;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use crate::common;

use common::*;
use gpui::accesskit::Role;
use gpui::{Entity, TestAppContext, VisualTestContext};
use ryn_api::*;
use ryn_ui::LibraryWindow;
use ryn_ui::reader::MenuItem;
use ryn_ui::reader::source::Notice;
use ryn_ui::shared::{Change, publish};
use ryn_view::book::{BookTarget, UndoDelete};
use ryn_view::reader::source::UndoHighlight;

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
        r.model.doc.notices.shown().map(|n| n.text.clone())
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

/// The toast of the window, if it shows: its words, and if it is an error. It has Undo.
fn window_toast(
    view: &Entity<LibraryWindow>,
    vcx: &mut VisualTestContext,
) -> Option<(String, bool)> {
    let toast = view.read_with(vcx, |v, _| {
        let notices = &v.state.notices;
        Some((notices.message.clone()?, notices.is_error))
    });
    assert_eq!(toast.is_some(), undo_shows(vcx), "{toast:?}");
    toast
}

const OFFLINE: &str = "The other computer is offline.";

/// The user presses Undo and closes the book before the reply. The Undo then fails: the window
/// says why and keeps Undo until the user takes it (`docs/process.md`, "The data of the user").
#[test]
fn an_undo_that_fails_after_the_book_closed_shows_in_the_window() {
    let mut cx = TestAppContext::single();
    let backend = annotated_middlemarch(vec![noted()]);
    let (details, fails) = (backend.details.clone(), backend.restore_fails.clone());
    let (view, vcx) = open_highlighted(&mut cx, backend);
    open_bar(&view, vcx);
    update_reader(&view, vcx, |r, _, cx| r.delete_highlight(cx));
    *fails.lock().unwrap() = true;
    update_reader(&view, vcx, |r, _, cx| {
        r.undo_delete(cx);
        r.close_book(cx);
    });
    assert!(view.read_with(vcx, |v, _| v.reader.is_none()));
    vcx.executor().advance_clock(Duration::from_secs(20));
    settle(vcx);
    assert!(stored(&details).is_empty());
    assert_eq!(window_toast(&view, vcx), Some((OFFLINE.to_owned(), true)));

    *fails.lock().unwrap() = false;
    click_on(vcx, "undo-delete");
    assert_eq!(stored(&details), vec![noted()], "the same highlight");
    assert_eq!(window_toast(&view, vcx), None);
}

/// The book closes while the toast of a failed Undo shows: the window keeps the error and the
/// Undo, and they do not go by themselves.
#[test]
fn a_failed_undo_goes_with_its_error_to_the_window() {
    let mut cx = TestAppContext::single();
    let backend = annotated_middlemarch(vec![noted()]);
    let (details, fails) = (backend.details.clone(), backend.restore_fails.clone());
    let (view, vcx) = open_highlighted(&mut cx, backend);
    open_bar(&view, vcx);
    update_reader(&view, vcx, |r, _, cx| r.delete_highlight(cx));
    *fails.lock().unwrap() = true;
    click_on(vcx, "undo-delete");
    update_reader_and_close(&view, vcx);
    vcx.executor().advance_clock(Duration::from_secs(20));
    settle(vcx);
    assert_eq!(window_toast(&view, vcx), Some((OFFLINE.to_owned(), true)));
    *fails.lock().unwrap() = false;
    click_on(vcx, "undo-delete");
    assert_eq!(stored(&details), vec![noted()]);
}

/// The user deletes a highlight while the Undo of another one runs, and that Undo then fails:
/// Undo brings back both highlights, in the reader and after the book closed. The reply of the
/// delete and the reply of the Undo come in each order.
#[test]
fn a_failed_undo_keeps_the_undo_of_a_newer_delete_in_the_reader() {
    let highlights = || vec![anchored("gulls", 40, 60, HighlightColor::Yellow), noted()];
    for close in [false, true] {
        // The executor of the test chooses the order of the replies. True: the Undo failed
        // after the delete, so its error is the toast that shows.
        let mut orders = HashSet::new();
        for round in 0..8 {
            let mut cx = TestAppContext::single();
            let at = format!("closed: {close}, round {round}");
            let backend = annotated_middlemarch(highlights());
            let (details, fails) = (backend.details.clone(), backend.restore_fails.clone());
            let (view, vcx) = open_highlighted(&mut cx, backend);
            let placed = drawn(&view, vcx);
            assert_eq!(placed.len(), 2, "{at}");
            let delete =
                |r: &mut ryn_ui::reader::ReaderView,
                 index: usize,
                 cx: &mut gpui::Context<ryn_ui::reader::ReaderView>| {
                    r.open_highlight(&placed[index], cx);
                    r.delete_highlight(cx);
                };
            // Each round takes another number of steps before, for another order.
            for _ in 0..round {
                update_reader(&view, vcx, |r, _, cx| delete(r, 0, cx));
                update_reader(&view, vcx, |r, _, cx| r.undo_delete(cx));
            }
            update_reader(&view, vcx, |r, _, cx| delete(r, 0, cx));
            *fails.lock().unwrap() = true;
            update_reader(&view, vcx, |r, _, cx| {
                r.undo_delete(cx);
                delete(r, 1, cx);
            });
            assert!(stored(&details).is_empty(), "{at}");
            let failed_last = toast(&view, vcx).as_deref() == Some(OFFLINE);
            orders.insert(failed_last);
            if failed_last {
                // The toast of the error stays, and the newer Undo waits as long.
                vcx.executor().advance_clock(Duration::from_secs(20));
                settle(vcx);
            }
            if close {
                update_reader_and_close(&view, vcx);
            }

            *fails.lock().unwrap() = false;
            for undo in 1..=2 {
                assert!(undo_shows(vcx), "{at}: Undo {undo} of 2 shows");
                click_on(vcx, "undo-delete");
            }
            let mut ids: Vec<_> = stored(&details).into_iter().map(|a| a.id).collect();
            ids.sort();
            assert_eq!(ids, ["gulls", "tea"], "{at}");
            assert!(!undo_shows(vcx), "{at}: no Undo is left");
        }
        assert_eq!(
            orders.len(),
            2,
            "closed: {close}: the replies came in each order"
        );
    }
}

/// An error of another step covers the toast of a delete: its Undo shows again after the error,
/// for the time of a message.
#[test]
fn an_error_over_the_message_does_not_end_the_undo() {
    let mut cx = TestAppContext::single();
    let (view, vcx, details) = open_with(&mut cx, vec![noted()]);
    open_bar(&view, vcx);
    update_reader(&view, vcx, |r, _, cx| r.delete_highlight(cx));
    update_reader(&view, vcx, |r, _, cx| {
        r.show_notice(Notice::failure("No voice."), cx)
    });
    vcx.executor().advance_clock(Duration::from_secs(20));
    settle(vcx);
    assert_eq!(toast(&view, vcx).as_deref(), Some("No voice."));
    click_on(vcx, "reader-toast-dismiss");
    assert_eq!(
        toast(&view, vcx).as_deref(),
        Some("Highlight and its note deleted.")
    );
    click_on(vcx, "undo-delete");
    assert_eq!(stored(&details), vec![noted()]);

    open_bar(&view, vcx);
    update_reader(&view, vcx, |r, _, cx| r.delete_highlight(cx));
    update_reader(&view, vcx, |r, _, cx| {
        r.show_notice(Notice::failure("No voice."), cx)
    });
    // Not a click: the pointer on the toast would keep the next toast.
    vcx.simulate_mouse_move(
        gpui::point(gpui::px(20.), gpui::px(400.)),
        None,
        gpui::Modifiers::none(),
    );
    assert!(key_to(vcx, "tab", "Dismiss", 12), "{:?}", focused(vcx));
    press(vcx, "enter");
    assert!(undo_shows(vcx));
    press(vcx, "shift-tab");
    press(vcx, "shift-tab");
    vcx.executor().advance_clock(Duration::from_secs(6));
    settle(vcx);
    assert_eq!(toast(&view, vcx), None);
}

/// The end of an Undo of the reader that closed before. It brings back [`noted`].
fn undo_ended(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext, error: Option<&str>) {
    let library = view.read_with(vcx, |v, _| v.state.library.current.clone());
    let undo = Box::new(UndoHighlight {
        delete: UndoDelete {
            target: BookTarget {
                library: library.expect("a library"),
                book: BookId(1),
            },
            annotation: noted(),
        },
        chapter: 0,
    });
    let error = error.map(str::to_owned);
    vcx.update(|_, cx| publish(Change::HighlightUndone { undo, error }, cx));
    settle(vcx);
}

/// The Undo of a closed book ends while a book is open again: the reader that shows offers the
/// failed Undo, and shows the highlight that came back.
#[test]
fn the_end_of_an_undo_of_a_closed_book_shows_in_the_open_reader() {
    let mut cx = TestAppContext::single();
    let (view, vcx, details) = open_with(&mut cx, vec![noted()]);
    let before = drawn(&view, vcx);
    open_bar(&view, vcx);
    update_reader(&view, vcx, |r, _, cx| r.delete_highlight(cx));
    update_reader(&view, vcx, |r, _, cx| {
        r.show_notice(Notice::info("Added."), cx)
    });
    assert!(!undo_shows(vcx), "a later message ends the Undo");

    undo_ended(&view, vcx, Some(OFFLINE));
    assert_eq!(toast(&view, vcx).as_deref(), Some(OFFLINE));
    click_on(vcx, "undo-delete");
    assert_eq!(stored(&details), vec![noted()]);
    assert_eq!(drawn(&view, vcx), before);
    assert_eq!(toast(&view, vcx), None);
}

/// A comic is open when the Undo of a closed book fails: its toast says why, and the window
/// offers the Undo when the comic closes.
#[test]
fn a_failed_undo_of_a_closed_book_waits_behind_a_comic() {
    let mut cx = TestAppContext::single();
    let mut backend = annotated_middlemarch(vec![]);
    backend.details.lock().unwrap()[0].row.formats = vec![Format::Cbz];
    backend.comic = Some(ComicBook {
        book: BookId(1),
        title: "The Lantern Keeper #1".into(),
        pages: vec![ComicPage {
            name: "p01.jpg".into(),
            width: 1000,
            height: 1500,
            spread: false,
        }],
        direction: ReadingDirection::LeftToRight,
        position: None,
        series: None,
        bookmarks: Vec::new(),
    });
    let details = backend.details.clone();
    let (view, vcx) = open(&mut cx, backend, Appearance::default(), 1280., 800.);
    vcx.update(|window, _| window.set_a11y_forced(true));
    update(&view, vcx, |v, _, cx| v.select_book(BookId(1), cx));
    update(&view, vcx, |v, w, cx| v.open_reader(w, cx));
    let comic = view.read_with(vcx, |v, _| v.comic.clone().expect("the comic is open"));

    undo_ended(&view, vcx, Some(OFFLINE));
    let said = comic.read_with(vcx, |c, _| c.state.notice.clone());
    assert_eq!(said, Some(Notice::failure(OFFLINE)));
    comic.update_in(vcx, |comic, _, cx| comic.close(cx));
    settle(vcx);
    assert_eq!(window_toast(&view, vcx), Some((OFFLINE.to_owned(), true)));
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
