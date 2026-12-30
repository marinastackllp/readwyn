//! The user goes on while a slow library stores a note of the Notebook or of the tab Highlights.

use crate::common;

use common::*;
use gpui::{Context, Entity, TestAppContext, VisualTestContext, Window};
use ryn_api::{BookId, LibraryId};
use ryn_ui::LibraryWindow;
use ryn_view::book::{BookTarget, NoteEdit};
use ryn_view::state::BookTab;

use crate::book_page_end_of_app::{Computer, show_highlights_tab, show_notebook, type_note};

type View = Entity<LibraryWindow>;
type Show = fn(&View, &mut VisualTestContext);
type Leave = fn(&mut LibraryWindow, &mut Window, &mut Context<LibraryWindow>);

const PAGES: [(&str, Show); 2] = [
    ("Notebook", show_notebook),
    ("Highlights tab", show_highlights_tab),
];

/// No store runs and no reply comes before the next [`settle`].
fn press_at_once(vcx: &mut VisualTestContext, key: &str) {
    let key = gpui::Keystroke::parse(key).expect("a key");
    vcx.update(|window, cx| window.dispatch_keystroke(key, cx));
}

fn field(view: &View, vcx: &mut VisualTestContext) -> Option<String> {
    view.read_with(vcx, |v, cx| Some(v.annotation_editor(0)?.read(cx).text()))
}

fn cancel(v: &mut LibraryWindow, window: &mut Window, cx: &mut Context<LibraryWindow>) {
    v.cancel_annotation_edit(0, window, cx);
}

fn leave_and_come_back(
    v: &mut LibraryWindow,
    window: &mut Window,
    cx: &mut Context<LibraryWindow>,
) {
    v.close_annotations(window, cx);
    v.set_book_tab(BookTab::Highlights, window, cx);
}

fn note(computer: &Computer) -> String {
    computer.note().unwrap_or_default()
}

#[test]
fn words_typed_after_save_note_stay_in_the_field_of_the_notebook_when_the_reply_comes() {
    assert_the_typed_words_stay(show_notebook);
}

#[test]
fn words_typed_after_save_note_stay_in_the_field_when_the_reply_comes() {
    assert_the_typed_words_stay(show_highlights_tab);
}

fn assert_the_typed_words_stay(show: Show) {
    let computer = Computer::new();
    let mut cx = TestAppContext::single();
    let (view, vcx) = computer.start(&mut cx);
    for fails in [false, true] {
        let way = format!("fails: {fails}");
        let before = note(&computer);
        show(&view, vcx);
        type_note(&view, vcx, "one");
        computer.fail(fails);
        press_at_once(vcx, "enter");
        press_at_once(vcx, "x");
        assert_eq!(note(&computer), before, "{way}: the store must not run yet");
        settle(vcx);
        let stored = format!("{before}{}", if fails { "" } else { "one" });
        assert_eq!(note(&computer), stored, "{way}");
        assert_eq!(field(&view, vcx), Some(format!("{before}onex")), "{way}");

        computer.fail(false);
        type_text(vcx, "y");
        press(vcx, "enter");
        assert_eq!(note(&computer), format!("{before}onexy"), "{way}");
        assert_eq!(field(&view, vcx), None, "{way}");
    }
}

const LEAVES: [(&str, Show, Leave); 3] = [
    ("Notebook, Cancel", show_notebook, cancel),
    ("Highlights tab, Cancel", show_highlights_tab, cancel),
    ("another tab", show_highlights_tab, leave_and_come_back),
];

#[test]
fn a_field_of_the_notebook_that_opens_while_a_note_is_stored_starts_with_that_note() {
    assert_the_new_field_has_the_stored_note(show_notebook, cancel);
}

#[test]
fn a_field_that_opens_while_a_note_is_stored_starts_with_that_note() {
    assert_the_new_field_has_the_stored_note(show_highlights_tab, cancel);
}

#[test]
fn a_field_that_opens_after_another_tab_while_a_note_is_stored_starts_with_that_note() {
    assert_the_new_field_has_the_stored_note(show_highlights_tab, leave_and_come_back);
}

fn assert_the_new_field_has_the_stored_note(show: Show, leave: Leave) {
    let computer = Computer::new();
    computer.set_note("Old");
    let mut cx = TestAppContext::single();
    let (view, vcx) = computer.start(&mut cx);
    for fails in [false, true] {
        let way = format!("fails: {fails}");
        let before = note(&computer);
        show(&view, vcx);
        type_note(&view, vcx, " one");
        computer.fail(fails);
        view.update_in(vcx, |v, window, cx| {
            v.save_annotation(0, window, cx);
            leave(v, window, cx);
            v.edit_annotation(0, window, cx);
        });
        press_at_once(vcx, "x");
        assert_eq!(note(&computer), before, "{way}: no store ran yet");
        settle(vcx);
        let typed = format!("{before} onex");
        assert_eq!(field(&view, vcx).as_ref(), Some(&typed), "{way}");

        computer.fail(false);
        press(vcx, "enter");
        assert_eq!(note(&computer), typed, "{way}");
        assert_eq!(field(&view, vcx), None, "{way}");
    }
}

#[test]
fn a_field_that_opens_while_a_note_is_stored_stays_open_at_the_reply() {
    let computer = Computer::new();
    let mut cx = TestAppContext::single();
    let (view, vcx) = computer.start(&mut cx);
    for (way, show, leave) in LEAVES {
        let before = note(&computer);
        show(&view, vcx);
        type_note(&view, vcx, "one");
        view.update_in(vcx, |v, window, cx| {
            v.save_annotation(0, window, cx);
            leave(v, window, cx);
            v.edit_annotation(0, window, cx);
        });
        settle(vcx);
        assert_eq!(field(&view, vcx), Some(format!("{before}one")), "{way}");
        vcx.simulate_input("x");
        assert_eq!(field(&view, vcx), Some(format!("{before}onex")), "{way}");
        update(&view, vcx, cancel);
    }
}

