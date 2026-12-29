// Readwyn: the search of the rotor of VoiceOver (READWYN.md, "The search of the rotor").
//
// VoiceOver fills the menus of its rotor (Headings, Links, Tables, Lists, Images, ...)
// with the parameterized attributes `AXUIElementsForSearchPredicate` and
// `AXUIElementCountForSearchPredicate`. Their parameter is a dictionary with the keys of
// `NSAccessibilityConstants.h` of the macOS 26 SDK. This file is the search itself, over
// the tree of AccessKit. It uses no AppKit type, so that a test of the workspace can
// include it with `#[path]` (`crates/ryn-ui-layout/tests/checks/accessibility.rs`).

use accesskit::Role;
use accesskit_consumer::{FilterResult, FullNodeId, NodeRef, common_filter};

/// The kind of element that a search asks for: the value of a string of `AXSearchKey`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum SearchKey {
    AnyType,
    Article,
    Blockquote,
    Button,
    CheckBox,
    Control,
    DifferentType,
    Frame,
    Graphic,
    Heading,
    HeadingLevel(usize),
    HeadingSameLevel,
    KeyboardFocusable,
    Landmark,
    Link,
    List,
    Outline,
    RadioGroup,
    SameType,
    StaticText,
    Table,
    TableSameLevel,
    TextField,
    UnvisitedLink,
    VisitedLink,
    /// A key that the tree of AccessKit cannot answer, for example the changes of the
    /// font or the misspelled words. It matches no element.
    Other,
}

impl SearchKey {
    /// The key of a string of `AXSearchKey`, for example "AXHeadingSearchKey".
    pub(crate) fn parse(text: &str) -> Self {
        match text {
            "AXAnyTypeSearchKey" => Self::AnyType,
            "AXArticleSearchKey" => Self::Article,
            "AXBlockquoteSearchKey" | "AXBlockquoteSameLevelSearchKey" => Self::Blockquote,
            "AXButtonSearchKey" => Self::Button,
            "AXCheckBoxSearchKey" => Self::CheckBox,
            "AXControlSearchKey" => Self::Control,
            "AXDifferentTypeSearchKey" => Self::DifferentType,
            "AXFrameSearchKey" => Self::Frame,
            "AXGraphicSearchKey" => Self::Graphic,
            "AXHeadingSearchKey" => Self::Heading,
            "AXHeadingLevel1SearchKey" => Self::HeadingLevel(1),
            "AXHeadingLevel2SearchKey" => Self::HeadingLevel(2),
            "AXHeadingLevel3SearchKey" => Self::HeadingLevel(3),
            "AXHeadingLevel4SearchKey" => Self::HeadingLevel(4),
            "AXHeadingLevel5SearchKey" => Self::HeadingLevel(5),
            "AXHeadingLevel6SearchKey" => Self::HeadingLevel(6),
            "AXHeadingSameLevelSearchKey" => Self::HeadingSameLevel,
            "AXKeyboardFocusableSearchKey" => Self::KeyboardFocusable,
            "AXLandmarkSearchKey" => Self::Landmark,
            "AXLinkSearchKey" => Self::Link,
            "AXListSearchKey" => Self::List,
            "AXOutlineSearchKey" => Self::Outline,
            "AXRadioGroupSearchKey" => Self::RadioGroup,
            "AXSameTypeSearchKey" => Self::SameType,
            "AXStaticTextSearchKey" => Self::StaticText,
            "AXTableSearchKey" => Self::Table,
            "AXTableSameLevelSearchKey" => Self::TableSameLevel,
            "AXTextFieldSearchKey" => Self::TextField,
            "AXUnvisitedLinkSearchKey" => Self::UnvisitedLink,
            "AXVisitedLinkSearchKey" => Self::VisitedLink,
            _ => Self::Other,
        }
    }
}

