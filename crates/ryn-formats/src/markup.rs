//! Never fails on malformed markup: book files often break the XML rules, for example with `&nbsp;`
//! in XHTML.

use ryn_parse::entities;

#[derive(Debug, Clone, PartialEq)]
pub enum Token<'a> {
    Start {
        name: &'a str,
        attrs: Vec<(&'a str, String)>,
        self_closing: bool,
    },
    End {
        name: &'a str,
    },
    Text(String),
    Raw(&'a str),
}

/// Later attributes are skipped, so that a crafted tag with millions of them does not take many
/// times its size in memory.
pub const MAX_TAG_ATTRIBUTES: usize = 1_024;

pub struct Tokenizer<'a> {
    src: &'a str,
    pos: usize,
    raw_until: Option<&'static str>,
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

    pub fn token_range(&self) -> std::ops::Range<usize> {
        self.token_start..self.pos
    }

    fn rest(&self) -> &'a str {
        &self.src[self.pos..]
    }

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

/// HTML of Word holds `<?xml:namespace ... />`, which an HTML parser ends at the first `>`.
pub(crate) fn instruction_end(src: &str) -> usize {
    let body = src.get(2..).unwrap_or_default();
    let holds_tags = body
        .trim_start_matches(|c| !matches!(c, '<' | '>'))
        .starts_with('<');
    let limit = if holds_tags { "<?" } else { "<" };
    body.split(limit)
        .next()
        .and_then(|part| part.find("?>"))
        .map(|at| at + 4)
        .or_else(|| body.find('>').map(|at| at + 3))
        .unwrap_or(src.len())
}

/// Returns the length with the `>`, and the offset of the `[` of the internal subset.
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
                self.pos += instruction_end(rest);
            } else if rest.starts_with("</") {
                if let Some(token) = self.end_tag() {
                    return Some(token);
                }
            } else if rest[1..].starts_with(|c: char| c.is_alphabetic() || c == '_' || c == ':') {
                if let Some(token) = self.start_tag() {
                    return Some(token);
                }
            } else {
                let len = rest[1..].find('<').map_or(rest.len(), |i| i + 1);
                self.pos += len;
                return Some(Token::Text(entities::decode(&rest[..len])));
            }
        }
        None
    }
}

pub fn local_name(name: &str) -> String {
    name.rsplit(':').next().unwrap_or(name).to_ascii_lowercase()
}

/// The names are local names in ASCII lowercase.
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

/// A node takes about 72 bytes, so a tree takes at most about 20 MB. A package file of a book with
/// 50,000 chapters has about 200,000 nodes.
pub const MAX_NODES: usize = 250_000;

/// For the whole tree. The largest package file of `corpus/` has about 2,500 attributes.
pub const MAX_ATTRIBUTES: usize = 1_000_000;

pub fn parse_document(src: &str) -> Element {
    parse_document_within(src, MAX_NODES, MAX_ATTRIBUTES)
}

fn parse_document_within(src: &str, max_nodes: usize, max_attributes: usize) -> Element {
    /// Deeper elements are flattened into their ancestor.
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
    let mut attributes_left = max_attributes;
    for token in Tokenizer::new(src) {
        if nodes >= max_nodes {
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
    pub fn attr(&self, name: &str) -> Option<&str> {
        self.attrs
            .iter()
            .find(|(n, _)| n == name)
            .map(|(_, v)| v.as_str())
    }

    /// The text without that of the elements of the same name inside. With it, a text below nested
    /// elements would count once for each of them.
    pub fn text(&self) -> String {
        let mut out = String::new();
        self.collect_text(&self.name, &mut out);
        out.trim().to_owned()
    }

    fn collect_text(&self, name: &str, out: &mut String) {
        for child in &self.children {
            match child {
                Node::Text(text) => out.push_str(text),
                Node::Element(e) if e.name == name => {}
                Node::Element(e) => e.collect_text(name, out),
            }
        }
    }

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

    pub fn find(&self, name: &str) -> Option<&Element> {
        self.descendants().into_iter().find(|e| e.name == name)
    }
}

#[cfg(test)]
#[path = "markup_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "markup_declaration_quotes_tests.rs"]
mod markup_declaration_quotes_tests;
