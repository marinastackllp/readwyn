//! Remove book and Remove books can be undone (`docs/features.md`, "Remove from library"):
//! the books leave the screen at once, a held toast offers Undo for 5 seconds, and the
//! removal goes to the backend only when the toast ends (`LibraryRemoveUndo.dc.html`).

use crate::common;

use std::time::Duration;

use common::*;
use gpui::{Entity, TestAppContext, VisualTestContext};
use ryn_api::*;
use ryn_ui::LibraryWindow;

/// Each `remove_book` and `remove_books` of the fake backend.
type Removals = common::Shared<(&'static str, Vec<BookId>)>;

fn window(cx: &mut TestAppContext) -> (Entity<LibraryWindow>, &mut VisualTestContext, Removals) {
    let fake = Fake::new(vec![
        detail(row(1, "Middlemarch", &["George Eliot"])),
        detail(row(2, "Persuasion", &["Jane Austen"])),
        detail(row(3, "Walden", &["Henry David Thoreau"])),
    ]);
    let removals = fake.removals.clone();
    let (view, vcx) = open_with(cx, fake);
    (view, vcx, removals)
}

fn wait(vcx: &mut VisualTestContext, millis: u64) {
    vcx.executor().advance_clock(Duration::from_millis(millis));
    settle(vcx);
}

fn calls(removals: &Removals) -> Vec<(&'static str, Vec<BookId>)> {
    removals.lock().unwrap().clone()
}

fn listed(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext, book: u64) -> bool {
    view.read_with(vcx, |v, _| {
        v.state.library.rows.iter().any(|r| r.id == BookId(book))
    })
}

fn held_texts(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext) -> Vec<String> {
    view.read_with(vcx, |v, _| {
        v.state
            .notices
            .held
            .toasts()
            .iter()
            .map(|t| t.text.clone())
            .collect()
    })
}

/// "Remove book" of the alert of "Remove from library…" on the page of Middlemarch.
fn remove_middlemarch(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext) {
    update(view, vcx, |v, _, cx| v.select_book(BookId(1), cx));
    update(view, vcx, |v, _, cx| {
        v.state.book.ask_removal();
        cx.notify();
    });
    assert!(
        tab_to_named(vcx, "Remove book", 6),
        "the alert has Remove book: {:?}",
        focused(vcx)
    );
    press(vcx, "enter");
}

/// "Remove 2 books" of the alert of "Remove…" of the selection bar, with Middlemarch and
/// Persuasion selected.
fn remove_two_books(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext) {
    update(view, vcx, |v, window, cx| {
        v.state.selection.toggle(BookId(1));
        v.state.selection.toggle(BookId(2));
        v.ask_remove_selection(window, cx);
    });
    assert!(
        tab_to_named(vcx, "Remove 2 books", 6),
        "the alert has Remove 2 books: {:?}",
        focused(vcx)
    );
    press(vcx, "enter");
}

/// The book leaves the list at once, and the held toast names it. The backend gets the
/// removal only when the toast ends, 5 seconds after it shows, once.
#[test]
fn a_removed_book_goes_at_once_and_its_removal_waits_for_the_end_of_the_toast() {
    let mut cx = TestAppContext::single();
    let (view, vcx, removals) = window(&mut cx);
    remove_middlemarch(&view, vcx);
    assert!(!listed(&view, vcx, 1), "Middlemarch goes at once");
    assert!(listed(&view, vcx, 2));
    assert_eq!(held_texts(&view, vcx), ["Removed “Middlemarch”."]);
    assert!(calls(&removals).is_empty(), "{:?}", calls(&removals));
    wait(vcx, 4_900);
    assert!(calls(&removals).is_empty(), "{:?}", calls(&removals));
    assert!(!listed(&view, vcx, 1), "a refresh does not bring it back");
    wait(vcx, 5_000);
    assert_eq!(calls(&removals), [("remove_book", vec![BookId(1)])]);
    assert!(held_texts(&view, vcx).is_empty());
    view.read_with(vcx, |v, _| {
        assert!(v.state.library.removing.pending().is_empty());
    });
}

/// Undo within the 5 seconds: the book is back, and the backend never gets the removal.
#[test]
fn undo_keeps_the_book_and_nothing_goes_to_the_backend() {
    let mut cx = TestAppContext::single();
    let (view, vcx, removals) = window(&mut cx);
    remove_middlemarch(&view, vcx);
    wait(vcx, 2_000);
    click_on(vcx, "held-toast-undo 0");
    assert!(listed(&view, vcx, 1), "Middlemarch is back in the list");
    assert!(held_texts(&view, vcx).is_empty());
    wait(vcx, 10_000);
    assert!(calls(&removals).is_empty(), "{:?}", calls(&removals));
    assert!(listed(&view, vcx, 1));
}

/// Dismiss ends the toast: the removal goes at once.
#[test]
fn dismiss_sends_the_removal_at_once() {
    let mut cx = TestAppContext::single();
    let (view, vcx, removals) = window(&mut cx);
    remove_middlemarch(&view, vcx);
    click_on(vcx, "held-toast-dismiss 0");
    assert_eq!(calls(&removals), [("remove_book", vec![BookId(1)])]);
    wait(vcx, 10_000);
    assert_eq!(calls(&removals).len(), 1, "{:?}", calls(&removals));
}

/// "Remove…" of the selection bar: both books go at once, and one `remove_books` of both
/// goes when the toast ends.
#[test]
fn removed_books_go_at_once_and_their_removal_waits_for_the_end_of_the_toast() {
    let mut cx = TestAppContext::single();
    let (view, vcx, removals) = window(&mut cx);
    remove_two_books(&view, vcx);
    assert!(!listed(&view, vcx, 1));
    assert!(!listed(&view, vcx, 2));
    assert!(listed(&view, vcx, 3));
    assert!(view.read_with(vcx, |v, _| v.selection().is_empty()));
    assert_eq!(held_texts(&view, vcx), ["Removed 2 books."]);
    wait(vcx, 4_900);
    assert!(calls(&removals).is_empty(), "{:?}", calls(&removals));
    wait(vcx, 5_000);
    assert_eq!(
        calls(&removals),
        [("remove_books", vec![BookId(1), BookId(2)])]
    );
}

/// Undo of "Remove…" brings both books back, and nothing goes to the backend.
#[test]
fn undo_brings_both_removed_books_back() {
    let mut cx = TestAppContext::single();
    let (view, vcx, removals) = window(&mut cx);
    remove_two_books(&view, vcx);
    wait(vcx, 2_000);
    click_on(vcx, "held-toast-undo 0");
    assert!(listed(&view, vcx, 1));
    assert!(listed(&view, vcx, 2));
    wait(vcx, 10_000);
    assert!(calls(&removals).is_empty(), "{:?}", calls(&removals));
}

/// The app quits during the 5 seconds: the removal goes, once.
#[test]
fn a_removal_goes_when_the_app_quits() {
    let mut cx = TestAppContext::single();
    let (view, vcx, removals) = window(&mut cx);
    remove_middlemarch(&view, vcx);
    assert!(calls(&removals).is_empty(), "{:?}", calls(&removals));
    // The app context, not `vcx`: the quit frees the test context of the window.
    cx.quit();
    assert_eq!(calls(&removals), [("remove_book", vec![BookId(1)])]);
}
