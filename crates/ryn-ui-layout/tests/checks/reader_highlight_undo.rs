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
use ryn_view::reader::source::{DeletedHighlight, UndoHighlight};
use ryn_view::state::BookTab;

fn noted() -> Annotation {
    let mut annotation = anchored("tea", 5, 19, HighlightColor::Pink);
    annotation.note = Some("Ask about the tea".into());
    annotation.created = Some(Timestamp(1_780_000_000_000));
    annotation.modified = Some(Timestamp(1_790_000_000_000));
    annotation
}

fn plain() -> Annotation {
    Annotation {
        note: None,
        ..noted()
    }
}

type Details = Arc<Mutex<Vec<BookDetail>>>;

fn open_with(
    cx: &mut TestAppContext,
    annotations: Vec<Annotation>,
) -> (Entity<LibraryWindow>, &mut VisualTestContext, Details) {
    let backend = annotated_middlemarch(annotations);
    let details = backend.details.clone();
    let (view, vcx) = open_short_highlighted(cx, backend);
    (view, vcx, details)
}

fn stored(details: &Details) -> Vec<Annotation> {
    details.lock().unwrap()[0].annotations.clone()
}

fn drawn(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext) -> Vec<PlacedHighlight> {
    read_reader(view, vcx, |r| r.model.pages.chapters[&0].highlights.clone())
}

fn open_bar(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext) {
    let highlight = drawn(view, vcx)[0].clone();
    update_reader(view, vcx, |r, _, cx| r.open_highlight(&highlight, cx));
}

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
    let mut cx = TestAppContext::single();
    let (view, vcx, details) = open_with(&mut cx, vec![]);
    for (count, (way, end)) in ways.into_iter().enumerate() {
        let start = 5 + 40 * count as u32;
        update_reader(&view, vcx, |r, window, cx| {
            r.select(start..start + 14, cx);
            r.edit_note(window, cx);
        });
        let marks = drawn(&view, vcx).len();
        assert_eq!(marks, count + 1, "{way}: Add note highlights");
        update_reader(&view, vcx, end);
        assert_eq!(drawn(&view, vcx).len(), count, "{way}");
        assert_eq!(
            toast(&view, vcx).as_deref(),
            Some("Highlight deleted."),
            "{way}"
        );
        click_on(vcx, "undo-delete");
        assert_eq!(drawn(&view, vcx).len(), count + 1, "{way}: Undo");
    }

    let before = stored(&details);
    update_reader(&view, vcx, |r, _, cx| {
        r.model.place.a11y_caret = Some((0, 5));
        cx.notify();
    });
    press(vcx, "shift-f10");
    update_reader(&view, vcx, |r, window, cx| {
        r.choose_menu_item(MenuItem::DeleteHighlight, window, cx)
    });
    assert_eq!(stored(&details), before[1..], "the menu");
    assert_eq!(toast(&view, vcx).as_deref(), Some("Highlight deleted."));
    click_on(vcx, "undo-delete");
    assert_eq!(stored(&details).last(), before.first(), "the menu: Undo");
}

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

#[test]
fn space_presses_the_buttons_of_the_message() {
    let mut cx = TestAppContext::single();
    let (view, vcx, details) = open_with(&mut cx, vec![plain()]);
    let spread = read_reader(&view, vcx, |r| r.model.place.spread);
    open_bar(&view, vcx);
    update_reader(&view, vcx, |r, _, cx| r.delete_highlight(cx));
    assert!(key_to(vcx, "tab", "Undo", 12), "{:?}", focused(vcx));
    press(vcx, "space");
    assert_eq!(stored(&details), vec![plain()], "Undo");
    update_reader(&view, vcx, |r, _, cx| {
        r.show_notice(Notice::failure(OFFLINE.to_owned()), cx)
    });
    assert!(key_to(vcx, "tab", "Dismiss", 12), "{:?}", focused(vcx));
    press(vcx, "space");
    assert_eq!(toast(&view, vcx), None, "Dismiss");
    assert_eq!(read_reader(&view, vcx, |r| r.model.place.spread), spread);
}

#[test]
fn escape_on_a_button_of_the_message_goes_back_to_the_page() {
    let mut cx = TestAppContext::single();
    let (view, vcx, _) = open_with(&mut cx, vec![plain()]);
    open_bar(&view, vcx);
    update_reader(&view, vcx, |r, _, cx| r.delete_highlight(cx));
    assert!(key_to(vcx, "tab", "Undo", 12), "{:?}", focused(vcx));
    press(vcx, "escape");
    assert!(view.read_with(vcx, |v, _| v.reader.is_some()));
    assert_eq!(focused(vcx).map(|(role, _)| role), Some(Role::Document));
}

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

