//! Each step keeps the canonical text (`ryn_formats::ChapterText`): the characters, and a gap (a
//! space) between two characters exactly where the original has one.
//! A boundary is safe if the original has a gap there. Only an element with safe boundaries can
//! become a block element, and a chapter can start only at a safe place.

use std::collections::{HashMap, HashSet};

use ryn_formats::safe_markup::{
    Action, UrlUse, clean_attribute, element_action, safe_declaration, safe_url,
    split_declarations, without_comments,
};
use ryn_formats::{Token, Tokenizer, local_name};
use ryn_parse::escape;

/// The same list as `BLOCKS` of `ryn_formats` (`booktext.rs`).
pub const BLOCKS: [&str; 33] = [
    "address",
    "article",
    "aside",
    "blockquote",
    "br",
    "caption",
    "dd",
    "div",
    "dl",
    "dt",
    "figcaption",
    "figure",
    "footer",
    "h1",
    "h2",
    "h3",
    "h4",
    "h5",
    "h6",
    "header",
    "hr",
    "li",
    "nav",
    "ol",
    "p",
    "pre",
    "section",
    "table",
    "td",
    "th",
    "tr",
    "ul",
    "body",
];

/// The void elements of the canonical-text rules.
const VOID: [&str; 13] = [
    "area", "base", "br", "col", "embed", "hr", "img", "input", "link", "meta", "source", "track",
    "wbr",
];

const HTML_VOID: [&str; 14] = [
    "area", "base", "br", "col", "embed", "hr", "img", "input", "link", "meta", "param", "source",
    "track", "wbr",
];

pub fn is_block(name: &str) -> bool {
    BLOCKS.contains(&name)
}

#[derive(Debug, Clone, PartialEq)]
pub enum Node {
    Element(Element),
    Text(String),
    Raw(String),
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Element {
    pub name: String,
    pub raw_name: String,
    pub attrs: Vec<(String, String)>,
    pub children: Vec<Node>,
    pub start_safe: bool,
    pub end_safe: bool,
    pub foreign: bool,
}

impl Element {
    pub fn new(name: &str) -> Element {
        Element {
            name: name.to_owned(),
            raw_name: name.to_owned(),
            ..Element::default()
        }
    }

    pub fn attr(&self, name: &str) -> Option<&str> {
        self.attrs
            .iter()
            .find(|(n, _)| n.eq_ignore_ascii_case(name))
            .map(|(_, v)| v.as_str())
    }

    pub fn set_attr(&mut self, name: &str, value: impl Into<String>) {
        let value = value.into();
        match self
            .attrs
            .iter_mut()
            .find(|(n, _)| n.eq_ignore_ascii_case(name))
        {
            Some(slot) => slot.1 = value,
            None => self.attrs.push((name.to_owned(), value)),
        }
    }

    pub fn remove_attr(&mut self, name: &str) -> Option<String> {
        let index = self
            .attrs
            .iter()
            .position(|(n, _)| n.eq_ignore_ascii_case(name))?;
        Some(self.attrs.remove(index).1)
    }

    fn shell(&self) -> Element {
        let mut shell = Element {
            name: self.name.clone(),
            raw_name: self.raw_name.clone(),
            attrs: self.attrs.clone(),
            children: Vec::new(),
            start_safe: true,
            end_safe: true,
            foreign: self.foreign,
        };
        shell.remove_attr("id");
        shell
    }

    /// Over the limit, an unknown element becomes a `span`: its name can have any length.
    fn copy_within(&self, room: &mut usize) -> Element {
        let attrs: usize = self.attrs.iter().map(|(n, v)| n.len() + v.len()).sum();
        if let Some(left) = room.checked_sub(self.name.len() + self.raw_name.len() + attrs) {
            *room = left;
            return self.clone();
        }
        let known = HTML5.contains(&self.name.as_str());
        let mut bare = Element {
            start_safe: self.start_safe,
            end_safe: self.end_safe,
            ..Element::new(if known { &self.name } else { "span" })
        };
        for (name, value) in hiding_attributes(self) {
            bare.set_attr(name, value);
        }
        bare
    }

    pub fn text(&self) -> String {
        let mut out = String::new();
        collect_text(&self.children, &mut out);
        out
    }
}

fn collect_text(nodes: &[Node], out: &mut String) {
    for node in nodes {
        match node {
            Node::Text(t) => out.push_str(t),
            Node::Element(e) => {
                let gap = if is_block(&e.name) { " " } else { "" };
                out.push_str(gap);
                collect_text(&e.children, out);
                out.push_str(gap);
            }
            Node::Raw(_) => {}
        }
    }
}

pub fn has_text(nodes: &[Node]) -> bool {
    nodes.iter().any(|node| match node {
        Node::Text(t) => t.chars().any(|c| !c.is_whitespace()),
        Node::Element(e) => has_text(&e.children),
        Node::Raw(_) => false,
    })
}

pub(crate) fn is_media(name: &str) -> bool {
    matches!(name, "img" | "svg" | "hr" | "image")
}

fn is_blank(node: &Node) -> bool {
    matches!(node, Node::Text(t) if t.chars().all(char::is_whitespace))
}

struct Pending {
    slot: usize,
    left: bool,
    gaps: u64,
}

#[derive(Default)]
struct Gaps {
    safe: Vec<bool>,
    pending: Vec<Pending>,
    gaps: u64,
    chars_seen: bool,
    gaps_at_last_char: u64,
}

impl Gaps {
    fn boundary(&mut self) -> usize {
        let slot = self.safe.len();
        let left = !self.chars_seen || self.gaps > self.gaps_at_last_char;
        self.safe.push(left);
        if !left {
            self.pending.push(Pending {
                slot,
                left,
                gaps: self.gaps,
            });
        }
        slot
    }

    fn gap(&mut self) {
        self.gaps += 1;
    }

    fn char(&mut self) {
        for p in self.pending.drain(..) {
            self.safe[p.slot] = p.left || self.gaps > p.gaps;
        }
        self.chars_seen = true;
        self.gaps_at_last_char = self.gaps;
    }