#[test]
fn the_old_note_put_back_while_the_note_after_it_is_stored_is_a_change() {
    let computer = Computer::new();
    computer.set_note("Old");
    let mut cx = TestAppContext::single();
    let (view, vcx) = computer.start(&mut cx);
    for (way, show, leave) in LEAVES {
        show(&view, vcx);
        type_note(&view, vcx, "x");
        view.update_in(vcx, |v, window, cx| {
            v.save_annotation(0, window, cx);
            leave(v, window, cx);
            v.edit_annotation(0, window, cx);
        });
        press_at_once(vcx, "backspace");
        assert_eq!(field(&view, vcx).as_deref(), Some("Old"), "{way}");
        view.update_in(vcx, |v, window, cx| v.close_annotations(window, cx));
        settle(vcx);
        assert_eq!(note(&computer), "Old", "{way}");
        assert_eq!(computer.waiting(), [], "{way}");
    }
}

/// The library has the note, and the page still loads the book again.
#[test]
fn a_field_that_opens_before_the_page_loads_the_stored_note_starts_with_that_note() {
    let computer = Computer::new();
    computer.set_note("Old");
    let mut cx = TestAppContext::single();
    let (view, vcx) = computer.start(&mut cx);
    for (page, show) in PAGES {
        let before = note(&computer);
        show(&view, vcx);
        type_note(&view, vcx, " one");
        press_at_once(vcx, "enter");
        while field(&view, vcx).is_some() {
            assert!(vcx.executor().tick(), "{page}: the reply closes the field");
        }
        view.update_in(vcx, |v, window, cx| v.edit_annotation(0, window, cx));
        press_at_once(vcx, "x");
        settle(vcx);
        press(vcx, "enter");
        assert_eq!(note(&computer), format!("{before} onex"), "{page}");
    }
}

fn shown_note(view: &View, vcx: &mut VisualTestContext) -> Option<String> {
    view.read_with(vcx, |v, _| v.state.book.dialog_annotation(0)?.note.clone())
}

fn connection(computer: &Computer, cut: bool) {
    computer.fail(cut);
    *computer.book_fails.lock().unwrap() = cut;
}

/// This page stored "A", and then another computer stored "B". The store of the second save waits
/// until the first reply came.
fn two_saves_before_the_first_reply(first_runs: bool, cut: bool) {
    let computer = Computer::new();
    let mut cx = TestAppContext::single();
    let (view, vcx) = computer.start(&mut cx);
    show_highlights_tab(&view, vcx);
    type_note(&view, vcx, "A");
    press(vcx, "enter");
    computer.set_note("B");
    update(&view, vcx, |v, _, cx| v.select_book(BookId(2), cx));
    show_highlights_tab(&view, vcx);
    assert_eq!(shown_note(&view, vcx).as_deref(), Some("B"));

    type_note(&view, vcx, " c");
    press_at_once(vcx, "enter");
    press_at_once(vcx, "d");
    let target = BookTarget {
        library: LibraryId("home".into()),
        book: BookId(1),
    };
    let edit = NoteEdit::note("mark".into(), "B cd".into());
    let unsaved = vcx.update(|_, cx| ryn_ui::shared::unsaved_notes(cx));
    let after = computer.clone();
    let second_save = move || {
        let _waits = unsaved.book_page_note(target, edit, Some(Some("B".into())));
        connection(&after, cut);
    };
    if first_runs {
        *computer.during_store.lock().unwrap() = Some(Box::new(second_save));
    } else {
        second_save();
    }
    while vcx.executor().tick() {
        let shown = shown_note(&view, vcx);
        assert_ne!(shown.as_deref(), Some("A"), "the page shows an older note");
    }
    let first = if first_runs { "B c" } else { "B" };
    assert_eq!(computer.note().as_deref(), Some(first));
    press(vcx, "enter");
    let stored = if cut { first } else { "B cd" };
    assert_eq!(computer.note().as_deref(), Some(stored));

    update(&view, vcx, cancel);
    connection(&computer, false);
    type_note(&view, vcx, "x");
    press(vcx, "enter");
    assert_eq!(computer.note(), Some(format!("{stored}x")));
}

#[test]
fn a_store_that_a_newer_save_replaced_shows_no_older_note() {
    two_saves_before_the_first_reply(false, false);
}

#[test]
fn a_store_that_a_newer_save_replaced_shows_no_older_note_without_a_connection() {
    two_saves_before_the_first_reply(false, true);
}

#[test]
fn a_store_that_ran_while_a_newer_save_came_shows_its_note() {
    two_saves_before_the_first_reply(true, false);
}

#[test]
fn a_store_that_ran_while_a_newer_save_came_shows_its_note_without_a_connection() {
    two_saves_before_the_first_reply(true, true);
}

#[test]
fn a_note_saved_on_an_old_page_goes_below_the_newer_note() {
    let computer = Computer::new();
    let mut cx = TestAppContext::single();
    let (view, vcx) = computer.start(&mut cx);
    for (page, show) in PAGES {
        let before = note(&computer);
        show(&view, vcx);
        type_note(&view, vcx, "one");
        computer.set_note(page);
        press(vcx, "enter");
        let both = format!("{page}\n\n{before}one");
        assert_eq!(note(&computer), both, "{page}");
        assert_eq!(shown_note(&view, vcx).as_ref(), Some(&both), "{page}");

        type_note(&view, vcx, " two");
        press(vcx, "enter");
        assert_eq!(note(&computer), format!("{both} two"), "{page}");
    }
}
