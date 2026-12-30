use super::*;
use std::collections::HashSet;

use gpui::accesskit::{Action, ActionRequest, Live, Node, NodeId, Role, Toggled, TreeId};

pub fn ancestors(nodes: &HashMap<NodeId, Node>, id: NodeId) -> Vec<NodeId> {
    let mut out = Vec::new();
    let mut at = id;
    while let Some((parent, _)) = nodes.iter().find(|(_, n)| n.children().contains(&at)) {
        out.push(*parent);
        at = *parent;
    }
    out
}

pub fn button_description(nodes: &HashMap<NodeId, Node>, label: &str) -> String {
    nodes
        .values()
        .find(|n| n.role() == Role::Button && n.label() == Some(label))
        .unwrap_or_else(|| panic!("no button {label}"))
        .description()
        .unwrap_or_default()
        .to_owned()
}

pub fn button_expanded(vcx: &mut VisualTestContext, words: &str) -> Option<bool> {
    let nodes = tree(vcx);
    nodes
        .values()
        .find(|n| n.role() == Role::Button && name(&nodes, n) == words)
        .unwrap_or_else(|| panic!("no {words}: {:?}", names_of(&nodes, Role::Button)))
        .is_expanded()
}

pub fn buttons(vcx: &mut VisualTestContext) -> Vec<String> {
    let nodes = tree(vcx);
    nodes
        .values()
        .filter(|n| n.role() == Role::Button)
        .map(|n| name(&nodes, n))
        .collect()
}

pub fn caret(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext) -> Option<(u32, u32)> {
    read_reader(view, vcx, |r| r.model.place.a11y_caret)
}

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

pub fn description_of(nodes: &HashMap<NodeId, Node>, role: Role, label: &str) -> String {
    labeled(nodes, role, label)
        .unwrap_or_else(|| panic!("no {role:?} {label}"))
        .description()
        .unwrap_or_default()
        .to_owned()
}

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

pub fn dialog_of_sheet(nodes: &HashMap<NodeId, Node>) -> (NodeId, Node) {
    nodes
        .iter()
        .find(|(_, n)| n.role() == Role::Dialog)
        .map(|(id, n)| (*id, n.clone()))
        .expect("the sheet is a dialog")
}

pub fn shows_words(vcx: &mut VisualTestContext, words: &str) -> bool {
    tree(vcx).values().any(|n| {
        [n.label(), n.value(), n.description()]
            .into_iter()
            .flatten()
            .any(|text| text.contains(words))
    })
}

pub fn drawn(vcx: &mut VisualTestContext, text: String) -> bool {
    vcx.debug_bounds(leak(text)).is_some()
}

pub fn f1_words(vcx: &mut VisualTestContext) -> String {
    let before = statuses(vcx);
    press(vcx, "f1");
    let after = statuses(vcx);
    after
        .into_iter()
        .find(|s| !before.contains(s) && s.contains("F1 says these keys again"))
        .unwrap_or_else(|| panic!("F1 said nothing new: {:?}", statuses(vcx)))
}

pub fn find_in(nodes: &HashMap<NodeId, Node>, role: Role, start: &str) -> Option<Node> {
    nodes
        .values()
        .find(|n| n.role() == role && name(nodes, n).starts_with(start))
        .cloned()
}

pub fn find_node(vcx: &mut VisualTestContext, role: Role, start: &str) -> Option<Node> {
    let nodes = tree(vcx);
    nodes
        .values()
        .find(|n| n.role() == role && name(&nodes, n).starts_with(start))
        .cloned()
}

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

pub fn focused(vcx: &mut VisualTestContext) -> Option<(Role, String)> {
    let nodes = tree(vcx);
    let focus = vcx.update(|window, _| window.a11y_focus())?;
    let node = nodes.get(&focus)?;
    Some((node.role(), name(&nodes, node)))
}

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

pub fn focused_description(vcx: &mut VisualTestContext) -> Option<String> {
    let nodes = tree(vcx);
    let focus = vcx.update(|window, _| window.a11y_focus())?;
    nodes
        .get(&focus)
        .and_then(|node| node.description().map(str::to_owned))
}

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