/// The parameter of a search, read from its dictionary.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct SearchPredicate {
    /// `AXSearchKey`: an element matches if it matches one of the keys. No key matches
    /// every element.
    pub(crate) keys: Vec<SearchKey>,
    /// `AXStartElement`: the search starts after (or before) this element. Without it,
    /// or if it is the element that searches, the search starts at the first (or the
    /// last) element.
    pub(crate) start: Option<FullNodeId>,
    /// `AXDirection` is "AXDirectionPrevious".
    pub(crate) previous: bool,
    /// `AXResultsLimit`: at most this count of elements. No limit, or a limit of 0 or
    /// less, gives every element.
    pub(crate) limit: Option<isize>,
    /// `AXImmediateDescendantsOnly`: only the children of the element that searches.
    pub(crate) immediate_descendants_only: bool,
    /// `AXVisibleOnly`: only the elements in the bounds of the root of the tree.
    pub(crate) visible_only: bool,
    /// `AXSearchText`: only the elements whose name, value, or description holds this
    /// text, in any case.
    pub(crate) text: Option<String>,
}

/// The elements under `container` that match `predicate`, in the order of the search:
/// the order of the tree for "next", the reverse order for "previous". The container
/// itself is not a result. With "previous", an element that holds the start element is
/// not a result either: it is not before the start.
pub(crate) fn search<'a>(container: &NodeRef<'a>, predicate: &SearchPredicate) -> Vec<NodeRef<'a>> {
    let limit = predicate
        .limit
        .filter(|limit| *limit > 0)
        .map_or(usize::MAX, |limit| limit as usize);
    if tabs_through_the_window(container, predicate) {
        return focusable_in_the_window(container, predicate, limit);
    }
    let mut order: Vec<NodeRef<'a>> = Vec::new();
    if predicate.immediate_descendants_only {
        order.extend(container.filtered_children(common_filter));
    } else {
        for child in container.filtered_children(common_filter) {
            in_tree_order(child, &mut order);
        }
    }
    let start = predicate
        .start
        .filter(|id| *id != container.id())
        .and_then(|id| order.iter().position(|node| node.id() == id));
    let candidates: Vec<NodeRef<'a>> = match (start, predicate.previous) {
        (None, false) => order,
        (None, true) => order.into_iter().rev().collect(),
        (Some(at), false) => order.into_iter().skip(at + 1).collect(),
        (Some(at), true) => {
            let start_node = order[at];
            order
                .into_iter()
                .take(at)
                .rev()
                .filter(|node| !start_node.is_descendant_of(node))
                .collect()
        }
    };
    // The keys "same type", "different type", and "same level" compare with the start
    // element, also when it is outside the container.
    let start_node = predicate
        .start
        .and_then(|id| container.tree_state.node_by_id(id));
    let bounds = predicate
        .visible_only
        .then(|| container.tree_state.root().bounding_box())
        .flatten();
    let text = predicate.text.as_deref().map(str::to_lowercase);
    candidates
        .into_iter()
        .filter(|node| {
            matches_keys(node, &predicate.keys, start_node.as_ref())
                && bounds.is_none_or(|bounds| {
                    node.bounding_box()
                        .is_none_or(|own| !own.intersect(bounds).is_empty())
                })
                && text.as_deref().is_none_or(|text| holds_text(node, text))
        })
        .take(limit)
        .collect()
}

/// True for the search of Full Keyboard Access: the next or the previous
/// keyboard-focusable element, asked of an element under the root (the page).
fn tabs_through_the_window(container: &NodeRef, predicate: &SearchPredicate) -> bool {
    predicate.keys == [SearchKey::KeyboardFocusable]
        && !predicate.immediate_descendants_only
        && container.parent().is_some()
}

/// The search of Full Keyboard Access in the page: the keyboard-focusable elements of the
/// whole window, in the order of the tree, from the start element, round to the other end.
/// Without a start element (or with the page as the start), the search starts at the page:
/// the first element under it, or for "previous" the last element under it. Full Keyboard
/// Access asks the web content that it entered also from the elements after it, and an
/// empty answer kept its focus on a page without a link.
fn focusable_in_the_window<'a>(
    container: &NodeRef<'a>,
    predicate: &SearchPredicate,
    limit: usize,
) -> Vec<NodeRef<'a>> {
    // The elements under the window, without the window itself.
    let mut order: Vec<NodeRef<'a>> = Vec::new();
    for child in container.tree_state.root().filtered_children(common_filter) {
        in_tree_order(child, &mut order);
    }
    let start = predicate
        .start
        .filter(|id| *id != container.id())
        .and_then(|id| order.iter().position(|node| node.id() == id));
    let Some(page) = order.iter().position(|node| node.id() == container.id()) else {
        return Vec::new();
    };
    let count = order.len();
    // The positions in the order of the search, each once.
    let positions: Vec<usize> = match (start, predicate.previous) {
        (Some(at), false) => (1..count).map(|step| (at + step) % count).collect(),
        (Some(at), true) => (1..count).map(|step| (at + count - step) % count).collect(),
        (None, false) => (1..count).map(|step| (page + step) % count).collect(),
        (None, true) => {
            let end = (page + 1..count)
                .find(|i| !order[*i].is_descendant_of(container))
                .unwrap_or(count);
            (1..count)
                .map(|step| (end + count - step) % count)
                .collect()
        }
    };
    let held_by_start = |node: &NodeRef| {
        start.is_some_and(|at| predicate.previous && order[at].is_descendant_of(node))
    };
    positions
        .into_iter()
        .map(|i| order[i])
        .filter(|node| node.is_focusable(&common_filter) && !held_by_start(node))
        .take(limit)
        .collect()
}

