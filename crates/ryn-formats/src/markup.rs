//! A lenient tokenizer for XML and HTML, and a small element tree for XML documents.
//!
//! The tokenizer never fails. Malformed markup gives text or is skipped. It does not
//! check well-formedness, because book files often break the XML rules (for example
//! with HTML entities such as `&nbsp;` in XHTML).

use ryn_parse::entities;

#[derive(Debug, Clone, PartialEq)]
pub enum Token<'a> {
    /// A start tag. `name` is as written, for example `dc:title`.
    Start {
        name: &'a str,
        attrs: Vec<(&'a str, String)>,
        self_closing: bool,
    },
    End {
        name: &'a str,
    },
    /// Text with entities decoded.
    Text(String),
    /// The raw content of a `<script>` or `<style>` element.
    Raw(&'a str),
}

/// The most attributes that a start tag keeps. Later attributes of the tag are skipped.
/// A real tag has a few attributes; the limit keeps a crafted tag with millions of
/// attributes from taking many times its size in memory.
pub const MAX_TAG_ATTRIBUTES: usize = 1_024;

pub struct Tokenizer<'a> {
    src: &'a str,
    pos: usize,
    /// The end-tag name of a raw text element (`script` or `style`) that starts here.
    raw_until: Option<&'static str>,
    /// The byte offset where the last returned token starts.
    token_start: usize,
}

impl<'a> Tokenizer<'a> {
    pub fn new(src: &'a str) -> Tokenizer<'a> {
        Tokenizer {
            src,
            pos: 0,
            raw_until: None,
            token_start: 0,
        }
    }

    /// The byte range in the source of the token that [`Iterator::next`] returned last.
    pub fn token_range(&self) -> std::ops::Range<usize> {
        self.token_start..self.pos
    }

    fn rest(&self) -> &'a str {
        &self.src[self.pos..]
    }

    /// Moves to the end of the first `needle` after `from` bytes, or to the end of the
    /// source. Returns the text before `needle`.
    fn skip_past(&mut self, from: usize, needle: &str) -> &'a str {
        let start = self.pos + from;
        match self.src[start..].find(needle) {
            Some(i) => {
                self.pos = start + i + needle.len();
                &self.src[start..start + i]
            }
            None => {
                self.pos = self.src.len();
                &self.src[start..]
            }
        }
    }

    fn raw_text(&mut self, end_name: &str) -> Token<'a> {
        let rest = self.rest();
        let bytes = rest.as_bytes();
        let needle = format!("</{end_name}");
        let mut len = 0;
        while let Some(at) = find_ascii_ci(&bytes[len..], needle.as_bytes()) {
            len += at;
            let after = len + needle.len();
            // `</stylex` ends no `style`.
            if bytes.get(after).is_none_or(|&b| is_tag_delimiter(b)) {
                self.pos += len;
                return Token::Raw(&rest[..len]);
            }
            len = after;
        }
        let len = rest.len();
        self.pos += len;
        Token::Raw(&rest[..len])
    }

    fn declaration(&mut self) {
        // `<!DOCTYPE ...>`, possibly with an internal subset in brackets.
        let (end, _) = declaration_parts(self.rest());
        self.pos += end;
    }

    fn end_tag(&mut self) -> Option<Token<'a>> {
        let rest = &self.rest()[2..];
        let name_len = rest
            .find(|c: char| c.is_ascii_whitespace() || c == '>')
            .unwrap_or(rest.len());
        let name = &rest[..name_len];
        self.skip_past(2 + name_len, ">");
        (!name.is_empty()).then_some(Token::End { name })
    }

    /// Parses a start tag. Returns `None` and moves to the end if the tag does not end.
    fn start_tag(&mut self) -> Option<Token<'a>> {
        let src = self.src;
        let bytes = src.as_bytes();
        let mut i = self.pos + 1;
        let name_start = i;
        while i < bytes.len() && !is_tag_delimiter(bytes[i]) {
            i += 1;
        }
        let name = &src[name_start..i];
        let mut attrs = Vec::new();
        loop {
            while i < bytes.len() && bytes[i].is_ascii_whitespace() {
                i += 1;
            }
            match bytes.get(i) {
                None => break,
                Some(b'>') => {
                    self.pos = i + 1;
                    self.raw_until = raw_text_element(name);
                    return Some(Token::Start {
                        name,
                        attrs,
                        self_closing: false,
                    });
                }
                Some(b'/') if bytes.get(i + 1) == Some(&b'>') => {
                    self.pos = i + 2;
                    return Some(Token::Start {
                        name,
                        attrs,
                        self_closing: true,
                    });
                }
                Some(b'/') => {
                    i += 1;
                    continue;
                }
                Some(_) => {}
            }
            let attr_start = i;
            while i < bytes.len() && !is_tag_delimiter(bytes[i]) && bytes[i] != b'=' {
                i += 1;
            }
            let attr_name = &src[attr_start..i];
            while i < bytes.len() && bytes[i].is_ascii_whitespace() {
                i += 1;
            }
            if bytes.get(i) != Some(&b'=') {
                if attrs.len() < MAX_TAG_ATTRIBUTES {
                    attrs.push((attr_name, String::new()));
                }
                continue;
            }
            i += 1;
            while i < bytes.len() && bytes[i].is_ascii_whitespace() {
                i += 1;
            }
            let value = match bytes.get(i) {
                Some(&quote @ (b'"' | b'\'')) => {
                    let value_start = i + 1;
                    match bytes[value_start..].iter().position(|&b| b == quote) {
                        Some(len) => {
                            i = value_start + len + 1;
                            &src[value_start..value_start + len]
                        }
                        None => break,
                    }
                }
                _ => {
                    let value_start = i;
                    while i < bytes.len() && !bytes[i].is_ascii_whitespace() && bytes[i] != b'>' {
                        i += 1;
                    }
                    &src[value_start..i]
                }
            };
            if attrs.len() < MAX_TAG_ATTRIBUTES {
                attrs.push((attr_name, entities::decode(value)));
            }
        }
        self.pos = src.len();
        None
    }
}

