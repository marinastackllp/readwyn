//! Readwyn: the last pass over the accessibility tree of a frame (READWYN.md, "The change:
//! a tree for screen readers").
//!
//! - A row with a click listener that holds one check box, switch, or radio button, and
//!   no other control, is that control: the screen reader hears one control with the text
//!   of the row as its name, not a button with a control in it.
//! - A control without a name takes the text in it, else (a check box or a radio
//!   button) the text after it, else the text before it: the label of a row or a field.
//! - A dialog without a name takes its first text: its title.
//! - A menu without a name takes its first text outside its items: its heading. Each item
//!   of a menu has its place among the items, and the menu their count.

use accesskit::{Node, NodeId, Role};
use collections::{FxHashMap, FxHashSet};

/// The roles that a screen reader announces as a control, and that need a name.
fn is_control(role: Role) -> bool {
    matches!(
        role,
        Role::Button
            | Role::DefaultButton
            | Role::CheckBox
            | Role::Switch
            | Role::RadioButton
            | Role::Link
            | Role::MenuItem
            | Role::MenuItemCheckBox
            | Role::MenuItemRadio
            | Role::Tab
            | Role::TextInput
            | Role::MultilineTextInput
            | Role::SearchInput
            | Role::ComboBox
            | Role::Slider
            | Role::SpinButton
            | Role::ListBoxOption
            | Role::DisclosureTriangle
    )
}

/// The roles that take the text in them as their name (`accesskit_consumer`).
fn named_by_contents(role: Role) -> bool {
    matches!(
        role,
        Role::Button
            | Role::CheckBox
            | Role::DefaultButton
            | Role::Link
            | Role::MenuItem
            | Role::MenuItemCheckBox
            | Role::MenuItemRadio
            | Role::RadioButton
    )
}

fn is_toggle(role: Role) -> bool {
    matches!(role, Role::CheckBox | Role::Switch | Role::RadioButton)
}

struct Tree {
    index: FxHashMap<NodeId, usize>,
    parent: FxHashMap<NodeId, NodeId>,
}

impl Tree {
    fn new(nodes: &[(NodeId, Node)]) -> Self {
        let mut index = FxHashMap::default();
        let mut parent = FxHashMap::default();
        for (i, (id, node)) in nodes.iter().enumerate() {
            index.insert(*id, i);
            for child in node.children() {
                parent.insert(*child, *id);
            }
        }
        Self { index, parent }
    }
}

fn descendants(nodes: &[(NodeId, Node)], tree: &Tree, id: NodeId, out: &mut Vec<NodeId>) {
    let Some(&i) = tree.index.get(&id) else {
        return;
    };
    for child in nodes[i].1.children() {
        out.push(*child);
        descendants(nodes, tree, *child, out);
    }
}

/// The text of the labels in the subtree of `id`, without the text inside controls.
fn text_of(nodes: &[(NodeId, Node)], tree: &Tree, id: NodeId, out: &mut Vec<String>) {
    let Some(&i) = tree.index.get(&id) else {
        return;
    };
    let node = &nodes[i].1;
    if node.role() == Role::Label {
        if let Some(value) = node.value() {
            out.push(value.to_string());
        }
        return;
    }
    if is_control(node.role()) {
        return;
    }
    for child in node.children() {
        text_of(nodes, tree, *child, out);
    }
}

fn has_name(nodes: &[(NodeId, Node)], tree: &Tree, id: NodeId) -> bool {
    let Some(&i) = tree.index.get(&id) else {
        return true;
    };
    let node = &nodes[i].1;
    if node.label().is_some() || node.role() == Role::Label {
        return true;
    }
    if named_by_contents(node.role()) {
        let mut text = Vec::new();
        for child in node.children() {
            text_of(nodes, tree, *child, &mut text);
        }
        return !text.is_empty();
    }
    false
}

