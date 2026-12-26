//! The user goes on while a slow library stores a note of the Notebook or of the tab Highlights.

use crate::common;

use common::*;
use gpui::{Context, Entity, TestAppContext, VisualTestContext, Window};
use ryn_ui::LibraryWindow;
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

#[test]
fn words_typed_after_save_note_stay_in_the_field_when_the_reply_comes() {
    for (page, show) in PAGES {
        for fails in [false, true] {
            let way = format!("{page}, fails: {fails}");
            let computer = Computer::new();
            let mut cx = TestAppContext::single();
            let (view, vcx) = computer.start(&mut cx);
            show(&view, vcx);
            type_note(&view, vcx, "one");
            computer.fail(fails);
            press_at_once(vcx, "enter");
            press_at_once(vcx, "x");
            assert_eq!(computer.note(), None, "{way}: the store must not run yet");
            settle(vcx);
            let stored = (!fails).then_some("one");
            assert_eq!(computer.note().as_deref(), stored, "{way}");
            assert_eq!(field(&view, vcx).as_deref(), Some("onex"), "{way}");

            computer.fail(false);
            vcx.simulate_input("y");
            press(vcx, "enter");
            assert_eq!(computer.note().as_deref(), Some("onexy"), "{way}");
            assert_eq!(field(&view, vcx), None, "{way}");
        }
    }
}

const LEAVES: [(&str, Show, Leave); 3] = [
    ("Notebook, Cancel", show_notebook, cancel),
    ("Highlights tab, Cancel", show_highlights_tab, cancel),
    ("another tab", show_highlights_tab, leave_and_come_back),
];

#[test]
fn a_field_that_opens_while_a_note_is_stored_starts_with_that_note() {
    for (way, show, leave) in LEAVES {
        for fails in [false, true] {
            let way = format!("{way}, fails: {fails}");
            let computer = Computer::new();
            computer.set_note("Old");
            let mut cx = TestAppContext::single();
            let (view, vcx) = computer.start(&mut cx);
            show(&view, vcx);
            type_note(&view, vcx, " one");
            computer.fail(fails);
            view.update_in(vcx, |v, window, cx| {
                v.save_annotation(0, window, cx);
                leave(v, window, cx);
                v.edit_annotation(0, window, cx);
            });
            press_at_once(vcx, "x");
            let before = computer.note();
            assert_eq!(before.as_deref(), Some("Old"), "{way}: no store ran yet");
            settle(vcx);
            assert_eq!(field(&view, vcx).as_deref(), Some("Old onex"), "{way}");

            computer.fail(false);
            press(vcx, "enter");
            assert_eq!(computer.note().as_deref(), Some("Old onex"), "{way}");
            assert_eq!(field(&view, vcx), None, "{way}");
        }
    }
}

#[test]
fn a_field_that_opens_while_a_note_is_stored_stays_open_at_the_reply() {
    for (way, show, leave) in LEAVES {
        let computer = Computer::new();
        let mut cx = TestAppContext::single();
        let (view, vcx) = computer.start(&mut cx);
        show(&view, vcx);
        type_note(&view, vcx, "one");
        view.update_in(vcx, |v, window, cx| {
            v.save_annotation(0, window, cx);
            leave(v, window, cx);
            v.edit_annotation(0, window, cx);
        });
        settle(vcx);
        assert_eq!(field(&view, vcx).as_deref(), Some("one"), "{way}");
        vcx.simulate_input("x");
        assert_eq!(field(&view, vcx).as_deref(), Some("onex"), "{way}");
    }
}

#[test]
fn the_old_note_put_back_while_the_note_after_it_is_stored_is_a_change() {
    for (way, show, leave) in LEAVES {
        let computer = Computer::new();
        computer.set_note("Old");
        let mut cx = TestAppContext::single();
        let (view, vcx) = computer.start(&mut cx);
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
        assert_eq!(computer.note().as_deref(), Some("Old"), "{way}");
        assert_eq!(computer.waiting(), [], "{way}");
    }
}

/// The library has the note, and the page still loads the book again.
#[test]
fn a_field_that_opens_before_the_page_loads_the_stored_note_starts_with_that_note() {
    for (page, show) in PAGES {
        let computer = Computer::new();
        computer.set_note("Old");
        let mut cx = TestAppContext::single();
        let (view, vcx) = computer.start(&mut cx);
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
        assert_eq!(computer.note().as_deref(), Some("Old onex"), "{page}");
    }
}
