// Readwyn: the element for the cursor of VoiceOver (READWYN.md, "The cursor of VoiceOver"). It uses
// no AppKit type: `crates/ryn-ui-layout/tests/checks/accessibility.rs` includes it with `#[path]`.

use accesskit::{Action, Role};
use accesskit_consumer::{NodeRef, common_filter};

/// The line or the picture where the document wants the cursor of VoiceOver (`details`). The filter
/// hides the run of a line, and the element is the label around it.
pub(crate) fn asked_line<'a>(document: &NodeRef<'a>) -> Option<NodeRef<'a>> {
    let to = document.data().details().first()?;
    let (_, tree) = document.tree_state.locate_node(document.id())?;
    let to = document.tree_state.node_by_tree_local_id(*to, tree)?;
    if to.role() == Role::TextRun {
        return to.filtered_parent(&common_filter);
    }
    Some(to)
}

/// The element that has the focus for VoiceOver. With its cursor on the document itself, a new
/// reading starts at the first line of the document.
pub(crate) fn focus_of(focus: NodeRef) -> NodeRef {
    let document = focus.role() == Role::Document;
    let line = document.then(|| asked_line(&focus)).flatten();
    line.unwrap_or(focus)
}

/// VoiceOver reaches a heading, a list, or a link as one element. The document then asks for the
/// first line in it.
pub(crate) fn first_line(reached: NodeRef) -> NodeRef {
    let in_view = |node: &NodeRef| node.data().supports_action(Action::ScrollIntoView);
    let inner = reached.filtered_children(&common_filter).find(in_view);
    inner.map_or(reached, first_line)
}

/// The lines that VoiceOver reached and the document did not name yet. VoiceOver is on the last one.
pub(crate) struct Reached<T>(Vec<T>);

impl<T: Copy + PartialEq> Reached<T> {
    pub(crate) fn new() -> Self {
        Self(Vec::new())
    }

    pub(crate) fn line(&mut self, line: T) {
        if self.0.last() != Some(&line) {
            self.0.push(line);
        }
    }

    /// Whether the cursor must move to the line that the document names now. An answer to a line
    /// that VoiceOver reached moves nothing: VoiceOver can be a line further.
    pub(crate) fn moves_to(&mut self, asked: T) -> bool {
        if let Some(answered) = self.0.iter().position(|line| *line == asked) {
            self.0.drain(..answered);
            return false;
        }
        self.0 = vec![asked];
        true
    }

    /// The element of `line` is gone. If VoiceOver was on it, it goes to the document.
    pub(crate) fn remove(&mut self, line: T) {
        if self.0.last() == Some(&line) {
            self.0.clear();
        }
        self.0.retain(|of| *of != line);
    }

    pub(crate) fn clear(&mut self) {
        self.0.clear();
    }
}

#[cfg(test)]
mod cursor_tests {
    use super::*;
    use accesskit::{Node, NodeId, TreeId, TreeInfo, TreeUpdate};
    use accesskit_consumer::Tree;

    const WINDOW: u64 = 0;
    const BUTTON: u64 = 1;
    const PAGE: u64 = 2;
    const LINES: [u64; 2] = [10, 11];
    const RUNS: [u64; 2] = [20, 21];

    fn tree(focus: u64, change_page: impl FnOnce(&mut Node)) -> Tree {
        let node = |role: Role, children: &[u64]| {
            let mut node = Node::new(role);
            node.set_children(children.iter().map(|id| NodeId(*id)).collect::<Vec<_>>());
            node
        };
        let mut page = node(Role::Document, &LINES);
        change_page(&mut page);
        let mut nodes = vec![
            (NodeId(WINDOW), node(Role::Window, &[BUTTON, PAGE])),
            (NodeId(BUTTON), node(Role::Button, &[])),
            (NodeId(PAGE), page),
        ];
        for (line, run) in LINES.into_iter().zip(RUNS) {
            let mut text = node(Role::TextRun, &[]);
            text.set_value("Line. ");
            text.set_character_lengths([1; 6]);
            let mut label = node(Role::Label, &[run]);
            label.add_action(Action::ScrollIntoView);
            nodes.push((NodeId(line), label));
            nodes.push((NodeId(run), text));
        }
        let update = TreeUpdate {
            nodes,
            tree: Some(TreeInfo::new(NodeId(WINDOW))),
            tree_id: TreeId::ROOT,
            focus: NodeId(focus),
        };
        Tree::new(update, true)
    }

    fn local(tree: &Tree, node: NodeRef) -> u64 {
        let of = |local: &u64| {
            let node = tree
                .state()
                .node_by_tree_local_id(NodeId(*local), TreeId::ROOT);
            node.map(|node| node.id())
        };
        let mut all = [WINDOW, BUTTON, PAGE].into_iter().chain(LINES).chain(RUNS);
        all.find(|local| of(local) == Some(node.id()))
            .expect("a node of the tree")
    }

    fn cursor(tree: &Tree) -> u64 {
        local(tree, focus_of(tree.state().focus().expect("a focus")))
    }

    #[test]
    fn the_focus_of_a_document_is_the_line_that_the_document_asks_for() {
        assert_eq!(cursor(&tree(PAGE, |_| {})), PAGE);
        let asks = |to: u64| move |page: &mut Node| page.set_details([NodeId(to)]);
        assert_eq!(cursor(&tree(PAGE, asks(RUNS[1]))), LINES[1]);
        assert_eq!(cursor(&tree(BUTTON, asks(RUNS[1]))), BUTTON);
        assert_eq!(cursor(&tree(PAGE, asks(LINES[0]))), LINES[0], "a picture");
    }

    #[test]
    fn a_part_that_voiceover_reaches_stands_for_its_first_line() {
        let tree = tree(PAGE, |_| {});
        let first = |of: u64| {
            let node = tree.state().node_by_tree_local_id(NodeId(of), TreeId::ROOT);
            local(&tree, first_line(node.expect("a node")))
        };
        assert_eq!(first(PAGE), LINES[0]);
        assert_eq!(first(LINES[1]), LINES[1]);
    }

    #[test]
    fn only_a_line_that_voiceover_did_not_reach_moves_its_cursor() {
        let mut reached = Reached::new();
        assert!(reached.moves_to(1), "a page that opens");
        assert!(!reached.moves_to(1));
        reached.line(2);
        reached.line(3);
        assert!(!reached.moves_to(2), "the answer comes late");
        assert!(!reached.moves_to(3));
        assert!(reached.moves_to(2), "a turn back");
        reached.remove(2);
        assert!(reached.moves_to(2), "a new layout has the line again");
        reached.line(3);
        reached.remove(3);
        assert!(reached.moves_to(2), "VoiceOver went from 3 to the document");
        reached.clear();
        assert!(reached.moves_to(2), "VoiceOver was on the document");
    }
}
