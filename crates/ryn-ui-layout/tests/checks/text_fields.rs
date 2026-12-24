use crate::common;

use std::collections::HashMap;

use common::*;
use gpui::accesskit::{Node, NodeId, Role};
use gpui::{Focusable, TestAppContext, VisualTestContext};
use ryn_api::*;
use ryn_ui::window::LibraryWindow;

fn open_sheet(cx: &mut TestAppContext) -> (gpui::Entity<LibraryWindow>, &mut VisualTestContext) {
    let fake = Fake::new(vec![detail(row(1, "Middlemarch", &["George Eliot"]))]);
    let (view, vcx) = open(cx, fake, Appearance::default(), 1280., 800.);
    vcx.update(|window, _| window.set_a11y_forced(true));
    settle(vcx);
    update(&view, vcx, |v, _, cx| v.select_book(BookId(1), cx));
    update(&view, vcx, |v, window, cx| v.open_edit(window, cx));
    (view, vcx)
}

fn under(nodes: &HashMap<NodeId, Node>, id: NodeId) -> Vec<NodeId> {
    let mut all = Vec::new();
    for child in nodes
        .get(&id)
        .map(|n| n.children().to_vec())
        .unwrap_or_default()
    {
        all.push(child);
        all.extend(under(nodes, child));
    }
    all
}

fn focus_description(
    view: &gpui::Entity<LibraryWindow>,
    vcx: &mut VisualTestContext,
    text: &str,
) -> gpui::Entity<ryn_ui::input::TextInput> {
    let text = text.to_owned();
    update(view, vcx, move |v, _, cx| {
        v.edit_form_mut().expect("the sheet").values.description = text;
        v.edit_changed(cx);
    });
    let input = view.read_with(vcx, |v, _| v.edit_input("description").expect("the field"));
    let focused = input.clone();
    update(view, vcx, move |_, window, cx| {
        window.focus(&focused.focus_handle(cx))
    });
    input
}

fn field_runs(vcx: &mut VisualTestContext) -> (Node, Vec<(NodeId, String)>) {
    let nodes = tree(vcx);
    let focus = vcx
        .update(|window, _| window.a11y_focus())
        .expect("a focus");
    let field = nodes.get(&focus).expect("the focused field").clone();
    let runs = under(&nodes, focus)
        .into_iter()
        .filter_map(|id| nodes.get(&id).map(|n| (id, n)))
        .filter(|(_, n)| n.role() == Role::TextRun)
        .map(|(id, n)| (id, n.value().unwrap_or_default().to_owned()))
        .collect();
    (field, runs)
}

fn field_node(
    view: &gpui::Entity<LibraryWindow>,
    vcx: &mut VisualTestContext,
    name: &'static str,
) -> Node {
    let input = view.read_with(vcx, |v, _| v.edit_input(name).expect("the field"));
    let focused = input.clone();
    update(view, vcx, move |_, window, cx| {
        window.focus(&focused.focus_handle(cx))
    });
    field_runs(vcx).0
}

#[test]
fn a_multi_line_field_gives_its_lines_and_its_caret() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_sheet(&mut cx);
    focus_description(&view, vcx, "A calm book.\nSecond");
    vcx.simulate_input(" line");
    settle(vcx);
    let (field, runs) = field_runs(vcx);
    assert_eq!(field.role(), Role::MultilineTextInput);
    let texts: Vec<&str> = runs.iter().map(|(_, t)| t.as_str()).collect();
    assert_eq!(texts, ["A calm book.\n", "Second line"]);
    let caret = field.text_selection().expect("the caret of the field");
    assert_eq!(caret.focus.node, runs[1].0);
    assert_eq!(caret.focus.character_index, "Second line".len());
    assert_eq!(caret.anchor, caret.focus);
}

#[test]
fn a_wrapped_line_of_a_multi_line_field_gives_a_run_for_each_row() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_sheet(&mut cx);
    let text = "A calm book for hard days, read slowly by the window. ".repeat(12);
    let text = text.trim_end();
    focus_description(&view, vcx, text);
    let (_, runs) = field_runs(vcx);
    assert!(runs.len() > 1, "the line wraps: {runs:?}");
    let all: String = runs.iter().map(|(_, t)| t.as_str()).collect();
    assert_eq!(all, text);
}

#[test]
fn a_selection_of_a_multi_line_field_covers_its_runs() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_sheet(&mut cx);
    let input = focus_description(&view, vcx, "One line.\nTwo lines.");
    update(&view, vcx, move |_, _, cx| {
        input.update(cx, |input, cx| input.select_all_text(cx))
    });
    let (field, runs) = field_runs(vcx);
    assert_eq!(runs.len(), 2, "{runs:?}");
    let selection = field.text_selection().expect("the selection of the field");
    assert_eq!(
        (selection.anchor.node, selection.anchor.character_index),
        (runs[0].0, 0)
    );
    assert_eq!(
        (selection.focus.node, selection.focus.character_index),
        (runs[1].0, "Two lines.".len())
    );
}