/// `node` and the elements under it, in the order of the tree (each element before its
/// children), without the elements that the filter of AccessKit hides.
fn in_tree_order<'a>(node: NodeRef<'a>, order: &mut Vec<NodeRef<'a>>) {
    if common_filter(&node) == FilterResult::Include {
        order.push(node);
    }
    for child in node.filtered_children(common_filter) {
        in_tree_order(child, order);
    }
}

fn matches_keys(node: &NodeRef, keys: &[SearchKey], start: Option<&NodeRef>) -> bool {
    keys.is_empty() || keys.iter().any(|key| matches_key(node, *key, start))
}

fn matches_key(node: &NodeRef, key: SearchKey, start: Option<&NodeRef>) -> bool {
    let role = node.role();
    match key {
        SearchKey::AnyType => true,
        SearchKey::Article => role == Role::Article,
        SearchKey::Blockquote => role == Role::Blockquote,
        SearchKey::Button => {
            matches!(role, Role::Button | Role::DefaultButton) && node.toggled().is_none()
        }
        SearchKey::CheckBox => {
            matches!(role, Role::CheckBox | Role::Switch)
                || (role == Role::Button && node.toggled().is_some())
        }
        SearchKey::Control => is_control(role),
        SearchKey::DifferentType => start.is_none_or(|start| start.role() != role),
        SearchKey::Frame => matches!(
            role,
            Role::Iframe | Role::IframePresentational | Role::WebView
        ),
        SearchKey::Graphic => matches!(
            role,
            Role::Image | Role::Canvas | Role::SvgRoot | Role::GraphicsDocument
        ),
        SearchKey::Heading => role == Role::Heading,
        SearchKey::HeadingLevel(level) => role == Role::Heading && node.level() == Some(level),
        SearchKey::HeadingSameLevel => {
            role == Role::Heading
                && start
                    .filter(|start| start.role() == Role::Heading)
                    .is_none_or(|start| start.level() == node.level())
        }
        SearchKey::KeyboardFocusable => node.is_focusable(&common_filter),
        SearchKey::Landmark => matches!(
            role,
            Role::Banner
                | Role::Complementary
                | Role::ContentInfo
                | Role::Form
                | Role::Main
                | Role::Navigation
                | Role::Region
                | Role::Search
        ),
        SearchKey::Link => is_link(role),
        SearchKey::List => matches!(role, Role::List | Role::DescriptionList),
        SearchKey::Outline => matches!(role, Role::Tree | Role::TreeGrid),
        SearchKey::RadioGroup => role == Role::RadioGroup,
        SearchKey::SameType => start.is_none_or(|start| start.role() == role),
        SearchKey::StaticText => matches!(role, Role::Label | Role::ListBoxOption),
        SearchKey::Table => is_table(role),
        SearchKey::TableSameLevel => {
            is_table(role) && start.is_none_or(|start| table_depth(start) == table_depth(node))
        }
        SearchKey::TextField => node.is_text_input(),
        SearchKey::UnvisitedLink => is_link(role) && !node.data().is_visited(),
        SearchKey::VisitedLink => is_link(role) && node.data().is_visited(),
        SearchKey::Other => false,
    }
}

fn is_link(role: Role) -> bool {
    matches!(
        role,
        Role::Link | Role::DocBackLink | Role::DocBiblioRef | Role::DocGlossRef | Role::DocNoteRef
    )
}

fn is_table(role: Role) -> bool {
    matches!(role, Role::Table | Role::Grid | Role::TreeGrid)
}

