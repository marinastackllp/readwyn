//! The parser: MathML markup to a tree of [`Node`]s, with the limits
//! [`MAX_SOURCE`], [`MAX_DEPTH`], [`MAX_NODES`], and [`MAX_ATTRIBUTES`].

use quick_xml::Reader;
use quick_xml::events::Event;
use ryn_parse::{entities, escape};

use crate::names;
use crate::tree::{Kind, Node};
use crate::{MAX_ATTRIBUTES, MAX_DEPTH, MAX_NODES, MAX_SOURCE, MathError};

/// Parses `source` and gives its first `math` element. An element that the markup does
/// not close closes at the end.
pub(crate) fn math_element(source: &str) -> Result<Node, MathError> {
    if source.len() > MAX_SOURCE {
        return Err(MathError::TooLarge);
    }
    let mut reader = Reader::from_str(source);
    let config = reader.config_mut();
    config.check_end_names = false;
    config.allow_unmatched_ends = true;
    config.expand_empty_elements = true;
    config.allow_dangling_amp = true;
    config.check_comments = false;

    let mut builder = Builder::default();
    loop {
        match reader.read_event().map_err(|_| MathError::Malformed)? {
            Event::Start(start) => {
                builder.flush()?;
                let name = local(start.local_name().as_ref());
                let attrs = start
                    .attributes()
                    .with_checks(false)
                    .flatten()
                    .take(MAX_ATTRIBUTES)
                    .map(|attribute| {
                        let value = String::from_utf8_lossy(&attribute.value);
                        (
                            local(attribute.key.local_name().as_ref()),
                            entities::decode_math(&value),
                        )
                    })
                    .collect();
                builder.open(name, attrs)?;
            }
            Event::End(end) => {
                builder.flush()?;
                builder.close_named(&local(end.local_name().as_ref()));
            }
            Event::Text(text) => {
                builder
                    .raw
                    .push_str(&text.decode().map_err(|_| MathError::Malformed)?);
            }
            Event::GeneralRef(reference) => {
                let name = reference.decode().map_err(|_| MathError::Malformed)?;
                builder.raw.push('&');
                builder.raw.push_str(&name);
                builder.raw.push(';');
            }
            Event::CData(data) => {
                // The raw text is decoded at the flush: escape it so that it stays as written.
                let text = data.decode().map_err(|_| MathError::Malformed)?;
                builder.raw.push_str(&escape::text(&text));
            }
            Event::Eof => break,
            _ => {}
        }
    }
    builder.flush()?;
    while builder.stack.len() > 1 {
        builder.close();
    }
    builder
        .stack
        .pop()
        .into_iter()
        .flat_map(|document| document.children)
        .find(|node| node.kind == Kind::Math)
        .ok_or(MathError::NotMath)
}

/// The local name of an element or an attribute, in ASCII lowercase.
fn local(name: &[u8]) -> String {
    String::from_utf8_lossy(name).to_ascii_lowercase()
}

/// The text with each run of XML white space as one space, without white space at the
/// ends (the rule of MathML for the text of a token element).
pub(crate) fn collapse(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for part in text
        .split([' ', '\t', '\n', '\r'])
        .filter(|part| !part.is_empty())
    {
        if !out.is_empty() {
            out.push(' ');
        }
        out.push_str(part);
    }
    out
}

#[derive(Default)]
struct Builder {
    /// The open elements. The first is the document, which is no element.
    stack: Vec<Node>,
    /// The local names of the open elements, beside `stack`.
    names: Vec<String>,
    /// The raw text since the last tag, with its references not decoded yet.
    raw: String,
    /// The elements and text nodes so far.
    nodes: usize,
}

impl Builder {
    fn top(&mut self) -> &mut Node {
        if self.stack.is_empty() {
            self.stack.push(Node::token(Kind::Other, ""));
            self.names.push(String::new());
        }
        let last = self.stack.len() - 1;
        &mut self.stack[last]
    }

    fn count(&mut self) -> Result<(), MathError> {
        self.nodes += 1;
        if self.nodes > MAX_NODES {
            return Err(MathError::TooLarge);
        }
        Ok(())
    }

