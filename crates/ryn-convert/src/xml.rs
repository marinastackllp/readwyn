//! A small element tree for package files (OPF), NCX files, and container files. Names
//! keep their prefix; [`XmlElement::local`] gives the local name in lowercase.

use std::collections::HashMap;

use ryn_formats::{Token, Tokenizer, local_name};

#[derive(Debug, Clone, Default, PartialEq)]
pub struct XmlElement {
    /// The name as written, for example `dc:Title`.
    pub name: String,
    pub attrs: Vec<(String, String)>,
    pub children: Vec<XmlNode>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum XmlNode {
    Element(XmlElement),
    Text(String),
}

impl XmlElement {
    pub fn local(&self) -> String {
        local_name(&self.name)
    }

    /// The value of the attribute whose local name is `name`, ignoring case.
    pub fn attr(&self, name: &str) -> Option<&str> {
        self.attrs
            .iter()
            .find(|(n, _)| local_name(n) == name.to_ascii_lowercase())
            .map(|(_, v)| v.as_str())
    }

    /// The attribute with exactly this name, for example `opf:role`.
    pub fn attr_exact(&self, name: &str) -> Option<&str> {
        self.attrs
            .iter()
            .find(|(n, _)| n.eq_ignore_ascii_case(name))
            .map(|(_, v)| v.as_str())
    }

    /// The text of the element and of its descendants, without the white space at its
    /// ends.
    pub fn text(&self) -> String {
        self.raw_text().trim().to_owned()
    }

    /// The text of the element and of its descendants, as the file has it: the white
    /// space at its ends stays. A `br` is a space.
    pub fn raw_text(&self) -> String {
        // A walk with its own stack: the depth of a tree costs no thread stack.
        let mut out = String::new();
        let mut pending = vec![self.children.iter()];
        while let Some(top) = pending.last_mut() {
            match top.next() {
                Some(XmlNode::Text(t)) => out.push_str(t),
                Some(XmlNode::Element(e)) => {
                    if e.local() == "br" {
                        out.push(' ');
                    }
                    pending.push(e.children.iter());
                }
                None => {
                    pending.pop();
                }
            }
        }
        out
    }

    pub fn elements(&self) -> impl Iterator<Item = &XmlElement> {
        self.children.iter().filter_map(|c| match c {
            XmlNode::Element(e) => Some(e),
            XmlNode::Text(_) => None,
        })
    }

    /// All descendants in document order.
    pub fn descendants(&self) -> Vec<&XmlElement> {
        let mut out = Vec::new();
        let mut pending = vec![self.children.iter()];
        while let Some(top) = pending.last_mut() {
            match top.next() {
                Some(XmlNode::Element(e)) => {
                    out.push(e);
                    pending.push(e.children.iter());
                }
                Some(XmlNode::Text(_)) => {}
                None => {
                    pending.pop();
                }
            }
        }
        out
    }

    /// The first descendant in document order whose local name is `local` (lowercase).
    pub fn find(&self, local: &str) -> Option<&XmlElement> {
        let mut pending = vec![self.children.iter()];
        while let Some(top) = pending.last_mut() {
            match top.next() {
                Some(XmlNode::Element(e)) => {
                    if e.is_local(local) {
                        return Some(e);
                    }
                    pending.push(e.children.iter());
                }
                Some(XmlNode::Text(_)) => {}
                None => {
                    pending.pop();
                }
            }
        }
        None
    }