fn is_control(role: Role) -> bool {
    matches!(
        role,
        Role::Button
            | Role::DefaultButton
            | Role::CheckBox
            | Role::RadioButton
            | Role::Switch
            | Role::ComboBox
            | Role::EditableComboBox
            | Role::ListBox
            | Role::Slider
            | Role::SpinButton
            | Role::ColorWell
            | Role::DisclosureTriangle
            | Role::TextInput
            | Role::MultilineTextInput
            | Role::SearchInput
            | Role::EmailInput
            | Role::NumberInput
            | Role::PasswordInput
            | Role::PhoneNumberInput
            | Role::UrlInput
            | Role::DateInput
            | Role::DateTimeInput
            | Role::WeekInput
            | Role::MonthInput
            | Role::TimeInput
    )
}

/// The count of tables that hold `node`, and `node` itself if it is a table.
fn table_depth(node: &NodeRef) -> usize {
    let mut depth = usize::from(is_table(node.role()));
    let mut parent = node.parent();
    while let Some(up) = parent {
        depth += usize::from(is_table(up.role()));
        parent = up.parent();
    }
    depth
}

fn holds_text(node: &NodeRef, lowercase: &str) -> bool {
    [node.label(), node.value(), node.description()]
        .into_iter()
        .flatten()
        .any(|text| text.to_lowercase().contains(lowercase))
}

#[cfg(test)]
mod search_tests {
    use super::*;
    use accesskit::{Node, NodeId, Rect, TreeId, TreeInfo, TreeUpdate};
    use accesskit_consumer::Tree;

    /// A window with a toolbar of one button, and a page: a heading of level 1, a
    /// paragraph with a link, a heading of level 2, a list, a link, a table, and a second
    /// heading of level 1.
    fn tree() -> Tree {
        let node = |role: Role, label: Option<&str>, children: &[u64]| {
            let mut node = Node::new(role);
            if let Some(label) = label {
                node.set_label(label);
            }
            node.set_children(children.iter().map(|id| NodeId(*id)).collect::<Vec<_>>());
            node.set_bounds(Rect::new(0.0, 0.0, 100.0, 20.0));
            node
        };
        let mut h1 = node(Role::Heading, Some("The Lamp Room"), &[]);
        h1.set_level(1);
        let mut h2 = node(Role::Heading, Some("The Lens"), &[]);
        h2.set_level(2);
        let mut last = node(Role::Heading, Some("The Fog Signal"), &[]);
        last.set_level(1);
        let mut far = node(Role::Link, Some("Far away"), &[]);
        far.set_bounds(Rect::new(5000.0, 5000.0, 5100.0, 5020.0));
        let mut window = node(Role::Window, None, &[1, 2]);
        window.set_bounds(Rect::new(0.0, 0.0, 1000.0, 800.0));
        let nodes = vec![
            (NodeId(0), window),
            (NodeId(1), node(Role::Toolbar, None, &[10])),
            (NodeId(10), node(Role::Button, Some("Back"), &[])),
            (
                NodeId(2),
                node(
                    Role::Document,
                    Some("Page"),
                    &[20, 21, 22, 23, 24, 25, 26, 27],
                ),
            ),
            (NodeId(20), h1),
            (NodeId(21), node(Role::Paragraph, None, &[30])),
            (
                NodeId(30),
                node(Role::Link, Some("see The Tide Tables"), &[]),
            ),
            (NodeId(22), h2),
            (NodeId(23), node(Role::List, None, &[31])),
            (
                NodeId(31),
                node(Role::ListItem, Some("A soft linen cloth"), &[]),
            ),
            (NodeId(24), node(Role::Link, Some("Note 1"), &[])),
            (NodeId(25), node(Role::Table, None, &[])),
            (NodeId(26), far),
            (NodeId(27), last),
        ];
        Tree::new(
            TreeUpdate {
                nodes,
                tree: Some(TreeInfo::new(NodeId(0))),
                tree_id: TreeId::ROOT,
                focus: NodeId(0),
            },
            true,
        )
    }

    fn id(tree: &Tree, local: u64) -> FullNodeId {
        tree.state()
            .root()
            .tree_state
            .node_by_tree_local_id(NodeId(local), TreeId::ROOT)
            .map(|node| node.id())
            .expect("the node is in the tree")
    }