/// The parts of a declaration `<!...>` at the start of `src` (for example a `DOCTYPE`):
/// the length of the declaration, with its `>`, and the offset of the `[` that starts its
/// internal subset, if it has one. A `[`, a `]`, or a `>` inside a quoted literal, and
/// inside a comment or a processing instruction of the subset, is part of that literal,
/// comment, or instruction, as the XML specification reads it. A quote without its
/// closing quote is an ordinary character. A declaration without its end runs to the end
/// of `src`.
pub(crate) fn declaration_parts(src: &str) -> (usize, Option<usize>) {
    let bytes = src.as_bytes();
    let after = |from: usize, needle: &[u8]| {
        bytes
            .get(from..)
            .and_then(|rest| rest.windows(needle.len()).position(|w| w == needle))
            .map(|at| from + at + needle.len())
    };
    let mut depth = 0usize;
    let mut subset = None;
    // Past `<!`, so that the start of a comment is not a comment of the subset.
    let mut i = 2.min(bytes.len());
    while i < bytes.len() {
        match bytes[i] {
            quote @ (b'"' | b'\'') => {
                if let Some(end) = after(i + 1, &[quote]) {
                    i = end;
                    continue;
                }
            }
            b'<' if depth > 0 && bytes[i..].starts_with(b"<!--") => {
                i = after(i + 4, b"-->").unwrap_or(bytes.len());
                continue;
            }
            b'<' if depth > 0 && bytes[i..].starts_with(b"<?") => {
                i = after(i + 2, b"?>").unwrap_or(bytes.len());
                continue;
            }
            b'[' => {
                if subset.is_none() {
                    subset = Some(i);
                }
                depth += 1;
            }
            b']' => depth = depth.saturating_sub(1),
            b'>' if depth == 0 => return (i + 1, subset),
            _ => {}
        }
        i += 1;
    }
    (bytes.len(), subset)
}

fn is_tag_delimiter(b: u8) -> bool {
    b.is_ascii_whitespace() || b == b'>' || b == b'/'
}

fn raw_text_element(name: &str) -> Option<&'static str> {
    if name.eq_ignore_ascii_case("script") {
        Some("script")
    } else if name.eq_ignore_ascii_case("style") {
        Some("style")
    } else {
        None
    }
}

fn find_ascii_ci(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    if needle.is_empty() || haystack.len() < needle.len() {
        return None;
    }
    (0..=haystack.len() - needle.len())
        .find(|&i| haystack[i..i + needle.len()].eq_ignore_ascii_case(needle))
}

impl<'a> Iterator for Tokenizer<'a> {
    type Item = Token<'a>;

    fn next(&mut self) -> Option<Token<'a>> {
        if let Some(end_name) = self.raw_until.take() {
            self.token_start = self.pos;
            return Some(self.raw_text(end_name));
        }
        while self.pos < self.src.len() {
            self.token_start = self.pos;
            let rest = self.rest();
            if !rest.starts_with('<') {
                let len = rest.find('<').unwrap_or(rest.len());
                self.pos += len;
                return Some(Token::Text(entities::decode(&rest[..len])));
            }
            if rest.starts_with("<!--") {
                self.skip_past(4, "-->");
            } else if rest.starts_with("<![CDATA[") {
                let text = self.skip_past(9, "]]>");
                return Some(Token::Text(text.to_owned()));
            } else if rest.starts_with("<!") {
                self.declaration();
            } else if rest.starts_with("<?") {
                self.skip_past(2, "?>");
            } else if rest.starts_with("</") {
                if let Some(token) = self.end_tag() {
                    return Some(token);
                }
            } else if rest[1..].starts_with(|c: char| c.is_alphabetic() || c == '_' || c == ':') {
                if let Some(token) = self.start_tag() {
                    return Some(token);
                }
            } else {
                // A `<` that does not start markup is text.
                let len = rest[1..].find('<').map_or(rest.len(), |i| i + 1);
                self.pos += len;
                return Some(Token::Text(entities::decode(&rest[..len])));
            }
        }
        None
    }
}