pub fn focused_label(vcx: &mut VisualTestContext) -> Option<(Role, String)> {
    let nodes = tree(vcx);
    let focus = vcx.update(|window, _| window.a11y_focus())?;
    let node = nodes.get(&focus)?;
    Some((node.role(), node.label().unwrap_or_default().to_owned()))
}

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

pub fn focused_node(vcx: &mut VisualTestContext) -> Option<Node> {
    let nodes = tree(vcx);
    let focus = vcx.update(|window, _| window.a11y_focus())?;
    nodes.get(&focus).cloned()
}

pub fn focused_with_id(vcx: &mut VisualTestContext) -> Option<(NodeId, Role, String)> {
    let nodes = tree(vcx);
    let focus = vcx.update(|window, _| window.a11y_focus())?;
    let node = nodes.get(&focus)?;
    Some((focus, node.role(), name(&nodes, node)))
}

pub fn focused_with_selection(vcx: &mut VisualTestContext) -> Option<(Role, String, Option<bool>)> {
    let nodes = tree(vcx);
    let focus = vcx.update(|window, _| window.a11y_focus())?;
    let node = nodes.get(&focus)?;
    Some((node.role(), name(&nodes, node), node.is_selected()))
}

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

pub fn in_dialog(nodes: &HashMap<NodeId, Node>, roles: &[Role]) -> Vec<(Node, String)> {
    let (id, _) = dialog_of_sheet(nodes);
    subtree(nodes, id)
        .iter()
        .filter_map(|c| nodes.get(c))
        .filter(|n| roles.contains(&n.role()))
        .map(|n| (n.clone(), name(nodes, n)))
        .collect()
}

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

pub fn a11y_press(vcx: &mut VisualTestContext, id: NodeId) {
    a11y_ask(vcx, Action::Click, id);
    settle(vcx);
}

fn a11y_ask(vcx: &mut VisualTestContext, action: Action, id: NodeId) {
    let window = vcx.window_handle();
    let request = ActionRequest {
        action,
        target_tree: TreeId::ROOT,
        target_node: id,
        data: None,
    };
    vcx.before_frame(|cx| window.update(cx, |_, window, cx| window.a11y_perform(request, cx)))
        .expect("the window is open");
}

pub fn a11y_focus_on(vcx: &mut VisualTestContext, start: &str) {
    a11y_focus_on_one(vcx, start, |_| true);
}

/// The page behind a menu can have a button of the same name.
pub fn a11y_focus_on_role(vcx: &mut VisualTestContext, role: Role, start: &str) {
    a11y_focus_on_one(vcx, start, |of| of == role);
}

fn a11y_focus_on_one(vcx: &mut VisualTestContext, start: &str, wanted: impl Fn(Role) -> bool) {
    let nodes = tree(vcx);
    let found: Vec<NodeId> = nodes
        .iter()
        .filter(|(_, n)| wanted(n.role()))
        .filter(|(_, n)| n.supports_action(gpui::accesskit::Action::Focus))
        .filter(|(_, n)| name(&nodes, n).starts_with(start))
        .map(|(id, _)| *id)
        .collect();
    let [id] = found[..] else {
        panic!("{} controls start with {start:?}", found.len());
    };
    a11y_ask(vcx, Action::Focus, id);
    settle(vcx);
}

/// Runs no call that the click starts.
pub fn a11y_click(vcx: &mut VisualTestContext, id: NodeId) {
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
}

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

pub fn labeled<'a>(nodes: &'a HashMap<NodeId, Node>, role: Role, label: &str) -> Option<&'a Node> {
    nodes
        .values()
        .find(|n| n.role() == role && n.label() == Some(label))
}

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

pub fn live_status_words(vcx: &mut VisualTestContext, start: &str) -> Option<(NodeId, String)> {
    tree(vcx).into_iter().find_map(|(id, n)| {
        let label = n.label()?;
        (n.role() == Role::Status && n.live().is_some() && label.starts_with(start))
            .then(|| (id, label.to_owned()))
    })
}

/// Also a status with `Live::Off`, which a screen reader does not say when it shows.
pub fn live_statuses(vcx: &mut VisualTestContext) -> Vec<String> {
    tree(vcx)
        .values()
        .filter(|n| n.role() == Role::Status && n.live().is_some())
        .filter_map(|n| n.label().map(str::to_owned))
        .collect()
}