    fn finish(&mut self) {
        for p in self.pending.drain(..) {
            self.safe[p.slot] = true;
        }
    }
}

struct Open {
    element: Element,
    start_slot: usize,
    skipped: bool,
}

/// The deepest nesting that [`parse`] builds. The deepest file of `corpus/` has 50 levels: old MOBI
/// files do not close `<mbp:pagebreak>`.
/// The later passes and the drop of the tree recurse once for each level, and the cleaner can make
/// the tree a few times deeper, so `STACK` must hold a few thousand levels.
pub(crate) const MAX_DEPTH: usize = 1024;

/// The most open phantoms that take no node of the limit of [`parse_within`]. Each takes about 50
/// bytes, so these take about 50 MB.
const MAX_BARE_PHANTOMS: usize = 1_000_000;

/// Only elements whose empty form without attributes shows nothing.
const BARE_PHANTOMS: [&str; 23] = [
    "a",
    "article",
    "b",
    "big",
    "blockquote",
    "center",
    "code",
    "div",
    "em",
    "font",
    "i",
    "li",
    "ol",
    "p",
    "s",
    "section",
    "small",
    "span",
    "strong",
    "sub",
    "sup",
    "u",
    "ul",
];

struct Phantom {
    name: String,
    block: bool,
    skipped: bool,
}

#[derive(Default)]
struct Phantoms {
    open: Vec<Phantom>,
    skipped: usize,
}

struct Built {
    element: Element,
    start_slot: usize,
    end_slot: usize,
}

enum Item {
    Built(Built),
    Text(String),
    Raw(String),
}

pub fn parse(html: &str) -> Vec<Node> {
    parse_within(html, usize::MAX).nodes
}

pub fn parse_within(html: &str, max_nodes: usize) -> Within {
    let mut nodes = 0usize;
    let mut cut = false;
    let mut gaps = Gaps::default();
    let mut stack: Vec<(Open, Vec<Item>)> = Vec::new();
    let mut top: Vec<Item> = Vec::new();
    let mut skip = 0usize;
    let mut phantoms = Phantoms::default();
    // With this count, an end tag without an open element costs no search of the stack.
    let mut open_names: HashMap<String, usize> = HashMap::new();

    fn current<'s>(
        stack: &'s mut [(Open, Vec<Item>)],
        top: &'s mut Vec<Item>,
    ) -> &'s mut Vec<Item> {
        match stack.last_mut() {
            Some((_, children)) => children,
            None => top,
        }
    }

    fn forget(open_names: &mut HashMap<String, usize>, name: &str) {
        if let Some(count) = open_names.get_mut(name) {
            *count -= 1;
            if *count == 0 {
                open_names.remove(name);
            }
        }
    }

    fn close(
        stack: &mut Vec<(Open, Vec<Item>)>,
        top: &mut Vec<Item>,
        gaps: &mut Gaps,
        skip: &mut usize,
        open_names: &mut HashMap<String, usize>,
    ) {
        let (open, children) = stack
            .pop()
            .expect("each call follows a check that `stack` is not empty");
        forget(open_names, &open.element.name);
        let end_slot = gaps.boundary();
        if open.skipped {
            *skip = skip.saturating_sub(1);
        } else if is_block(&open.element.name) {
            gaps.gap();
        }
        let mut element = open.element;
        element.children = children.into_iter().map(Item::into_node_pending).collect();
        let built = Built {
            element,
            start_slot: open.start_slot,
            end_slot,
        };
        current(stack, top).push(Item::Built(built));
    }

    fn push_space(items: &mut Vec<Item>) {
        if !matches!(items.last(), Some(Item::Text(t)) if t.ends_with(char::is_whitespace)) {
            items.push(Item::Text(" ".to_owned()));
        }
    }

    fn close_phantom(
        phantoms: &mut Phantoms,
        stack: &mut [(Open, Vec<Item>)],
        top: &mut Vec<Item>,
        gaps: &mut Gaps,
        skip: &mut usize,
        open_names: &mut HashMap<String, usize>,
    ) {
        let phantom = phantoms
            .open
            .pop()
            .expect("each call follows a check that `phantoms.open` is not empty");
        forget(open_names, &phantom.name);
        if phantom.skipped {
            *skip = skip.saturating_sub(1);
            phantoms.skipped -= 1;
        } else if phantom.block {
            gaps.gap();
            if phantoms.skipped == 0 {
                push_space(current(stack, top));
            }
        }
    }

    fn close_named(
        name: &str,
        phantoms: &mut Phantoms,
        stack: &mut Vec<(Open, Vec<Item>)>,
        top: &mut Vec<Item>,
        gaps: &mut Gaps,
        skip: &mut usize,
        open_names: &mut HashMap<String, usize>,
    ) {
        if !open_names.contains_key(name) {
            return;
        }
        if let Some(pos) = phantoms.open.iter().rposition(|p| p.name == name) {
            while phantoms.open.len() > pos {
                close_phantom(phantoms, stack, top, gaps, skip, open_names);
            }
        } else if let Some(pos) = stack.iter().rposition(|(o, _)| o.element.name == name) {
            while !phantoms.open.is_empty() {
                close_phantom(phantoms, stack, top, gaps, skip, open_names);
            }
            while stack.len() > pos {
                close(stack, top, gaps, skip, open_names);
            }
        }
    }

    for token in Tokenizer::new(html) {
        let bare = match &token {
            Token::Start {
                name,
                attrs,
                self_closing,
            } => {
                attrs.is_empty()
                    && !*self_closing
                    && stack.len() >= MAX_DEPTH
                    && phantoms.skipped == 0
                    && phantoms.open.len() < MAX_BARE_PHANTOMS
                    && BARE_PHANTOMS.contains(&local_name(name).as_str())
            }
            _ => false,
        };
        if !bare && !matches!(token, Token::End { .. }) {
            if nodes >= max_nodes {
                cut = true;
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
                let local = local_name(name);
                // HTML lets a document leave out `</head>`: its `body` ends the head.
                while local == "body" && open_names.contains_key("head") {
                    close_named(
                        "head",
                        &mut phantoms,
                        &mut stack,
                        &mut top,
                        &mut gaps,
                        &mut skip,
                        &mut open_names,
                    );
                }
                let void = self_closing || VOID.contains(&local.as_str());
                let skipped = matches!(local.as_str(), "head" | "title");
                if bare {
                    let block = is_block(&local);
                    if block {
                        gaps.gap();
                        push_space(current(&mut stack, &mut top));
                    }
                    *open_names.entry(local.clone()).or_insert(0) += 1;
                    phantoms.open.push(Phantom {
                        name: local,
                        block,
                        skipped: false,
                    });
                    continue;
                }
                let element = Element {
                    name: local.clone(),
                    raw_name: name.to_owned(),
                    attrs: attrs.into_iter().map(|(n, v)| (n.to_owned(), v)).collect(),
                    ..Element::default()
                };
                if phantoms.skipped > 0 && void {
                    if !skipped && is_block(&local) {
                        gaps.gap();
                        gaps.gap();
                    }
                    continue;
                }
                if !void && stack.len() >= MAX_DEPTH {
                    let block = is_block(&local);
                    if skipped {
                        skip += 1;
                        phantoms.skipped += 1;
                    } else if phantoms.skipped > 0 {
                        if block {
                            gaps.gap();
                        }
                    } else {
                        let start_slot = gaps.boundary();
                        if block {
                            gaps.gap();
                        }
                        let end_slot = gaps.boundary();
                        if block {
                            gaps.gap();
                        }
                        current(&mut stack, &mut top).push(Item::Built(Built {
                            element,
                            start_slot,
                            end_slot,
                        }));
                    }
                    *open_names.entry(local.clone()).or_insert(0) += 1;
                    phantoms.open.push(Phantom {
                        name: local,
                        block,
                        skipped,
                    });
                    continue;
                }
                if !void {
                    *open_names.entry(local.clone()).or_insert(0) += 1;
                }
                let start_slot = gaps.boundary();
                if skipped {
                    if void {
                        let end_slot = gaps.boundary();
                        current(&mut stack, &mut top).push(Item::Built(Built {
                            element,
                            start_slot,
                            end_slot,
                        }));
                    } else {
                        skip += 1;
                        stack.push((
                            Open {
                                element,
                                start_slot,
                                skipped: true,
                            },
                            Vec::new(),
                        ));
                    }
                    continue;
                }
                let block = is_block(&local);
                if block {
                    gaps.gap();
                }
                if void {
                    let end_slot = gaps.boundary();
                    if block {
                        gaps.gap();
                    }
                    current(&mut stack, &mut top).push(Item::Built(Built {
                        element,
                        start_slot,
                        end_slot,
                    }));
                } else {
                    stack.push((
                        Open {
                            element,
                            start_slot,
                            skipped: false,
                        },
                        Vec::new(),
                    ));
                }
            }
            Token::End { name } => {
                let local = local_name(name);
                close_named(
                    &local,
                    &mut phantoms,
                    &mut stack,
                    &mut top,
                    &mut gaps,
                    &mut skip,
                    &mut open_names,
                );
            }
            Token::Text(text) => {
                if skip == 0 {
                    for c in text.chars() {
                        if c.is_whitespace() {
                            gaps.gap();
                        } else {
                            gaps.char();
                        }
                    }
                }
                if phantoms.skipped == 0 {
                    current(&mut stack, &mut top).push(Item::Text(text));
                }
            }
            Token::Raw(raw) => {
                if phantoms.open.is_empty() {
                    current(&mut stack, &mut top).push(Item::Raw(raw.to_owned()));
                } else if phantoms.skipped == 0
                    && let Some(Item::Built(built)) = current(&mut stack, &mut top).last_mut()
                    && phantoms
                        .open
                        .last()
                        .is_some_and(|p| p.name == built.element.name)
                {
                    built.element.children.push(Node::Raw(raw.to_owned()));
                }
            }
        }
    }
    while !phantoms.open.is_empty() {
        close_phantom(
            &mut phantoms,
            &mut stack,
            &mut top,
            &mut gaps,
            &mut skip,
            &mut open_names,
        );
    }
    while !stack.is_empty() {
        close(&mut stack, &mut top, &mut gaps, &mut skip, &mut open_names);
    }
    gaps.finish();
    let tree = top
        .into_iter()
        .map(|item| item.into_node(&gaps.safe))
        .collect();
    Within {
        nodes: tree,
        used: nodes,
        cut,
    }
}

#[derive(Debug)]
pub struct Within {
    pub nodes: Vec<Node>,
    pub used: usize,
    pub cut: bool,
}

impl Item {
    fn into_node_pending(self) -> Node {
        match self {
            Item::Text(t) => Node::Text(t),
            Item::Raw(r) => Node::Raw(r),
            Item::Built(b) => {
                let mut element = b.element;
                element.attrs.push((
                    SLOT_ATTR.to_owned(),
                    format!("{} {}", b.start_slot, b.end_slot),
                ));
                Node::Element(element)
            }
        }
    }

    fn into_node(self, safe: &[bool]) -> Node {
        let node = self.into_node_pending();
        resolve_slots(node, safe)
    }
}

// Not UI text: a declaration of CSS of the converted book.
const SLOT_ATTR: &str = "\u{0}slots";

