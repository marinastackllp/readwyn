//! Readers of the tree for screen readers: the focused node, the names, the roles,
//! and the live regions of the window.

use super::*;
use std::collections::HashSet;

use gpui::accesskit::{Live, Node, NodeId, Role, Toggled};

/// The nodes that hold `id`, from its parent up to the window.
pub fn ancestors(nodes: &HashMap<NodeId, Node>, id: NodeId) -> Vec<NodeId> {
    let mut out = Vec::new();
    let mut at = id;
    while let Some((parent, _)) = nodes.iter().find(|(_, n)| n.children().contains(&at)) {
        out.push(*parent);
        at = *parent;
    }
    out
}

/// The description of the button with the label `label`, or "" if it has none.
pub fn button_description(nodes: &HashMap<NodeId, Node>, label: &str) -> String {
    nodes
        .values()
        .find(|n| n.role() == Role::Button && n.label() == Some(label))
        .unwrap_or_else(|| panic!("no button {label}"))
        .description()
        .unwrap_or_default()
        .to_owned()
}

/// The names of the buttons of the tree.
pub fn buttons(vcx: &mut VisualTestContext) -> Vec<String> {
    let nodes = tree(vcx);
    nodes
        .values()
        .filter(|n| n.role() == Role::Button)
        .map(|n| name(&nodes, n))
        .collect()
}

/// The caret of the screen reader in the model: a chapter and an offset.
pub fn caret(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext) -> Option<(u32, u32)> {
    read_reader(view, vcx, |r| r.model.place.a11y_caret)
}

/// The ids of the node `id` and of every node in it.
pub fn collect_subtree(nodes: &HashMap<NodeId, Node>, id: NodeId, out: &mut HashSet<NodeId>) {
    if !out.insert(id) {
        return;
    }
    if let Some(node) = nodes.get(&id) {
        for child in node.children() {
            collect_subtree(nodes, *child, out);
        }
    }
}

/// The description of the node of `role` with the label `label`, or "" if it has none.
pub fn description_of(nodes: &HashMap<NodeId, Node>, role: Role, label: &str) -> String {
    labeled(nodes, role, label)
        .unwrap_or_else(|| panic!("no {role:?} {label}"))
        .description()
        .unwrap_or_default()
        .to_owned()
}

/// The description of the node of `role` whose name starts with `start`.
pub fn description_of_named(
    vcx: &mut VisualTestContext,
    role: Role,
    start: &str,
) -> Option<String> {
    let nodes = tree(vcx);
    let node = nodes
        .values()
        .find(|n| n.role() == role && name(&nodes, n).starts_with(start))
        .unwrap_or_else(|| panic!("no {role:?} {start:?}"));
    node.description().map(str::to_owned)
}

/// The dialog of the open sheet.
pub fn dialog_of_sheet(nodes: &HashMap<NodeId, Node>) -> (NodeId, Node) {
    nodes
        .iter()
        .find(|(_, n)| n.role() == Role::Dialog)
        .map(|(id, n)| (*id, n.clone()))
        .expect("the sheet is a dialog")
}

pub fn drawn(vcx: &mut VisualTestContext, text: String) -> bool {
    vcx.debug_bounds(leak(text)).is_some()
}

/// Presses F1 and returns the words of the status of the keys.
pub fn f1_words(vcx: &mut VisualTestContext) -> String {
    let before = statuses(vcx);
    press(vcx, "f1");
    let after = statuses(vcx);
    after
        .into_iter()
        .find(|s| !before.contains(s) && s.contains("F1 says these keys again"))
        .unwrap_or_else(|| panic!("F1 said nothing new: {:?}", statuses(vcx)))
}

/// The first node of `role` whose name starts with `start`.
pub fn find_in(nodes: &HashMap<NodeId, Node>, role: Role, start: &str) -> Option<Node> {
    nodes
        .values()
        .find(|n| n.role() == role && name(nodes, n).starts_with(start))
        .cloned()
}

/// The first node of `role` whose name starts with `start`.
pub fn find_node(vcx: &mut VisualTestContext, role: Role, start: &str) -> Option<Node> {
    let nodes = tree(vcx);
    nodes
        .values()
        .find(|n| n.role() == role && name(&nodes, n).starts_with(start))
        .cloned()
}

/// The first node of `role` whose name starts with `start`, with its id.
pub fn find_with_id<'a>(
    nodes: &'a HashMap<NodeId, Node>,
    role: Role,
    start: &str,
) -> Option<(NodeId, &'a Node)> {
    nodes
        .iter()
        .find(|(_, n)| n.role() == role && name(nodes, n).starts_with(start))
        .map(|(id, n)| (*id, n))
}

