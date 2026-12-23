//! The parts of a formula for navigation: a tree of parts, each with its role and its
//! words. `docs/information/reader.md`, "The page for a screen reader", gives what AccessKit
//! carries of them.

use std::slice;

use crate::Word;
use crate::speech::{self, Item, MAX_SPEECH_DEPTH};
use crate::tree::{Kind, Node};

/// The role of a part of a formula.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Role {
    /// The whole formula.
    Math,
    /// A group of items.
    Row,
    Identifier,
    Number,
    Operator,
    Text,
    Fraction,
    Numerator,
    Denominator,
    SquareRoot,
    /// A root with an index.
    Root,
    /// What is under the radical sign.
    Radicand,
    /// The index of a root.
    Index,
    /// A base with scripts: sub, sup, under, over, or multiscripts.
    Scripted,
    Base,
    Subscript,
    Superscript,
    Underscript,
    Overscript,
    PreSubscript,
    PreSuperscript,
    /// A group between two fences.
    Fenced,
    /// A table or a matrix.
    Table,
    TableRow,
    TableCell,
    /// The content of `menclose`.
    Enclosed,
}

impl Role {
    /// Every role.
    pub const ALL: [Role; 26] = [
        Role::Math,
        Role::Row,
        Role::Identifier,
        Role::Number,
        Role::Operator,
        Role::Text,
        Role::Fraction,
        Role::Numerator,
        Role::Denominator,
        Role::SquareRoot,
        Role::Root,
        Role::Radicand,
        Role::Index,
        Role::Scripted,
        Role::Base,
        Role::Subscript,
        Role::Superscript,
        Role::Underscript,
        Role::Overscript,
        Role::PreSubscript,
        Role::PreSuperscript,
        Role::Fenced,
        Role::Table,
        Role::TableRow,
        Role::TableCell,
        Role::Enclosed,
    ];

    /// The name of the role, for a screen reader: "numerator".
    pub fn word(self) -> Word {
        match self {
            Role::Math => Word::RoleMath,
            Role::Row => Word::RoleRow,
            Role::Identifier => Word::RoleIdentifier,
            Role::Number => Word::RoleNumber,
            Role::Operator => Word::RoleOperator,
            Role::Text => Word::RoleText,
            Role::Fraction => Word::RoleFraction,
            Role::Numerator => Word::RoleNumerator,
            Role::Denominator => Word::RoleDenominator,
            Role::SquareRoot => Word::RoleSquareRoot,
            Role::Root => Word::RoleRoot,
            Role::Radicand => Word::RoleRadicand,
            Role::Index => Word::RoleIndex,
            Role::Scripted => Word::RoleScripted,
            Role::Base => Word::RoleBase,
            Role::Subscript => Word::RoleSubscript,
            Role::Superscript => Word::RoleSuperscript,
            Role::Underscript => Word::RoleUnderscript,
            Role::Overscript => Word::RoleOverscript,
            Role::PreSubscript => Word::RolePreSubscript,
            Role::PreSuperscript => Word::RolePreSuperscript,
            Role::Fenced => Word::RoleFenced,
            Role::Table => Word::RoleTable,
            Role::TableRow => Word::RoleTableRow,
            Role::TableCell => Word::RoleTableCell,
            Role::Enclosed => Word::RoleEnclosed,
        }
    }
}

/// A part of a formula: its role, its words, and its parts.
#[derive(Debug, Clone, PartialEq)]
pub struct Part {
    pub role: Role,
    /// The words of the part alone, as `Formula::words` gives them for a formula.
    pub words: String,
    pub children: Vec<Part>,
}

/// The parts of the content of a node list: one part for each item of the row. A row with
/// one item gives the parts of that item.
pub(crate) fn content(nodes: &[Node], depth: usize) -> Vec<Part> {
    if depth > MAX_SPEECH_DEPTH {
        return Vec::new();
    }
    let items = speech::group(nodes);
    if let [Item::Node(node)] = items.as_slice() {
        let inner = speech::unwrap(node);
        if is_row(inner) {
            return content(&inner.children, depth + 1);
        }
    }
    items
        .iter()
        .filter_map(|item| item_part(item, depth + 1))
        .collect()
}

fn is_row(node: &Node) -> bool {
    matches!(
        node.kind,
        Kind::Row
            | Kind::Style
            | Kind::Padded
            | Kind::Math
            | Kind::Other
            | Kind::Error
            | Kind::TableCell
    ) && node.attr(crate::names::INTENT).is_none()
}

/// The part of `item`. An item without words gives no part: an invisible operator, or a
/// pause (`mspace`).
fn item_part(item: &Item<'_>, depth: usize) -> Option<Part> {
    let words = speech::item_text(item);
    if words.is_empty() {
        return None;
    }
    match item {
        Item::Node(node) => Some(node_part(node, words, depth)),
        Item::Fenced(fenced) => Some(match fenced.table() {
            Some(table) => Part {
                role: Role::Table,
                words,
                children: table_rows(table, depth),
            },
            None => Part {
                role: Role::Fenced,
                words,
                children: fenced
                    .inner
                    .iter()
                    .filter_map(|item| item_part(item, depth + 1))
                    .collect(),
            },
        }),
    }
}

fn leaf(role: Role, words: String) -> Part {
    Part {
        role,
        words,
        children: Vec::new(),
    }
}

