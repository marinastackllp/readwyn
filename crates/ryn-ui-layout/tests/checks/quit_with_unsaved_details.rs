//! A quit, or a close of the library window, while "Edit details" (of one book or of many
//! books) has changes that the library does not have. The app ended at once, and the typed
//! changes were lost without a word. Now it asks "Discard N changes?" first, as Escape and
//! "Cancel" do, and the user quits again after the answer.

use crate::common;

use std::path::PathBuf;

use common::*;
use gpui::{Entity, Modifiers, TestAppContext, VisualTestContext};
use ryn_api::*;
use ryn_ui::LibraryWindow;

use crate::quit_while_importing::{alert_open, importing, open_shelf};

pub const TYPED: &str = "A long description that the user typed.";

/// "Edit details" of a book in a window with room for all its fields.
fn sheet_of_one(cx: &mut TestAppContext) -> (Entity<LibraryWindow>, &mut VisualTestContext) {
    sheet_over(
        cx,
        Fake::new(vec![detail(row(1, "Middlemarch", &["George Eliot"]))]),
    )
}

fn sheet_over(
    cx: &mut TestAppContext,
    fake: Fake,
) -> (Entity<LibraryWindow>, &mut VisualTestContext) {
    let (view, vcx) = open(cx, fake, Appearance::default(), 1280., 1100.);
    update(&view, vcx, |v, _, cx| v.select_book(BookId(1), cx));
    update(&view, vcx, |v, window, cx| v.open_edit(window, cx));
    (view, vcx)
}

/// The user types a description, and does not save it.
pub fn type_description(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext) {
    update(view, vcx, |v, _, cx| {
        v.edit_form_mut().expect("the sheet").values.description = TYPED.into();
        v.edit_changed(cx);
    });
}

fn sheet_of_many(cx: &mut TestAppContext) -> (Entity<LibraryWindow>, &mut VisualTestContext) {
    let fake = Fake::new(numbered_books(2));
    let (view, vcx) = open(cx, fake, Appearance::default(), 1280., 1100.);
    update(&view, vcx, |v, _, cx| {
        v.state.selection.toggle(BookId(1));
        v.state.selection.toggle(BookId(2));
        cx.notify();
    });
    press(vcx, &shortcut("cmd-e"));
    assert!(view.read_with(vcx, |v, _| v.many_form().is_some()));
    (view, vcx)
}

pub fn click(vcx: &mut VisualTestContext, element: &'static str) {
    let at = bounds(vcx, element).center();
    vcx.simulate_click(at, Modifiers::none());
    settle(vcx);
}

/// The sheet and its typed description are there, and the alert asks over them.
pub fn asks_first(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext) {
    view.read_with(vcx, |v, _| {
        assert!(v.edit_open(), "the sheet stays");
        assert!(v.discard_open(), "the app did not ask");
        let form = v.edit_form().expect("the sheet");
        assert_eq!(form.values.description, TYPED);
    });
    bounds(vcx, "discard-alert");
}

fn may_close(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext) -> bool {
    update(view, vcx, |v, window, cx| v.close_may_go_on(window, cx))
}

/// The close button of the window. "Keep editing" keeps the text, and the next close asks
/// again. After "Discard changes" the close goes on.
#[test]
fn a_close_of_the_window_with_a_typed_description_asks_first() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = sheet_of_one(&mut cx);
    type_description(&view, vcx);
    assert!(!may_close(&view, vcx), "the window closed");
    asks_first(&view, vcx);
    press(vcx, "escape");
    view.read_with(vcx, |v, _| assert!(v.edit_open() && !v.discard_open()));
    assert!(!may_close(&view, vcx), "the window closed");
    asks_first(&view, vcx);
    click(vcx, "discard-changes");
    assert!(!view.read_with(vcx, |v, _| v.edit_open()));
    assert!(may_close(&view, vcx), "nothing is unsaved now");
}

/// ⌘W in the sheet, which the user presses to close the sheet.
#[test]
fn the_close_key_with_a_typed_description_asks_first() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = sheet_of_one(&mut cx);
    type_description(&view, vcx);
    vcx.simulate_keystrokes(&shortcut("cmd-w"));
    assert_eq!(vcx.windows().len(), 1, "the window closed");
    settle(vcx);
    asks_first(&view, vcx);
}

/// Quit (⌘Q), and a quit by the system.
#[test]
fn a_quit_with_a_typed_description_asks_first() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = sheet_of_one(&mut cx);
    type_description(&view, vcx);
    vcx.dispatch_action(ryn_ui::Quit);
    settle(vcx);
    asks_first(&view, vcx);
    press(vcx, "escape");
    assert!(!vcx.simulate_system_quit(), "the system ended the app");
    settle(vcx);
    asks_first(&view, vcx);
}

