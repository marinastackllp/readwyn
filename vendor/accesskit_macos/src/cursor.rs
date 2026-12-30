// Readwyn: the element for the cursor of VoiceOver (READWYN.md, "The cursor of VoiceOver"). It uses
// no AppKit type: `crates/ryn-ui-layout/tests/checks/accessibility.rs` includes it with `#[path]`.

use accesskit::Role;
use accesskit_consumer::{FullNodeId, NodeRef, common_filter};

/// The element of the line where the document wants the cursor of VoiceOver (`details`). The filter
/// hides the run of the line itself.
pub(crate) fn asked_line<'a>(document: &NodeRef<'a>) -> Option<NodeRef<'a>> {
    let run = document.data().details().first()?;
    let (_, tree) = document.tree_state.locate_node(document.id())?;
    let run = document.tree_state.node_by_tree_local_id(*run, tree)?;
    run.filtered_parent(&common_filter)
}

/// The element that has the focus for VoiceOver. In a document it is the line that the document asks
/// for, else the line that VoiceOver read last: with its cursor on the document itself, a new reading
/// starts at the first line of the document. A selection of the document needs the focus on the
/// document.
pub(crate) fn focus_of<'a>(focus: NodeRef<'a>, read_last: Option<FullNodeId>) -> NodeRef<'a> {
    let selects = focus
        .raw_text_selection()
        .is_some_and(|selection| selection.anchor != selection.focus);
    if focus.role() != Role::Document || selects {
        return focus;
    }
    let read_last = || {
        let line = focus.tree_state.node_by_id(read_last?)?;
        line.is_descendant_of(&focus).then_some(line)
    };
    asked_line(&focus).or_else(read_last).unwrap_or(focus)
}

#[cfg(test)]
mod cursor_tests {
    use super::*;
    use accesskit::{Node, NodeId, TextPosition, TextSelection, TreeId, TreeInfo, TreeUpdate};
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
            nodes.push((NodeId(line), node(Role::Label, &[run])));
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

    fn cursor(tree: &Tree, read_last: Option<u64>) -> u64 {
        let state = tree.state();
        let find = |local: u64| state.node_by_tree_local_id(NodeId(local), TreeId::ROOT);
        let read_last = read_last.and_then(find).map(|node| node.id());
        let to = focus_of(state.focus().expect("a focus"), read_last).id();
        let all = [WINDOW, BUTTON, PAGE].into_iter().chain(LINES).chain(RUNS);
        all.into_iter()
            .find(|local| find(*local).is_some_and(|node| node.id() == to))
            .expect("a node of the tree")
    }

    #[test]
    fn the_focus_of_a_document_is_the_line_that_voiceover_read_last() {
        let page = tree(PAGE, |_| {});
        assert_eq!(cursor(&page, None), PAGE);
        assert_eq!(cursor(&page, Some(LINES[1])), LINES[1]);
        assert_eq!(cursor(&page, Some(BUTTON)), PAGE);
        assert_eq!(cursor(&tree(BUTTON, |_| {}), Some(LINES[1])), BUTTON);
    }

    #[test]
    fn the_focus_of_a_document_is_the_line_that_the_document_asks_for() {
        let page = tree(PAGE, |page| page.set_details([NodeId(RUNS[0])]));
        assert_eq!(cursor(&page, None), LINES[0]);
        assert_eq!(cursor(&page, Some(LINES[1])), LINES[0]);
    }

    #[test]
    fn a_document_with_a_selection_keeps_the_focus() {
        let at = |character_index: usize| TextPosition {
            node: NodeId(RUNS[1]),
            character_index,
        };
        let selected = |from: usize, to: usize| {
            let selection = TextSelection {
                anchor: at(from),
                focus: at(to),
            };
            tree(PAGE, |page| page.set_text_selection(selection))
        };
        assert_eq!(cursor(&selected(1, 1), Some(LINES[1])), LINES[1]);
        assert_eq!(cursor(&selected(1, 4), Some(LINES[1])), PAGE);
    }
}