/// The node of the first action of the page of Middlemarch ("Read Middlemarch",
/// "Continue reading Middlemarch").
pub fn first_action(vcx: &mut VisualTestContext) -> Option<NodeId> {
    let nodes = tree(vcx);
    nodes
        .iter()
        .find(|(_, n)| {
            n.role() == Role::Button && {
                let words = name(&nodes, n);
                words == "Read Middlemarch" || words == "Continue reading Middlemarch"
            }
        })
        .map(|(id, _)| *id)
}

/// True if the focus is in the dialog named `dialog`.
pub fn focus_in_dialog(vcx: &mut VisualTestContext, dialog: &str) -> bool {
    let nodes = tree(vcx);
    let Some(focus) = vcx.update(|window, _| window.a11y_focus()) else {
        return false;
    };
    ancestors(&nodes, focus).into_iter().any(|id| {
        nodes
            .get(&id)
            .is_some_and(|n| n.role() == Role::Dialog && n.label() == Some(dialog))
    })
}

/// The focused node: its role and its name.
pub fn focused(vcx: &mut VisualTestContext) -> Option<(Role, String)> {
    let nodes = tree(vcx);
    let focus = vcx.update(|window, _| window.a11y_focus())?;
    let node = nodes.get(&focus)?;
    Some((node.role(), name(&nodes, node)))
}

/// The focused node: its role, its name, and its description.
pub fn focused_described(vcx: &mut VisualTestContext) -> Option<(Role, String, Option<String>)> {
    let nodes = tree(vcx);
    let focus = vcx.update(|window, _| window.a11y_focus())?;
    let node = nodes.get(&focus)?;
    Some((
        node.role(),
        name(&nodes, node),
        node.description().map(str::to_owned),
    ))
}

/// The description of the focused node.
pub fn focused_description(vcx: &mut VisualTestContext) -> Option<String> {
    let nodes = tree(vcx);
    let focus = vcx.update(|window, _| window.a11y_focus())?;
    nodes
        .get(&focus)
        .and_then(|node| node.description().map(str::to_owned))
}

/// The description of the focused node, or "" if it has none.
pub fn focused_description_or_empty(vcx: &mut VisualTestContext) -> String {
    let nodes = tree(vcx);
    let focus = vcx
        .update(|window, _| window.a11y_focus())
        .expect("a focus");
    nodes
        .get(&focus)
        .and_then(|n| n.description())
        .unwrap_or_default()
        .to_owned()
}

/// The focused node: its id, its role, its name, and its description.
pub fn focused_full(vcx: &mut VisualTestContext) -> Option<(NodeId, Role, String, Option<String>)> {
    let nodes = tree(vcx);
    let focus = vcx.update(|window, _| window.a11y_focus())?;
    let node = nodes.get(&focus)?;
    Some((
        focus,
        node.role(),
        name(&nodes, node),
        node.description().map(str::to_owned),
    ))
}

/// The focused node: its role and its name.
pub fn focused_label(vcx: &mut VisualTestContext) -> Option<(Role, String)> {
    let nodes = tree(vcx);
    let focus = vcx.update(|window, _| window.a11y_focus())?;
    let node = nodes.get(&focus)?;
    Some((node.role(), node.label().unwrap_or_default().to_owned()))
}

/// The focused node: its role, its name, and its description.
pub fn focused_label_described(
    vcx: &mut VisualTestContext,
) -> Option<(Role, String, Option<String>)> {
    let nodes = tree(vcx);
    let focus = vcx.update(|window, _| window.a11y_focus())?;
    let node = nodes.get(&focus)?;
    Some((
        node.role(),
        node.label().unwrap_or_default().to_owned(),
        node.description().map(str::to_owned),
    ))
}

/// The focused node itself.
pub fn focused_node(vcx: &mut VisualTestContext) -> Option<Node> {
    let nodes = tree(vcx);
    let focus = vcx.update(|window, _| window.a11y_focus())?;
    nodes.get(&focus).cloned()
}

/// The focused node: its id, its role, and its name.
pub fn focused_with_id(vcx: &mut VisualTestContext) -> Option<(NodeId, Role, String)> {
    let nodes = tree(vcx);
    let focus = vcx.update(|window, _| window.a11y_focus())?;
    let node = nodes.get(&focus)?;
    Some((focus, node.role(), name(&nodes, node)))
}

