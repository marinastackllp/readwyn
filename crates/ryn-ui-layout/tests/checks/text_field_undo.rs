use crate::common;
use crate::text_field_menu::{line, window_of_a_field};

use common::*;
use gpui::{
    ClipboardItem, Entity, EntityInputHandler, Focusable, TestAppContext, VisualTestContext,
};
use ryn_api::BookId;
use ryn_ui::input::TextInput;

/// More than the steps that the field keeps, which are 100.
const REPEATS: usize = 120;

fn typed<'a>(
    cx: &'a mut TestAppContext,
    text: &str,
) -> (Entity<TextInput>, &'a mut VisualTestContext) {
    let (field, vcx) = window_of_a_field(cx, line);
    field.update_in(vcx, |field, window, cx| {
        window.focus(&field.focus_handle(cx));
    });
    settle(vcx);
    vcx.simulate_input(text);
    assert_eq!(text_of(&field, vcx), text);
    (field, vcx)
}

fn text_of(field: &Entity<TextInput>, vcx: &mut VisualTestContext) -> String {
    field.read_with(vcx, |field, _| field.text())
}

fn hold(vcx: &mut VisualTestContext, key: &str, repeats: usize) {
    let key = gpui::Keystroke::parse(key).expect("a key");
    vcx.update(|window, cx| {
        for _ in 0..repeats {
            window.dispatch_keystroke(key.clone(), cx);
        }
    });
    settle(vcx);
}

#[test]
fn one_undo_brings_the_text_back_after_backspace_is_held_in_the_empty_field() {
    let mut cx = TestAppContext::single();
    let (field, vcx) = typed(&mut cx, "Middle");
    hold(vcx, "backspace", "Middle".len() + REPEATS);
    assert_eq!(text_of(&field, vcx), "");
    press(vcx, &shortcut("cmd-z"));
    assert_eq!(text_of(&field, vcx), "Middle");
}

#[test]
fn one_undo_brings_the_text_back_after_delete_is_held_at_the_end() {
    let mut cx = TestAppContext::single();
    let (field, vcx) = typed(&mut cx, "Middle");
    press(vcx, "home");
    press(vcx, "right");
    hold(vcx, "delete", "iddle".len() + REPEATS);
    assert_eq!(text_of(&field, vcx), "M");
    press(vcx, &shortcut("cmd-z"));
    assert_eq!(text_of(&field, vcx), "Middle");
}

#[test]
fn backspace_in_the_empty_field_keeps_the_redo() {
    let mut cx = TestAppContext::single();
    let (field, vcx) = typed(&mut cx, "Middle");
    press(vcx, &shortcut("cmd-z"));
    assert_eq!(text_of(&field, vcx), "", "the typing goes");
    press(vcx, "backspace");
    press(vcx, &shortcut("cmd-shift-z"));
    assert_eq!(text_of(&field, vcx), "Middle");
}

#[test]
fn a_paste_of_no_text_is_no_step() {
    let mut cx = TestAppContext::single();
    let (field, vcx) = typed(&mut cx, "Middle");
    vcx.write_to_clipboard(ClipboardItem::new_string(String::new()));
    press(vcx, &shortcut("cmd-v"));
    press(vcx, &shortcut("cmd-z"));
    assert_eq!(text_of(&field, vcx), "", "one Undo takes the typing");
}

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
