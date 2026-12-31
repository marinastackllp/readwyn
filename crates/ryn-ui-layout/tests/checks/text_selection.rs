use crate::common;
use crate::common::book_controls::copied;
use crate::text_field_menu::window_of_a_field;

use common::*;
use gpui::{
    Context, Entity, Modifiers, MouseButton, MouseDownEvent, MouseUpEvent, TestAppContext,
    VisualTestContext, point, px,
};
use ryn_ui::input::TextInput;

fn two_lines(cx: &mut Context<TextInput>) -> TextInput {
    TextInput::read_only("A highlighted line.\nAnother one.", cx)
}

fn click(text: &Entity<TextInput>, vcx: &mut VisualTestContext, button: MouseButton, count: usize) {
    let text = text.read_with(vcx, |text, _| text.text_bounds());
    let position = text.expect("the text is drawn").origin + point(px(40.), px(8.));
    vcx.simulate_event(MouseDownEvent {
        button,
        position,
        modifiers: Modifiers::none(),
        click_count: count,
        first_mouse: false,
    });
    vcx.simulate_event(MouseUpEvent {
        button,
        position,
        modifiers: Modifiers::none(),
        click_count: count,
    });
    settle(vcx);
}

fn selected(text: &Entity<TextInput>, vcx: &mut VisualTestContext) -> Option<String> {
    text.read_with(vcx, |text, _| text.selected_text())
}

fn menu_open(text: &Entity<TextInput>, vcx: &mut VisualTestContext) -> bool {
    let drawn = vcx.debug_bounds("text-menu Copy").is_some();
    assert_eq!(drawn, text.read_with(vcx, |text, _| text.menu_open()));
    drawn
}

#[test]
fn two_clicks_select_a_word_and_three_select_its_line() {
    let mut cx = TestAppContext::single();
    let (text, vcx) = window_of_a_field(&mut cx, two_lines);
    click(&text, vcx, MouseButton::Left, 1);
    assert_eq!(selected(&text, vcx), None);
    click(&text, vcx, MouseButton::Left, 2);
    assert_eq!(selected(&text, vcx).as_deref(), Some("highlighted"));
    click(&text, vcx, MouseButton::Left, 3);
    assert_eq!(selected(&text, vcx).as_deref(), Some("A highlighted line."));
}

#[test]
fn copy_in_the_menu_of_a_text_copies_the_selection_and_closes_the_menu() {
    let mut cx = TestAppContext::single();
    let (text, vcx) = window_of_a_field(&mut cx, two_lines);
    click(&text, vcx, MouseButton::Left, 3);
    click(&text, vcx, MouseButton::Right, 1);
    assert!(menu_open(&text, vcx));
    click_on(vcx, "text-menu Copy");
    assert_eq!(copied(vcx), "A highlighted line.");
    assert!(!menu_open(&text, vcx));

    click(&text, vcx, MouseButton::Right, 1);
    assert!(menu_open(&text, vcx));
    press(vcx, "escape");
    settle(vcx);
    assert!(!menu_open(&text, vcx));
}

#[test]
fn a_text_that_only_shows_takes_no_typing_but_copies() {
    let mut cx = TestAppContext::single();
    let (text, vcx) = window_of_a_field(&mut cx, two_lines);
    click(&text, vcx, MouseButton::Left, 1);
    for key in ["cmd-a", "x", "backspace", "cmd-c"] {
        press(vcx, &shortcut(key));
    }
    assert_eq!(copied(vcx), "A highlighted line.\nAnother one.");
}