/// The focused node: its role, its name, and whether it is selected.
pub fn focused_with_selection(vcx: &mut VisualTestContext) -> Option<(Role, String, Option<bool>)> {
    let nodes = tree(vcx);
    let focus = vcx.update(|window, _| window.a11y_focus())?;
    let node = nodes.get(&focus)?;
    Some((node.role(), name(&nodes, node), node.is_selected()))
}

/// The place of the footer: its words, and true if a screen reader hears a change of it as
/// news (a live status that is not off).
pub fn footer_place(vcx: &mut VisualTestContext) -> Option<(String, bool)> {
    tree(vcx)
        .values()
        .find(|n| n.role() == Role::Status && n.label().is_some_and(|l| l.ends_with('%')))
        .map(|n| {
            (
                n.label().unwrap_or_default().to_owned(),
                n.live().is_some_and(|live| live != Live::Off),
            )
        })
}

/// The nodes of `roles` in the dialog, with their names.
pub fn in_dialog(nodes: &HashMap<NodeId, Node>, roles: &[Role]) -> Vec<(Node, String)> {
    let (id, _) = dialog_of_sheet(nodes);
    subtree(nodes, id)
        .iter()
        .filter_map(|c| nodes.get(c))
        .filter(|n| roles.contains(&n.role()))
        .map(|n| (n.clone(), name(nodes, n)))
        .collect()
}

/// The ids of the nodes in the node `id`, not the node itself.
pub fn inside(nodes: &HashMap<NodeId, Node>, id: NodeId) -> Vec<NodeId> {
    let mut found = Vec::new();
    let mut open: Vec<NodeId> = nodes
        .get(&id)
        .map(|n| n.children().to_vec())
        .unwrap_or_default();
    while let Some(at) = open.pop() {
        let Some(node) = nodes.get(&at) else {
            continue;
        };
        found.push(at);
        open.extend(node.children().iter().copied());
    }
    found
}

/// The screen reader presses node `id` (`AXPress` on macOS, the action Click of AccessKit),
/// and the window settles.
pub fn a11y_press(vcx: &mut VisualTestContext, id: NodeId) {
    vcx.update(|window, cx| {
        window.a11y_perform(
            gpui::accesskit::ActionRequest {
                action: gpui::accesskit::Action::Click,
                target_tree: gpui::accesskit::TreeId::ROOT,
                target_node: id,
                data: None,
            },
            cx,
        )
    });
    settle(vcx);
}

/// The top left corner of the box of node `id` in the window: the translations of the
/// nodes above it move its box.
pub fn placed(nodes: &HashMap<NodeId, Node>, id: NodeId) -> Option<(f64, f64)> {
    fn walk(
        nodes: &HashMap<NodeId, Node>,
        at: NodeId,
        (x, y): (f64, f64),
        id: NodeId,
    ) -> Option<(f64, f64)> {
        let node = nodes.get(&at)?;
        let coeffs = node.transform().map_or([0.0; 6], |t| t.as_coeffs());
        let (x, y) = (x + coeffs[4], y + coeffs[5]);
        if at == id {
            let bounds = node.bounds().unwrap_or_default();
            return Some((x + bounds.x0, y + bounds.y0));
        }
        node.children()
            .iter()
            .find_map(|child| walk(nodes, *child, (x, y), id))
    }
    let root = nodes
        .keys()
        .find(|k| !nodes.values().any(|n| n.children().contains(k)))?;
    walk(nodes, *root, (0.0, 0.0), id)
}

/// The first node of `role` with the label `label`.
pub fn labeled<'a>(nodes: &'a HashMap<NodeId, Node>, role: Role, label: &str) -> Option<&'a Node> {
    nodes
        .values()
        .find(|n| n.role() == role && n.label() == Some(label))
}

/// The live names of `nodes` (as [`said`]), with the id of each node.
pub fn live_names(nodes: &HashMap<NodeId, Node>) -> Vec<(NodeId, String)> {
    fn walk(
        nodes: &HashMap<NodeId, Node>,
        id: NodeId,
        live: bool,
        out: &mut Vec<(NodeId, String)>,
    ) {
        let Some(node) = nodes.get(&id) else {
            return;
        };
        let live = match node.live() {
            Some(Live::Off) => false,
            Some(_) => true,
            None => live,
        };
        if live && let Some(words) = node.label().or(node.value()) {
            out.push((id, words.to_owned()));
        }
        for child in node.children() {
            walk(nodes, *child, live, out);
        }
    }
    let root = nodes
        .iter()
        .find(|(_, n)| n.role() == Role::Window)
        .map(|(id, _)| *id)
        .expect("the window");
    let mut out = Vec::new();
    walk(nodes, root, false, &mut out);
    out
}