/// A part that holds the content of `nodes` with the role `role`. A content of one item
/// without parts gives no children.
fn slot(role: Role, nodes: &[Node], depth: usize) -> Option<Part> {
    let words = speech::nodes_text(nodes);
    let inner = content(nodes, depth + 1);
    let children = match inner.as_slice() {
        [one] if one.children.is_empty() => Vec::new(),
        _ => inner,
    };
    Some(Part {
        role,
        words,
        children,
    })
}

fn child_slot(role: Role, node: Option<&Node>, depth: usize) -> Option<Part> {
    node.filter(|node| node.kind != Kind::NoScript)
        .and_then(|node| slot(role, slice::from_ref(node), depth))
}

fn node_part(node: &Node, words: String, depth: usize) -> Part {
    let node = speech::unwrap(node);
    let with = |role: Role, children: Vec<Option<Part>>| Part {
        role,
        words: words.clone(),
        children: children.into_iter().flatten().collect(),
    };
    if depth > MAX_SPEECH_DEPTH {
        return leaf(Role::Row, words.clone());
    }
    if speech::large(node).is_some() && node.kind != Kind::Operator {
        return scripted(node, words.clone(), depth);
    }
    match node.kind {
        Kind::Identifier => leaf(Role::Identifier, words),
        Kind::Number => leaf(Role::Number, words),
        Kind::Operator => leaf(Role::Operator, words),
        Kind::Text | Kind::StringLiteral => leaf(Role::Text, words),
        Kind::Fraction => with(
            Role::Fraction,
            vec![
                child_slot(Role::Numerator, node.child(0), depth),
                child_slot(Role::Denominator, node.child(1), depth),
            ],
        ),
        Kind::SquareRoot => with(
            Role::SquareRoot,
            vec![slot(Role::Radicand, &node.children, depth)],
        ),
        Kind::Root => with(
            Role::Root,
            vec![
                child_slot(Role::Radicand, node.child(0), depth),
                child_slot(Role::Index, node.child(1), depth),
            ],
        ),
        Kind::Sub
        | Kind::Sup
        | Kind::SubSup
        | Kind::Under
        | Kind::Over
        | Kind::UnderOver
        | Kind::Multiscripts => scripted(node, words, depth),
        Kind::Table => Part {
            role: Role::Table,
            words,
            children: table_rows(node, depth),
        },
        Kind::TableRow | Kind::LabeledRow => Part {
            role: Role::TableRow,
            words,
            children: table_cells(node, depth),
        },
        Kind::TableCell => Part {
            role: Role::TableCell,
            words,
            children: content(&node.children, depth + 1),
        },
        Kind::Enclose => with(Role::Enclosed, vec![slot(Role::Row, &node.children, depth)]),
        Kind::Semantics => match node.child(0) {
            Some(first) => node_part(first, words, depth + 1),
            None => leaf(Role::Row, words),
        },
        _ => Part {
            role: Role::Row,
            words,
            children: content(&node.children, depth + 1),
        },
    }
}

fn scripted(node: &Node, words: String, depth: usize) -> Part {
    let children = match node.kind {
        Kind::Sub => vec![
            child_slot(Role::Base, node.child(0), depth),
            child_slot(Role::Subscript, node.child(1), depth),
        ],
        Kind::Sup => vec![
            child_slot(Role::Base, node.child(0), depth),
            child_slot(Role::Superscript, node.child(1), depth),
        ],
        Kind::SubSup => vec![
            child_slot(Role::Base, node.child(0), depth),
            child_slot(Role::Subscript, node.child(1), depth),
            child_slot(Role::Superscript, node.child(2), depth),
        ],
        Kind::Under => vec![
            child_slot(Role::Base, node.child(0), depth),
            child_slot(Role::Underscript, node.child(1), depth),
        ],
        Kind::Over => vec![
            child_slot(Role::Base, node.child(0), depth),
            child_slot(Role::Overscript, node.child(1), depth),
        ],
        Kind::UnderOver => vec![
            child_slot(Role::Base, node.child(0), depth),
            child_slot(Role::Underscript, node.child(1), depth),
            child_slot(Role::Overscript, node.child(2), depth),
        ],
        _ => multiscripts(node, depth),
    };
    Part {
        role: Role::Scripted,
        words,
        children: children.into_iter().flatten().collect(),
    }
}

fn multiscripts(node: &Node, depth: usize) -> Vec<Option<Part>> {
    let mut children = node.children.iter();
    let mut parts = vec![child_slot(Role::Base, children.next(), depth)];
    let mut pre = false;
    let mut index = 0;
    for child in children {
        if child.kind == Kind::PreScripts {
            pre = true;
            index = 0;
            continue;
        }
        let role = match (pre, index % 2 == 0) {
            (false, true) => Role::Subscript,
            (false, false) => Role::Superscript,
            (true, true) => Role::PreSubscript,
            (true, false) => Role::PreSuperscript,
        };
        parts.push(child_slot(role, Some(child), depth));
        index += 1;
    }
    parts
}

fn table_rows(table: &Node, depth: usize) -> Vec<Part> {
    speech::table_rows(table)
        .map(|row| Part {
            role: Role::TableRow,
            words: speech::node_text(row),
            children: table_cells(row, depth + 1),
        })
        .collect()
}

fn table_cells(row: &Node, depth: usize) -> Vec<Part> {
    speech::table_cells(row)
        .filter_map(|cell| slot(Role::TableCell, slice::from_ref(cell), depth + 1))
        .collect()
}