    /// Adds the raw text as a text node of the open element. In a token element, the text
    /// stays as written until the token closes. Elsewhere, only text that is not white
    /// space stays.
    fn flush(&mut self) -> Result<(), MathError> {
        if self.raw.is_empty() {
            return Ok(());
        }
        let text = entities::decode_math(&std::mem::take(&mut self.raw));
        let in_token = self.top().kind.is_token();
        let text = if in_token { text } else { collapse(&text) };
        if text.is_empty() {
            return Ok(());
        }
        if let Some(last) = self.top().children.last_mut()
            && last.kind == Kind::Text
            && last.attrs.is_empty()
            && last.children.is_empty()
            && in_token
        {
            last.text.push_str(&text);
            return Ok(());
        }
        self.count()?;
        self.top().children.push(Node::token(Kind::Text, &text));
        Ok(())
    }

    fn open(&mut self, name: String, attrs: Vec<(String, String)>) -> Result<(), MathError> {
        self.top();
        if self.stack.len() > MAX_DEPTH {
            return Err(MathError::TooDeep);
        }
        self.count()?;
        self.stack.push(Node {
            kind: names::kind(&name),
            attrs,
            ..Node::default()
        });
        self.names.push(name);
        Ok(())
    }

    /// Closes the open element `name` and the elements inside it. An end tag without its
    /// start tag does nothing.
    fn close_named(&mut self, name: &str) {
        if let Some(index) = self.names.iter().skip(1).rposition(|open| open == name) {
            while self.stack.len() > index + 1 {
                self.close();
            }
        }
    }

    fn close(&mut self) {
        if self.stack.len() < 2 {
            return;
        }
        if let (Some(node), Some(_)) = (self.stack.pop(), self.names.pop()) {
            let node = finish(node);
            self.top().children.push(node);
        }
    }
}

/// The last step of an element: a token element (`mi`, `mn`, `mo`, `mtext`, `ms`,
/// `annotation`) takes the text of its content and keeps no children, and `mfenced`
/// becomes a row with its fences and separators as `mo` children. The text has its
/// references decoded, no white space at the ends, and each run of white space as one
/// space (`collapse`). The text of an element inside a token goes into the token.
fn finish(mut node: Node) -> Node {
    if node.kind.is_token() {
        let mut text = String::new();
        collect_text(&node.children, &mut text);
        node.text = collapse(&text);
        node.children.clear();
        return node;
    }
    if node.kind == Kind::Fenced {
        return fenced_row(node);
    }
    node
}

/// The text of `children` and their content, in order. The depth of the tree is
/// limited by `MAX_DEPTH`.
fn collect_text(children: &[Node], out: &mut String) {
    for child in children {
        out.push_str(&child.text);
        collect_text(&child.children, out);
    }
}

/// `mfenced` as a row: its open fence, its children with a separator between each two, and
/// its close fence. The defaults are `(`, `)`, and `,`. The last separator repeats.
fn fenced_row(node: Node) -> Node {
    let open = collapse(node.attr(names::OPEN).unwrap_or("("));
    let close = collapse(node.attr(names::CLOSE).unwrap_or(")"));
    let separators: Vec<char> = node
        .attr(names::SEPARATORS)
        .unwrap_or(",")
        .chars()
        .filter(|c| !c.is_whitespace())
        .collect();
    let operator = |text: &str| Node::token(Kind::Operator, text);
    let mut children = Vec::with_capacity(node.children.len() * 2 + 2);
    if !open.is_empty() {
        children.push(operator(&open));
    }
    for (index, child) in node.children.into_iter().enumerate() {
        if index > 0
            && let Some(&separator) = separators.get(index - 1).or(separators.last())
        {
            children.push(operator(separator.encode_utf8(&mut [0; 4])));
        }
        children.push(child);
    }
    if !close.is_empty() {
        children.push(operator(&close));
    }
    Node {
        kind: Kind::Row,
        text: String::new(),
        attrs: node.attrs,
        children,
    }
}