/// The node of a live status whose label starts with `start`.
pub fn live_status(vcx: &mut VisualTestContext, start: &str) -> Option<NodeId> {
    tree(vcx)
        .into_iter()
        .find(|(_, n)| {
            n.role() == Role::Status
                && n.live().is_some()
                && n.label().is_some_and(|l| l.starts_with(start))
        })
        .map(|(id, _)| id)
}

/// The id and the words of the live status whose label starts with `start`.
pub fn live_status_words(vcx: &mut VisualTestContext, start: &str) -> Option<(NodeId, String)> {
    tree(vcx).into_iter().find_map(|(id, n)| {
        let label = n.label()?;
        (n.role() == Role::Status && n.live().is_some() && label.starts_with(start))
            .then(|| (id, label.to_owned()))
    })
}

/// The names of the live statuses: what a screen reader says when they show.
pub fn live_statuses(vcx: &mut VisualTestContext) -> Vec<String> {
    tree(vcx)
        .values()
        .filter(|n| n.role() == Role::Status && n.live().is_some())
        .filter_map(|n| n.label().map(str::to_owned))
        .collect()
}

/// The words of each text node (`Role::Label`) in the node `holder`: the loose text that
/// Orca reads when the focus goes into a panel or a dialog.
pub fn loose_texts_in(nodes: &HashMap<NodeId, Node>, holder: NodeId) -> Vec<String> {
    nodes
        .iter()
        .filter(|(id, n)| n.role() == Role::Label && ancestors(nodes, **id).contains(&holder))
        .map(|(_, n)| name(nodes, n))
        .filter(|w| !w.is_empty())
        .collect()
}

/// The texts of three words or more in the dialog that are not in a control: Orca reads
/// them when the focus goes into the dialog, in place of its description.
pub fn loose_texts_of_dialog(nodes: &HashMap<NodeId, Node>) -> Vec<String> {
    let (id, _) = dialog_of_sheet(nodes);
    let in_controls: Vec<NodeId> = subtree(nodes, id)
        .iter()
        .filter(|c| {
            nodes.get(c).is_some_and(|n| {
                matches!(
                    n.role(),
                    Role::TextInput
                        | Role::MultilineTextInput
                        | Role::Button
                        | Role::CheckBox
                        | Role::RadioButton
                        | Role::Tab
                        | Role::MenuItem
                        | Role::MenuItemRadio
                        | Role::MenuItemCheckBox
                )
            })
        })
        .flat_map(|c| subtree(nodes, *c))
        .collect();
    subtree(nodes, id)
        .iter()
        .filter(|c| !in_controls.contains(c))
        .filter_map(|c| nodes.get(c))
        .filter(|n| n.role() == Role::Label)
        .filter_map(|n| n.label().or(n.value()))
        .filter(|words| words.split_whitespace().count() >= 3)
        .map(str::to_owned)
        .collect()
}