/// The text before `id`: the labels of the nearest earlier sibling with text, of the node
/// or of one of its three nearest ancestors.
fn text_before(nodes: &[(NodeId, Node)], tree: &Tree, id: NodeId) -> Option<String> {
    let mut current = id;
    for _ in 0..4 {
        let parent = *tree.parent.get(&current)?;
        let siblings = nodes[*tree.index.get(&parent)?].1.children();
        let at = siblings.iter().position(|c| *c == current)?;
        for sibling in siblings[..at].iter().rev() {
            let mut text = Vec::new();
            text_of(nodes, tree, *sibling, &mut text);
            if !text.is_empty() {
                text.truncate(2);
                return Some(text.join(", "));
            }
        }
        current = parent;
    }
    None
}

/// The text after `id` among its siblings, before the next control: the label of a check
/// box or a radio button, which follows it.
fn text_after(nodes: &[(NodeId, Node)], tree: &Tree, id: NodeId) -> Option<String> {
    let parent = *tree.parent.get(&id)?;
    let siblings = nodes[*tree.index.get(&parent)?].1.children();
    let at = siblings.iter().position(|c| *c == id)?;
    for sibling in &siblings[at + 1..] {
        let i = *tree.index.get(sibling)?;
        if is_control(nodes[i].1.role()) {
            return None;
        }
        let mut text = Vec::new();
        text_of(nodes, tree, *sibling, &mut text);
        if !text.is_empty() {
            text.truncate(2);
            return Some(text.join(", "));
        }
    }
    None
}

fn is_menu_item(role: Role) -> bool {
    matches!(
        role,
        Role::MenuItem | Role::MenuItemCheckBox | Role::MenuItemRadio
    )
}

/// The items of the menu `id` in their order, without the items of a menu in it.
fn menu_items(nodes: &[(NodeId, Node)], tree: &Tree, id: NodeId, out: &mut Vec<NodeId>) {
    let Some(&i) = tree.index.get(&id) else {
        return;
    };
    for child in nodes[i].1.children() {
        let Some(&c) = tree.index.get(child) else {
            continue;
        };
        let role = nodes[c].1.role();
        if is_menu_item(role) {
            out.push(*child);
        } else if role != Role::Menu {
            menu_items(nodes, tree, *child, out);
        }
    }
}