    /// Whether [`XmlElement::local`] is `local`, without a copy of the name.
    pub fn is_local(&self, local: &str) -> bool {
        let own = self.name.rsplit(':').next().unwrap_or(self.name.as_str());
        own.len() == local.len()
            && own
                .bytes()
                .zip(local.bytes())
                .all(|(a, b)| a.to_ascii_lowercase() == b)
    }
}

/// The deepest nesting of elements that [`parse`] keeps. A start tag below this depth
/// becomes a child of the deepest open element, as in
/// `ryn_formats::markup::parse_document`. Real package, NCX, and container files nest
/// fewer than 20 levels. The limit keeps the recursive drop and clone of a tree within
/// any thread stack, and it bounds the search of an end tag.
const MAX_DEPTH: usize = 256;

/// The most nodes (elements and texts) that [`parse`] keeps; the parse stops there, and
/// gives the tree of the part before. A node takes about 150 bytes with its strings, so a
/// navigation document of a million entries (3 million nodes) took more than 1 GiB. A
/// package file of a book of 80,000 chapters has about 240,000 nodes.
pub(crate) const MAX_NODES: usize = 1_000_000;

/// Parses XML. The root is an element named `#document`. The tree keeps at most
/// [`MAX_NODES`] nodes.
pub fn parse(src: &str) -> XmlElement {
    let mut stack = vec![XmlElement {
        name: "#document".into(),
        ..XmlElement::default()
    }];
    // The lowercase local name of each element of `stack` (the root has none), and the
    // count of the open elements of each name. An end tag of a name that is not open
    // then costs no search of the stack.
    let mut names: Vec<String> = vec![String::new()];
    let mut open: HashMap<String, usize> = HashMap::new();
    fn close(
        stack: &mut Vec<XmlElement>,
        names: &mut Vec<String>,
        open: &mut HashMap<String, usize>,
    ) {
        if stack.len() > 1 {
            let e = stack
                .pop()
                .expect("`close` checked that an element is above the root");
            let name = names
                .pop()
                .expect("`names` has one entry for each element of `stack`");
            let left = open.get_mut(&name).map(|count| {
                *count -= 1;
                *count
            });
            if left == Some(0) {
                open.remove(&name);
            }
            stack
                .last_mut()
                .expect("the root stays on the stack until the end of the parse")
                .children
                .push(XmlNode::Element(e));
        }
    }
    let mut nodes = 0usize;
    for token in Tokenizer::new(src) {
        if !matches!(token, Token::End { .. }) {
            if nodes >= MAX_NODES {
                break;
            }
            nodes += 1;
        }
        match token {
            Token::Start {
                name,
                attrs,
                self_closing,
            } => {
                let e = XmlElement {
                    name: name.to_owned(),
                    attrs: attrs.into_iter().map(|(n, v)| (n.to_owned(), v)).collect(),
                    children: Vec::new(),
                };
                if self_closing || stack.len() >= MAX_DEPTH {
                    stack
                        .last_mut()
                        .expect("the root stays on the stack until the end of the parse")
                        .children
                        .push(XmlNode::Element(e));
                } else {
                    let local = local_name(name);
                    *open.entry(local.clone()).or_insert(0) += 1;
                    names.push(local);
                    stack.push(e);
                }
            }
            Token::End { name } => {
                let local = local_name(name);
                if open.contains_key(&local)
                    && let Some(i) = names.iter().skip(1).rposition(|n| *n == local)
                {
                    while stack.len() > i + 1 {
                        close(&mut stack, &mut names, &mut open);
                    }
                }
            }
            Token::Text(t) => stack
                .last_mut()
                .expect("the root stays on the stack until the end of the parse")
                .children
                .push(XmlNode::Text(t)),
            Token::Raw(r) => stack
                .last_mut()
                .expect("the root stays on the stack until the end of the parse")
                .children
                .push(XmlNode::Text(r.to_owned())),
        }
    }
    while stack.len() > 1 {
        close(&mut stack, &mut names, &mut open);
    }
    stack.pop().expect("the loop above stops at the root")
}

#[cfg(test)]
#[path = "xml_unmatched_end_tags_time_tests.rs"]
mod xml_unmatched_end_tags_time_tests;

#[cfg(test)]
#[path = "xml_node_limit_tests.rs"]
mod xml_node_limit_tests;