/// The words of a node: its label, else its value, else the words of the labels in it,
/// as a screen reader names a button from its contents.
pub fn name(nodes: &HashMap<NodeId, Node>, node: &Node) -> String {
    if let Some(words) = node.label().or(node.value()) {
        return words.trim().to_owned();
    }
    node.children()
        .iter()
        .filter_map(|c| nodes.get(c))
        .map(|c| name(nodes, c))
        .filter(|w| !w.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

/// The names of the nodes of `role`, for the messages of the tests.
pub fn names_of(nodes: &HashMap<NodeId, Node>, role: Role) -> Vec<String> {
    nodes
        .values()
        .filter(|n| n.role() == role)
        .map(|n| name(nodes, n))
        .collect()
}

/// The names of the nodes of `role`.
pub fn names_of_role(vcx: &mut VisualTestContext, role: Role) -> Vec<String> {
    let nodes = tree(vcx);
    nodes
        .values()
        .filter(|n| n.role() == role)
        .map(|n| name(&nodes, n))
        .collect()
}

/// The node of `role` whose name is `name`.
pub fn node_named(vcx: &mut VisualTestContext, role: Role, name: &str) -> Option<Node> {
    tree(vcx)
        .into_values()
        .find(|n| n.role() == role && n.label() == Some(name))
}

/// The node of `role` whose name starts with `start`.
pub fn node_of(nodes: &HashMap<NodeId, Node>, role: Role, start: &str) -> Node {
    nodes
        .values()
        .find(|n| n.role() == role && name(nodes, n).starts_with(start))
        .cloned()
        .unwrap_or_else(|| panic!("the {role:?} {start}"))
}

/// The nodes inside the node `id`, at any depth.
pub fn nodes_inside(nodes: &HashMap<NodeId, Node>, id: NodeId) -> Vec<&Node> {
    let mut out = Vec::new();
    let mut next = vec![id];
    while let Some(id) = next.pop() {
        let Some(node) = nodes.get(&id) else {
            continue;
        };
        for child in node.children() {
            if let Some(c) = nodes.get(child) {
                out.push(c);
            }
            next.push(*child);
        }
    }
    out
}

/// True if the focus is on a text field: the search of the library.
pub fn on_a_field(vcx: &mut VisualTestContext) -> bool {
    focused(vcx).is_some_and(|(r, _)| matches!(r, Role::TextInput | Role::SearchInput))
}

/// The start of page `index` of the chapter.
pub fn page_start(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext, index: usize) -> u32 {
    read_reader(view, vcx, |r| {
        r.layout(0)
            .and_then(|l| l.pages.get(index).map(|p| p.start))
    })
    .expect("the page is laid out")
}

/// The radio buttons in the radio group `group`: their names and states.
pub fn radios(nodes: &HashMap<NodeId, Node>, group: &str) -> Vec<(String, Option<Toggled>)> {
    let Some((id, _)) = nodes
        .iter()
        .find(|(_, n)| n.role() == Role::RadioGroup && n.label() == Some(group))
    else {
        return Vec::new();
    };
    subtree(nodes, *id)
        .iter()
        .filter_map(|c| nodes.get(c))
        .filter(|n| n.role() == Role::RadioButton)
        .map(|n| (name(nodes, n), n.toggled()))
        .collect()
}

/// The texts of the tree that hold `words`: what Orca reads as the loose texts of a group.
pub fn read_texts(nodes: &HashMap<NodeId, Node>, words: &str) -> Vec<String> {
    nodes
        .values()
        .filter(|n| n.role() == Role::Label)
        .filter_map(|n| n.value().or(n.label()))
        .filter(|w| w.contains(words))
        .map(str::to_owned)
        .collect()
}

/// Each name that a screen reader speaks as it shows: a named node that is live, or that
/// is in a live node and does not turn it off.
pub fn said(vcx: &mut VisualTestContext) -> Vec<String> {
    fn walk(nodes: &HashMap<NodeId, Node>, id: NodeId, live: bool, out: &mut Vec<String>) {
        let Some(node) = nodes.get(&id) else {
            return;
        };
        let live = match node.live() {
            Some(Live::Off) => false,
            Some(_) => true,
            None => live,
        };
        if live && let Some(words) = node.label().or(node.value()) {
            out.push(words.to_owned());
        }
        for child in node.children() {
            walk(nodes, *child, live, out);
        }
    }
    let nodes = tree(vcx);
    let root = nodes
        .iter()
        .find(|(_, n)| n.role() == Role::Window)
        .map(|(id, _)| *id)
        .expect("the window");
    let mut out = Vec::new();
    walk(&nodes, root, false, &mut out);
    out
}

/// The place that the footer says after a turn ("Pages 1 to 2 of 30, 0%").
pub fn spoken_place(vcx: &mut VisualTestContext) -> Option<String> {
    live_statuses(vcx)
        .into_iter()
        .find(|l| l.starts_with("Page"))
}

/// The first node of `role` whose label starts with `start`.
pub fn starting<'a>(nodes: &'a HashMap<NodeId, Node>, role: Role, start: &str) -> Option<&'a Node> {
    nodes
        .values()
        .find(|n| n.role() == role && n.label().is_some_and(|l| l.starts_with(start)))
}

/// The id of the live status that says `words`.
pub fn status_id(vcx: &mut VisualTestContext, words: &str) -> Option<NodeId> {
    tree(vcx)
        .into_iter()
        .find(|(_, n)| n.role() == Role::Status && n.live().is_some() && n.label() == Some(words))
        .map(|(id, _)| id)
}

/// The labels of every live status, for the messages of the tests.
pub fn statuses(vcx: &mut VisualTestContext) -> Vec<String> {
    tree(vcx)
        .into_values()
        .filter(|n| n.role() == Role::Status)
        .filter_map(|n| n.label().map(str::to_owned))
        .collect()
}