#[test]
fn an_undo_that_fails_stays_in_the_message() {
    let mut cx = TestAppContext::single();
    let backend = annotated_middlemarch(vec![noted()]);
    let (details, fails) = (backend.details.clone(), backend.restore_fails.clone());
    let (view, vcx) = open_short_highlighted(&mut cx, backend);
    open_bar(&view, vcx);
    update_reader(&view, vcx, |r, _, cx| r.delete_highlight(cx));
    *fails.lock().unwrap() = true;
    click_on(vcx, "undo-delete");
    vcx.executor().advance_clock(Duration::from_secs(20));
    settle(vcx);
    assert_eq!(
        toast(&view, vcx).as_deref(),
        Some("The highlight was not restored. The other computer is offline.")
    );
    *fails.lock().unwrap() = false;
    click_on(vcx, "undo-delete");
    assert_eq!(stored(&details), vec![noted()]);
    assert_eq!(toast(&view, vcx), None);
}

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

const OFFLINE: &str = "The highlight was not restored. The other computer is offline.";

#[test]
fn an_undo_that_fails_after_the_book_closed_shows_in_the_window() {
    let mut cx = TestAppContext::single();
    let backend = annotated_middlemarch(vec![noted()]);
    let (details, fails) = (backend.details.clone(), backend.restore_fails.clone());
    let (view, vcx) = open_short_highlighted(&mut cx, backend);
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

#[test]
fn a_failed_undo_goes_with_its_error_to_the_window() {
    let mut cx = TestAppContext::single();
    let backend = annotated_middlemarch(vec![noted()]);
    let (details, fails) = (backend.details.clone(), backend.restore_fails.clone());
    let (view, vcx) = open_short_highlighted(&mut cx, backend);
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

fn assert_a_failed_undo_keeps_a_newer_undo(close: bool, failed_last: bool) {
    let mut cx = TestAppContext::single();
    let at = format!("closed: {close}, the failure came last: {failed_last}");
    let highlights = vec![anchored("gulls", 40, 60, HighlightColor::Yellow), noted()];
    let backend = annotated_middlemarch(highlights);
    let (details, fails) = (backend.details.clone(), backend.restore_fails.clone());
    let slow = if failed_last {
        backend.slow_restore.clone()
    } else {
        backend.slow_delete.clone()
    };
    let (view, vcx) = open_short_highlighted(&mut cx, backend);
    let placed = drawn(&view, vcx);
    assert_eq!(placed.len(), 2, "{at}");
    let delete = |r: &mut ryn_ui::reader::ReaderView,
                  index: usize,
                  cx: &mut gpui::Context<ryn_ui::reader::ReaderView>| {
        r.open_highlight(&placed[index], cx);
        r.delete_highlight(cx);
    };
    update_reader(&view, vcx, |r, _, cx| delete(r, 0, cx));
    *fails.lock().unwrap() = true;
    *slow.lock().unwrap() = Some(vcx.executor());
    update_reader(&view, vcx, |r, _, cx| {
        r.undo_delete(cx);
        delete(r, 1, cx);
    });
    assert!(stored(&details).is_empty(), "{at}");
    let first = if failed_last {
        OFFLINE
    } else {
        "Highlight and its note deleted."
    };
    assert_eq!(toast(&view, vcx).as_deref(), Some(first), "{at}");
    if failed_last {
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

#[test]
fn a_failed_undo_keeps_the_undo_of_a_newer_delete_in_the_reader() {
    assert_a_failed_undo_keeps_a_newer_undo(false, true);
}

#[test]
fn a_failed_undo_keeps_the_undo_of_a_newer_delete_after_the_close() {
    assert_a_failed_undo_keeps_a_newer_undo(true, false);
}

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

fn delete_and_close_before_the_reply(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext) {
    open_bar(view, vcx);
    update_reader(view, vcx, |r, _, cx| {
        r.delete_highlight(cx);
        r.close_book(cx);
    });
    assert!(view.read_with(vcx, |v, _| v.reader.is_none()));
}

#[test]
fn a_delete_whose_reply_comes_after_the_book_closed_offers_the_undo_in_the_window() {
    let mut cx = TestAppContext::single();
    let (view, vcx, details) = open_with(&mut cx, vec![noted()]);
    delete_and_close_before_the_reply(&view, vcx);
    assert!(stored(&details).is_empty());
    assert_eq!(
        window_toast(&view, vcx),
        Some(("Highlight and its note deleted.".to_owned(), false))
    );
    click_on(vcx, "undo-delete");
    assert_eq!(stored(&details), vec![noted()], "the same highlight");
    assert_eq!(window_toast(&view, vcx), None);
}

#[test]
fn a_delete_whose_reply_comes_after_the_book_closed_leaves_the_highlights_tab() {
    let mut cx = TestAppContext::single();
    let backend = annotated_middlemarch(vec![noted()]);
    let slow = backend.slow_delete.clone();
    let (view, vcx) = open_short_highlighted(&mut cx, backend);
    update(&view, vcx, |v, window, cx| {
        v.set_book_tab(BookTab::Highlights, window, cx)
    });
    let listed = |vcx: &mut VisualTestContext| {
        view.read_with(vcx, |v, _| v.state.book.dialog_annotation(0).cloned())
    };
    assert_eq!(listed(vcx), Some(noted()));
    *slow.lock().unwrap() = Some(vcx.executor());
    delete_and_close_before_the_reply(&view, vcx);
    assert_eq!(listed(vcx), None);
    click_on(vcx, "undo-delete");
    assert_eq!(listed(vcx), Some(noted()));
}

#[test]
fn a_delete_that_fails_says_so_in_the_book_and_after_the_book_closed_in_the_window() {
    let mut cx = TestAppContext::single();
    let backend = annotated_middlemarch(vec![noted()]);
    let (details, fails) = (backend.details.clone(), backend.delete_fails.clone());
    let (view, vcx) = open_short_highlighted(&mut cx, backend);
    *fails.lock().unwrap() = true;
    let not_deleted = "The highlight was not deleted. The other computer is offline.";
    open_bar(&view, vcx);
    update_reader(&view, vcx, |r, _, cx| r.delete_highlight(cx));
    assert_eq!(toast(&view, vcx).as_deref(), Some(not_deleted));
    delete_and_close_before_the_reply(&view, vcx);
    vcx.executor().advance_clock(Duration::from_secs(20));
    settle(vcx);
    let shown = view.read_with(vcx, |v, _| {
        (v.state.notices.message.clone(), v.state.notices.is_error)
    });
    assert_eq!(shown, (Some(not_deleted.to_owned()), true));
    assert!(!undo_shows(vcx), "nothing is deleted");
    assert_eq!(stored(&details), vec![noted()]);
}

#[test]
fn a_delete_whose_reply_comes_after_the_book_opened_again_shows_in_the_reader() {
    let mut cx = TestAppContext::single();
    let backend = annotated_middlemarch(vec![noted()]);
    let (details, slow) = (backend.details.clone(), backend.slow_delete.clone());
    let (view, vcx) = open_short_highlighted(&mut cx, backend);
    let before = drawn(&view, vcx);
    open_bar(&view, vcx);
    *slow.lock().unwrap() = Some(vcx.executor());
    let reader = view.read_with(vcx, |v, _| v.reader.clone().expect("the reader is open"));
    reader.update(vcx, |r, cx| {
        r.delete_highlight(cx);
        r.close_book(cx);
    });
    drop(reader);
    assert!(view.read_with(vcx, |v, _| v.reader.is_none()));
    update(&view, vcx, |v, window, cx| v.open_reader(window, cx));
    assert!(stored(&details).is_empty());
    assert!(drawn(&view, vcx).is_empty(), "the mark goes from the page");
    assert_eq!(
        toast(&view, vcx).as_deref(),
        Some("Highlight and its note deleted.")
    );
    click_on(vcx, "undo-delete");
    assert_eq!(stored(&details), vec![noted()]);
    assert_eq!(drawn(&view, vcx), before);
}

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

fn open_comic(cx: &mut TestAppContext) -> (Entity<LibraryWindow>, &mut VisualTestContext, Details) {
    let mut backend = annotated_middlemarch(vec![]);
    backend.details.lock().unwrap()[0].row.formats = vec![Format::Cbz];
    backend.comic = Some(one_page_comic());
    let details = backend.details.clone();
    let (view, vcx) = open_a11y(cx, backend, Appearance::default(), 1280., 800.);
    update(&view, vcx, |v, w, cx| {
        v.select_book(BookId(1), cx);
        v.open_reader(w, cx);
    });
    (view, vcx, details)
}

#[test]
fn the_undo_of_a_delete_of_a_closed_book_waits_behind_a_comic() {
    let mut cx = TestAppContext::single();
    let (view, vcx, details) = open_comic(&mut cx);
    let comic = view.read_with(vcx, |v, _| v.comic.clone().expect("the comic is open"));
    let library = view.read_with(vcx, |v, _| v.state.library.current.clone());
    let target = BookTarget {
        library: library.expect("a library"),
        book: BookId(1),
    };
    let deleted = DeletedHighlight {
        target: target.clone(),
        chapter: 0,
        undo: Some(UndoDelete {
            target,
            annotation: noted(),
        }),
    };
    vcx.update(|_, cx| publish(Change::HighlightDeleted(Ok(Box::new(deleted))), cx));
    vcx.executor().advance_clock(Duration::from_secs(20));
    settle(vcx);
    let deleted = "Highlight and its note deleted.";
    let said = comic.read_with(vcx, |c, _| c.state.notice.clone());
    assert_eq!(said, Some(Notice::info(deleted)));
    comic.update_in(vcx, |comic, _, cx| comic.close(cx));
    settle(vcx);
    assert_eq!(window_toast(&view, vcx), Some((deleted.to_owned(), false)));
    click_on(vcx, "undo-delete");
    assert_eq!(stored(&details), vec![noted()]);
}

#[test]
fn a_failed_undo_of_a_closed_book_waits_behind_a_comic() {
    let mut cx = TestAppContext::single();
    let (view, vcx, details) = open_comic(&mut cx);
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

#[test]
fn a_highlight_of_a_later_chapter_goes_from_its_page_and_comes_back() {
    let mut cx = TestAppContext::single();
    let mut backend = annotated_middlemarch(vec![noted()]);
    backend.places_details = true;
    let chapter = chapter(PROSE, 10, Vec::new());
    let mut book = reader_book("Middlemarch", &chapter, 1);
    book.chapters.insert(0, "title.xhtml".into());
    book.chapter_lengths.insert(0, chapter.length);
    let (view, vcx) = open_reader(&mut cx, backend, book, chapter, 1280., 800.);
    update_reader(&view, vcx, |r, _, cx| r.go_to(1, 0, cx));
    let shown = |vcx: &mut _| {
        read_reader(&view, vcx, |r| {
            r.model.pages.placed_highlight(1, "tea").cloned()
        })
    };
    let tea = shown(vcx).expect("the highlight of the second chapter");
    update_reader(&view, vcx, |r, _, cx| r.open_highlight(&tea, cx));
    update_reader(&view, vcx, |r, _, cx| r.delete_highlight(cx));
    assert_eq!(shown(vcx), None);
    update_reader(&view, vcx, |r, _, cx| r.undo_delete(cx));
    assert_eq!(shown(vcx), Some(tea));
}

fn return_over_the_text_panel_gives_the_focus_back_to_it(button: &str) {
    let mut cx = TestAppContext::single();
    let (view, vcx, _) = open_with(&mut cx, vec![noted()]);
    open_bar(&view, vcx);
    click_on(vcx, "delete-highlight");
    update_reader(&view, vcx, |r, _, cx| {
        r.toggle_panel(ryn_ui::reader::ReaderPanel::Settings, cx)
    });
    let first = focused(vcx);
    assert!(press_to(vcx, "shift-tab", 2, Role::Button, button));
    press(vcx, "enter");
    assert!(!undo_shows(vcx));
    assert!(vcx.debug_bounds("reader-panel").is_some());
    assert_eq!(focused(vcx), first);
}

#[test]
fn return_on_undo_over_the_text_panel_gives_the_focus_back_to_the_panel() {
    return_over_the_text_panel_gives_the_focus_back_to_it("Undo");
}

#[test]
fn return_on_dismiss_over_the_text_panel_gives_the_focus_back_to_the_panel() {
    return_over_the_text_panel_gives_the_focus_back_to_it("Dismiss");
}

fn the_keys_reach_the_page_after_a_click_on(button: &'static str) {
    let mut cx = TestAppContext::single();
    let (view, vcx, _) = open_with(&mut cx, vec![plain()]);
    let page = |vcx: &mut _| read_reader(&view, vcx, |r| r.model.place.spread.page);
    let first = page(vcx);
    open_bar(&view, vcx);
    click_on(vcx, "delete-highlight");
    click_on(vcx, button);
    assert!(!undo_shows(vcx));
    press(vcx, "right");
    assert_ne!(page(vcx), first);
    press(vcx, "escape");
    assert!(view.read_with(vcx, |v, _| v.reader.is_none()));
}

#[test]
fn the_keys_reach_the_page_after_a_click_on_dismiss() {
    the_keys_reach_the_page_after_a_click_on("reader-toast-dismiss");
}

#[test]
fn the_keys_reach_the_page_after_a_click_on_undo() {
    the_keys_reach_the_page_after_a_click_on("undo-delete");
}