    fn labels(nodes: &[NodeRef]) -> Vec<String> {
        nodes
            .iter()
            .map(|node| node.label().unwrap_or_default())
            .collect()
    }

    fn keys(keys: &[SearchKey]) -> SearchPredicate {
        SearchPredicate {
            keys: keys.to_vec(),
            ..SearchPredicate::default()
        }
    }

    #[test]
    fn the_rotor_finds_the_headings_and_the_links_in_the_order_of_the_tree() {
        let tree = tree();
        let root = tree.state().root();
        assert_eq!(
            labels(&search(&root, &keys(&[SearchKey::Heading]))),
            ["The Lamp Room", "The Lens", "The Fog Signal"]
        );
        assert_eq!(
            labels(&search(&root, &keys(&[SearchKey::Link]))),
            ["see The Tide Tables", "Note 1", "Far away"]
        );
        assert_eq!(
            labels(&search(&root, &keys(&[SearchKey::HeadingLevel(2)]))),
            ["The Lens"]
        );
        assert_eq!(search(&root, &keys(&[SearchKey::Table])).len(), 1);
        assert_eq!(search(&root, &keys(&[SearchKey::List])).len(), 1);
        assert_eq!(
            labels(&search(&root, &keys(&[SearchKey::Button]))),
            ["Back"]
        );
    }

    #[test]
    fn two_keys_find_the_elements_of_either_key_and_an_unknown_key_finds_nothing() {
        let tree = tree();
        let root = tree.state().root();
        assert_eq!(
            labels(&search(
                &root,
                &keys(&[SearchKey::Heading, SearchKey::Link])
            )),
            [
                "The Lamp Room",
                "see The Tide Tables",
                "The Lens",
                "Note 1",
                "Far away",
                "The Fog Signal"
            ]
        );
        assert!(search(&root, &keys(&[SearchKey::Other])).is_empty());
        assert_eq!(
            SearchKey::parse("AXMisspelledWordSearchKey"),
            SearchKey::Other
        );
        assert_eq!(
            SearchKey::parse("AXHeadingLevel3SearchKey"),
            SearchKey::HeadingLevel(3)
        );
    }

    #[test]
    fn the_search_starts_after_or_before_the_start_element() {
        let tree = tree();
        let root = tree.state().root();
        let after = SearchPredicate {
            start: Some(id(&tree, 20)),
            ..keys(&[SearchKey::Heading])
        };
        assert_eq!(
            labels(&search(&root, &after)),
            ["The Lens", "The Fog Signal"]
        );
        let before = SearchPredicate {
            start: Some(id(&tree, 24)),
            previous: true,
            ..keys(&[SearchKey::Link])
        };
        assert_eq!(labels(&search(&root, &before)), ["see The Tide Tables"]);
        let from_the_end = SearchPredicate {
            previous: true,
            ..keys(&[SearchKey::Heading])
        };
        assert_eq!(
            labels(&search(&root, &from_the_end)),
            ["The Fog Signal", "The Lens", "The Lamp Room"]
        );
        // An element that holds the start element is not before it.
        let in_the_paragraph = SearchPredicate {
            start: Some(id(&tree, 30)),
            previous: true,
            ..keys(&[SearchKey::AnyType])
        };
        let found = search(&root, &in_the_paragraph);
        assert!(found.iter().all(|node| node.role() != Role::Paragraph));
        assert_eq!(found.first().map(|node| node.role()), Some(Role::Heading));
    }

    #[test]
    fn the_limit_the_text_the_children_and_the_visible_part_narrow_the_search() {
        let tree = tree();
        let root = tree.state().root();
        let one = SearchPredicate {
            limit: Some(1),
            ..keys(&[SearchKey::Link])
        };
        assert_eq!(labels(&search(&root, &one)), ["see The Tide Tables"]);
        let no_limit = SearchPredicate {
            limit: Some(-1),
            ..keys(&[SearchKey::Link])
        };
        assert_eq!(search(&root, &no_limit).len(), 3);
        let text = SearchPredicate {
            text: Some("tide".to_owned()),
            ..keys(&[SearchKey::Link])
        };
        assert_eq!(labels(&search(&root, &text)), ["see The Tide Tables"]);
        let visible = SearchPredicate {
            visible_only: true,
            ..keys(&[SearchKey::Link])
        };
        assert_eq!(
            labels(&search(&root, &visible)),
            ["see The Tide Tables", "Note 1"]
        );
        let page = tree
            .state()
            .node_by_id(id(&tree, 2))
            .expect("the page is in the tree");
        let children = SearchPredicate {
            immediate_descendants_only: true,
            ..keys(&[SearchKey::Link])
        };
        assert_eq!(labels(&search(&page, &children)), ["Note 1", "Far away"]);
    }