fn resolve_slots(node: Node, safe: &[bool]) -> Node {
    let Node::Element(mut root) = node else {
        return node;
    };
    let mut work: Vec<&mut Element> = vec![&mut root];
    while let Some(element) = work.pop() {
        if let Some(slots) = element.remove_attr(SLOT_ATTR) {
            let mut parts = slots.split(' ').filter_map(|s| s.parse::<usize>().ok());
            let (start, end) = (parts.next(), parts.next());
            element.start_safe = start.and_then(|s| safe.get(s).copied()).unwrap_or(true);
            element.end_safe = end.and_then(|s| safe.get(s).copied()).unwrap_or(true);
        }
        for child in &mut element.children {
            if let Node::Element(e) = child {
                work.push(e);
            }
        }
    }
    Node::Element(root)
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Head {
    pub title: Option<String>,
    pub styles: Vec<String>,
    pub stylesheets: Vec<String>,
    pub lang: Option<String>,
    dir: Option<String>,
    pub body_attrs: Vec<(String, String)>,
    pub guide: Vec<Element>,
}

pub fn take_head(nodes: Vec<Node>) -> (Vec<Node>, Head) {
    let mut head = Head::default();
    let mut out = Vec::new();
    strip(nodes, &mut head, &mut out);
    let bodies = out
        .iter()
        .filter(|n| matches!(n, Node::Element(e) if e.name == "body"))
        .count();
    let outside_text = out.iter().any(|n| match n {
        Node::Element(e) if e.name == "body" => false,
        other => has_text(std::slice::from_ref(other)),
    });
    if bodies == 1 && !outside_text {
        let mut flat = Vec::new();
        for node in out {
            match node {
                Node::Element(e) if e.name == "body" => {
                    head.body_attrs = e.attrs.clone();
                    flat.extend(e.children);
                }
                other => flat.push(other),
            }
        }
        out = flat;
    }
    rename_all(&mut out, "body", "div");
    let own = head
        .body_attrs
        .iter()
        .find(|(n, _)| n.eq_ignore_ascii_case("dir"));
    if own.is_none_or(|(_, v)| direction(v).is_none())
        && let Some(dir) = head.dir.take()
    {
        head.body_attrs
            .retain(|(n, _)| !n.eq_ignore_ascii_case("dir"));
        head.body_attrs.push(("dir".to_owned(), dir));
    }
    (out, head)
}

fn direction(value: &str) -> Option<String> {
    let value = value.trim().to_ascii_lowercase();
    matches!(value.as_str(), "ltr" | "rtl" | "auto").then_some(value)
}

fn rename_all(nodes: &mut [Node], from: &str, to: &str) {
    for node in nodes {
        if let Node::Element(e) = node {
            if e.name == from {
                e.name = to.to_owned();
                e.raw_name = to.to_owned();
            }
            rename_all(&mut e.children, from, to);
        }
    }
}

fn strip(nodes: Vec<Node>, head: &mut Head, out: &mut Vec<Node>) {
    for node in nodes {
        match node {
            Node::Element(e) if e.name == "head" => strip_head(e.children, head),
            Node::Element(e) if e.name == "title" => {
                if head.title.is_none() {
                    let t = e.text().split_whitespace().collect::<Vec<_>>().join(" ");
                    if !t.is_empty() {
                        head.title = Some(t);
                    }
                }
            }
            Node::Element(e) if e.name == "script" => {}
            Node::Element(e) if e.name == "style" => {
                head.styles.extend(raw_content(&e));
            }
            Node::Element(e) if e.name == "link" => {
                if let Some(href) = stylesheet_href(&e) {
                    head.stylesheets.push(href);
                }
            }
            Node::Element(e) if e.name == "guide" => {
                collect_guide(&e, head);
                // A broken file can have text in the guide: keep it.
                strip(e.children, head, out);
            }
            Node::Element(e) if e.name == "html" => {
                if head.lang.is_none() {
                    head.lang = e
                        .attr("xml:lang")
                        .or_else(|| e.attr("lang"))
                        .map(str::to_owned)
                        .filter(|l| !l.trim().is_empty());
                }
                if head.dir.is_none() {
                    head.dir = e.attr("dir").and_then(direction);
                }
                strip(e.children, head, out);
            }
            Node::Element(mut e) => {
                let children = std::mem::take(&mut e.children);
                let mut kept = Vec::new();
                strip(children, head, &mut kept);
                e.children = kept;
                out.push(Node::Element(e));
            }
            other => out.push(other),
        }
    }
}

fn raw_content(e: &Element) -> Option<String> {
    let mut css = String::new();
    for child in &e.children {
        match child {
            Node::Raw(r) | Node::Text(r) => css.push_str(r),
            Node::Element(_) => {}
        }
    }
    (!css.trim().is_empty()).then_some(css)
}

fn stylesheet_href(e: &Element) -> Option<String> {
    let rel = e.attr("rel").unwrap_or_default().to_ascii_lowercase();
    let kind = e.attr("type").unwrap_or_default().to_ascii_lowercase();
    let href = e.attr("href")?.trim();
    if rel.split_whitespace().any(|r| r == "alternate") {
        return None;
    }
    (rel.split_whitespace().any(|r| r == "stylesheet") || kind == "text/css")
        .then(|| href.to_owned())
        .filter(|h| !h.is_empty())
}

fn collect_guide(e: &Element, head: &mut Head) {
    for child in &e.children {
        if let Node::Element(c) = child {
            if c.name == "reference" {
                head.guide.push(c.shell());
            }
            collect_guide(c, head);
        }
    }
}

fn strip_head(children: Vec<Node>, head: &mut Head) {
    for node in children {
        if let Node::Element(e) = node {
            match e.name.as_str() {
                "title" => {
                    if head.title.is_none() {
                        let t = e.text().split_whitespace().collect::<Vec<_>>().join(" ");
                        if !t.is_empty() {
                            head.title = Some(t);
                        }
                    }
                }
                "style" => head.styles.extend(raw_content(&e)),
                "link" => {
                    if let Some(href) = stylesheet_href(&e) {
                        head.stylesheets.push(href);
                    }
                }
                "guide" => collect_guide(&e, head),
                _ => strip_head(e.children, head),
            }
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Split {
    No,
    Marker,
    Before,
}

/// The caller must name only safe split points.
pub fn split(nodes: Vec<Node>, kind: &dyn Fn(&Element) -> Split) -> Vec<Vec<Node>> {
    let mut parts = vec![Part::default()];
    let mut room = shell_bytes(count_nodes(&nodes));
    split_into(nodes, kind, &mut parts, &mut room);
    parts.into_iter().map(|p| p.nodes).collect()
}

#[derive(Default)]
struct Part {
    nodes: Vec<Node>,
    shows: bool,
}

fn push_node(parts: &mut [Part], node: Node, shows: bool) {
    let part = parts
        .last_mut()
        .expect("`split` starts with one part, and parts are only added");
    part.nodes.push(node);
    part.shows |= shows;
}

/// The cleaner drops this attribute.
// Not UI text: a detail of the converter, for developers.
const CONTINUED: &str = "\u{0}continued";

fn hide_marker(li: &mut Element) {
    li.remove_attr("type");
    let style = li.remove_attr("style").unwrap_or_default();
    // Not UI text: a declaration of CSS of the converted book.
    li.set_attr("style", format!("{style}; list-style-type: none"));
}

fn number_pieces(pieces: &mut [Element]) {
    let number = |e: &Element, name: &str| e.attr(name).and_then(|v| v.trim().parse::<i64>().ok());
    let Some(first) = pieces.first() else { return };
    let reversed = first.attr("reversed").is_some();
    let step = if reversed { -1 } else { 1 };
    let given = number(first, "start");
    let numbers: Vec<Vec<(bool, Option<i64>)>> = pieces
        .iter()
        .map(|piece| {
            let items = piece.children.iter().filter_map(|n| match n {
                Node::Element(e) if e.name == "li" => Some(e),
                _ => None,
            });
            items
                .map(|li| (li.attr(CONTINUED).is_some(), number(li, "value")))
                .collect()
        })
        .collect();
    let mut next = given.unwrap_or_else(|| {
        if reversed {
            let count = numbers.iter().flatten().filter(|(continued, _)| !continued);
            i64::try_from(count.count()).unwrap_or(i64::MAX)
        } else {
            1
        }
    });
    for (i, (piece, items)) in pieces.iter_mut().zip(numbers).enumerate() {
        if i > 0 || (reversed && given.is_none()) {
            let continued = items.first().is_some_and(|(continued, _)| *continued);
            let start = if continued {
                next.saturating_sub(step)
            } else {
                next
            };
            piece.set_attr("start", start.to_string());
        }
        for (_, value) in items.into_iter().filter(|(continued, _)| !continued) {
            next = value.unwrap_or(next).saturating_add(step);
        }
    }
}

fn split_into(
    nodes: Vec<Node>,
    kind: &dyn Fn(&Element) -> Split,
    parts: &mut Vec<Part>,
    room: &mut usize,
) {
    for node in nodes {
        match node {
            Node::Element(e) if kind(&e) == Split::Marker => {
                parts.push(Part::default());
                split_into(e.children, kind, parts, room);
            }
            Node::Element(mut e) => {
                if kind(&e) == Split::Before
                    && !parts.last().is_some_and(|p| p.nodes.iter().all(is_blank))
                {
                    parts.push(Part::default());
                }
                let media = is_media(&e.name);
                if !e.children.iter().any(|c| matches!(c, Node::Element(_))) {
                    let shows = media || has_text(&e.children);
                    push_node(parts, Node::Element(e), shows);
                    continue;
                }
                let children = std::mem::take(&mut e.children);
                let mut sub = vec![Part::default()];
                split_into(children, kind, &mut sub, room);
                if sub.len() == 1 {
                    let part = sub.pop().unwrap_or_default();
                    e.children = part.nodes;
                    push_node(parts, Node::Element(e), media || part.shows);
                    continue;
                }
                let marked = sub.iter().position(|p| p.shows).unwrap_or(0);
                let shows: Vec<bool> = sub.iter().map(|p| media || p.shows).collect();
                let shell = e.shell();
                let mut pieces: Vec<Element> = Vec::with_capacity(sub.len());
                for (i, part) in sub.into_iter().enumerate() {
                    let mut piece = if i == 0 {
                        e.clone()
                    } else {
                        shell.copy_within(room)
                    };
                    piece.children = part.nodes;
                    if e.name == "li" {
                        if i != marked {
                            hide_marker(&mut piece);
                        }
                        if i > 0 {
                            piece.set_attr(CONTINUED, "");
                        }
                    }
                    pieces.push(piece);
                }
                if e.name == "ol" {
                    number_pieces(&mut pieces);
                }
                for (i, (piece, shows)) in pieces.into_iter().zip(shows).enumerate() {
                    if i > 0 {
                        parts.push(Part::default());
                    }
                    push_node(parts, Node::Element(piece), shows);
                }
            }
            other => {
                let shows = has_text(std::slice::from_ref(&other));
                push_node(parts, other, shows);
            }
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct Cleaned {
    pub nodes: Vec<Node>,
    pub ids: HashSet<String>,
    pub id_map: HashMap<String, String>,
    pub has_svg: bool,
    pub has_mathml: bool,
}

const HTML5: &[&str] = &[
    "a",
    "abbr",
    "address",
    "article",
    "aside",
    "b",
    "bdi",
    "bdo",
    "blockquote",
    "br",
    "caption",
    "cite",
    "code",
    "col",
    "colgroup",
    "data",
    "dd",
    "del",
    "details",
    "dfn",
    "div",
    "dl",
    "dt",
    "em",
    "figcaption",
    "figure",
    "footer",
    "h1",
    "h2",
    "h3",
    "h4",
    "h5",
    "h6",
    "header",
    "hgroup",
    "hr",
    "i",
    "img",
    "ins",
    "kbd",
    "li",
    "main",
    "mark",
    "nav",
    "ol",
    "p",
    "pre",
    "q",
    "rb",
    "rp",
    "rt",
    "ruby",
    "s",
    "samp",
    "section",
    "small",
    "span",
    "strong",
    "sub",
    "summary",
    "sup",
    "table",
    "tbody",
    "td",
    "tfoot",
    "th",
    "thead",
    "time",
    "tr",
    "u",
    "ul",
    "var",
    "wbr",
];

const FLOW_ONLY: &[&str] = &[
    "address",
    "article",
    "aside",
    "blockquote",
    "details",
    "div",
    "dl",
    "figcaption",
    "figure",
    "footer",
    "h1",
    "h2",
    "h3",
    "h4",
    "h5",
    "h6",
    "header",
    "hgroup",
    "hr",
    "main",
    "nav",
    "ol",
    "p",
    "pre",
    "section",
    "table",
    "ul",
    "li",
    "dd",
    "dt",
    "tr",
    "td",
    "th",
    "tbody",
    "thead",
    "tfoot",
    "caption",
    "colgroup",
    "col",
    "summary",
    "menu",
    "body",
];

fn flow_only(name: &str) -> bool {
    name == GROUP || FLOW_ONLY.contains(&name)
}

/// A temporary element around the blocks that left a split element: many nested elements pass them
/// as one node.
// Not UI text: a detail of the converter, for developers.
const GROUP: &str = "\u{0}group";

fn group_blocks(nodes: Vec<Node>) -> Vec<Node> {
    let is_flow = |n: &Node| matches!(n, Node::Element(e) if flow_only(&e.name));
    let mut out = Vec::new();
    let mut stretch: Vec<Node> = Vec::new();
    let flush = |stretch: &mut Vec<Node>, out: &mut Vec<Node>| {
        let blocks = stretch.iter().rposition(is_flow).map_or(0, |i| i + 1);
        let tail = stretch.split_off(blocks);
        if blocks > 1 {
            out.push(group(std::mem::take(stretch)));
        }
        out.append(stretch);
        out.extend(tail);
    };
    for node in nodes {
        if is_flow(&node) || (!stretch.is_empty() && is_blank(&node)) {
            stretch.push(node);
        } else {
            flush(&mut stretch, &mut out);
            out.push(node);
        }
    }
    flush(&mut stretch, &mut out);
    out
}

fn group(nodes: Vec<Node>) -> Node {
    let mut group = Element::new(GROUP);
    group.children = nodes;
    Node::Element(group)
}

/// The blocks take what [`split_around_flow`] gave their group: the attributes that hide text, and
/// the `style` of [`keep_lines`].
fn open_groups(nodes: Vec<Node>) -> Vec<Node> {
    fn open(nodes: Vec<Node>, hiding: &[(&'static str, &str)], lines: bool, out: &mut Vec<Node>) {
        for node in nodes {
            match node {
                Node::Element(e) if e.name == GROUP => {
                    let mut hiding = hiding.to_vec();
                    for attr in hiding_attributes(&e) {
                        if !hiding.contains(&attr) {
                            hiding.push(attr);
                        }
                    }
                    let lines = lines || keeps_lines(&e);
                    open(e.children, &hiding, lines, out);
                }
                Node::Element(mut e) if flow_only(&e.name) => {
                    for (name, value) in hiding {
                        e.set_attr(name, *value);
                    }
                    if lines && !matches!(e.name.as_str(), "pre" | "hr") {
                        keep_lines(&mut e);
                    }
                    out.push(Node::Element(e));
                }
                other => out.push(other),
            }
        }
    }
    let is_group = |n: &Node| matches!(n, Node::Element(e) if e.name == GROUP);
    if !nodes.iter().any(is_group) {
        return nodes;
    }
    let mut out = Vec::with_capacity(nodes.len());
    open(nodes, &[], false, &mut out);
    out
}

fn open_all_groups(nodes: Vec<Node>) -> Vec<Node> {
    let mut nodes = open_groups(nodes);
    for node in &mut nodes {
        if let Node::Element(e) = node {
            e.children = open_all_groups(std::mem::take(&mut e.children));
        }
    }
    nodes
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Model {
    Flow,
    Phrasing,
    List,
    Dl,
    Table,
    Section,
    Row,
    ColumnGroup,
    Figure,
    Foreign,
    Empty,
}

fn model(name: &str) -> Model {
    match name {
        "p" | "h1" | "h2" | "h3" | "h4" | "h5" | "h6" | "pre" | "span" | "a" | "abbr" | "b"
        | "bdi" | "bdo" | "cite" | "code" | "data" | "dfn" | "em" | "i" | "kbd" | "mark" | "q"
        | "ruby" | "rb" | "rt" | "rp" | "s" | "samp" | "small" | "strong" | "sub" | "sup"
        | "time" | "u" | "var" | "summary" | "del" | "ins" | "map" => Model::Phrasing,
        "ul" | "ol" => Model::List,
        "dl" => Model::Dl,
        "table" => Model::Table,
        "thead" | "tbody" | "tfoot" => Model::Section,
        "tr" => Model::Row,
        "colgroup" => Model::ColumnGroup,
        "figure" => Model::Figure,
        "svg" | "math" => Model::Foreign,
        "br" | "hr" | "img" | "wbr" | "col" | "area" => Model::Empty,
        _ => Model::Flow,
    }
}

/// A `dl` in a `dt` comes from a `dt` without its end tag: the definitions follow the term.
fn splits_around(parent: &str, child: &str) -> bool {
    if parent == "dt" {
        matches!(child, "dl" | GROUP)
    } else {
        model(parent) == Model::Phrasing && flow_only(child)
    }
}

fn is_formatting(name: &str) -> bool {
    matches!(
        name,
        "a" | "abbr"
            | "b"
            | "bdi"
            | "bdo"
            | "cite"
            | "code"
            | "dfn"
            | "em"
            | "i"
            | "kbd"
            | "mark"
            | "q"
            | "s"
            | "samp"
            | "small"
            | "span"
            | "strong"
            | "sub"
            | "sup"
            | "u"
            | "var"
            | "del"
            | "ins"
    )
}

pub struct Cleaner {
    ids: HashSet<String>,
    id_map: HashMap<String, String>,
    has_svg: bool,
    has_mathml: bool,
    counter: usize,
}

impl Default for Cleaner {
    fn default() -> Self {
        Cleaner::new()
    }
}

pub const CLEANER_CSS: &str = "\
.ryn-center { text-align: center; }
.ryn-nobullet { list-style-type: none; }
.ryn-u { text-decoration: underline; }
.ryn-big { font-size: larger; }
.ryn-block { display: block; }
.ryn-pagebreak { page-break-before: always; }
";

impl Cleaner {
    pub fn new() -> Cleaner {
        Cleaner {
            ids: HashSet::new(),
            id_map: HashMap::new(),
            has_svg: false,
            has_mathml: false,
            counter: 0,
        }
    }

    pub fn clean(mut self, nodes: Vec<Node>) -> Cleaned {
        let renamed = self.rename_nodes(nodes);
        let mut copies = Copies::for_nodes(&renamed);
        let nodes = open_all_groups(fix(renamed, Model::Flow, &mut copies));
        let mut nodes = fix_links_in_links(nodes, false);
        fix_list_values(&mut nodes, false);
        fix_terms(&mut nodes, false);
        Cleaned {
            nodes,
            ids: self.ids,
            id_map: self.id_map,
            has_svg: self.has_svg,
            has_mathml: self.has_mathml,
        }
    }

    fn rename_nodes(&mut self, nodes: Vec<Node>) -> Vec<Node> {
        let mut out = Vec::with_capacity(nodes.len());
        self.rename_into(nodes, &mut out);
        out
    }

    fn rename_into(&mut self, nodes: Vec<Node>, out: &mut Vec<Node>) {
        for node in nodes {
            match node {
                Node::Text(t) => {
                    let t = xml_text(&t);
                    if !t.is_empty() {
                        out.push(Node::Text(t));
                    }
                }
                Node::Raw(_) => {}
                Node::Element(e) => self.rename(e, out),
            }
        }
    }

    fn take_id(&mut self, old: &str) -> Option<String> {
        let old = old.trim();
        if old.is_empty() {
            return None;
        }
        if let Some(existing) = self.id_map.get(old)
            && self.ids.contains(existing)
        {
            return None;
        }
        let mut id: String = old
            .chars()
            .map(|c| if is_name_char(c) { c } else { '_' })
            .collect();
        if !id.starts_with(is_name_start) {
            id.insert_str(0, "id-");
        }
        while self.ids.contains(&id) {
            self.counter += 1;
            id = format!("{id}-{}", self.counter);
        }
        self.ids.insert(id.clone());
        self.id_map
            .entry(old.to_owned())
            .or_insert_with(|| id.clone());
        Some(id)
    }

    fn rename(&mut self, mut e: Element, out: &mut Vec<Node>) {
        let name = e.name.clone();
        if name == "svg" || name == "math" {
            if name == "svg" {
                self.has_svg = true;
            } else {
                self.has_mathml = true;
            }
            let mut root = self.foreign(e);
            if uses_prefix(&root, "xlink:") && root.attr("xmlns:xlink").is_none() {
                root.set_attr("xmlns:xlink", "http://www.w3.org/1999/xlink");
            }
            out.push(Node::Element(root));
            return;
        }
        let children = std::mem::take(&mut e.children);
        let id = e.attr("id").map(str::to_owned);
        let anchor_name = (name == "a")
            .then(|| e.attr("name").map(str::to_owned))
            .flatten();
        let mut style = Vec::new();
        let mut classes: Vec<String> = Vec::new();
        let target: Option<&str> = match name.as_str() {
            n if HTML5.contains(&n) => Some(n),
            "center" => {
                classes.push("ryn-center".into());
                if e.start_safe && e.end_safe {
                    Some("div")
                } else {
                    Some("span")
                }
            }
            "font" | "basefont" => {
                font_style(&e, &mut style);
                Some("span")
            }
            "big" => {
                classes.push("ryn-big".into());
                Some("span")
            }
            "tt" | "listing" | "xmp" | "plaintext" if name == "tt" => Some("code"),
            "listing" | "xmp" | "plaintext" => {
                if e.start_safe && e.end_safe {
                    Some("pre")
                } else {
                    Some("code")
                }
            }
            "strike" => Some("s"),
            "acronym" => Some("abbr"),
            "dir" | "menu" => {
                if e.start_safe && e.end_safe {
                    Some("ul")
                } else {
                    None
                }
            }
            _ => None,
        };
        let Some(target) = target else {
            let hiding = hiding_attributes(&e);
            if is_block(&name) {
                let mut div = Element::new("div");
                for (attr, value) in &hiding {
                    div.set_attr(attr, *value);
                }
                div.children = self.rename_nodes(children);
                out.push(Node::Element(div));
                return;
            }
            if let Some(id) = id.as_deref().and_then(|i| self.take_id(i)) {
                let mut span = Element::new("span");
                span.set_attr("id", id);
                out.push(Node::Element(span));
            }
            if hiding.is_empty() {
                // Many nested elements must not move the same children at each level.
                self.rename_into(children, out);
                return;
            }
            let children = self.rename_nodes(children);
            if !children.is_empty() {
                let mut span = Element::new("span");
                for (attr, value) in &hiding {
                    span.set_attr(attr, *value);
                }
                span.children = children;
                out.push(Node::Element(span));
            }
            return;
        };
        let children = self.rename_nodes(children);
        let mut clean = Element::new(target);
        clean.start_safe = e.start_safe;
        clean.end_safe = e.end_safe;
        if let Some(new) = id.as_deref().and_then(|i| self.take_id(i)) {
            clean.set_attr("id", new);
            if let Some(name) = anchor_name.as_deref() {
                self.id_map
                    .entry(name.trim().to_owned())
                    .or_insert_with(|| clean.attr("id").unwrap_or_default().to_owned());
            }
        } else if let Some(new) = anchor_name.as_deref().and_then(|n| self.take_id(n)) {
            clean.set_attr("id", new);
        }
        self.attributes(&e, &mut clean, &mut style);
        if !classes.is_empty() {
            let existing = clean.remove_attr("class").unwrap_or_default();
            let mut all: Vec<String> = existing.split_whitespace().map(str::to_owned).collect();
            all.extend(classes);
            clean.set_attr("class", all.join(" "));
        }
        if !style.is_empty() {
            let existing = clean.remove_attr("style").unwrap_or_default();
            let mut all = existing.trim().trim_end_matches(';').to_owned();
            for s in style {
                if !all.is_empty() {
                    all.push_str("; ");
                }
                all.push_str(&s);
            }
            clean.set_attr("style", all);
        }
        if target == "img" {
            if clean.attr("src").is_none() {
                if let Some(id) = clean.attr("id").map(str::to_owned) {
                    let mut span = Element::new("span");
                    span.set_attr("id", id);
                    out.push(Node::Element(span));
                }
                return;
            }
            if clean.attr("alt").is_none() {
                clean.set_attr("alt", "");
            }
        }
        if HTML_VOID.contains(&target) {
            out.push(Node::Element(clean));
            out.extend(children);
            return;
        }
        clean.children = children;
        out.push(Node::Element(clean));
    }

    fn foreign(&mut self, mut e: Element) -> Element {
        e.foreign = true;
        if let Some(id) = e.attr("id").map(str::to_owned) {
            match self.take_id(&id) {
                Some(new) => e.set_attr("id", new),
                None => {
                    e.remove_attr("id");
                }
            }
        }
        let name = e.name.clone();
        e.attrs = std::mem::take(&mut e.attrs)
            .into_iter()
            .filter(|(n, _)| n != SLOT_ATTR)
            .filter_map(|(n, v)| {
                let kept = clean_attribute(&name, &n, &v, None)?.into_owned();
                Some((n, kept))
            })
            .collect();
        let children = std::mem::take(&mut e.children);
        e.children = Vec::with_capacity(children.len());
        self.foreign_into(children, &mut e.children);
        let ns = match e.name.as_str() {
            "svg" => "http://www.w3.org/2000/svg",
            "math" => "http://www.w3.org/1998/Math/MathML",
            _ => return e,
        };
        match e.raw_name.split_once(':') {
            Some((prefix, _)) => {
                // Not UI text: an attribute of the converted book.
                let declaration = format!("xmlns:{prefix}");
                if e.attr(&declaration).is_none() {
                    e.set_attr(&declaration, ns);
                }
            }
            None => e.set_attr("xmlns", ns),
        }
        e
    }

    fn foreign_into(&mut self, children: Vec<Node>, kept: &mut Vec<Node>) {
        for child in children {
            match child {
                Node::Element(c) => {
                    let attrs = c.attrs.iter().map(|(n, v)| (n.as_str(), v.as_str()));
                    match element_action(&c.name, attrs) {
                        Action::Remove => {}
                        Action::Unwrap => self.foreign_into(c.children, kept),
                        Action::Keep => kept.push(Node::Element(self.foreign(c))),
                    }
                }
                Node::Text(t) => kept.push(Node::Text(xml_text(&t))),
                Node::Raw(r) => kept.push(Node::Text(xml_text(&r))),
            }
        }
    }

    fn attributes(&mut self, from: &Element, to: &mut Element, style: &mut Vec<String>) {
        let name = to.name.clone();
        for (raw, value) in &from.attrs {
            let attr = raw.to_ascii_lowercase();
            let value = xml_text(value);
            let v = value.trim();
            match attr.as_str() {
                "id" | "name" if attr == "id" || name == "a" => {}
                "class" => {
                    let classes: Vec<&str> = v.split_whitespace().collect();
                    if !classes.is_empty() {
                        to.set_attr("class", classes.join(" "));
                    }
                }
                "style" => {
                    let css = clean_declarations(v);
                    if !css.is_empty() {
                        to.set_attr("style", css);
                    }
                }
                "title" => to.set_attr("title", value.clone()),
                "lang" | "xml:lang" => {
                    if is_language_tag(v) {
                        to.set_attr(&attr, v);
                    }
                }
                "dir" => {
                    if let Some(d) = direction(v) {
                        to.set_attr("dir", d);
                    }
                }
                "epub:type" => {
                    if !v.is_empty() {
                        to.set_attr("epub:type", v);
                    }
                }
                "role" => {
                    if v.split_whitespace().all(|r| ROLES.contains(&r)) && !v.is_empty() {
                        to.set_attr("role", v);
                    }
                }
                "aria-label" => to.set_attr(&attr, value.clone()),
                // Every value of `hidden` hides, so the value is the one that XHTML writes.
                "hidden" => to.set_attr("hidden", "hidden"),
                "aria-hidden" => {
                    let h = v.to_ascii_lowercase();
                    if matches!(h.as_str(), "true" | "false") {
                        to.set_attr("aria-hidden", h);
                    }
                }
                "open" if name == "details" => to.set_attr("open", "open"),
                "align" => {
                    let a = v.to_ascii_lowercase();
                    match (name.as_str(), a.as_str()) {
                        // Not UI text: a declaration of CSS of the converted book.
                        ("img", "left" | "right") => style.push(format!("float: {a}")),
                        // Not UI text: a declaration of CSS of the converted book.
                        ("img", "middle" | "center") => style.push("vertical-align: middle".into()),
                        // Not UI text: a declaration of CSS of the converted book.
                        ("img", "top" | "bottom") => style.push(format!("vertical-align: {a}")),
                        (_, "left" | "right" | "center" | "justify") => {
                            // Not UI text: a declaration of CSS of the converted book.
                            style.push(format!("text-align: {a}"))
                        }
                        _ => {}
                    }
                }
                "valign" => {
                    let a = v.to_ascii_lowercase();
                    if matches!(a.as_str(), "top" | "middle" | "bottom" | "baseline") {
                        // Not UI text: a declaration of CSS of the converted book.
                        style.push(format!("vertical-align: {a}"));
                    }
                }
                "width" | "height" => match name.as_str() {
                    "img" => {
                        if v.chars().all(|c| c.is_ascii_digit()) && !v.is_empty() {
                            to.set_attr(&attr, v);
                        } else if let Some(length) = css_length(v) {
                            style.push(format!("{attr}: {length}"));
                        }
                    }
                    "table" | "td" | "th" | "col" | "colgroup" | "hr" | "div" | "p" => {
                        if let Some(length) = css_length(v) {
                            style.push(format!("{attr}: {length}"));
                        }
                    }
                    _ => {}
                },
                "bgcolor" => {
                    if is_color(v) {
                        // Not UI text: a declaration of CSS of the converted book.
                        style.push(format!("background-color: {v}"));
                    }
                }
                // Not UI text: a declaration of CSS of the converted book.
                "nowrap" => style.push("white-space: nowrap".into()),
                "clear" if name == "br" => {
                    let c = v.to_ascii_lowercase();
                    let c = if c == "all" { "both".to_owned() } else { c };
                    if matches!(c.as_str(), "left" | "right" | "both") {
                        // Not UI text: a declaration of CSS of the converted book.
                        style.push(format!("clear: {c}"));
                    }
                }
                "border" if name == "table" => {
                    // HTML5 allows only `border="1"`.
                    if v.is_empty() || (v.chars().all(|c| c.is_ascii_digit()) && v != "0") {
                        to.set_attr("border", "1");
                    }
                }
                "colspan" | "rowspan" if matches!(name.as_str(), "td" | "th") => {
                    if let Ok(n) = v.parse::<u32>()
                        && (1..=1000).contains(&n)
                    {
                        to.set_attr(&attr, n.to_string());
                    }
                }
                "span" if matches!(name.as_str(), "col" | "colgroup") => {
                    if let Ok(n) = v.parse::<u32>()
                        && (1..=1000).contains(&n)
                    {
                        to.set_attr("span", n.to_string());
                    }
                }
                "scope" if name == "th" => {
                    let s = v.to_ascii_lowercase();
                    if matches!(s.as_str(), "row" | "col" | "rowgroup" | "colgroup") {
                        to.set_attr("scope", s);
                    }
                }
                "start" if name == "ol" => {
                    if v.parse::<i64>().is_ok() {
                        to.set_attr("start", v);
                    }
                }
                "type" if name == "ol" => {
                    if matches!(v, "1" | "a" | "A" | "i" | "I") {
                        to.set_attr("type", v);
                    }
                }
                "type" if matches!(name.as_str(), "ul" | "li") => {
                    let t = v.to_ascii_lowercase();
                    if matches!(t.as_str(), "disc" | "circle" | "square" | "none") {
                        // Not UI text: a declaration of CSS of the converted book.
                        style.push(format!("list-style-type: {t}"));
                    }
                }
                "value" if name == "li" => {
                    if v.parse::<i64>().is_ok() {
                        to.set_attr("value", v);
                    }
                }
                "reversed" if name == "ol" => to.set_attr("reversed", "reversed"),
                "datetime" if matches!(name.as_str(), "time" | "del" | "ins") => {
                    if !v.is_empty() {
                        to.set_attr("datetime", v);
                    }
                }
                "href" if matches!(name.as_str(), "a" | "area") => {
                    if !v.is_empty() && safe_url(v, None, UrlUse::Link) {
                        to.set_attr("href", v);
                    }
                }
                "src" if name == "img" => {
                    if safe_url(v, None, UrlUse::Resource) {
                        to.set_attr("src", v);
                    }
                }
                "alt" if name == "img" => to.set_attr("alt", value.clone()),
                "cite" if matches!(name.as_str(), "blockquote" | "q" | "del" | "ins") => {
                    if is_url(v) && safe_url(v, None, UrlUse::Link) {
                        to.set_attr("cite", v);
                    }
                }
                "abbr" if name == "th" => to.set_attr("abbr", value.clone()),
                "headers" if matches!(name.as_str(), "td" | "th") => {}
                "hspace" | "vspace" if name == "img" => {
                    if let Some(length) = css_length(v) {
                        let side = if attr == "hspace" {
                            "margin-left"
                        } else {
                            "margin-top"
                        };
                        let other = if attr == "hspace" {
                            "margin-right"
                        } else {
                            "margin-bottom"
                        };
                        style.push(format!("{side}: {length}"));
                        style.push(format!("{other}: {length}"));
                    }
                }
                _ if attr.starts_with("data-") && is_data_name(&attr) => {
                    to.set_attr(&attr, value.clone());
                }
                _ => {}
            }
        }
    }
}

fn hides_text(e: &Element) -> bool {
    e.attr("hidden").is_some()
}

fn hiding_attributes(e: &Element) -> Vec<(&'static str, &'static str)> {
    let mut out = Vec::new();
    if hides_text(e) {
        out.push(("hidden", "hidden"));
    }
    if e.attr("aria-hidden")
        .is_some_and(|v| v.trim().eq_ignore_ascii_case("true"))
    {
        out.push(("aria-hidden", "true"));
    }
    out
}

fn uses_prefix(e: &Element, prefix: &str) -> bool {
    e.attrs.iter().any(|(n, _)| n.starts_with(prefix))
        || e.children.iter().any(|c| match c {
            Node::Element(c) => uses_prefix(c, prefix),
            _ => false,
        })
}

const ROLES: &[&str] = &[
    "doc-abstract",
    "doc-acknowledgments",
    "doc-afterword",
    "doc-appendix",
    "doc-backlink",
    "doc-biblioentry",
    "doc-bibliography",
    "doc-biblioref",
    "doc-chapter",
    "doc-colophon",
    "doc-conclusion",
    "doc-cover",
    "doc-credit",
    "doc-credits",
    "doc-dedication",
    "doc-endnote",
    "doc-endnotes",
    "doc-epigraph",
    "doc-epilogue",
    "doc-errata",
    "doc-example",
    "doc-footnote",
    "doc-foreword",
    "doc-glossary",
    "doc-glossref",
    "doc-index",
    "doc-introduction",
    "doc-noteref",
    "doc-notice",
    "doc-pagebreak",
    "doc-pagelist",
    "doc-part",
    "doc-preface",
    "doc-prologue",
    "doc-pullquote",
    "doc-qna",
    "doc-subtitle",
    "doc-tip",
    "doc-toc",
    "presentation",
    "none",
    "note",
    "img",
    "navigation",
    "region",
    "contentinfo",
    "banner",
    "main",
];

fn is_name_start(c: char) -> bool {
    c.is_alphabetic() || c == '_'
}

fn is_name_char(c: char) -> bool {
    c.is_alphanumeric() || matches!(c, '_' | '-' | '.' | '\u{B7}')
}

fn is_data_name(name: &str) -> bool {
    name.len() > 5
        && name[5..]
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-' || c == '_')
}

pub(crate) fn is_language_tag(v: &str) -> bool {
    !v.is_empty()
        && v.len() <= 35
        && v.split('-').all(|part| {
            !part.is_empty() && part.len() <= 8 && part.chars().all(|c| c.is_ascii_alphanumeric())
        })
}

fn is_color(v: &str) -> bool {
    let v = v.trim();
    if let Some(hex) = v.strip_prefix('#') {
        return matches!(hex.len(), 3 | 6) && hex.chars().all(|c| c.is_ascii_hexdigit());
    }
    !v.is_empty() && v.len() < 24 && v.chars().all(|c| c.is_ascii_alphabetic())
}

fn is_url(v: &str) -> bool {
    !v.is_empty()
        && !v
            .chars()
            .any(|c| c.is_whitespace() || c == '<' || c == '>' || c == '"')
}

fn css_length(v: &str) -> Option<String> {
    let v = v.trim();
    if let Some(number) = v.strip_suffix('%') {
        return number
            .trim()
            .parse::<f64>()
            .ok()
            .filter(|n| n.is_finite() && *n >= 0.0)
            .map(|n| format!("{n}%"));
    }
    let number = v.strip_suffix("px").unwrap_or(v);
    number
        .trim()
        .parse::<f64>()
        .ok()
        .filter(|n| n.is_finite() && *n >= 0.0)
        // Not UI text: a declaration of CSS of the converted book.
        .map(|n| format!("{n}px"))
}

fn font_style(e: &Element, style: &mut Vec<String>) {
    if let Some(color) = e.attr("color").map(str::trim)
        && is_color(color)
    {
        // Not UI text: a declaration of CSS of the converted book.
        style.push(format!("color: {color}"));
    }
    if let Some(face) = e.attr("face").map(str::trim)
        && !face.is_empty()
    {
        let families: Vec<String> = face
            .split(',')
            .map(|f| f.trim())
            .filter(|f| {
                !f.is_empty()
                    && f.chars()
                        .all(|c| c.is_alphanumeric() || c == ' ' || c == '-')
            })
            .map(|f| {
                if f.contains(' ') {
                    format!("\"{f}\"")
                } else {
                    f.to_owned()
                }
            })
            .collect();
        if !families.is_empty() {
            // Not UI text: a declaration of CSS of the converted book.
            style.push(format!("font-family: {}", families.join(", ")));
        }
    }
    if let Some(size) = e.attr("size").map(str::trim) {
        let keyword = match size {
            "1" => Some("x-small"),
            "2" => Some("small"),
            "3" => Some("medium"),
            "4" => Some("large"),
            "5" => Some("x-large"),
            "6" | "7" => Some("xx-large"),
            s if s.starts_with('+') => Some("larger"),
            s if s.starts_with('-') => Some("smaller"),
            _ => None,
        };
        if let Some(keyword) = keyword {
            // Not UI text: a declaration of CSS of the converted book.
            style.push(format!("font-size: {keyword}"));
        }
    }
}

pub fn clean_declarations(css: &str) -> String {
    let mut out: Vec<String> = Vec::new();
    for declaration in split_declarations(&without_comments(css)) {
        let Some((property, value)) = declaration.split_once(':') else {
            continue;
        };
        let property = property.trim().to_ascii_lowercase();
        let value = value.trim();
        let valid_property = !property.is_empty()
            && property
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '-')
            && !property.starts_with(|c: char| c.is_ascii_digit());
        if !valid_property || value.is_empty() || !balanced(value) {
            continue;
        }
        if value.contains(['{', '}', '<', '>']) {
            continue;
        }
        if !safe_declaration(declaration, None) {
            continue;
        }
        out.push(format!("{property}: {value}"));
    }
    // A string that a line break ended can take in the next declaration.
    let css = out.join("; ");
    if safe_declaration(&css, None) {
        css
    } else {
        String::new()
    }
}

fn balanced(value: &str) -> bool {
    let mut depth = 0i32;
    let mut quote: Option<char> = None;
    for c in value.chars() {
        match (quote, c) {
            (Some(q), c) if c == q => quote = None,
            (Some(_), _) => {}
            (None, '"' | '\'') => quote = Some(c),
            (None, '(') => depth += 1,
            (None, ')') => {
                depth -= 1;
                if depth < 0 {
                    return false;
                }
            }
            _ => {}
        }
    }
    depth == 0 && quote.is_none()
}

/// Vertical tab and form feed are whitespace in the canonical text, so they become spaces.
pub fn xml_text(text: &str) -> String {
    if text.chars().all(escape::is_xml_char) {
        return text.to_owned();
    }
    text.chars()
        .filter_map(|c| match c {
            '\u{B}' | '\u{C}' => Some(' '),
            c if escape::is_xml_char(c) => Some(c),
            _ => None,
        })
        .collect()
}

fn fix(children: Vec<Node>, container: Model, copies: &mut Copies) -> Vec<Node> {
    let children = close_open_elements(children);
    let mut out: Vec<Node> = Vec::with_capacity(children.len());
    for node in children {
        match node {
            Node::Element(mut e) => {
                let m = model(&e.name);
                if m != Model::Foreign {
                    let kids = std::mem::take(&mut e.children);
                    e.children = fix(kids, m, copies);
                }
                if e.name == "dt" && copies.left > 0 {
                    // A `dt` is split around a `dl` only, so it needs the blocks of the group.
                    e.children = open_groups(std::mem::take(&mut e.children));
                }
                if e.children
                    .iter()
                    .any(|c| matches!(c, Node::Element(c) if splits_around(&e.name, &c.name)))
                {
                    let pieces = split_around_flow(e, copies);
                    if out.is_empty() {
                        // The pieces of a first child become the list, so that no piece moves.
                        out = pieces;
                    } else {
                        out.extend(pieces);
                    }
                } else {
                    out.push(Node::Element(e));
                }
            }
            other => out.push(other),
        }
    }
    fit(out, container, copies)
}

/// HTML ends a `colgroup` at the first node that is no `col`, and a `dt` at the first `dt` or `dd`.
/// Text after that `dt` or `dd` would join its content, so the `dt` then stays as it is.
fn end_without_tag(e: &Element) -> Option<usize> {
    let is = |n: &Node, names: &[&str]| matches!(n, Node::Element(c) if names.contains(&c.name.as_str()));
    match e.name.as_str() {
        "colgroup" => e
            .children
            .iter()
            .position(|c| !is_blank(c) && !is(c, &["col"])),
        "dt" if hiding_attributes(e).is_empty() => {
            let end = e.children.iter().position(|c| is(c, &["dt", "dd"]))?;
            let mut rest = e.children[end..].iter();
            rest.all(|c| is_blank(c) || is(c, &["dt", "dd"]))
                .then_some(end)
        }
        _ => None,
    }
}

fn close_open_elements(nodes: Vec<Node>) -> Vec<Node> {
    let can_end =
        |n: &Node| matches!(n, Node::Element(e) if matches!(e.name.as_str(), "colgroup" | "dt"));
    if !nodes.iter().any(can_end) {
        return nodes;
    }
    let mut out = Vec::with_capacity(nodes.len());
    let mut rest = nodes;
    rest.reverse();
    while let Some(mut node) = rest.pop() {
        if let Node::Element(e) = &mut node
            && let Some(end) = end_without_tag(e)
        {
            rest.extend(e.children.drain(end..).rev());
        }
        out.push(node);
    }
    out
}

fn fit(out: Vec<Node>, container: Model, copies: &mut Copies) -> Vec<Node> {
    match container {
        Model::List => wrap_runs(
            out,
            &["li"],
            "li",
            |li| {
                li.set_attr("class", "ryn-nobullet");
            },
            copies,
        ),
        Model::Dl => wrap_runs(out, &["dt", "dd"], "dd", |_| {}, copies),
        Model::Row => wrap_runs(out, &["td", "th"], "td", |_| {}, copies),
        Model::Section => fix_rows(out, copies),
        Model::Table => fix_table(out, copies),
        Model::Flow | Model::Phrasing => wrap_orphans(out, copies),
        Model::Figure => fix_figure(out, copies),
        // [`close_open_elements`] left only `col` elements.
        Model::ColumnGroup | Model::Foreign | Model::Empty => out,
    }
}

/// Without this limit, 1,000 nested `b` elements around 100,000 paragraphs gave 10^8 elements.
/// After the copies, a split element loses its formatting and keeps its text.
pub(crate) const COPIES_PER_NODE: usize = 2;

pub(crate) const MIN_SHELL_COPIES: usize = 4096;

/// 1,000 nested `b` around 1,000,000 `hr` passed 10^9 nodes and took no copy. In a real book, a block
/// with text takes a copy after about two steps, so the copies end first.
const STEPS_PER_NODE: usize = 16;

const MIN_STEPS: usize = 262_144;

/// Without this limit, the copies of a `b` with a `title` of 1 MiB around 4,096 paragraphs took
/// 4 GiB.
const SHELL_BYTES_PER_NODE: usize = 256;

const MIN_SHELL_BYTES: usize = 64 * 1024;

fn shell_bytes(nodes: usize) -> usize {
    nodes
        .saturating_mul(SHELL_BYTES_PER_NODE)
        .max(MIN_SHELL_BYTES)
}

struct Copies {
    left: usize,
    bytes: usize,
    steps: usize,
}

impl Copies {
    fn for_nodes(nodes: &[Node]) -> Copies {
        let count = count_nodes(nodes);
        Copies {
            left: count.saturating_mul(COPIES_PER_NODE).max(MIN_SHELL_COPIES),
            bytes: shell_bytes(count),
            steps: count.saturating_mul(STEPS_PER_NODE).max(MIN_STEPS),
        }
    }

    fn pass(&mut self, nodes: &[Node]) {
        let steps = |n: &Node| match n {
            Node::Text(t) => 1 + t.len() / 1024,
            _ => 1,
        };
        match self.steps.checked_sub(nodes.iter().map(steps).sum()) {
            Some(left) => self.steps = left,
            None => self.left = 0,
        }
    }

    fn take(&mut self) -> bool {
        if self.left == 0 {
            return false;
        }
        self.left -= 1;
        true
    }
}

fn count_nodes(nodes: &[Node]) -> usize {
    let mut count = 0usize;
    let mut stack: Vec<&[Node]> = vec![nodes];
    while let Some(list) = stack.pop() {
        count = count.saturating_add(list.len());
        for node in list {
            if let Node::Element(e) = node {
                stack.push(&e.children);
            }
        }
    }
    count
}

fn id_span(id: &str) -> Node {
    let mut span = Element::new("span");
    span.set_attr("id", id);
    Node::Element(span)
}

// Not UI text: a declaration of CSS of the converted book.
const KEEPS_LINES: &str = "white-space: pre-wrap";

/// The declaration comes first, so a `white-space` of the book in the same `style` wins.
fn keep_lines(e: &mut Element) {
    if keeps_lines(e) {
        return;
    }
    let style = match e.remove_attr("style") {
        Some(style) => format!("{KEEPS_LINES}; {style}"),
        None => KEEPS_LINES.to_owned(),
    };
    e.set_attr("style", style);
}

fn keeps_lines(e: &Element) -> bool {
    e.name == "pre"
        || e.attr("style")
            .is_some_and(|style| style.starts_with(KEEPS_LINES))
}

fn split_around_flow(mut e: Element, copies: &mut Copies) -> Vec<Node> {
    let id = e.attr("id").map(str::to_owned);
    let hiding = hiding_attributes(&e);
    if !hiding.is_empty() {
        for child in &mut e.children {
            if let Node::Element(c) = child
                && splits_around(&e.name, &c.name)
            {
                for (name, value) in &hiding {
                    c.set_attr(name, *value);
                }
            }
        }
    }
    if e.name == "pre" {
        for child in &mut e.children {
            if let Node::Element(c) = child
                && flow_only(&c.name)
                && !matches!(c.name.as_str(), "pre" | "hr")
            {
                keep_lines(c);
            }
        }
    }
    copies.pass(&e.children);
    if copies.left == 0 {
        let start = id.map(|id| id_span(&id));
        return start.into_iter().chain([group(e.children)]).collect();
    }
    let formatting = is_formatting(&e.name);
    let mut pieces: Vec<Node> = Vec::new();
    let mut run: Vec<Node> = Vec::new();
    let mut first = true;
    let shell = e.shell();
    let flush =
        |run: &mut Vec<Node>, pieces: &mut Vec<Node>, first: &mut bool, copies: &mut Copies| {
            if run.is_empty() {
                return;
            }
            if run.iter().all(is_blank) && !(*first && id.is_some()) {
                pieces.append(run);
                return;
            }
            if !copies.take() {
                if *first && let Some(id) = &id {
                    pieces.push(id_span(id));
                }
                *first = false;
                pieces.append(run);
                return;
            }
            let mut piece = shell.copy_within(&mut copies.bytes);
            if *first && let Some(id) = &id {
                piece.set_attr("id", id.clone());
            }
            *first = false;
            piece.children = std::mem::take(run);
            pieces.push(Node::Element(piece));
        };
    for child in e.children {
        match child {
            Node::Element(c) if splits_around(&e.name, &c.name) => {
                flush(&mut run, &mut pieces, &mut first, copies);
                if first && let Some(id) = &id {
                    pieces.push(id_span(id));
                    first = false;
                }
                let c = if formatting && copies.left > 0 {
                    push_inside(c, &shell, copies)
                } else {
                    c
                };
                pieces.push(Node::Element(c));
            }
            other => run.push(other),
        }
    }
    flush(&mut run, &mut pieces, &mut first, copies);
    if first && let Some(id) = &id {
        pieces.insert(0, id_span(id));
    }
    // [`wrap_orphans`] must see each `dt` to put it into a list.
    if e.name == "dt" {
        pieces
    } else {
        group_blocks(pieces)
    }
}

fn push_inside(mut e: Element, shell: &Element, copies: &mut Copies) -> Element {
    copies.pass(&e.children);
    if copies.left == 0 {
        return e;
    }
    let m = model(&e.name);
    let children = std::mem::take(&mut e.children);
    let mut out = Vec::with_capacity(children.len());
    let mut run: Vec<Node> = Vec::new();
    let accepts_phrasing = matches!(m, Model::Flow | Model::Phrasing | Model::Figure);
    let flush = |run: &mut Vec<Node>, out: &mut Vec<Node>, copies: &mut Copies| {
        if run.is_empty() {
            return;
        }
        if run.iter().all(is_blank) || !accepts_phrasing || !copies.take() {
            out.append(run);
            return;
        }
        let mut piece = shell.copy_within(&mut copies.bytes);
        piece.children = std::mem::take(run);
        out.push(Node::Element(piece));
    };
    for child in children {
        match child {
            Node::Element(c) if flow_only(&c.name) => {
                flush(&mut run, &mut out, copies);
                let c = if copies.left > 0 {
                    push_inside(c, shell, copies)
                } else {
                    c
                };
                out.push(Node::Element(c));
            }
            Node::Element(c) if model(&c.name) == Model::Foreign || c.name == "img" => {
                if accepts_phrasing {
                    run.push(Node::Element(c));
                } else {
                    flush(&mut run, &mut out, copies);
                    out.push(Node::Element(c));
                }
            }
            other => run.push(other),
        }
    }
    flush(&mut run, &mut out, copies);
    e.children = out;
    e
}

fn wrap_runs(
    nodes: Vec<Node>,
    allowed: &[&str],
    wrapper: &str,
    decorate: impl Fn(&mut Element),
    copies: &mut Copies,
) -> Vec<Node> {
    let mut out = Vec::with_capacity(nodes.len());
    let mut run: Vec<Node> = Vec::new();
    let flush = |run: &mut Vec<Node>, out: &mut Vec<Node>, copies: &mut Copies| {
        if run.is_empty() {
            return;
        }
        if run.iter().all(is_blank) {
            out.append(run);
            return;
        }
        let mut w = Element::new(wrapper);
        decorate(&mut w);
        // The nodes of the run are already fixed, so only the rule of the wrapper applies.
        w.children = fit(std::mem::take(run), model(wrapper), copies);
        out.push(Node::Element(w));
    };
    for node in nodes {
        match &node {
            Node::Element(e) if allowed.contains(&e.name.as_str()) => {
                flush(&mut run, &mut out, copies);
                out.push(node);
            }
            Node::Raw(_) => {}
            _ => run.push(node),
        }
    }
    flush(&mut run, &mut out, copies);
    out
}

fn fix_rows(nodes: Vec<Node>, copies: &mut Copies) -> Vec<Node> {
    let cells = wrap_runs(nodes, &["tr", "td", "th"], "td", |_| {}, copies);
    wrap_runs(cells, &["tr"], "tr", |_| {}, copies)
}

fn fix_table(nodes: Vec<Node>, copies: &mut Copies) -> Vec<Node> {
    let nodes = wrap_runs(
        nodes,
        &[
            "caption", "colgroup", "col", "thead", "tbody", "tfoot", "tr",
        ],
        "tr",
        |_| {},
        copies,
    );
    let mut out: Vec<Node> = Vec::with_capacity(nodes.len());
    // 0 caption allowed, 1 colgroups, 2 head, 3 body, 4 foot seen.
    let mut stage = 0;
    let has_body = nodes
        .iter()
        .any(|n| matches!(n, Node::Element(e) if e.name == "tbody"));
    let mut loose_rows: Vec<Node> = Vec::new();
    let flush_rows = |rows: &mut Vec<Node>, out: &mut Vec<Node>| {
        if rows.iter().all(is_blank) {
            out.append(rows);
            return;
        }
        let mut body = Element::new("tbody");
        body.children = std::mem::take(rows);
        out.push(Node::Element(body));
    };
    for node in nodes {
        let Node::Element(mut e) = node else {
            if has_body {
                loose_rows.push(node);
            } else {
                out.push(node);
            }
            continue;
        };
        match e.name.as_str() {
            "caption" if stage == 0 => {
                stage = 1;
                out.push(Node::Element(e));
            }
            "caption" => {
                e.name = "td".into();
                e.raw_name = "td".into();
                let mut tr = Element::new("tr");
                tr.children = vec![Node::Element(e)];
                push_row(tr, has_body, &mut loose_rows, &mut out);
                stage = stage.max(3);
            }
            "colgroup" | "col" if stage <= 1 => {
                stage = 1;
                if e.name == "col" {
                    let mut group = Element::new("colgroup");
                    group.children = vec![Node::Element(e)];
                    out.push(Node::Element(group));
                } else {
                    e.children
                        .retain(|c| matches!(c, Node::Element(c) if c.name == "col"));
                    if !e.children.is_empty() {
                        // HTML allows `span` only on a `colgroup` without a `col`.
                        e.remove_attr("span");
                    }
                    out.push(Node::Element(e));
                }
            }
            "colgroup" | "col" => {}
            "thead" if stage <= 1 => {
                stage = 2;
                out.push(Node::Element(e));
            }
            "tfoot" if stage <= 3 => {
                flush_rows(&mut loose_rows, &mut out);
                stage = 4;
                out.push(Node::Element(e));
            }
            "thead" | "tfoot" | "tbody" => {
                if stage == 4
                    && let Some(Node::Element(last)) =
                        out.iter_mut().rev().find(|n| matches!(n, Node::Element(_)))
                    && last.name == "tfoot"
                {
                    last.name = "tbody".into();
                    last.raw_name = "tbody".into();
                }
                flush_rows(&mut loose_rows, &mut out);
                e.name = "tbody".into();
                e.raw_name = "tbody".into();
                stage = 3;
                out.push(Node::Element(e));
            }
            "tr" => {
                if stage == 4
                    && let Some(Node::Element(last)) =
                        out.iter_mut().rev().find(|n| matches!(n, Node::Element(_)))
                    && last.name == "tfoot"
                {
                    last.name = "tbody".into();
                    last.raw_name = "tbody".into();
                }
                stage = 3;
                push_row(e, has_body, &mut loose_rows, &mut out);
            }
            _ => out.push(Node::Element(e)),
        }
    }
    flush_rows(&mut loose_rows, &mut out);
    let mixed = out
        .iter()
        .any(|n| matches!(n, Node::Element(e) if e.name == "tbody"))
        && out
            .iter()
            .any(|n| matches!(n, Node::Element(e) if e.name == "tr"));
    if mixed {
        let mut fixed = Vec::new();
        let mut rows = Vec::new();
        for node in out {
            match node {
                Node::Element(e) if e.name == "tr" => rows.push(Node::Element(e)),
                other if is_blank(&other) && !rows.is_empty() => rows.push(other),
                other => {
                    flush_rows(&mut rows, &mut fixed);
                    fixed.push(other);
                }
            }
        }
        flush_rows(&mut rows, &mut fixed);
        out = fixed;
    }
    out
}

fn push_row(tr: Element, has_body: bool, loose: &mut Vec<Node>, out: &mut Vec<Node>) {
    if has_body {
        loose.push(Node::Element(tr));
    } else {
        out.push(Node::Element(tr));
    }
}

/// HTML allows one `figcaption`, as the first or the last child of the `figure`.
fn fix_figure(mut nodes: Vec<Node>, copies: &mut Copies) -> Vec<Node> {
    let is_caption = |i: &usize| matches!(&nodes[*i], Node::Element(e) if e.name == "figcaption");
    let first = nodes.iter().position(|n| !is_blank(n));
    let last = nodes.iter().rposition(|n| !is_blank(n));
    let Some(at) = first.filter(is_caption).or(last.filter(is_caption)) else {
        return wrap_orphans(nodes, copies);
    };
    let after = nodes.split_off(at + 1);
    let caption = nodes.pop();
    let mut out = wrap_orphans(nodes, copies);
    out.extend(caption);
    out.extend(wrap_orphans(after, copies));
    out
}

fn is_orphan(name: &str) -> bool {
    matches!(
        name,
        "li" | "dt"
            | "dd"
            | "tr"
            | "td"
            | "th"
            | "tbody"
            | "thead"
            | "tfoot"
            | "caption"
            | "figcaption"
            | "col"
            | "colgroup"
            | "area"
    )
}

fn wrap_orphans(nodes: Vec<Node>, copies: &mut Copies) -> Vec<Node> {
    // No node moves here: a split element can give a list of many blocks at each of many levels.
    if !nodes
        .iter()
        .any(|n| matches!(n, Node::Element(e) if is_orphan(&e.name)))
    {
        return nodes;
    }
    let mut out: Vec<Node> = Vec::with_capacity(nodes.len());
    let mut group: Vec<Node> = Vec::new();
    let mut group_kind: Option<&'static str> = None;
    let kind_of = |e: &Element| -> Option<&'static str> {
        match e.name.as_str() {
            "li" => Some("ul"),
            "dt" | "dd" => Some("dl"),
            "tr" | "td" | "th" | "tbody" | "thead" | "tfoot" => Some("table"),
            _ => None,
        }
    };
    let flush =
        |group: &mut Vec<Node>, kind: Option<&str>, out: &mut Vec<Node>, copies: &mut Copies| {
            let Some(kind) = kind else {
                out.append(group);
                return;
            };
            let kept = group
                .iter()
                .rposition(|n| !is_blank(n))
                .map_or(0, |i| i + 1);
            let tail = group.split_off(kept);
            let mut w = Element::new(kind);
            let children = std::mem::take(group);
            w.children = match kind {
                "ul" => children,
                "dl" => children,
                _ => fix_table(children, copies),
            };
            out.push(Node::Element(w));
            out.extend(tail);
        };
    for node in nodes {
        match node {
            Node::Element(mut e) => {
                if matches!(e.name.as_str(), "caption" | "figcaption") {
                    e.name = "div".into();
                    e.raw_name = "div".into();
                }
                if matches!(e.name.as_str(), "col" | "colgroup" | "area") {
                    continue;
                }
                let kind = kind_of(&e);
                if kind.is_some() && kind == group_kind {
                    group.push(Node::Element(e));
                } else {
                    flush(&mut group, group_kind, &mut out, copies);
                    group_kind = kind;
                    if kind.is_some() {
                        group.push(Node::Element(e));
                    } else {
                        out.push(Node::Element(e));
                    }
                }
            }
            other if group_kind.is_some() && is_blank(&other) => group.push(other),
            other => {
                flush(&mut group, group_kind, &mut out, copies);
                group_kind = None;
                out.push(other);
            }
        }
    }
    flush(&mut group, group_kind, &mut out, copies);
    out
}

fn fix_links_in_links(nodes: Vec<Node>, in_link: bool) -> Vec<Node> {
    let mut out = Vec::with_capacity(nodes.len());
    // A stack, not a recursion: each nested link would move all nodes after it again.
    let mut lists = vec![nodes.into_iter()];
    while let Some(list) = lists.last_mut() {
        let Some(node) = list.next() else {
            lists.pop();
            continue;
        };
        match node {
            Node::Element(mut e)
                if e.name == "a"
                    && !in_link
                    && e.attr("href").is_none()
                    && contains_a(&e.children) =>
            {
                e.name = "span".into();
                e.raw_name = "span".into();
                let kids = std::mem::take(&mut e.children);
                e.children = fix_links_in_links(kids, false);
                out.push(Node::Element(e));
            }
            Node::Element(mut e) if e.name == "a" && in_link => {
                e.remove_attr("href");
                e.name = "span".into();
                e.raw_name = "span".into();
                let kids = std::mem::take(&mut e.children);
                e.children = fix_links_in_links(kids, true);
                out.push(Node::Element(e));
            }
            Node::Element(mut e) if e.name == "a" => {
                let (kids, rest) = split_at_link(std::mem::take(&mut e.children));
                if rest.is_empty() || !kids.is_empty() || e.attr("id").is_some() {
                    e.children = fix_links_in_links(kids, true);
                    out.push(Node::Element(e));
                }
                lists.push(rest.into_iter());
            }
            Node::Element(mut e) => {
                let kids = std::mem::take(&mut e.children);
                e.children = fix_links_in_links(kids, in_link);
                out.push(Node::Element(e));
            }
            other => out.push(other),
        }
    }
    out
}

/// As in a browser, a link ends where the next link of the same block starts.
fn split_at_link(nodes: Vec<Node>) -> (Vec<Node>, Vec<Node>) {
    let mut before = Vec::with_capacity(nodes.len());
    let mut nodes = nodes.into_iter();
    while let Some(node) = nodes.next() {
        let mut e = match node {
            Node::Element(e) if !e.foreign => e,
            other => {
                before.push(other);
                continue;
            }
        };
        let mut rest = Vec::new();
        if e.name == "a" && e.attr("href").is_some() {
            rest.push(Node::Element(e));
        } else {
            let (kids, inner) = split_at_link(std::mem::take(&mut e.children));
            if !inner.is_empty() {
                let mut shell = e.shell();
                shell.children = inner;
                rest.push(Node::Element(shell));
            }
            if rest.is_empty() || !kids.is_empty() || e.attr("id").is_some() {
                e.children = kids;
                before.push(Node::Element(e));
            }
        }
        if !rest.is_empty() {
            rest.extend(nodes);
            return (before, rest);
        }
    }
    (before, Vec::new())
}

fn contains_a(nodes: &[Node]) -> bool {
    nodes.iter().any(|n| match n {
        Node::Element(e) => e.name == "a" || contains_a(&e.children),
        _ => false,
    })
}

fn fix_list_values(nodes: &mut [Node], in_ol: bool) {
    for node in nodes {
        if let Node::Element(e) = node {
            if e.name == "li" && !in_ol {
                e.remove_attr("value");
            }
            let is_ol = e.name == "ol";
            fix_list_values(&mut e.children, is_ol);
        }
    }
}

/// HTML allows no heading, section, header, or footer in a `dt`.
fn fix_terms(nodes: &mut [Node], in_dt: bool) {
    for node in nodes {
        let Node::Element(e) = node else { continue };
        if e.foreign {
            continue;
        }
        let renamed = match e.name.as_str() {
            "h1" | "h2" | "h3" | "h4" | "h5" | "h6" | "header" | "footer" | "article" | "aside"
            | "nav" | "section" => in_dt,
            // A `hgroup` is no block of the canonical text: a `div` can add a gap.
            "hgroup" => in_dt && e.start_safe && e.end_safe,
            _ => false,
        };
        if renamed {
            e.name = "div".into();
            e.raw_name = "div".into();
        }
        fix_terms(&mut e.children, in_dt || e.name == "dt");
    }
}

pub fn for_each_element(nodes: &mut [Node], f: &mut dyn FnMut(&mut Element)) {
    let mut work: Vec<&mut Node> = nodes.iter_mut().rev().collect();
    while let Some(node) = work.pop() {
        if let Node::Element(e) = node {
            f(e);
            work.extend(e.children.iter_mut().rev());
        }
    }
}

pub fn collect_ids(nodes: &[Node], out: &mut Vec<String>) {
    for node in nodes {
        if let Node::Element(e) = node {
            if let Some(id) = e.attr("id") {
                out.push(id.to_owned());
            }
            collect_ids(&e.children, out);
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct Document {
    pub title: String,
    pub lang: Option<String>,
    pub stylesheets: Vec<String>,
    pub styles: Vec<String>,
    pub body_attrs: Vec<(String, String)>,
    pub nodes: Vec<Node>,
}

impl Document {
    pub fn to_xhtml(&self) -> String {
        let mut out = String::with_capacity(4096);
        out.push_str("<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<!DOCTYPE html>\n");
        out.push_str(
            "<html xmlns=\"http://www.w3.org/1999/xhtml\" xmlns:epub=\"http://www.idpf.org/2007/ops\"",
        );
        if let Some(lang) = self.lang.as_deref().filter(|l| is_language_tag(l)) {
            out.push_str(" xml:lang=\"");
            escape::write_attr(lang, &mut out);
            out.push_str("\" lang=\"");
            escape::write_attr(lang, &mut out);
            out.push('"');
        }
        out.push_str(">\n<head>\n<meta charset=\"utf-8\"/>\n<title>");
        let title = if self.title.trim().is_empty() {
            // Not UI text: a text of the converted book file, not of the UI.
            "Untitled"
        } else {
            self.title.trim()
        };
        escape::write_text(&xml_text(title), &mut out);
        out.push_str("</title>\n");
        for href in &self.stylesheets {
            out.push_str("<link rel=\"stylesheet\" type=\"text/css\" href=\"");
            escape::write_attr(href, &mut out);
            out.push_str("\"/>\n");
        }
        for style in &self.styles {
            out.push_str("<style type=\"text/css\">\n");
            escape::write_style(&xml_text(&crate::css::clean(style)), &mut out);
            out.push_str("\n</style>\n");
        }
        out.push_str("</head>\n<body");
        for (name, value) in &self.body_attrs {
            out.push(' ');
            out.push_str(name);
            out.push_str("=\"");
            escape::write_attr(value, &mut out);
            out.push('"');
        }
        out.push_str(">\n");
        write_nodes(&self.nodes, &mut out, false);
        out.push_str("\n</body>\n</html>\n");
        out
    }
}

pub fn write_nodes(nodes: &[Node], out: &mut String, in_pre: bool) {
    enum Step<'a> {
        Node(&'a Node, bool),
        Close(&'a Element, bool),
    }
    let mut work: Vec<Step> = nodes.iter().rev().map(|n| Step::Node(n, in_pre)).collect();
    while let Some(step) = work.pop() {
        match step {
            Step::Node(Node::Text(t), _) => escape::write_text(t, out),
            Step::Node(Node::Raw(r), _) => escape::write_text(r, out),
            Step::Node(Node::Element(e), pre) => {
                let name = if e.foreign {
                    e.raw_name.as_str()
                } else {
                    e.name.as_str()
                };
                out.push('<');
                out.push_str(name);
                for (n, v) in &e.attrs {
                    if n == SLOT_ATTR {
                        continue;
                    }
                    out.push(' ');
                    out.push_str(n);
                    out.push_str("=\"");
                    escape::write_attr(v, out);
                    out.push('"');
                }
                if (!e.foreign && HTML_VOID.contains(&e.name.as_str()))
                    || (e.foreign && e.children.is_empty())
                {
                    out.push_str("/>");
                    // A line feed after a `br` is a second line break where the CSS of the
                    // book keeps line ends.
                    if is_block(&e.name) && e.name != "br" && !pre {
                        out.push('\n');
                    }
                    continue;
                }
                out.push('>');
                let pre = pre || keeps_lines(e);
                work.push(Step::Close(e, pre));
                for child in e.children.iter().rev() {
                    work.push(Step::Node(child, pre));
                }
            }
            Step::Close(e, pre) => {
                let name = if e.foreign {
                    e.raw_name.as_str()
                } else {
                    e.name.as_str()
                };
                out.push_str("</");
                out.push_str(name);
                out.push('>');
                if is_block(&e.name) && !pre {
                    out.push('\n');
                }
            }
        }
    }
}

#[cfg(test)]
#[path = "html_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "html_depth_limit_tests.rs"]
mod html_depth_limit_tests;

#[cfg(test)]
#[path = "html_lists_nested_without_items_time_tests.rs"]
mod html_lists_nested_without_items_time_tests;

#[cfg(test)]
#[path = "html_links_not_closed_time_tests.rs"]
mod html_links_not_closed_time_tests;

#[cfg(test)]
#[path = "html_nested_elements_around_blocks_time_tests.rs"]
mod html_nested_elements_around_blocks_time_tests;

#[cfg(test)]
#[path = "html_active_content_tests.rs"]
mod html_active_content_tests;

#[cfg(test)]
#[path = "html_node_limit_tests.rs"]
mod html_node_limit_tests;

#[cfg(test)]
#[path = "html_shell_copies_tests.rs"]
mod html_shell_copies_tests;

#[cfg(test)]
#[path = "html_hidden_text_tests.rs"]
mod html_hidden_text_tests;
