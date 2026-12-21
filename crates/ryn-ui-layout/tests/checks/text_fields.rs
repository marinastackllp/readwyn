//! The text fields for a screen reader: the lines, the runs, the caret, and the selection
//! of a multi-line field, and a field without a placeholder.

use crate::common;

use std::collections::HashMap;

use common::*;
use gpui::accesskit::{Node, NodeId, Role};
use gpui::{Focusable, TestAppContext, VisualTestContext};
use ryn_api::*;
use ryn_ui::window::LibraryWindow;

/// The sheet Edit details of Middlemarch, with the tree for screen readers.
fn open_sheet(cx: &mut TestAppContext) -> (gpui::Entity<LibraryWindow>, &mut VisualTestContext) {
    let fake = Fake::new(vec![detail(row(1, "Middlemarch", &["George Eliot"]))]);
    let (view, vcx) = open(cx, fake, Appearance::default(), 1280., 800.);
    vcx.update(|window, _| window.set_a11y_forced(true));
    settle(vcx);
    update(&view, vcx, |v, _, cx| v.select_book(BookId(1), cx));
    update(&view, vcx, |v, window, cx| v.open_edit(window, cx));
    (view, vcx)
}

/// The nodes under `id`, without `id` itself, in the order of the tree.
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

/// Gives the description of the sheet the text `text` and the focus.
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

/// The focused field: its node, and its runs of text with their ids, in their order.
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

/// The node of the field `name` of the sheet.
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

/// After a review or a note is typed, a multi-line field gives each line as a run of text,
/// the line break with it, and the caret after the typed text. Otherwise Where Am I says
/// only the name of the field ("Write a note. entry."), and flat review reads the
/// placeholder.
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

/// A long line that wraps gives a run for each row, and the runs hold the whole text.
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

/// A selection of the whole text goes from the start of the first run to the end of the
/// last run.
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

/// A field can give a screen reader another placeholder than the one that it shows, or
/// none: Orca reads the placeholder "None" of an empty field as if it were its text
/// ("Series entry None.").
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