/// The ids of `id` and of every node in it.
pub fn subtree(nodes: &HashMap<NodeId, Node>, id: NodeId) -> Vec<NodeId> {
    let mut all = vec![id];
    let mut i = 0;
    while i < all.len() {
        if let Some(node) = nodes.get(&all[i]) {
            all.extend(node.children().iter().copied());
        }
        i += 1;
    }
    all
}

pub fn tile(vcx: &mut VisualTestContext, id: u64) -> Bounds<Pixels> {
    let name: &'static str = Box::leak(format!("tile {id}").into_boxed_str());
    bounds(vcx, name)
}

/// How many times Orca can say `words` from the tree: each label, value, and description
/// that holds them counts once. A label node gives its label as its value too
/// (`vendor/gpui/src/a11y.rs`): it counts once.
pub fn times_said(nodes: &HashMap<NodeId, Node>, words: &str) -> usize {
    nodes
        .values()
        .map(|n| {
            let label = n.label().filter(|l| l.contains(words));
            let value = n.value().filter(|v| v.contains(words) && Some(*v) != label);
            let description = n.description().filter(|d| d.contains(words));
            [label, value, description].iter().flatten().count()
        })
        .sum()
}

/// The runs of text under `root` (and `root` itself), in the order of the tree, with their
/// boxes in the window: the translations of `root` and of the nodes under it move their
/// boxes. The translations above `root` do not count: the document of a page has none.
pub fn placed_runs_under(
    nodes: &HashMap<NodeId, Node>,
    root: NodeId,
) -> Vec<(NodeId, String, gpui::accesskit::Rect)> {
    fn walk(
        nodes: &HashMap<NodeId, Node>,
        id: NodeId,
        at: (f64, f64),
        out: &mut Vec<(NodeId, String, gpui::accesskit::Rect)>,
    ) {
        let Some(node) = nodes.get(&id) else {
            return;
        };
        let at = match node.transform() {
            Some(t) => {
                let [_, _, _, _, x, y] = t.as_coeffs();
                (at.0 + x, at.1 + y)
            }
            None => at,
        };
        if node.role() == Role::TextRun {
            let b = node.bounds().unwrap_or_default();
            let placed =
                gpui::accesskit::Rect::new(b.x0 + at.0, b.y0 + at.1, b.x1 + at.0, b.y1 + at.1);
            out.push((id, node.value().unwrap_or_default().to_owned(), placed));
        }
        for child in node.children() {
            walk(nodes, *child, at, out);
        }
    }
    let mut runs = Vec::new();
    walk(nodes, root, (0.0, 0.0), &mut runs);
    runs
}

/// The tree of the last frame, by id.
pub fn tree(vcx: &mut VisualTestContext) -> HashMap<NodeId, Node> {
    vcx.update(|window, _| window.a11y_nodes())
        .into_iter()
        .collect()
}

/// The nodes under `id`, without `id` itself.
pub fn under(nodes: &HashMap<NodeId, Node>, id: NodeId) -> Vec<NodeId> {
    let mut all: Vec<NodeId> = nodes
        .get(&id)
        .map(|n| n.children().to_vec())
        .unwrap_or_default();
    let mut i = 0;
    while i < all.len() {
        if let Some(node) = nodes.get(&all[i]) {
            all.extend(node.children().iter().copied());
        }
        i += 1;
    }
    all
}

/// Presses the button whose name starts with `start`, as a screen reader does.
pub fn press_button(vcx: &mut VisualTestContext, start: &str) {
    let nodes = tree(vcx);
    let (id, _) = find_with_id(&nodes, Role::Button, start)
        .unwrap_or_else(|| panic!("no {start}: {:?}", names_of(&nodes, Role::Button)));
    a11y_press(vcx, id);
}

/// The nodes of `role` with their names.
pub fn with_role(nodes: &HashMap<NodeId, Node>, role: Role) -> Vec<(&Node, String)> {
    nodes
        .values()
        .filter(|n| n.role() == role)
        .map(|n| (n, name(nodes, n)))
        .collect()
}

/// The library with books 1 to 3 selected.
pub fn with_selection(
    cx: &mut TestAppContext,
) -> (gpui::Entity<LibraryWindow>, &mut VisualTestContext) {
    let (view, vcx) = open_with(cx, three_books());
    update(&view, vcx, |v, _, cx| {
        for id in [1, 2, 3] {
            v.state.selection.toggle(BookId(id));
        }
        cx.notify();
    });
    settle(vcx);
    (view, vcx)
}