pub(crate) fn finish(nodes: &mut Vec<(NodeId, Node)>, auto_buttons: &FxHashSet<NodeId>) {
    if nodes.is_empty() {
        return;
    }
    let tree = Tree::new(nodes);
    let mut removed: FxHashSet<NodeId> = FxHashSet::default();

    // A row that holds one toggle and no other control is that toggle.
    for id in auto_buttons {
        let mut inside = Vec::new();
        descendants(nodes, &tree, *id, &mut inside);
        let controls: Vec<NodeId> = inside
            .iter()
            .copied()
            .filter(|c| {
                tree.index
                    .get(c)
                    .is_some_and(|&i| is_control(nodes[i].1.role()))
            })
            .collect();
        let [toggle] = controls[..] else {
            continue;
        };
        let Some(&t) = tree.index.get(&toggle) else {
            continue;
        };
        if !is_toggle(nodes[t].1.role()) {
            continue;
        }
        let role = nodes[t].1.role();
        let toggled = nodes[t].1.toggled();
        let Some(&parent) = tree.parent.get(&toggle) else {
            continue;
        };
        let mut gone = vec![toggle];
        descendants(nodes, &tree, toggle, &mut gone);
        removed.extend(gone);
        if let Some(&p) = tree.index.get(&parent) {
            let children: Vec<NodeId> = nodes[p]
                .1
                .children()
                .iter()
                .copied()
                .filter(|c| *c != toggle)
                .collect();
            nodes[p].1.set_children(children);
        }
        if let Some(&r) = tree.index.get(id) {
            let row = &mut nodes[r].1;
            row.set_role(role);
            if let Some(toggled) = toggled {
                row.set_toggled(toggled);
            }
        }
    }

    // A control without a name takes the text before it.
    let tree = Tree::new(nodes);
    let mut names = Vec::new();
    for (id, node) in nodes.iter() {
        if removed.contains(id) || !is_control(node.role()) {
            continue;
        }
        if has_name(nodes, &tree, *id) {
            continue;
        }
        // The text in the control names it (a tab, a menu row); else the text before it.
        let mut inside = Vec::new();
        for child in node.children() {
            text_of(nodes, &tree, *child, &mut inside);
        }
        if !inside.is_empty() {
            names.push((*id, inside.join(" ")));
            continue;
        }
        // A check box or a radio button: its label follows it.
        if is_toggle(node.role())
            && let Some(text) = text_after(nodes, &tree, *id)
        {
            names.push((*id, text));
            continue;
        }
        if let Some(text) = text_before(nodes, &tree, *id) {
            names.push((*id, text));
        }
    }
    // A dialog without a name takes its first text: its title.
    for (id, node) in nodes.iter() {
        if !matches!(node.role(), Role::Dialog | Role::AlertDialog) || node.label().is_some() {
            continue;
        }
        let mut text = Vec::new();
        text_of(nodes, &tree, *id, &mut text);
        if let Some(first) = text.into_iter().next() {
            names.push((*id, first));
        }
    }
    // A menu without a name takes its first text outside its items: its heading.
    for (id, node) in nodes.iter() {
        if node.role() != Role::Menu || node.label().is_some() || removed.contains(id) {
            continue;
        }
        let mut text = Vec::new();
        text_of(nodes, &tree, *id, &mut text);
        if let Some(first) = text.into_iter().next() {
            names.push((*id, first));
        }
    }
    for (id, text) in names {
        if let Some(&i) = tree.index.get(&id) {
            nodes[i].1.set_label(text);
        }
    }

    // Each item of a menu has its place among the items of the menu, and the menu their
    // count: a screen reader counted the children of the parent, a heading and a rule too.
    let menus: Vec<NodeId> = nodes
        .iter()
        .filter(|(id, node)| node.role() == Role::Menu && !removed.contains(id))
        .map(|(id, _)| *id)
        .collect();
    for menu in menus {
        let mut items = Vec::new();
        menu_items(nodes, &tree, menu, &mut items);
        items.retain(|id| !removed.contains(id));
        let count = items.len();
        if count == 0 {
            continue;
        }
        for (place, item) in items.iter().enumerate() {
            if let Some(&i) = tree.index.get(item) {
                let node = &mut nodes[i].1;
                if node.position_in_set().is_none() {
                    node.set_position_in_set(place);
                    node.set_size_of_set(count);
                }
            }
        }
        if let Some(&m) = tree.index.get(&menu)
            && nodes[m].1.size_of_set().is_none()
        {
            nodes[m].1.set_size_of_set(count);
        }
    }

    if !removed.is_empty() {
        nodes.retain(|(id, _)| !removed.contains(id));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn label(text: &str) -> Node {
        let mut node = Node::new(Role::Label);
        node.set_value(text.to_string());
        node
    }

    #[test]
    fn a_row_with_one_switch_is_the_switch_and_a_switch_takes_the_text_before_it() {
        let mut root = Node::new(Role::Window);
        root.set_children(vec![NodeId(1), NodeId(4), NodeId(5)]);
        let mut row = Node::new(Role::Button);
        row.set_children(vec![NodeId(2), NodeId(3)]);
        let mut switch = Node::new(Role::Switch);
        switch.set_toggled(accesskit::Toggled::True);
        let mut lone = Node::new(Role::Switch);
        lone.set_toggled(accesskit::Toggled::False);
        let mut nodes = vec![
            (NodeId(0), root),
            (NodeId(1), row),
            (NodeId(2), label("Larger text")),
            (NodeId(3), switch),
            (NodeId(4), label("Less motion")),
            (NodeId(5), lone),
        ];
        let mut auto = FxHashSet::default();
        auto.insert(NodeId(1));
        finish(&mut nodes, &auto);
        assert_eq!(nodes.len(), 5);
        let row = &nodes[1].1;
        assert_eq!(row.role(), Role::Switch);
        assert_eq!(row.toggled(), Some(accesskit::Toggled::True));
        assert_eq!(row.children(), &[NodeId(2)]);
        let lone = &nodes[4].1;
        assert_eq!(lone.label(), Some("Less motion"));
    }

    #[test]
    fn a_toggle_takes_the_text_after_it_and_a_dialog_its_first_text() {
        let mut root = Node::new(Role::Window);
        root.set_children(vec![NodeId(1), NodeId(2)]);
        let mut dialog = Node::new(Role::Dialog);
        dialog.set_children(vec![NodeId(3), NodeId(4), NodeId(5)]);
        let radio = Node::new(Role::RadioButton);
        let field = Node::new(Role::TextInput);
        let mut nodes = vec![
            (NodeId(0), root),
            (NodeId(1), label("Import into")),
            (NodeId(2), dialog),
            (NodeId(3), radio),
            (NodeId(4), label("A new library")),
            (NodeId(5), field),
        ];
        let mut heading = label("Import from calibre");
        heading.set_value("Import from calibre".to_string());
        nodes[2].1.set_children(vec![NodeId(6), NodeId(3), NodeId(4), NodeId(5)]);
        nodes.push((NodeId(6), heading));
        finish(&mut nodes, &FxHashSet::default());
        assert_eq!(nodes[2].1.label(), Some("Import from calibre"));
        assert_eq!(nodes[3].1.label(), Some("A new library"));
    }

    /// first-run-08 (step 24): Orca counted the heading of a menu as an item and said "2 of
    /// 5" for the first of 4 items.
    #[test]
    fn a_menu_takes_its_heading_and_its_items_their_place() {
        let mut root = Node::new(Role::Window);
        root.set_children(vec![NodeId(1)]);
        let mut menu = Node::new(Role::Menu);
        menu.set_children(vec![NodeId(2), NodeId(3), NodeId(4), NodeId(5), NodeId(6)]);
        let mut first = Node::new(Role::MenuItemRadio);
        first.set_label("My library");
        let mut create = Node::new(Role::MenuItem);
        create.set_label("Create library…");
        let mut group = Node::new(Role::GenericContainer);
        group.set_children(vec![NodeId(7)]);
        let mut import = Node::new(Role::MenuItem);
        import.set_label("Import from calibre…");
        let mut nodes = vec![
            (NodeId(0), root),
            (NodeId(1), menu),
            (NodeId(2), label("Libraries on this computer")),
            (NodeId(3), first),
            (NodeId(4), Node::new(Role::GenericContainer)),
            (NodeId(5), create),
            (NodeId(6), group),
            (NodeId(7), import),
        ];
        finish(&mut nodes, &FxHashSet::default());
        let menu = &nodes[1].1;
        assert_eq!(menu.label(), Some("Libraries on this computer"));
        assert_eq!(menu.size_of_set(), Some(3));
        let places: Vec<(Option<usize>, Option<usize>)> = [3, 5, 7]
            .iter()
            .map(|&i| (nodes[i].1.position_in_set(), nodes[i].1.size_of_set()))
            .collect();
        assert_eq!(
            places,
            vec![(Some(0), Some(3)), (Some(1), Some(3)), (Some(2), Some(3))]
        );
    }

    #[test]
    fn a_button_with_text_keeps_no_label() {
        let mut root = Node::new(Role::Window);
        root.set_children(vec![NodeId(1), NodeId(2)]);
        let mut button = Node::new(Role::Button);
        button.set_children(vec![NodeId(3)]);
        let mut nodes = vec![
            (NodeId(0), root),
            (NodeId(1), label("Before")),
            (NodeId(2), button),
            (NodeId(3), label("Read")),
        ];
        finish(&mut nodes, &FxHashSet::default());
        assert_eq!(nodes[2].1.label(), None);
    }
}
