//! An edit of a text field that changes nothing is no step of its Undo: Backspace at the
//! start, Delete at the end, a paste of no text, and an input method that takes back a
//! text that is not there. A held key repeats, so one hold can send many such edits.

use crate::common;
use crate::edit_menu::{search_text, typed_in_search};

use common::*;
use gpui::{ClipboardItem, EntityInputHandler, Focusable, TestAppContext, VisualTestContext};
use ryn_api::BookId;

/// More repeats of a held key than a field keeps steps (`MOST_STEPS`).
const REPEATS: usize = 120;

/// Holds `key` for `repeats` repeats.
fn hold(vcx: &mut VisualTestContext, key: &str, repeats: usize) {
    press(vcx, &vec![key; repeats].join(" "));
}

#[test]
fn one_undo_brings_the_text_back_after_backspace_is_held_in_the_empty_field() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = typed_in_search(&mut cx, "Middle");
    hold(vcx, "backspace", "Middle".len() + REPEATS);
    assert_eq!(search_text(&view, vcx), None, "the field is empty");
    press(vcx, &shortcut("cmd-z"));
    assert_eq!(
        search_text(&view, vcx).as_deref(),
        Some("Middle"),
        "one Undo brings the deleted text back"
    );
}

#[test]
fn one_undo_brings_the_text_back_after_delete_is_held_at_the_end() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = typed_in_search(&mut cx, "Middle");
    press(vcx, "home");
    press(vcx, "right");
    hold(vcx, "delete", "iddle".len() + REPEATS);
    assert_eq!(search_text(&view, vcx).as_deref(), Some("M"));
    press(vcx, &shortcut("cmd-z"));
    assert_eq!(search_text(&view, vcx).as_deref(), Some("Middle"));
}

#[test]
fn backspace_in_the_empty_field_keeps_the_redo() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = typed_in_search(&mut cx, "Middle");
    press(vcx, &shortcut("cmd-z"));
    assert_eq!(search_text(&view, vcx), None, "the typing goes");
    press(vcx, "backspace");
    press(vcx, &shortcut("cmd-shift-z"));
    assert_eq!(search_text(&view, vcx).as_deref(), Some("Middle"));
}

#[test]
fn a_paste_of_no_text_is_no_step() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = typed_in_search(&mut cx, "Middle");
    vcx.write_to_clipboard(ClipboardItem::new_string(String::new()));
    press(vcx, &shortcut("cmd-v"));
    press(vcx, &shortcut("cmd-z"));
    assert_eq!(search_text(&view, vcx), None, "one Undo takes the typing");
}

/// An input method can send an empty composition after it gave its text.
#[test]
fn an_empty_composition_is_no_step() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_two_books(&mut cx);
    update(&view, vcx, |v, _, cx| v.select_book(BookId(1), cx));
    update(&view, vcx, |v, window, cx| v.open_edit(window, cx));
    let title = view.read_with(vcx, |v, _| v.edit_input("title").expect("the title"));
    let before = title.read_with(vcx, |field, _| field.text());
    let field = title.clone();
    update(&view, vcx, move |_, window, cx| {
        window.focus(&field.focus_handle(cx));
        field.update(cx, |field, cx| {
            field.replace_and_mark_text_in_range(None, "か", None, window, cx);
            field.replace_text_in_range(None, "課", window, cx);
            field.replace_and_mark_text_in_range(None, "", None, window, cx);
        });
    });
    let typed = title.read_with(vcx, |field, _| field.text());
    assert_eq!(typed, format!("{before}課"));
    press(vcx, &shortcut("cmd-z"));
    let undone = title.read_with(vcx, |field, _| field.text());
    assert_eq!(
        undone, before,
        "one Undo takes the text of the input method"
    );
}