#[test]
fn a_field_can_give_a_screen_reader_no_placeholder() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_sheet(&mut cx);
    let series = field_node(&view, vcx, "series");
    let label = series.label().expect("the label of the field").to_owned();
    let input = view.read_with(vcx, |v, _| v.edit_input("series").expect("the field"));
    let field = input.clone();
    update(&view, vcx, move |_, _, cx| {
        field.update(cx, |field, cx| {
            field.set_a11y_placeholder(None);
            cx.notify();
        })
    });
    let series = field_node(&view, vcx, "series");
    assert_eq!(series.placeholder(), None);
    assert_eq!(series.label(), Some(label.as_str()));
    let words = label.clone();
    update(&view, vcx, move |_, _, cx| {
        input.update(cx, |field, cx| {
            field.set_a11y_placeholder(Some(words.into()));
            cx.notify();
        })
    });
    let series = field_node(&view, vcx, "series");
    assert_eq!(series.placeholder(), Some(label.as_str()));
}

#[test]
fn a_pasted_paragraph_separator_breaks_the_line_of_a_multi_line_field_only() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_sheet(&mut cx);
    vcx.write_to_clipboard(gpui::ClipboardItem::new_string(
        "שלום\u{2029}abc\u{85}def\u{2028}ghi".into(),
    ));
    let description = focus_description(&view, vcx, "");
    press(vcx, &shortcut("cmd-v"));
    let text = description.read_with(vcx, |input, _| input.text());
    assert_eq!(text, "שלום\nabc\ndef\nghi");

    let series = view.read_with(vcx, |v, _| v.edit_input("series").expect("the field"));
    field_node(&view, vcx, "series");
    press(vcx, &shortcut("cmd-v"));
    let text = series.read_with(vcx, |input, _| input.text());
    assert_eq!(text, "שלום abc def ghi");
}

fn wrapped_paragraph(
    view: &gpui::Entity<LibraryWindow>,
    vcx: &mut VisualTestContext,
) -> (gpui::Entity<ryn_ui::input::TextInput>, Vec<String>) {
    let text = "A calm book for hard days, read slowly by the window. ".repeat(12);
    let input = focus_description(view, vcx, text.trim_end());
    let rows: Vec<String> = field_runs(vcx).1.into_iter().map(|(_, t)| t).collect();
    assert!(rows.len() > 4, "the line wraps: {rows:?}");
    (input, rows)
}

fn caret(
    input: &gpui::Entity<ryn_ui::input::TextInput>,
    vcx: &mut VisualTestContext,
) -> gpui::Bounds<gpui::Pixels> {
    input
        .read_with(vcx, |input, _| input.caret_bounds())
        .expect("the caret")
}

#[test]
fn down_from_the_start_of_a_wrapped_line_goes_to_the_start_of_each_row() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_sheet(&mut cx);
    let (input, rows) = wrapped_paragraph(&view, vcx);
    press(vcx, &shortcut("cmd-up"));
    let start = caret(&input, vcx);
    for row in 1..=3 {
        press(vcx, "down");
        let at = caret(&input, vcx);
        let down = start.size.height * row as f32;
        assert_eq!(at.origin, start.origin + gpui::point(gpui::px(0.), down));
    }
    let (field, runs) = field_runs(vcx);
    let focus = field
        .text_selection()
        .expect("the caret of the field")
        .focus;
    assert_eq!((focus.node, focus.character_index), (runs[3].0, 0));

    for _ in 0..3 {
        press(vcx, "up");
    }
    assert_eq!(caret(&input, vcx), start);
    for _ in 0..3 {
        press(vcx, "shift-down");
    }
    let selected = input.read_with(vcx, |input, _| input.selected_text());
    assert_eq!(selected, Some(rows[..3].concat()));
}

#[test]
fn a_click_at_an_end_of_a_wrapped_row_puts_the_caret_there_and_down_skips_no_row() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_sheet(&mut cx);
    let (input, _) = wrapped_paragraph(&view, vcx);
    let field = input
        .read_with(vcx, |input, _| input.text_bounds())
        .expect("the field is drawn");
    press(vcx, &shortcut("cmd-up"));
    let height = caret(&input, vcx).size.height;
    let middle = |row: usize| field.top() + height * (row as f32 + 0.5);

    vcx.simulate_click(
        gpui::point(field.left(), middle(1)),
        gpui::Modifiers::none(),
    );
    settle(vcx);
    let left = gpui::point(field.left(), field.top() + height);
    assert_eq!(caret(&input, vcx).origin, left);

    vcx.simulate_click(
        gpui::point(field.right() - gpui::px(1.), middle(0)),
        gpui::Modifiers::none(),
    );
    settle(vcx);
    let right = caret(&input, vcx);
    assert!(right.left() > field.center().x, "{right:?} in {field:?}");
    for row in 0..=3 {
        let at = caret(&input, vcx);
        assert_eq!(at.top(), field.top() + height * row as f32, "row {row}");
        press(vcx, "down");
    }
}
