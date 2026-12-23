use std::collections::HashMap;

use ryn_formats::{Token, Tokenizer, local_name};

#[derive(Debug, Clone, Default, PartialEq)]
pub struct XmlElement {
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

    pub fn attr(&self, name: &str) -> Option<&str> {
        self.attrs
            .iter()
            .find(|(n, _)| local_name(n) == name.to_ascii_lowercase())
            .map(|(_, v)| v.as_str())
    }

    pub fn attr_exact(&self, name: &str) -> Option<&str> {
        self.attrs
            .iter()
            .find(|(n, _)| n.eq_ignore_ascii_case(name))
            .map(|(_, v)| v.as_str())
    }

    pub fn text(&self) -> String {
        self.raw_text().trim().to_owned()
    }

    /// The text of the element and of its descendants, as the file has it: the white
    /// space at its ends stays. A `br` is a space.
    pub fn raw_text(&self) -> String {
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

    /// `local` must be in lowercase.
    pub fn is_local(&self, local: &str) -> bool {
        let own = self.name.rsplit(':').next().unwrap_or(self.name.as_str());
        own.len() == local.len()
            && own
                .bytes()
                .zip(local.bytes())
                .all(|(a, b)| a.to_ascii_lowercase() == b)
    }
}

/// The deepest nesting that [`parse`] keeps, so that the recursive drop and clone of a tree fit any
/// thread stack. Real files nest fewer than 20 levels.
const MAX_DEPTH: usize = 256;

/// The parse stops at this count of elements and texts. A node takes about 150 bytes, and a book of
/// 80,000 chapters has about 240,000 nodes.
pub(crate) const MAX_NODES: usize = 1_000_000;

pub fn parse(src: &str) -> XmlElement {
    let mut stack = vec![XmlElement {
        name: "#document".into(),
        ..XmlElement::default()
    }];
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