pub fn loose_texts_in(nodes: &HashMap<NodeId, Node>, holder: NodeId) -> Vec<String> {
    nodes
        .iter()
        .filter(|(id, n)| n.role() == Role::Label && ancestors(nodes, **id).contains(&holder))
        .map(|(_, n)| name(nodes, n))
        .filter(|w| !w.is_empty())
        .collect()
}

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

pub fn names_of(nodes: &HashMap<NodeId, Node>, role: Role) -> Vec<String> {
    nodes
        .values()
        .filter(|n| n.role() == role)
        .map(|n| name(nodes, n))
        .collect()
}

pub fn names_of_role(vcx: &mut VisualTestContext, role: Role) -> Vec<String> {
    let nodes = tree(vcx);
    nodes
        .values()
        .filter(|n| n.role() == role)
        .map(|n| name(&nodes, n))
        .collect()
}

pub fn node_named(vcx: &mut VisualTestContext, role: Role, name: &str) -> Option<Node> {
    tree(vcx)
        .into_values()
        .find(|n| n.role() == role && n.label() == Some(name))
}

pub fn node_of(nodes: &HashMap<NodeId, Node>, role: Role, start: &str) -> Node {
    nodes
        .values()
        .find(|n| n.role() == role && name(nodes, n).starts_with(start))
        .cloned()
        .unwrap_or_else(|| panic!("the {role:?} {start}"))
}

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

pub fn on_a_field(vcx: &mut VisualTestContext) -> bool {
    focused(vcx).is_some_and(|(r, _)| matches!(r, Role::TextInput | Role::SearchInput))
}

pub fn page_start(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext, index: usize) -> u32 {
    read_reader(view, vcx, |r| {
        r.layout(0)
            .and_then(|l| l.pages.get(index).map(|p| p.start))
    })
    .expect("the page is laid out")
}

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

pub fn read_texts(nodes: &HashMap<NodeId, Node>, words: &str) -> Vec<String> {
    nodes
        .values()
        .filter(|n| n.role() == Role::Label)
        .filter_map(|n| n.value().or(n.label()))
        .filter(|w| w.contains(words))
        .map(str::to_owned)
        .collect()
}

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

pub fn spoken_place(vcx: &mut VisualTestContext) -> Option<String> {
    live_statuses(vcx)
        .into_iter()
        .find(|l| l.starts_with("Page"))
}

pub fn starting<'a>(nodes: &'a HashMap<NodeId, Node>, role: Role, start: &str) -> Option<&'a Node> {
    nodes
        .values()
        .find(|n| n.role() == role && n.label().is_some_and(|l| l.starts_with(start)))
}

pub fn status_id(vcx: &mut VisualTestContext, words: &str) -> Option<NodeId> {
    tree(vcx)
        .into_iter()
        .find(|(_, n)| n.role() == Role::Status && n.live().is_some() && n.label() == Some(words))
        .map(|(id, _)| id)
}

pub fn statuses(vcx: &mut VisualTestContext) -> Vec<String> {
    tree(vcx)
        .into_values()
        .filter(|n| n.role() == Role::Status)
        .filter_map(|n| n.label().map(str::to_owned))
        .collect()
}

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

/// The translations above `root` do not count.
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

pub fn tree(vcx: &mut VisualTestContext) -> HashMap<NodeId, Node> {
    vcx.update(|window, _| window.a11y_nodes())
        .into_iter()
        .collect()
}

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

pub fn press_button(vcx: &mut VisualTestContext, start: &str) {
    let nodes = tree(vcx);
    let (id, _) = find_with_id(&nodes, Role::Button, start)
        .unwrap_or_else(|| panic!("no {start}: {:?}", names_of(&nodes, Role::Button)));
    a11y_press(vcx, id);
}

pub fn with_role(nodes: &HashMap<NodeId, Node>, role: Role) -> Vec<(&Node, String)> {
    nodes
        .values()
        .filter(|n| n.role() == role)
        .map(|n| (n, name(nodes, n)))
        .collect()
}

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