/// Returns the part of a name after the namespace prefix, in ASCII lowercase.
pub fn local_name(name: &str) -> String {
    name.rsplit(':').next().unwrap_or(name).to_ascii_lowercase()
}

/// An element of an XML document. Names are local names in ASCII lowercase.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Element {
    pub name: String,
    pub attrs: Vec<(String, String)>,
    pub children: Vec<Node>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Node {
    Element(Element),
    Text(String),
}

/// The most nodes (elements and text nodes) that [`parse_document`] keeps. A node takes
/// about 72 bytes, also for the 4 bytes of `<a/>`, so a document without a limit takes
/// about 20 times its size in memory. The largest package file of `corpus/` has about
/// 2,100 nodes, and a package file of a book with 50,000 chapters has about 200,000.
/// With this limit, a tree takes at most about 20 MB.
pub const MAX_NODES: usize = 250_000;

/// The most attributes that [`parse_document`] keeps in the whole tree. An attribute
/// takes about 48 bytes and its two strings. The largest package file of `corpus/` has
/// about 2,500 attributes.
pub const MAX_ATTRIBUTES: usize = 1_000_000;

/// Parses a document into a tree. The root is an element named `#document`.
///
/// The tree keeps at most [`MAX_NODES`] nodes and [`MAX_ATTRIBUTES`] attributes. If the
/// document has more nodes, the parse stops there and gives the tree of the part before.
/// If it has more attributes, the later elements have no attributes.
pub fn parse_document(src: &str) -> Element {
    /// The maximum element depth. Deeper elements are flattened into their ancestor.
    const MAX_DEPTH: usize = 256;

    fn close(stack: &mut Vec<Element>) {
        if stack.len() > 1 {
            let element = stack.pop().expect("the stack has two elements");
            let parent = stack.last_mut().expect("the stack has a root");
            parent.children.push(Node::Element(element));
        }
    }

    let mut stack = vec![Element {
        name: "#document".into(),
        ..Element::default()
    }];
    let mut nodes = 0usize;
    let mut attributes_left = MAX_ATTRIBUTES;
    for token in Tokenizer::new(src) {
        if nodes >= MAX_NODES {
            break;
        }
        match token {
            Token::Start {
                name,
                attrs,
                self_closing,
            } => {
                nodes += 1;
                let attrs: Vec<(String, String)> = attrs
                    .into_iter()
                    .take(attributes_left)
                    .map(|(n, v)| (local_name(n), v))
                    .collect();
                attributes_left -= attrs.len();
                let element = Element {
                    name: local_name(name),
                    attrs,
                    children: Vec::new(),
                };
                if self_closing || stack.len() >= MAX_DEPTH {
                    let top = stack.last_mut().expect("the stack has a root");
                    top.children.push(Node::Element(element));
                } else {
                    stack.push(element);
                }
            }
            Token::End { name } => {
                let name = local_name(name);
                if let Some(index) = stack.iter().skip(1).rposition(|e| e.name == name) {
                    while stack.len() > index + 1 {
                        close(&mut stack);
                    }
                }
            }
            Token::Text(text) => {
                nodes += 1;
                let top = stack.last_mut().expect("the stack has a root");
                top.children.push(Node::Text(text));
            }
            Token::Raw(_) => {}
        }
    }
    while stack.len() > 1 {
        close(&mut stack);
    }
    stack.pop().expect("the stack has a root")
}

impl Element {
    /// Returns the value of an attribute by local name.
    pub fn attr(&self, name: &str) -> Option<&str> {
        self.attrs
            .iter()
            .find(|(n, _)| n == name)
            .map(|(_, v)| v.as_str())
    }

    /// Returns the text of the element and all its descendants, trimmed.
    pub fn text(&self) -> String {
        let mut out = String::new();
        self.collect_text(&mut out);
        out.trim().to_owned()
    }

    fn collect_text(&self, out: &mut String) {
        for child in &self.children {
            match child {
                Node::Text(text) => out.push_str(text),
                Node::Element(e) => e.collect_text(out),
            }
        }
    }

    /// Returns all descendant elements in document order.
    pub fn descendants(&self) -> Vec<&Element> {
        let mut out = Vec::new();
        self.collect_descendants(&mut out);
        out
    }

    fn collect_descendants<'s>(&'s self, out: &mut Vec<&'s Element>) {
        for child in &self.children {
            if let Node::Element(e) = child {
                out.push(e);
                e.collect_descendants(out);
            }
        }
    }

    /// Returns the first descendant element with the local name `name`.
    pub fn find(&self, name: &str) -> Option<&Element> {
        self.descendants().into_iter().find(|e| e.name == name)
    }
}

#[cfg(test)]
#[path = "markup_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "markup_tree_memory_limit_tests.rs"]
mod markup_tree_memory_limit_tests;

#[cfg(test)]
#[path = "markup_declaration_quotes_tests.rs"]
mod markup_declaration_quotes_tests;