    #[test]
    fn same_level_compares_with_the_start_element() {
        let tree = tree();
        let root = tree.state().root();
        let same = SearchPredicate {
            start: Some(id(&tree, 10)),
            ..keys(&[SearchKey::HeadingSameLevel])
        };
        assert_eq!(search(&root, &same).len(), 3, "the start is not a heading");
        let from_h1 = SearchPredicate {
            start: Some(id(&tree, 20)),
            ..keys(&[SearchKey::HeadingSameLevel])
        };
        assert_eq!(labels(&search(&root, &from_h1)), ["The Fog Signal"]);
    }

    /// A window with the button "Back", a page, and the button "p. 1 of 30". The page holds
    /// a heading, a line, and a link if `link` is true. The buttons and the link take the
    /// focus.
    fn tab_tree(link: bool) -> Tree {
        let node = |role: Role, label: &str, children: &[u64]| {
            let mut node = Node::new(role);
            node.set_label(label);
            node.set_children(children.iter().map(|id| NodeId(*id)).collect::<Vec<_>>());
            node.set_bounds(Rect::new(0.0, 0.0, 100.0, 20.0));
            if matches!(role, Role::Button | Role::Link) {
                node.add_action(accesskit::Action::Focus);
            }
            node
        };
        let page: &[u64] = if link { &[20, 21, 22] } else { &[20, 21] };
        let mut nodes = vec![
            (NodeId(0), node(Role::Window, "Readwyn", &[1, 2, 3])),
            (NodeId(1), node(Role::Button, "Back", &[])),
            (NodeId(2), node(Role::Document, "Page", page)),
            (NodeId(20), node(Role::Heading, "The Lamp Room", &[])),
            (NodeId(21), node(Role::Label, "The keeper climbed", &[])),
            (NodeId(3), node(Role::Button, "p. 1 of 30", &[])),
        ];
        if link {
            nodes.push((NodeId(22), node(Role::Link, "Note 1", &[])));
        }
        Tree::new(
            TreeUpdate {
                nodes,
                tree: Some(TreeInfo::new(NodeId(0))),
                tree_id: TreeId::ROOT,
                focus: NodeId(0),
            },
            true,
        )
    }

    #[test]
    fn the_keyboard_focusable_search_of_a_page_goes_on_through_the_window() {
        // Full Keyboard Access asks the page that it entered for the next (or previous)
        // keyboard-focusable element, from the element that it is on. An empty answer
        // kept its focus on a page without a link.
        let focusable = SearchPredicate {
            limit: Some(1),
            ..keys(&[SearchKey::KeyboardFocusable])
        };
        let from = |tree: &Tree, start: Option<u64>, previous: bool| {
            let page = tree.state().node_by_id(id(tree, 2)).expect("the page");
            let predicate = SearchPredicate {
                start: start.map(|local| id(tree, local)),
                previous,
                ..focusable.clone()
            };
            labels(&search(&page, &predicate))
        };
        let tree = tab_tree(false);
        assert_eq!(from(&tree, None, false), ["p. 1 of 30"]);
        assert_eq!(from(&tree, None, true), ["Back"]);
        // From the last control the search goes round to the first, and back.
        assert_eq!(from(&tree, Some(3), false), ["Back"]);
        assert_eq!(from(&tree, Some(1), true), ["p. 1 of 30"]);
        // A page with a link gives the link first, and after it the control after the page.
        let tree = tab_tree(true);
        assert_eq!(from(&tree, None, false), ["Note 1"]);
        assert_eq!(from(&tree, None, true), ["Note 1"]);
        assert_eq!(from(&tree, Some(22), false), ["p. 1 of 30"]);
        assert_eq!(from(&tree, Some(3), true), ["Note 1"]);
        // Other keys keep to the page.
        let page = tree.state().node_by_id(id(&tree, 2)).expect("the page");
        assert!(search(&page, &keys(&[SearchKey::Button])).is_empty());
    }
}
