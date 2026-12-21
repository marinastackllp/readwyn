//! Widgets that many screens share: the tabs, the focus when it falls to the window, the
//! name of the screen while a sheet comes and goes, and the remove alert.

use crate::common;

use std::collections::HashMap;

use common::*;
use gpui::accesskit::{Node, NodeId, Role};
use gpui::{Focusable, TestAppContext, VisualTestContext};
use ryn_api::*;
use ryn_ui::window::Menu;

/// The id of the status that names the screen ("Library"), if it is in the tree.
fn screen_status(vcx: &mut VisualTestContext) -> Option<NodeId> {
    tree(vcx)
        .into_iter()
        .find(|(_, n)| n.role() == Role::Status && n.label() == Some("Library"))
        .map(|(id, _)| id)
}

/// A tab has its words as its name, and its texts are no nodes of their own: otherwise flat
/// review reads each tab twice ("All 21 All 21").
#[test]
fn a_tab_says_its_words_once() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_with(&mut cx, two_books());
    let nodes = tree(vcx);
    let tabs: Vec<(&NodeId, &Node)> = nodes
        .iter()
        .filter(|(_, n)| n.role() == Role::Tab)
        .collect();
    let all = tabs
        .iter()
        .find(|(_, n)| n.label().is_some_and(|l| l.starts_with("All")))
        .expect("the status tab All, with its words as its name");
    assert_eq!(all.1.is_selected(), Some(true));
    for (id, tab) in &tabs {
        let words: Vec<String> = under(&nodes, **id)
            .iter()
            .filter_map(|c| nodes.get(c))
            .filter_map(|n| n.label().or(n.value()).map(str::to_owned))
            .collect();
        assert!(
            words.is_empty(),
            "the tab {:?} holds the words {words:?}",
            tab.label()
        );
    }
}

/// A focus that falls to the window alone goes to the search of the library, for example
/// after a sheet or a menu closes. Orca says only "Readwyn frame" for the window, and a key
/// without a focused control reaches only the root of the window.
#[test]
fn a_focus_that_falls_to_the_window_goes_to_the_search() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_with(&mut cx, two_books());
    update(&view, vcx, |v, window, cx| {
        window.focus(&v.focus_handle(cx))
    });
    settle(vcx);
    assert!(on_a_field(vcx), "{:?}", focused(vcx));
}

/// The status with the name of the screen keeps its node while the screen stays, also when
/// a sheet or a menu comes or goes and while the reader types in the search. A screen
/// reader says a status that appears: with the id of its place under the window, the status
/// got a new id from each node before it, and Orca said "Library" again.
#[test]
fn the_name_of_the_screen_keeps_its_node_while_a_sheet_comes_and_goes() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_with(&mut cx, two_books());
    let before = screen_status(vcx).expect("the status names the screen");
    vcx.dispatch_action(ryn_ui::menus::ImportCalibre);
    settle(vcx);
    assert!(
        tree(vcx).values().any(|n| n.role() == Role::Dialog),
        "the import sheet is open"
    );
    assert_eq!(screen_status(vcx), Some(before), "while the sheet shows");
    press(vcx, "escape");
    assert!(
        tree(vcx).values().all(|n| n.role() != Role::Dialog),
        "the import sheet closed"
    );
    assert_eq!(screen_status(vcx), Some(before), "after the sheet closed");
}

/// The focus goes from the menu straight into the alert of "Remove from library…", on its
/// first button. If the first frame gives the focus to the layer of the alert, a node
/// without a name, Orca says only "Remove book push button" and not the question.
#[test]
fn the_remove_alert_takes_the_focus_in_one_move() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_with(&mut cx, two_books());
    update(&view, vcx, |v, _, cx| v.select_book(BookId(1), cx));
    settle(vcx);
    update(&view, vcx, |v, _, cx| v.toggle_menu(Menu::More, cx));
    settle(vcx);
    press(vcx, "end");
    assert!(
        focused(vcx).is_some_and(|(r, n)| r == Role::MenuItem && n.starts_with("Remove")),
        "{:?}",
        focused(vcx)
    );
    vcx.update(|window, _| window.a11y_take_focus_moves());
    press(vcx, "enter");
    let moves = vcx.update(|window, _| window.a11y_take_focus_moves());
    assert_eq!(focused(vcx), Some((Role::Button, "Remove book".to_owned())));
    let nodes = tree(vcx);
    let heard: Vec<(Role, String)> = moves
        .iter()
        .map(|id| {
            nodes
                .get(id)
                .map(|n| (n.role(), name(&nodes, n)))
                .unwrap_or((Role::Unknown, String::new()))
        })
        .collect();
    assert_eq!(
        heard,
        [(Role::Button, "Remove book".to_owned())],
        "the focus on its way into the alert"
    );
}

/// The nodes above `id`, the nearest first.
fn ancestors(nodes: &HashMap<NodeId, Node>, id: NodeId) -> Vec<NodeId> {
    let mut parent_of = HashMap::new();
    for (parent, node) in nodes {
        for child in node.children() {
            parent_of.insert(*child, *parent);
        }
    }
    let mut out = Vec::new();
    let mut at = id;
    while let Some(parent) = parent_of.get(&at) {
        out.push(*parent);
        at = *parent;
    }
    out
}

/// Orca says the name and the description of a dialog as the focus goes into it, and
/// nothing of an alert. So the alert of "Remove from library…" is a modal dialog with its
/// question as its name and its text as its description.
#[test]
fn the_remove_alert_says_its_question_as_the_focus_goes_into_it() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_book(&mut cx);
    update(&view, vcx, |v, _, cx| {
        v.state.book.ask_removal();
        cx.notify();
    });
    settle(vcx);
    let (title, text) = view
        .read_with(vcx, |v, _| v.state.book_remove_alert())
        .expect("the question of the alert");
    let nodes = tree(vcx);
    let focus = vcx
        .update(|window, _| window.a11y_focus())
        .expect("a node has the focus");
    assert_eq!(
        nodes.get(&focus).map(|n| (n.role(), name(&nodes, n))),
        Some((Role::Button, "Remove book".to_owned())),
        "the alert takes the focus"
    );
    let dialog = ancestors(&nodes, focus)
        .into_iter()
        .filter_map(|id| nodes.get(&id))
        .find(|n| matches!(n.role(), Role::Dialog | Role::AlertDialog))
        .expect("the button is in the alert");
    assert_eq!(
        dialog.role(),
        Role::Dialog,
        "Orca says a dialog that it goes into"
    );
    assert_eq!(dialog.label(), Some(title.as_str()));
    assert_eq!(dialog.description(), Some(text.as_str()));
    assert!(dialog.is_modal());
}
