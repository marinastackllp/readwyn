//! A press, Select All, and a move of the focus end the composition of an input method: its
//! text stays, and the next edit acts on the caret or the selection.

use gpui::{Entity, Modifiers, TestAppContext, VisualTestContext};

use super::super::*;

/// Two fields, one under the other, as in Edit details.
struct TwoFields {
    first: Entity<TextInput>,
    second: Entity<TextInput>,
}

impl Render for TwoFields {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .flex()
            .flex_col()
            .child(self.first.clone())
            .child(self.second.clone())
    }
}

/// The two fields in a window. The first one holds "one two" with the focus, and an input
/// method composes "녕" at its end.
fn composing(cx: &mut TestAppContext) -> (Entity<TextInput>, Entity<TextInput>, Cx<'_>) {
    cx.update(|cx| {
        crate::install(cx);
        crate::theme::apply(ryn_api::Appearance::default(), cx);
    });
    let (view, cx) = cx.add_window_view(|_, cx| TwoFields {
        first: cx.new(|cx| TextInput::new("", cx)),
        second: cx.new(|cx| TextInput::new("", cx)),
    });
    let (first, second) = view.read_with(cx, |v, _| (v.first.clone(), v.second.clone()));
    edit(&first, cx, |field, window, cx| {
        field.set_text("one two", cx);
        window.focus(&field.focus_handle);
        field.replace_and_mark_text_in_range(None, "녕", None, window, cx);
    });
    assert_eq!(text(&first, cx), "one two녕");
    assert!(marked(&first, cx));
    (first, second, cx)
}

type Cx<'a> = &'a mut VisualTestContext;

fn edit(
    field: &Entity<TextInput>,
    cx: Cx,
    change: impl FnOnce(&mut TextInput, &mut Window, &mut Context<TextInput>),
) {
    cx.update(|window, cx| field.update(cx, |field, cx| change(field, window, cx)));
    cx.run_until_parked();
}

/// Types `letter` as the platform gives it: without a range.
fn type_letter(field: &Entity<TextInput>, cx: Cx, letter: &str) {
    edit(field, cx, |field, window, cx| {
        field.replace_text_in_range(None, letter, window, cx)
    });
}

/// A press and a release at the start of the text of `field`.
fn press_at_start(field: &Entity<TextInput>, cx: Cx, button: MouseButton) {
    let bounds = field.read_with(cx, |field, _| field.text_bounds()).unwrap();
    let start = bounds.origin + gpui::point(px(0.5), bounds.size.height / 2.);
    cx.simulate_mouse_down(start, button, Modifiers::default());
    cx.simulate_mouse_up(start, button, Modifiers::default());
}

fn text(field: &Entity<TextInput>, cx: Cx) -> String {
    field.read_with(cx, |field, _| field.text())
}

fn marked(field: &Entity<TextInput>, cx: Cx) -> bool {
    field.read_with(cx, |field, _| field.marked_range.is_some())
}

#[test]
fn a_click_during_a_composition_moves_the_place_of_the_next_text() {
    let mut cx = TestAppContext::single();
    let (field, _, cx) = composing(&mut cx);
    press_at_start(&field, cx, MouseButton::Left);
    type_letter(&field, cx, "나");
    assert_eq!(text(&field, cx), "나one two녕");
}

#[test]
fn cut_after_a_right_click_during_a_composition_takes_the_clicked_word() {
    let mut cx = TestAppContext::single();
    let (field, _, cx) = composing(&mut cx);
    press_at_start(&field, cx, MouseButton::Right);
    edit(&field, cx, |field, window, cx| {
        assert_eq!(field.selected_text().as_deref(), Some("one"));
        field.run_menu(MenuCommand::Cut, window, cx);
    });
    assert_eq!(text(&field, cx), " two녕");
}

#[test]
fn cut_after_select_all_during_a_composition_takes_the_whole_text() {
    let mut cx = TestAppContext::single();
    let (field, _, cx) = composing(&mut cx);
    edit(&field, cx, |field, window, cx| {
        field.run_menu(MenuCommand::SelectAll, window, cx);
        field.run_menu(MenuCommand::Cut, window, cx);
    });
    assert_eq!(text(&field, cx), "");
}

#[test]
fn a_click_in_another_field_ends_the_composition() {
    let mut cx = TestAppContext::single();
    let (first, second, cx) = composing(&mut cx);
    press_at_start(&second, cx, MouseButton::Left);
    assert!(!marked(&first, cx));
    press_at_start(&first, cx, MouseButton::Left);
    type_letter(&first, cx, "x");
    assert_eq!(text(&first, cx), "xone two녕");
}

#[test]
fn a_move_of_the_focus_without_a_click_ends_the_composition() {
    let mut cx = TestAppContext::single();
    let (first, second, cx) = composing(&mut cx);
    edit(&second, cx, |field, window, _| {
        window.focus(&field.focus_handle)
    });
    assert!(!marked(&first, cx));
    assert_eq!(text(&first, cx), "one two녕");
}