/// A sheet without a change does not hold the window.
#[test]
fn a_close_with_an_unchanged_sheet_goes_on() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = sheet_of_one(&mut cx);
    assert!(may_close(&view, vcx));
}

/// The sheet of many books, with a tag that is typed and not yet in its list.
#[test]
fn a_close_with_a_typed_tag_for_many_books_asks_first() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = sheet_of_many(&mut cx);
    assert!(may_close(&view, vcx), "the sheet has no change yet");
    click(vcx, "many-well Tags");
    vcx.simulate_input("Victorian");
    settle(vcx);
    assert!(!may_close(&view, vcx), "the window closed");
    bounds(vcx, "many-discard-alert");
    press(vcx, "escape");
    view.read_with(vcx, |v, _| {
        let form = v.many_form().expect("the sheet stays");
        assert_eq!(form.tags.names, ["Victorian"]);
    });
}

/// A book file from the desktop opens over the sheet. The question needs the sheet, so the
/// file closes, and the alert has the keys.
#[test]
fn a_close_with_a_book_file_over_the_changed_sheet_shows_the_question() {
    let mut cx = TestAppContext::single();
    let chapter = chapter(PROSE, 40, Vec::new());
    let book = reader_book("Frankenstein", &chapter, 1);
    let mut fake = Fake::new(vec![detail(row(1, "Middlemarch", &["George Eliot"]))]);
    *fake.opening.lock().unwrap() = Some(Ok(FileOpening::Outside(Box::new(OpenFile {
        id: FileId(7),
        copy: PathBuf::from("/cache/opened-files/1/Frankenstein.epub"),
        content: FileContent::Book(ReaderBook {
            opened_from_device: None,
            book: BookId(0),
            ..book.clone()
        }),
    }))));
    fake.reader = Some((book, chapter));
    let (view, vcx) = sheet_over(&mut cx, fake);
    type_description(&view, vcx);
    update(&view, vcx, |v, _, cx| {
        v.open_book_files(vec![PathBuf::from("/Downloads/Frankenstein.epub")], cx)
    });
    settle(vcx);
    update_reader(&view, vcx, |_, _, cx| cx.notify());
    assert!(!may_close(&view, vcx), "the window closed");
    settle(vcx);
    asks_first(&view, vcx);
    press(vcx, "escape");
    view.read_with(vcx, |v, _| assert!(v.edit_open() && !v.discard_open()));
}

/// "Import from calibre" of the menu File opens its sheet over the changed sheet: the alert
/// shows over both.
#[test]
fn the_question_shows_over_a_sheet_that_covers_the_changed_sheet() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = sheet_of_one(&mut cx);
    type_description(&view, vcx);
    update(&view, vcx, |v, _, cx| v.import_calibre(None, cx));
    assert!(!may_close(&view, vcx), "the window closed");
    asks_first(&view, vcx);
    click(vcx, "discard-keep");
    view.read_with(vcx, |v, _| assert!(v.edit_open() && !v.discard_open()));
}

/// The save can fail, and then only the sheet has the text: a close in that time waits. The
/// saved sheet goes, and the next close goes on.
#[test]
fn a_close_while_the_save_runs_waits_for_the_save() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = sheet_of_one(&mut cx);
    type_description(&view, vcx);
    let goes_on = update(&view, vcx, |v, window, cx| {
        v.save_edit(window, cx);
        v.close_may_go_on(window, cx)
    });
    assert!(!goes_on, "the window closed before the end of the save");
    assert!(!view.read_with(vcx, |v, _| v.edit_open()), "the save works");
    assert!(may_close(&view, vcx));
}

/// "Stop and Quit" ends the app, so the question of the import comes after the question of
/// the changes.
#[test]
fn a_quit_while_an_import_runs_asks_for_the_changes_first() {
    let mut cx = TestAppContext::single();
    let (view, vcx, jobs) = open_shelf(&mut cx);
    importing(&view, vcx, &jobs);
    update(&view, vcx, |v, _, cx| v.select_book(BookId(1), cx));
    update(&view, vcx, |v, window, cx| v.open_edit(window, cx));
    type_description(&view, vcx);
    vcx.dispatch_action(ryn_ui::Quit);
    settle(vcx);
    asks_first(&view, vcx);
    assert!(!alert_open(&view, vcx), "one question at a time");
    click(vcx, "discard-changes");
    vcx.dispatch_action(ryn_ui::Quit);
    settle(vcx);
    assert!(alert_open(&view, vcx), "the import still asks");
}
