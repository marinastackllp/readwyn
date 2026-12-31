//! The canonical text is the same for an EPUB and for the KEPUB that a Kobo has of it, so a
//! position of one file applies to the other.

use std::collections::{BTreeSet, HashMap, HashSet};
use std::ops::Range;
use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::thread;

use parking_lot::Mutex;
use ryn_api::{AnnotationContext, AnnotationLocation, Footnote, LabelPlace};
use ryn_parse::clean::is_unseen;
use ryn_parse::cut::{cut_at_word, word_reach};
use ryn_parse::percent;
use unicode_normalization::UnicodeNormalization;

use crate::FormatError;
use crate::epub::{Book, MAX_ENTRY_SIZE, ReadBudget, resolve_href};
use crate::markup::{Token, Tokenizer, local_name};
use crate::meta::decode_text_file;

/// Raise it if a rule of the canonical text changes (for example, a tag joins [`BLOCKS`]): the
/// offsets of stored anchors then move.
pub const CANONICAL_RULES: u32 = 2;

/// The most characters of each side of the context of a highlight.
pub const MAX_CONTEXT: usize = 700;

/// The most characters of the text of one footnote. A longer note is cut and ends with "…".
const MAX_NOTE: usize = 1000;

/// [`MAX_NOTE`] does not count the links that a note leaves out, so a crafted note full of them
/// needs this bound. A real note takes a few thousand steps.
const NOTE_STEPS: usize = 64 * MAX_NOTE;

/// The most bytes of documents of one book: it bounds the memory of many compressed entries. The
/// largest book of `corpus/` has 20 MB.
#[derive(Clone, Copy)]
struct DocumentLimits {
    /// The text takes about 4 bytes for each character.
    reading: u64,
    /// For [`BookText::open`]: it also keeps the text of the file, about 16 bytes for each
    /// character.
    file_text: u64,
}

const DOCUMENT_LIMITS: DocumentLimits = DocumentLimits {
    reading: 128 * 1024 * 1024,
    file_text: 32 * 1024 * 1024,
};

/// The most characters of a page label. Without it, nested page break markers around a long text
/// each copy all of it.
const MAX_PAGE_LABEL: usize = 100;

/// The most entries of a page list. A long reference work has some thousand pages.
const MAX_PAGE_LIST: usize = 100_000;

fn page_label(label: &str) -> String {
    spaced(label).chars().take(MAX_PAGE_LABEL).collect()
}

/// Four times the limit: [`page_label`] collapses the white space later.
fn push_label_text(label: &mut String, text: &str) {
    let room = (4 * MAX_PAGE_LABEL).saturating_sub(label.chars().count());
    label.extend(text.chars().take(room));
}

const SUPERSCRIPT: [char; 10] = ['⁰', '¹', '²', '³', '⁴', '⁵', '⁶', '⁷', '⁸', '⁹'];

const BLOCKS: [&str; 33] = [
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

const VOID: [&str; 13] = [
    "area", "base", "br", "col", "embed", "hr", "img", "input", "link", "meta", "source", "track",
    "wbr",
];

const HEADINGS: [&str; 6] = ["h1", "h2", "h3", "h4", "h5", "h6"];

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Gap {
    None,
    Space,
    Break,
}

#[derive(Debug, Clone)]
struct Extent {
    start: usize,
    end: usize,
    raw_start: usize,
    raw_end: usize,
    block: bool,
    heading_or_page_break: bool,
    in_note: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Link {
    pub range: Range<usize>,
    pub href: String,
    pub id: Option<String>,
    pub noteref: bool,
    pub backlink: bool,
}

#[derive(Debug, Clone, Default)]
pub struct ChapterText {
    chars: Vec<char>,
    breaks: BTreeSet<usize>,
    raw: Vec<char>,
    raw_to_text: Vec<usize>,
    raw_bytes: Vec<usize>,
    elements: HashMap<String, Extent>,
    duplicated: HashSet<String>,
    links: Vec<Link>,
    page_breaks: Vec<(usize, String)>,
    /// Sorted ranges that do not touch or overlap.
    hidden: Vec<Range<usize>>,
    /// Sorted by the start. A range can hold others.
    hidden_elements: Vec<Range<usize>>,
    formulas: Vec<ChapterFormula>,
    pictures_after_text: usize,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ChapterFormula {
    pub range: Range<usize>,
    /// The same source as in the render tree of the reader, so `ryn_math::parse` gives the same
    /// words.
    pub mathml: String,
    pub description: Option<String>,
    pub block: bool,
}

/// The formulas show in words in `text`. Their places count its characters.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct NoteText {
    pub text: String,
    pub formulas: Vec<ryn_api::Formula>,
}

struct OpenFormula {
    index: usize,
    annotation: Option<String>,
}

fn collapsed(text: &str) -> Option<String> {
    Some(text.split_whitespace().collect::<Vec<_>>().join(" ")).filter(|t| !t.is_empty())
}

fn write_start(source: &mut String, name: &str, attrs: &[(&str, String)]) {
    source.push('<');
    source.push_str(name);
    for (key, value) in attrs {
        source.push(' ');
        source.push_str(key);
        source.push_str("=\"");
        ryn_parse::escape::write_attr(value, source);
        source.push('"');
    }
    source.push('>');
}

struct Open {
    name: String,
    skipped: bool,
    id: Option<String>,
    anchor_name: Option<String>,
    start: usize,
    raw_start: usize,
    block: bool,
    link: Option<usize>,
    /// The outer `None`: no page break marker. The inner `None`: its attributes give no label.
    page_break: Option<Option<String>>,
    in_heading: bool,
    in_note: bool,
    hides: bool,
    formula: bool,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum WalkEvent<'a> {
    Open {
        name: &'a str,
        attrs: &'a [(&'a str, String)],
        position: usize,
        in_head: bool,
    },
    Close {
        name: &'a str,
        position: usize,
    },
    /// A whitespace character gets the position that a space there would have. The canonical text
    /// can have no space there.
    Char {
        c: char,
        position: usize,
    },
    Style(&'a str),
}

type Visitor<'v> = &'v mut dyn FnMut(WalkEvent);

struct Builder<'v> {
    out: ChapterText,
    file_text: bool,
    bytes: bool,
    gap: Gap,
    skip: usize,
    stack: Vec<Open>,
    /// The count of each name in `stack`: a stray end tag then needs no search of a deep stack.
    open_names: HashMap<String, usize>,
    open_headings: usize,
    visit: Option<Visitor<'v>>,
    math: Option<OpenFormula>,
    anchor_names: HashMap<String, Extent>,
}

/// `case` is `epub:case` of an `epub:switch`: the reader shows its `epub:default`. An element that
/// a style sheet hides stays in the shown text, because the canonical text reads no style sheets.
pub fn hidden_by_markup(name: &str, attrs: &[(&str, String)], in_math: bool) -> bool {
    attrs.iter().any(|(n, _)| n.eq_ignore_ascii_case("hidden"))
        || matches!(name, "script" | "style" | "rt" | "rp" | "case")
        || (in_math && matches!(name, "annotation" | "annotation-xml"))
}

pub fn footnote_aside(name: &str, attrs: &[(&str, String)]) -> bool {
    name == "aside"
        && attribute(attrs, "epub:type").is_some_and(|types| {
            types
                .split_whitespace()
                .any(|t| matches!(t, "footnote" | "rearnote" | "endnote" | "note"))
        })
}

fn names_note(attrs: &[(&str, String)]) -> bool {
    let has = |key: &str, names: &[&str]| {
        attribute(attrs, key)
            .is_some_and(|value| value.split_whitespace().any(|word| names.contains(&word)))
    };
    has(
        "epub:type",
        &[
            "footnote",
            "footnotes",
            "rearnote",
            "rearnotes",
            "endnote",
            "endnotes",
            "note",
        ],
    ) || has("role", &["doc-footnote", "doc-endnote", "doc-endnotes"])
}

fn joined(sorted: &[Range<usize>]) -> Vec<Range<usize>> {
    let mut out: Vec<Range<usize>> = Vec::with_capacity(sorted.len());
    for range in sorted {
        match out.last_mut() {
            Some(last) if range.start <= last.end => last.end = last.end.max(range.end),
            _ => out.push(range.clone()),
        }
    }
    out
}

fn attribute<'a>(attrs: &'a [(&str, String)], name: &str) -> Option<&'a str> {
    attrs
        .iter()
        .find(|(n, _)| n.eq_ignore_ascii_case(name))
        .map(|(_, v)| v.trim())
        .filter(|v| !v.is_empty())
}

impl Builder<'_> {
    fn next_position(&self) -> usize {
        self.out.chars.len() + usize::from(self.gap != Gap::None && !self.out.chars.is_empty())
    }

    fn open(&mut self, name: String, attrs: &[(&str, String)], void: bool) {
        if let Some(visit) = self.visit.as_mut() {
            let position = self.out.chars.len()
                + usize::from(self.gap != Gap::None && !self.out.chars.is_empty());
            visit(WalkEvent::Open {
                name: &name,
                attrs,
                position,
                in_head: self.skip > 0 || matches!(name.as_str(), "head" | "title"),
            });
            if void && matches!(name.as_str(), "head" | "title") {
                visit(WalkEvent::Close {
                    name: &name,
                    position,
                });
            }
        }
        if matches!(name.as_str(), "head" | "title") {
            if !void {
                self.skip += 1;
                self.push(Open {
                    name,
                    skipped: true,
                    id: None,
                    anchor_name: None,
                    start: 0,
                    raw_start: 0,
                    block: false,
                    link: None,
                    page_break: None,
                    in_heading: false,
                    in_note: false,
                    hides: false,
                    formula: false,
                });
            }
            return;
        }
        if matches!(name.as_str(), "img" | "image") {
            self.out.pictures_after_text += 1;
        }
        let block = BLOCKS.contains(&name.as_str());
        if block {
            self.gap = self.gap.max(Gap::Break);
        }
        let start = self.next_position();
        let types: Vec<&str> = attribute(attrs, "epub:type")
            .map(|t| t.split_whitespace().collect())
            .unwrap_or_default();
        let role = attribute(attrs, "role").unwrap_or_default();
        let id = attribute(attrs, "id").map(str::to_owned);
        let anchor_name = attribute(attrs, "name")
            .filter(|_| name == "a")
            .map(str::to_owned);
        let link = match (name.as_str(), attribute(attrs, "href")) {
            ("a", Some(href)) => {
                self.out.links.push(Link {
                    range: start..start,
                    href: href.to_owned(),
                    id: id.clone().or_else(|| anchor_name.clone()),
                    noteref: types.contains(&"noteref") || role == "doc-noteref",
                    backlink: types.contains(&"backlink") || role == "doc-backlink",
                });
                Some(self.out.links.len() - 1)
            }
            _ => None,
        };
        let page_break = (types.contains(&"pagebreak") || role == "doc-pagebreak").then(|| {
            attribute(attrs, "title")
                .or_else(|| attribute(attrs, "aria-label"))
                .map(str::to_owned)
        });
        let in_heading = HEADINGS.contains(&name.as_str()) || self.open_headings > 0;
        let in_note = names_note(attrs) || self.stack.last().is_some_and(|open| open.in_note);
        let in_math = self.open_names.get("math").is_some_and(|&count| count > 0);
        let hides = hidden_by_markup(&name, attrs, in_math);
        let formula = name == "math" && self.math.is_none() && self.skip == 0;
        if formula {
            let description = ["aria-label", "alttext"]
                .iter()
                .find_map(|key| attribute(attrs, key))
                .and_then(collapsed);
            self.out.formulas.push(ChapterFormula {
                range: start..start,
                mathml: String::new(),
                description,
                block: attribute(attrs, "display").is_some_and(|d| d.eq_ignore_ascii_case("block")),
            });
            self.math = Some(OpenFormula {
                index: self.out.formulas.len() - 1,
                annotation: None,
            });
        }
        if let Some(math) = &mut self.math {
            if let Some(source) = self.out.formulas.get_mut(math.index) {
                write_start(&mut source.mathml, &name, attrs);
            }
            if name == "annotation"
                && attribute(attrs, "encoding")
                    .is_some_and(|e| e.eq_ignore_ascii_case("text/plain"))
            {
                math.annotation = Some(String::new());
            }
        }
        let open = Open {
            name,
            skipped: false,
            id,
            anchor_name,
            start,
            raw_start: self.out.raw.len(),
            block,
            link,
            page_break,
            in_heading,
            in_note,
            hides,
            formula,
        };
        if void {
            self.finish(open);
        } else {
            self.push(open);
        }
    }

    fn push(&mut self, open: Open) {
        if let Some(count) = self.open_names.get_mut(open.name.as_str()) {
            *count += 1;
        } else {
            self.open_names.insert(open.name.clone(), 1);
        }
        self.open_headings += usize::from(HEADINGS.contains(&open.name.as_str()));
        self.stack.push(open);
    }

    fn close(&mut self, name: &str) {
        if self.open_names.get(name).is_none_or(|&count| count == 0) {
            return;
        }
        if let Some(pos) = self.stack.iter().rposition(|o| o.name == name) {
            let closed: Vec<Open> = self.stack.drain(pos..).collect();
            for open in &closed {
                if let Some(count) = self.open_names.get_mut(open.name.as_str()) {
                    *count = count.saturating_sub(1);
                }
                self.open_headings -= usize::from(HEADINGS.contains(&open.name.as_str()));
            }
            for open in closed.into_iter().rev() {
                self.finish(open);
            }
        }
    }

    fn finish(&mut self, open: Open) {
        if let Some(visit) = self.visit.as_mut() {
            visit(WalkEvent::Close {
                name: &open.name,
                position: self.out.chars.len().max(open.start),
            });
        }
        if open.skipped {
            self.skip = self.skip.saturating_sub(1);
            return;
        }
        let start = open.start;
        let end = self.out.chars.len().max(start);
        if let Some(math) = &mut self.math {
            if let Some(formula) = self.out.formulas.get_mut(math.index) {
                formula.mathml.push_str("</");
                formula.mathml.push_str(&open.name);
                formula.mathml.push('>');
                if open.name == "annotation"
                    && let Some(text) = math.annotation.take()
                    && formula.description.is_none()
                {
                    formula.description = collapsed(&text);
                }
                if open.formula {
                    formula.range = start..end;
                }
            }
            if open.formula {
                self.math = None;
            }
        }
        let extent = Extent {
            start,
            end,
            raw_start: open.raw_start,
            raw_end: self.out.raw.len(),
            block: open.block,
            heading_or_page_break: open.in_heading || open.page_break.is_some(),
            in_note: open.in_note,
        };
        if let Some(name) = open.anchor_name {
            self.anchor_names
                .entry(name)
                .or_insert_with(|| extent.clone());
        }
        if let Some(id) = open.id
            && self.out.elements.insert(id.clone(), extent).is_some()
        {
            self.out.duplicated.insert(id);
        }
        if let Some(index) = open.link {
            self.out.links[index].range = start..end;
        }
        if open.hides && start < end {
            self.out.hidden_elements.push(start..end);
        }
        if let Some(label) = open.page_break {
            let label = label.unwrap_or_else(|| {
                let cut = end.min(start.saturating_add(MAX_PAGE_LABEL));
                self.out.slice(start..cut).trim().to_owned()
            });
            if !label.is_empty() {
                self.out.page_breaks.push((start, label));
            }
        }
        if open.block {
            self.gap = self.gap.max(Gap::Break);
        }
    }

    fn text(&mut self, text: &str, offsets: &[usize], source: &[u8]) {
        if self.skip > 0 {
            return;
        }
        let mut chars = text.chars().enumerate().peekable();
        while let Some((i, c)) = chars.next() {
            // An XML or HTML parser reads a CR LF as one LF, so a Kobo offset and an EPUB CFI count
            // it once. A CR from `&#13;` stays.
            if c == '\r'
                && chars.peek().is_some_and(|&(_, next)| next == '\n')
                && offsets
                    .get(i)
                    .is_some_and(|&at| source.get(at) == Some(&b'\r'))
            {
                continue;
            }
            if let Some(math) = &mut self.math {
                if let Some(annotation) = &mut math.annotation {
                    annotation.push(c);
                }
                if let Some(formula) = self.out.formulas.get_mut(math.index) {
                    let mut buffer = [0u8; 4];
                    ryn_parse::escape::write_text(c.encode_utf8(&mut buffer), &mut formula.mathml);
                }
            }
            if self.file_text {
                self.out.raw.push(c);
            }
            if self.bytes {
                self.out
                    .raw_bytes
                    .push(offsets.get(i).copied().unwrap_or(0));
            }
            if c.is_whitespace() {
                let position = self.out.chars.len();
                if self.file_text {
                    self.out.raw_to_text.push(position);
                }
                self.gap = self.gap.max(Gap::Space);
                if let Some(visit) = self.visit.as_mut() {
                    visit(WalkEvent::Char { c, position });
                }
                continue;
            }
            if self.gap != Gap::None && !self.out.chars.is_empty() {
                if self.gap == Gap::Break {
                    self.out.breaks.insert(self.out.chars.len());
                }
                self.out.chars.push(' ');
            }
            self.gap = Gap::None;
            let position = self.out.chars.len();
            if self.file_text {
                self.out.raw_to_text.push(position);
            }
            self.out.chars.push(c);
            self.out.pictures_after_text = 0;
            if let Some(visit) = self.visit.as_mut() {
                visit(WalkEvent::Char { c, position });
            }
        }
    }
}

fn spaced(text: &str) -> String {
    text.nfc()
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

fn seen(text: &str) -> String {
    let seen: String = text.chars().filter(|&c| !is_unseen(c)).collect();
    spaced(&seen)
}

fn note_label(text: &str) -> String {
    let digits: String = text
        .chars()
        .filter_map(|c| c.to_digit(10).map(|d| SUPERSCRIPT[d as usize]))
        .collect();
    if !digits.is_empty() {
        digits
    } else if !text.trim().is_empty() {
        text.trim().to_owned()
    } else {
        "*".to_owned()
    }
}

struct Rendered {
    text: String,
    kept: usize,
    /// The render stops only at a non-whitespace character past the limit: the trimmed text is then
    /// surely longer than `limit`.
    limit: usize,
    steps: usize,
    more: bool,
    last_space: bool,
    formula_words: bool,
    /// The label, and its start in `text` in bytes.
    labels: Vec<(Range<usize>, usize)>,
    /// The index of the formula, and the place of its words in `text` in bytes.
    formulas: Vec<(usize, Range<usize>)>,
}

impl Rendered {
    fn new(limit: usize, steps: usize) -> Rendered {
        Rendered {
            text: String::new(),
            kept: 0,
            limit,
            steps,
            more: false,
            last_space: true,
            formula_words: false,
            labels: Vec::new(),
            formulas: Vec::new(),
        }
    }

    fn shown(after_text: bool) -> Rendered {
        Rendered {
            last_space: !after_text,
            ..Rendered::new(usize::MAX, usize::MAX)
        }
    }

    fn step(&mut self) -> bool {
        self.take_steps(1)
    }

    fn take_steps(&mut self, count: usize) -> bool {
        let Some(left) = self.steps.checked_sub(count) else {
            self.steps = 0;
            self.more = true;
            return true;
        };
        self.steps = left;
        false
    }

    /// The text of a book can touch a formula: "n" stays joined in "nth", but "×" becomes "times"
    /// between two numbers.
    fn push_words(
        &mut self,
        index: usize,
        words: &str,
        formula: &[char],
        next: Option<char>,
    ) -> bool {
        let apart = !words.chars().eq(formula.iter().copied());
        if apart && self.text.ends_with(char::is_alphanumeric) && self.push(' ') {
            return true;
        }
        let start = self.text.len();
        for c in words.chars() {
            if self.push(c) {
                return true;
            }
        }
        self.formulas.push((index, start..self.text.len()));
        apart
            && words.ends_with(char::is_alphanumeric)
            && next.is_some_and(char::is_alphanumeric)
            && self.push(' ')
    }

    fn push(&mut self, c: char) -> bool {
        self.text.push(c);
        self.last_space = c == ' ' || c == '\n';
        let solid = !c.is_whitespace();
        if solid || self.kept > 0 {
            self.kept += 1;
        }
        if solid && self.kept > self.limit {
            self.more = true;
            return true;
        }
        false
    }
}

struct Hidden<'a> {
    ranges: &'a [Range<usize>],
    /// The element of a note. A book can hide its notes on the page, so the elements around it hide
    /// no text of the note.
    note: Option<Range<usize>>,
}

impl Hidden<'_> {
    fn is_around_note(&self, hidden: &Range<usize>) -> bool {
        self.note.as_ref().is_some_and(|note| {
            hidden.start <= note.start && note.start < hidden.end && note.end <= hidden.end
        })
    }
}

pub fn walk(html: &str, visit: &mut dyn FnMut(WalkEvent)) {
    build(html, Some(visit), false);
}

fn build(html: &str, visit: Option<Visitor<'_>>, file_text: bool) -> ChapterText {
    build_with(html, visit, file_text, false)
}

fn text_offsets(html: &str, range: Range<usize>) -> Vec<usize> {
    let source = &html[range.clone()];
    match source.strip_prefix("<![CDATA[") {
        Some(rest) => rest
            .char_indices()
            .map(|(i, _)| range.start + 9 + i)
            .collect(),
        None => ryn_parse::entities::decode_with_offsets(source)
            .1
            .into_iter()
            .map(|i| range.start + i)
            .collect(),
    }
}

fn build_with(html: &str, visit: Option<Visitor<'_>>, file_text: bool, bytes: bool) -> ChapterText {
    let mut builder = Builder {
        out: ChapterText::default(),
        file_text,
        bytes,
        gap: Gap::None,
        skip: 0,
        stack: Vec::new(),
        open_names: HashMap::new(),
        open_headings: 0,
        visit,
        math: None,
        anchor_names: HashMap::new(),
    };
    let mut tokens = Tokenizer::new(html);
    while let Some(token) = tokens.next() {
        match token {
            Token::Start {
                name,
                attrs,
                self_closing,
            } => {
                let name = local_name(name);
                let void = self_closing || VOID.contains(&name.as_str());
                // HTML lets a document leave out `</head>`: its `body` ends the head.
                while name == "body" && builder.open_names.get("head").is_some_and(|&n| n > 0) {
                    builder.close("head");
                }
                builder.open(name, &attrs, void);
            }
            Token::End { name } => builder.close(&local_name(name)),
            Token::Text(text) => {
                let offsets = if bytes || text.contains('\r') {
                    text_offsets(html, tokens.token_range())
                } else {
                    Vec::new()
                };
                builder.text(&text, &offsets, html.as_bytes());
            }
            Token::Raw(raw) => {
                let in_style = builder.stack.last().is_some_and(|o| o.name == "style");
                if let (true, Some(visit)) = (in_style, builder.visit.as_mut()) {
                    visit(WalkEvent::Style(raw));
                }
            }
        }
    }
    while let Some(open) = builder.stack.pop() {
        builder.finish(open);
    }
    let mut out = builder.out;
    // As in a browser, an ID goes before the name of an anchor.
    for (name, extent) in builder.anchor_names {
        out.elements.entry(name).or_insert(extent);
    }
    if file_text {
        out.raw_to_text.push(out.chars.len());
    }
    out.hidden_elements.sort_by_key(|h| h.start);
    out.hidden = joined(&out.hidden_elements);
    out
}

impl ChapterText {
    pub fn parse(html: &str) -> ChapterText {
        build(html, None, true)
    }

    pub fn parse_with_bytes(html: &str) -> ChapterText {
        build_with(html, None, true, true)
    }

    pub fn position_at_byte(&self, byte: usize) -> Option<usize> {
        if self.raw_bytes.is_empty() {
            return None;
        }
        let raw = self.raw_bytes.partition_point(|&b| b < byte);
        self.raw_to_text.get(raw).copied()
    }

    pub fn byte_at_position(&self, position: usize) -> Option<usize> {
        if self.raw_bytes.is_empty() {
            return None;
        }
        (0..self.raw.len())
            .find(|&r| self.raw_to_text[r] >= position && !self.raw[r].is_whitespace())
            .map(|r| self.raw_bytes[r])
    }

    /// Keeps no text of the file, which takes 12 bytes for each character, so
    /// [`ChapterText::position_in_element`] and [`ChapterText::span_position`] give `None`.
    pub fn parse_for_reading(html: &str) -> ChapterText {
        build(html, None, false)
    }

    pub fn text(&self) -> String {
        self.chars.iter().collect()
    }

    pub fn chars(&self) -> &[char] {
        &self.chars
    }

    pub fn len(&self) -> usize {
        self.chars.len()
    }

    /// The offset of the first picture after the last text: the offset of a next block of text.
    pub fn offset_after_text(&self) -> usize {
        self.len() + usize::from(!self.is_empty())
    }

    /// Each picture after the last text takes one offset, so its place is not the end. A chapter
    /// without text and pictures has the end 1: at 0, its end would be its start.
    pub(crate) fn end(&self) -> usize {
        match self.pictures_after_text {
            0 => self.len().max(1),
            pictures => self.offset_after_text() + pictures,
        }
    }

    pub fn is_empty(&self) -> bool {
        self.chars.is_empty()
    }

    pub fn slice(&self, range: Range<usize>) -> String {
        self.chars
            .get(range)
            .map(|c| c.iter().collect())
            .unwrap_or_default()
    }

    pub fn formulas(&self) -> &[ChapterFormula] {
        &self.formulas
    }

    pub fn links(&self) -> &[Link] {
        &self.links
    }

    pub fn element(&self, id: &str) -> Option<Range<usize>> {
        if self.duplicated.contains(id) {
            return None;
        }
        self.elements.get(id).map(|e| e.start..e.end)
    }

    pub fn is_heading_or_page_break(&self, id: &str) -> bool {
        self.elements
            .get(id)
            .is_some_and(|extent| extent.heading_or_page_break)
    }

    pub fn is_in_body_text(&self, id: &str) -> bool {
        self.elements.get(id).is_some_and(|extent| !extent.in_note)
    }

    pub fn paragraphs_of(&self, id: &str) -> Option<Range<usize>> {
        let extent = self.elements.get(id)?;
        Some(self.paragraph_start(extent.start)..self.paragraph_end(extent.end))
    }

    pub fn links_from(&self, range: Range<usize>) -> &[Link] {
        let place = |at: usize| self.links.partition_point(|link| link.range.start < at);
        self.links
            .get(place(range.start)..place(range.end))
            .unwrap_or_default()
    }

    pub fn link_inside_paragraph(&self, id: &str) -> Option<&Link> {
        let extent = self.elements.get(id).filter(|extent| !extent.block)?;
        let after = self
            .links
            .partition_point(|link| link.range.start <= extent.start);
        self.links[..after]
            .last()
            .filter(|link| link.range.start == extent.start && !link.range.is_empty())
            .filter(|_| self.paragraph_start(extent.start) < extent.start)
    }

    /// Kobo counts the offset of a highlight in UTF-16 units of the element's text as the file has
    /// it.
    pub fn position_in_element(&self, id: &str, units: usize) -> Option<usize> {
        if self.duplicated.contains(id) {
            return None;
        }
        let extent = self.elements.get(id)?;
        let mut left = units;
        let mut at = extent.raw_start;
        while left > 0 {
            if at >= extent.raw_end {
                return None;
            }
            let width = self.raw[at].len_utf16();
            if width > left {
                return None;
            }
            left -= width;
            at += 1;
        }
        self.raw_to_text.get(at).copied()
    }

    pub fn span_position(&self, position: usize, end: bool) -> Option<(String, usize)> {
        let target = if end {
            position.checked_sub(1)?
        } else {
            position
        };
        let raw = (0..self.raw.len())
            .find(|&r| self.raw_to_text[r] == target && !self.raw[r].is_whitespace())?;
        let (id, extent) = self
            .elements
            .iter()
            .filter(|(id, _)| id.starts_with("kobo.") && !self.duplicated.contains(*id))
            .filter(|(_, e)| e.raw_start <= raw && raw < e.raw_end)
            .min_by_key(|(_, e)| e.raw_end - e.raw_start)?;
        let upto = if end { raw + 1 } else { raw };
        let units = self.raw[extent.raw_start..upto]
            .iter()
            .map(|c| c.len_utf16())
            .sum();
        Some((id.clone(), units))
    }

    pub fn shown_slice(&self, range: Range<usize>) -> String {
        let mut text: String = self
            .shown(range, false, usize::MAX)
            .into_iter()
            .map(|(_, c)| c)
            .collect();
        text.truncate(text.trim_end_matches(' ').len());
        text
    }

    /// The range and the text of a highlight, without the spaces at its ends. `None`: the range has
    /// no text, or it is not of this chapter.
    pub fn highlighted(&self, range: Range<usize>) -> Option<(Range<usize>, String)> {
        let selected = self.chars.get(range.clone())?;
        let leading = selected.iter().take_while(|c| **c == ' ').count();
        let trailing = selected.iter().rev().take_while(|c| **c == ' ').count();
        if leading == selected.len() {
            return None;
        }
        let range = range.start + leading..range.end - trailing;
        let text = self.shown_slice(range.clone());
        (!text.is_empty()).then_some((range, text))
    }

    pub fn shown_from(&self, start: usize, count: usize) -> String {
        self.shown(start..self.chars.len(), false, count)
            .into_iter()
            .map(|(_, c)| c)
            .collect()
    }

    pub fn has_hidden(&self) -> bool {
        !self.hidden.is_empty()
    }

    pub fn shown_chars(&self) -> Option<Vec<(usize, char)>> {
        self.has_hidden()
            .then(|| self.shown(0..self.chars.len(), false, usize::MAX))
    }

    /// A hidden element between two spaces leaves one space. `after_text`: shown text without a
    /// space at its end comes before `range`.
    pub(crate) fn shown(
        &self,
        range: Range<usize>,
        after_text: bool,
        limit: usize,
    ) -> Vec<(usize, char)> {
        let end = range.end.min(self.chars.len());
        let mut at = range.start.min(end);
        let mut next = self.hidden.partition_point(|h| h.end <= at);
        let mut out: Vec<(usize, char)> = Vec::new();
        let mut last_space = !after_text;
        while at < end && out.len() < limit {
            if let Some(hidden) = self.hidden.get(next)
                && hidden.start <= at
            {
                at = hidden.end;
                next += 1;
                continue;
            }
            let c = self.chars[at];
            if !(c == ' ' && last_space) {
                out.push((at, c));
                last_space = c == ' ';
            }
            at += 1;
        }
        out
    }

    pub(crate) fn shown_before(&self, position: usize, count: usize) -> String {
        if position > self.chars.len() {
            return String::new();
        }
        let mut at = position;
        let mut next = self.hidden.partition_point(|h| h.start < at);
        let mut out: Vec<char> = Vec::new();
        let text_before = |mut at: usize, mut next: usize| {
            while at > 0 {
                if next > 0 && self.hidden[next - 1].end >= at {
                    at = self.hidden[next - 1].start;
                    next -= 1;
                } else if self.chars[at - 1] == ' ' {
                    at -= 1;
                } else {
                    return true;
                }
            }
            false
        };
        while at > 0 && out.len() < count {
            if next > 0 && self.hidden[next - 1].end >= at {
                at = self.hidden[next - 1].start;
                next -= 1;
                continue;
            }
            at -= 1;
            let c = self.chars[at];
            if c == ' ' && out.last() == Some(&' ') {
                continue;
            }
            out.push(c);
        }
        if out.last() == Some(&' ') && !text_before(at, next) {
            out.pop();
        }
        out.iter().rev().collect()
    }

    pub fn quote(&self, range: Range<usize>, quote: &str) -> Option<Range<usize>> {
        if range.start > range.end || range.end > self.len() {
            return None;
        }
        let (mut start, mut end) = (range.start, range.end);
        while start < end && self.chars[start] == ' ' {
            start += 1;
        }
        while end > start && self.chars[end - 1] == ' ' {
            end -= 1;
        }
        let quote = seen(quote);
        let matches = seen(&self.slice(start..end)) == quote
            || (self.has_hidden() && seen(&self.shown_slice(start..end)) == quote);
        (!quote.is_empty() && matches).then_some(start..end)
    }

    fn paragraph_start(&self, position: usize) -> usize {
        self.breaks
            .range(..position)
            .next_back()
            .map_or(0, |b| b + 1)
    }

    fn paragraph_end(&self, position: usize) -> usize {
        self.breaks
            .range(position..)
            .next()
            .copied()
            .unwrap_or(self.len())
    }

    pub fn shown_paragraphs(&self, range: Range<usize>) -> Range<usize> {
        let mut start = self.paragraph_start(range.start);
        while let Some(hidden) = start.checked_sub(1).and_then(|b| self.hidden_at(b)) {
            start = self.paragraph_start(hidden.start);
        }
        let mut end = self.paragraph_end(range.end);
        while let Some(hidden) = self.hidden_at(end) {
            end = self.paragraph_end(hidden.end);
        }
        start..end
    }

    #[cfg(test)]
    fn render(&self, range: Range<usize>, skip: &dyn Fn(&Link) -> bool) -> String {
        let mut out = Rendered::new(usize::MAX, usize::MAX);
        let hidden = Hidden {
            ranges: &[],
            note: None,
        };
        self.render_into(range, skip, hidden, &mut out);
        out.text
    }

    fn render_into(
        &self,
        range: Range<usize>,
        skip: &dyn Fn(&Link) -> bool,
        mut hidden: Hidden,
        out: &mut Rendered,
    ) {
        let end = range.end.min(self.chars.len());
        let mut at = range.start;
        // The links are in document order, so their starts never decrease.
        let mut next = self.links.partition_point(|l| l.range.start < at);
        let mut formulas = if out.formula_words {
            &self.formulas[self.formulas.partition_point(|f| f.range.start < at)..]
        } else {
            &[]
        };
        while at < end {
            if out.step() {
                return;
            }
            if let Some((first, rest)) = hidden.ranges.split_first()
                && first.start <= at
            {
                hidden.ranges = rest;
                if !hidden.is_around_note(first) {
                    at = at.max(first.end);
                }
                continue;
            }
            while next < self.links.len() && self.links[next].range.start < at {
                next += 1;
                if out.step() {
                    return;
                }
            }
            let mut link = None;
            for candidate in &self.links[next..] {
                if candidate.range.start != at {
                    break;
                }
                if out.step() {
                    return;
                }
                if candidate.range.end > at && candidate.range.end <= end {
                    link = Some(candidate);
                    break;
                }
            }
            match link {
                Some(link) if skip(link) => {
                    at = link.range.end;
                    continue;
                }
                Some(link) if link.noteref => {
                    out.labels.push((link.range.clone(), out.text.len()));
                    if self.push_label(link.range.clone(), out) {
                        return;
                    }
                    at = link.range.end;
                    continue;
                }
                _ => {}
            }
            while let Some((formula, rest)) = formulas.split_first()
                && (formula.range.start < at || formula.range.is_empty())
            {
                formulas = rest;
                if out.step() {
                    return;
                }
            }
            if let Some(formula) = formulas.first()
                && formula.range.start == at
                && formula.range.end <= end
            {
                let index = self.formulas.len() - formulas.len();
                formulas = &formulas[1..];
                if out.take_steps(formula.mathml.len()) {
                    return;
                }
                let description = formula.description.as_deref();
                if let Some(words) = ryn_api::math::words_of(description, &formula.mathml) {
                    at = formula.range.end;
                    let next = self.chars[at..end].first().copied();
                    if out.push_words(index, &words, &self.chars[formula.range.clone()], next) {
                        return;
                    }
                    continue;
                }
            }
            let c = self.chars[at];
            let line = c == ' ' && self.breaks.contains(&at);
            if c == ' ' && out.last_space {
                if line && out.text.ends_with(' ') {
                    out.text.pop();
                    out.text.push('\n');
                }
                at += 1;
                continue;
            }
            if out.push(if line { '\n' } else { c }) {
                return;
            }
            at += 1;
        }
    }

    /// The same label as [`note_label`], one character at a time, so that `out` can stop it.
    fn push_label(&self, range: Range<usize>, out: &mut Rendered) -> bool {
        let text = &self.chars[range];
        let mut digits = false;
        for &c in text {
            if out.step() {
                return true;
            }
            if let Some(d) = c.to_digit(10) {
                digits = true;
                if out.push(SUPERSCRIPT[d as usize]) {
                    return true;
                }
            }
        }
        if digits {
            return false;
        }
        let Some(first) = text.iter().position(|c| !c.is_whitespace()) else {
            return out.push('*');
        };
        let last = text
            .iter()
            .rposition(|c| !c.is_whitespace())
            .unwrap_or(first);
        for &c in &text[first..=last] {
            if out.step() || out.push(c) {
                return true;
            }
        }
        false
    }

    pub fn context(
        &self,
        range: Range<usize>,
        note: &dyn Fn(&Link) -> Option<String>,
    ) -> AnnotationContext {
        let (start, end) = (range.start.min(self.len()), range.end.min(self.len()));
        let (before_start, cut_before) = self.context_start(start);
        let (after_end, cut_after) = self.context_end(end);
        let keep = |_: &Link| false;
        let mut out = Rendered::shown(false);
        self.render_into(
            before_start..start,
            &keep,
            self.hidden_from(before_start),
            &mut out,
        );
        let mut before = out.text;
        let mut cut = 0;
        if cut_before {
            before.insert(0, '…');
            cut = '…'.len_utf8();
        }
        let byte = |at: usize| u32::try_from(at).unwrap_or(u32::MAX);
        let mut places: HashMap<Range<usize>, LabelPlace> = out
            .labels
            .into_iter()
            .map(|(range, at)| (range, LabelPlace::Before(byte(at + cut))))
            .collect();
        let mut length = 0;
        let marked: Vec<(usize, usize)> = self
            .shown(start..end, false, usize::MAX)
            .into_iter()
            .map(|(at, c)| {
                length += c.len_utf8();
                (at, length - c.len_utf8())
            })
            .collect();
        let mut out = Rendered::shown(true);
        self.render_into(end..after_end, &keep, self.hidden_from(end), &mut out);
        let mut after = out.text;
        if cut_after {
            after.push('…');
        }
        places.extend(
            out.labels
                .into_iter()
                .map(|(range, at)| (range, LabelPlace::After(byte(at)))),
        );
        let notes = self
            .links
            .iter()
            .filter(|l| l.noteref && l.range.start >= before_start && l.range.end <= after_end)
            .filter(|l| !l.range.is_empty() && !self.in_hidden(l.range.start))
            .filter_map(|l| {
                let in_marked = || {
                    let label = marked.partition_point(|(at, _)| *at < l.range.start);
                    let (_, at) = marked.get(label).filter(|_| l.range.end <= end)?;
                    (l.range.start >= start).then(|| LabelPlace::Marked(byte(*at)))
                };
                Some(Footnote {
                    label: note_label(&self.slice(l.range.clone())),
                    text: note(l)?,
                    place: places.get(&l.range).copied().or_else(in_marked),
                })
            })
            .collect();
        AnnotationContext {
            before,
            after,
            notes,
        }
    }

    fn hidden_from(&self, at: usize) -> Hidden<'_> {
        Hidden {
            ranges: &self.hidden[self.hidden.partition_point(|h| h.end <= at)..],
            note: None,
        }
    }

    fn hidden_at(&self, at: usize) -> Option<&Range<usize>> {
        let next = self.hidden.partition_point(|h| h.end <= at);
        self.hidden.get(next).filter(|h| h.start <= at)
    }

    fn in_hidden(&self, at: usize) -> bool {
        self.hidden_at(at).is_some()
    }

    fn space_near(&self, places: impl Iterator<Item = usize>) -> Option<usize> {
        places
            .filter(|&at| !self.in_hidden(at))
            .take(word_reach(MAX_CONTEXT))
            .find(|&at| self.chars[at] == ' ')
    }

    fn context_start(&self, start: usize) -> (usize, bool) {
        let mut at = start;
        let mut next = self.hidden.partition_point(|h| h.start < at);
        let mut own_start = false;
        let mut text = false;
        let mut count = 0;
        let mut last = start;
        while at > 0 {
            if next > 0 && self.hidden[next - 1].end >= at {
                at = self.hidden[next - 1].start;
                next -= 1;
                continue;
            }
            let p = at - 1;
            let c = self.chars[p];
            if c == ' ' && self.breaks.contains(&p) {
                if own_start && text {
                    return (p + 1, false);
                }
                own_start = true;
            } else if own_start && c != ' ' {
                text = true;
            }
            count += 1;
            if count > MAX_CONTEXT {
                let from = last;
                let word = self.space_near(from..start).map_or(from, |i| i + 1);
                return (word, true);
            }
            last = p;
            at = p;
        }
        (0, false)
    }

    fn context_end(&self, end: usize) -> (usize, bool) {
        let len = self.chars.len();
        let mut at = end;
        let mut next = self.hidden.partition_point(|h| h.end <= at);
        let mut own_end = false;
        let mut text = false;
        let mut count = 0;
        while at < len {
            if let Some(hidden) = self.hidden.get(next)
                && hidden.start <= at
            {
                at = hidden.end;
                next += 1;
                continue;
            }
            let c = self.chars[at];
            if c == ' ' && self.breaks.contains(&at) {
                if own_end && text {
                    return (at, false);
                }
                own_end = true;
            } else if own_end && c != ' ' {
                text = true;
            }
            count += 1;
            if count > MAX_CONTEXT {
                let to = at;
                let word = self.space_near((end + 1..=to).rev()).unwrap_or(to);
                return (word, true);
            }
            at += 1;
        }
        (len, false)
    }

    /// A formula keeps its characters here, as in the other texts that a highlight stores.
    pub fn note(&self, id: &str, reference: Option<&str>) -> Option<String> {
        let mut steps = NOTE_STEPS;
        self.render_note(id, reference, &mut steps, false)
            .map(|note| note.text)
    }

    /// `steps` is the budget that all notes of a chapter share: the note takes its steps from it.
    pub fn note_within(
        &self,
        id: &str,
        reference: Option<&str>,
        steps: &mut usize,
    ) -> Option<NoteText> {
        self.render_note(id, reference, steps, true)
    }

    fn render_note(
        &self,
        id: &str,
        reference: Option<&str>,
        steps: &mut usize,
        formula_words: bool,
    ) -> Option<NoteText> {
        if *steps == 0 || self.duplicated.contains(id) {
            return None;
        }
        let extent = self.elements.get(id)?;
        let range = if extent.block {
            extent.start..extent.end
        } else {
            self.paragraph_start(extent.start)..self.paragraph_end(extent.end)
        };
        let back = |link: &Link| {
            link.backlink
                || reference.is_some_and(|r| {
                    link.href
                        .split_once('#')
                        .is_some_and(|(_, fragment)| percent::decode(fragment) == r)
                })
        };
        let given = NOTE_STEPS.min(*steps);
        let mut out = Rendered {
            formula_words,
            ..Rendered::new(MAX_NOTE, given)
        };
        let first = self
            .hidden_elements
            .partition_point(|h| h.start < range.start);
        let hidden = Hidden {
            ranges: &self.hidden_elements[first..],
            note: Some(extent.start..extent.end),
        };
        self.render_into(range, &back, hidden, &mut out);
        *steps -= given - out.steps;
        let text = out.text.trim();
        if text.is_empty() {
            return None;
        }
        let whole = !out.more && text.chars().count() <= MAX_NOTE;
        let kept = if whole {
            text
        } else {
            cut_at_word(text, MAX_NOTE)
        };
        let trimmed = out.text.len() - out.text.trim_start().len();
        let place = |byte: usize| {
            let before = kept.get(..byte.checked_sub(trimmed)?)?;
            u32::try_from(before.chars().count()).ok()
        };
        let formulas = out.formulas.iter().filter_map(|(index, words)| {
            let formula = self.formulas.get(*index)?;
            Some(ryn_api::Formula {
                start: place(words.start)?,
                end: place(words.end)?,
                mathml: formula.mathml.clone(),
                description: None,
                block: formula.block,
            })
        });
        Some(NoteText {
            formulas: formulas.collect(),
            text: format!("{kept}{}", if whole { "" } else { "…" }),
        })
    }
}

/// The caller must check the text at the result.
pub fn carry_range(
    from: &ChapterText,
    to: &ChapterText,
    range: Range<usize>,
) -> Option<Range<usize>> {
    if range.start > range.end {
        return None;
    }
    if from.chars == to.chars {
        return Some(range);
    }
    let (a, b) = (&from.chars, &to.chars);
    let prefix = a.iter().zip(b).take_while(|(x, y)| x == y).count();
    let limit = a.len().min(b.len()) - prefix;
    let suffix = a
        .iter()
        .rev()
        .zip(b.iter().rev())
        .take(limit)
        .take_while(|(x, y)| x == y)
        .count();
    if range.end <= prefix {
        Some(range)
    } else if range.start >= a.len() - suffix && range.end <= a.len() {
        let shift = |p: usize| (p + b.len()).checked_sub(a.len());
        Some(shift(range.start)?..shift(range.end)?)
    } else {
        None
    }
}

#[derive(Debug, Default)]
pub struct BookText {
    spine: Vec<String>,
    spine_lookup: PathIndex,
    offsets: Vec<usize>,
    total: usize,
    chapters: HashMap<String, ChapterText>,
    aliases: HashMap<String, String>,
    chapter_names: Vec<String>,
    chapter_lookup: PathIndex,
    /// For each spine index, the first one of the same document: a spine can name one document many
    /// times.
    page_spine: Vec<usize>,
    /// Sorted: the index of `page_spine`, the position, and the label.
    pages: Vec<(usize, usize, String)>,
}

/// The most threads that parse the documents of one book.
const MAX_PARSE_THREADS: usize = 4;

/// A page list of many entries over a long spine must not compare each path with each path.
#[derive(Debug, Default)]
struct PathIndex {
    exact: HashMap<String, usize>,
    composed: HashMap<String, usize>,
    folded: HashMap<String, usize>,
}

impl PathIndex {
    fn new(paths: &[String]) -> PathIndex {
        let mut index = PathIndex::default();
        for (i, path) in paths.iter().enumerate() {
            if index.exact.contains_key(path) {
                continue;
            }
            index.exact.insert(path.clone(), i);
            index.composed.entry(path.nfc().collect()).or_insert(i);
            index.folded.entry(path.to_ascii_lowercase()).or_insert(i);
        }
        index
    }

    fn find(&self, path: &str) -> Option<usize> {
        if let Some(&i) = self.exact.get(path) {
            return Some(i);
        }
        let composed = self.composed.get(&path.nfc().collect::<String>()).copied();
        let folded = self.folded.get(&path.to_ascii_lowercase()).copied();
        match (composed, folded) {
            (Some(a), Some(b)) => Some(a.min(b)),
            (a, b) => a.or(b),
        }
    }
}

pub fn unless_damaged(
    read: Result<Option<Vec<u8>>, FormatError>,
) -> Result<Option<Vec<u8>>, FormatError> {
    match read {
        Err(FormatError::Io(error)) => Err(FormatError::Io(error)),
        read => Ok(read.ok().flatten()),
    }
}

type OpenEntries<'a> = &'a (dyn Fn() -> Result<Book, FormatError> + Sync);

fn parse_documents(
    open: OpenEntries,
    documents: &[String],
    file_text: bool,
    limit: u64,
) -> Result<HashMap<String, ChapterText>, FormatError> {
    let next = AtomicUsize::new(0);
    let read = AtomicU64::new(0);
    let stop = AtomicBool::new(false);
    let failure = Mutex::new(None);
    let fail = |error: FormatError| {
        failure.lock().get_or_insert(error);
        stop.store(true, Ordering::Relaxed);
    };
    let chapters = Mutex::new(HashMap::new());
    let work = || {
        let mut book = match open() {
            Ok(book) => book,
            Err(error) => return fail(error),
        };
        loop {
            if stop.load(Ordering::Relaxed) {
                return;
            }
            let Some(href) = documents.get(next.fetch_add(1, Ordering::Relaxed)) else {
                return;
            };
            let mut budget = ReadBudget::new(limit.saturating_sub(read.load(Ordering::Relaxed)));
            let result = book.read_entry_charged(href, MAX_ENTRY_SIZE, &mut budget);
            let before = read.fetch_add(budget.spent(), Ordering::Relaxed);
            if budget.is_spent() || before.saturating_add(budget.spent()) > limit {
                return fail(FormatError::Unsupported(format!(
                    // Not UI text: an error of the reader of the file format, for developers.
                    "the documents of the book have more than {limit} bytes"
                )));
            }
            let bytes = match unless_damaged(result) {
                Ok(bytes) => bytes,
                Err(error) => return fail(error),
            };
            if let Some(bytes) = bytes
                && !crate::meta::is_binary_document(&bytes)
            {
                let html = decode_text_file(&bytes);
                drop(bytes);
                let chapter = build(&html, None, file_text);
                chapters.lock().insert(href.clone(), chapter);
            }
        }
    };
    let threads = thread::available_parallelism()
        .map_or(1, |n| n.get())
        .min(MAX_PARSE_THREADS)
        .min(documents.len());
    if threads <= 1 {
        work();
    } else {
        thread::scope(|scope| {
            for _ in 1..threads {
                let _ = thread::Builder::new().spawn_scoped(scope, work);
            }
            work();
        });
    }
    match failure.into_inner() {
        Some(error) => Err(error),
        None => Ok(chapters.into_inner()),
    }
}

fn directory(path: &str) -> &str {
    path.rfind('/').map_or("", |i| &path[..=i])
}

fn target(document: &str, href: &str) -> (String, Option<String>) {
    let fragment = href
        .split_once('#')
        .map(|(_, f)| percent::decode(f))
        .filter(|f| !f.is_empty());
    let path = if href.starts_with('#') {
        document.to_owned()
    } else {
        resolve_href(directory(document), href)
    };
    (path, fragment)
}

fn nav_page_list(src: &str, limit: usize) -> Vec<(String, String)> {
    let mut pages = Vec::new();
    let mut depth = 0usize;
    let mut list_depth = None;
    let mut link: Option<(String, String)> = None;
    for token in Tokenizer::new(src) {
        if pages.len() >= limit {
            break;
        }
        match token {
            Token::Start {
                name,
                attrs,
                self_closing,
            } => {
                let name = local_name(name);
                if name == "nav" && !self_closing {
                    depth += 1;
                    let page_list = attribute(&attrs, "epub:type")
                        .is_some_and(|t| t.split_whitespace().any(|t| t == "page-list"));
                    if page_list && list_depth.is_none() {
                        list_depth = Some(depth);
                    }
                } else if name == "a"
                    && list_depth.is_some()
                    && let Some(href) = attribute(&attrs, "href")
                {
                    link = Some((href.to_owned(), String::new()));
                }
            }
            Token::End { name } => {
                let name = local_name(name);
                if name == "nav" {
                    if list_depth == Some(depth) {
                        list_depth = None;
                    }
                    depth = depth.saturating_sub(1);
                } else if name == "a"
                    && let Some((href, label)) = link.take()
                {
                    pages.push((href, page_label(&label)));
                }
            }
            Token::Text(text) => {
                if let Some((_, label)) = &mut link {
                    push_label_text(label, &text);
                }
            }
            Token::Raw(_) => {}
        }
    }
    pages
}

fn ncx_page_list(src: &str, limit: usize) -> Vec<(String, String)> {
    let mut pages = Vec::new();
    let mut in_list = false;
    let mut in_label = false;
    let mut current: Option<(Option<String>, String)> = None;
    for token in Tokenizer::new(src) {
        if pages.len() >= limit {
            break;
        }
        match token {
            Token::Start { name, attrs, .. } => match local_name(name).as_str() {
                "pagelist" => in_list = true,
                "pagetarget" if in_list => current = Some((None, String::new())),
                "text" if current.is_some() => in_label = true,
                "content" => {
                    if let Some((src, _)) = &mut current {
                        *src = attribute(&attrs, "src").map(str::to_owned);
                    }
                }
                _ => {}
            },
            Token::End { name } => match local_name(name).as_str() {
                "pagelist" => in_list = false,
                "text" => in_label = false,
                "pagetarget" => {
                    if let Some((Some(src), label)) = current.take() {
                        pages.push((src, page_label(&label)));
                    }
                }
                _ => {}
            },
            Token::Text(text) if in_label => {
                if let Some((_, label)) = &mut current {
                    push_label_text(label, &text);
                }
            }
            _ => {}
        }
    }
    pages
}

impl BookText {
    pub fn open_for_reading(path: &Path) -> Result<BookText, FormatError> {
        BookText::read(&|| Book::open_entries(path), false)
    }

    pub fn open(path: &Path) -> Result<BookText, FormatError> {
        BookText::read(&|| Book::open_entries(path), true)
    }

    fn read(open: OpenEntries, file_text: bool) -> Result<BookText, FormatError> {
        BookText::read_within(open, file_text, DOCUMENT_LIMITS)
    }

    fn read_within(
        open: OpenEntries,
        file_text: bool,
        limits: DocumentLimits,
    ) -> Result<BookText, FormatError> {
        let mut book = open()?.with_package()?;
        let spine = book.spine_documents();
        let mut hrefs = book.html_documents();
        hrefs.extend(spine.iter().cloned());
        // `Book::read_entry` ignores the ASCII case, so many paths can name one large entry. Read
        // and keep each entry once.
        let mut documents = Vec::new();
        let mut aliases = HashMap::new();
        let mut alias_names = Vec::new();
        let mut first_path: HashMap<Result<usize, String>, String> = HashMap::new();
        for href in hrefs {
            let entry = book.entry_index(&href).ok_or_else(|| href.clone());
            if let Some(first) = first_path.get(&entry).cloned() {
                if first != href && !aliases.contains_key(&href) {
                    alias_names.push(href.clone());
                    aliases.insert(href, first);
                }
            } else {
                first_path.insert(entry, href.clone());
                documents.push(href);
            }
        }
        let limit = if file_text {
            limits.file_text
        } else {
            limits.reading
        };
        let chapters = parse_documents(open, &documents, file_text, limit)?;
        let mut chapter_names: Vec<String> = documents
            .into_iter()
            .filter(|d| chapters.contains_key(d))
            .collect();
        chapter_names.extend(alias_names);
        let mut text = BookText {
            spine_lookup: PathIndex::new(&spine),
            spine,
            chapters,
            aliases,
            chapter_lookup: PathIndex::new(&chapter_names),
            chapter_names,
            ..BookText::default()
        };
        let mut offsets = Vec::with_capacity(text.spine.len());
        let mut total = 0usize;
        for entry in &text.spine {
            offsets.push(total);
            total += text.stored(entry).map_or(0, |c| c.len() + 1);
        }
        text.offsets = offsets;
        text.total = total;
        let mut first_index: HashMap<*const ChapterText, usize> = HashMap::new();
        let page_spine: Vec<usize> = text
            .spine
            .iter()
            .enumerate()
            .map(|(index, entry)| match text.stored(entry) {
                Some(chapter) => *first_index
                    .entry(chapter as *const ChapterText)
                    .or_insert(index),
                None => index,
            })
            .collect();
        text.page_spine = page_spine;

        let mut list = Vec::new();
        if let Some(nav) = book.nav_document()
            && let Some(bytes) = unless_damaged(book.read_entry(&nav))?
        {
            list = nav_page_list(&decode_text_file(&bytes), MAX_PAGE_LIST)
                .into_iter()
                .map(|(href, label)| (target(&nav, &href), label))
                .collect();
        }
        if list.is_empty()
            && let Some(ncx) = book.ncx_document()
            && let Some(bytes) = unless_damaged(book.read_entry(&ncx))?
        {
            list = ncx_page_list(&decode_text_file(&bytes), MAX_PAGE_LIST)
                .into_iter()
                .map(|(href, label)| (target(&ncx, &href), label))
                .collect();
        }
        let mut pages: Vec<(usize, usize, String)> = list
            .into_iter()
            .filter(|(_, label)| !label.is_empty())
            .filter_map(|((path, fragment), label)| {
                let index = text.page_spine[text.spine_index(&path)?];
                let chapter = text.stored(&text.spine[index])?;
                let position = match fragment {
                    Some(id) => chapter.element(&id)?.start,
                    None => 0,
                };
                Some((index, position, label))
            })
            .collect();
        if pages.is_empty() {
            for (index, entry) in text.spine.iter().enumerate() {
                if text.page_spine[index] != index {
                    continue;
                }
                if let Some(chapter) = text.stored(entry) {
                    pages.extend(
                        chapter
                            .page_breaks
                            .iter()
                            .map(|(position, label)| (index, *position, label.clone())),
                    );
                }
            }
        }
        pages.sort_by_key(|(index, position, _)| (*index, *position));
        text.pages = pages;
        Ok(text)
    }

    pub(crate) fn spine_index(&self, path: &str) -> Option<usize> {
        self.spine_lookup.find(path)
    }

    fn stored(&self, path: &str) -> Option<&ChapterText> {
        self.chapters
            .get(path)
            .or_else(|| self.chapters.get(self.aliases.get(path)?))
    }

    pub fn chapter_path(&self, path: &str) -> Option<&str> {
        let index = self.chapter_lookup.find(path)?;
        self.chapter_names.get(index).map(String::as_str)
    }

    pub fn chapter(&self, path: &str) -> Option<&ChapterText> {
        self.stored(self.chapter_path(path)?)
    }

    pub fn spine(&self) -> &[String] {
        &self.spine
    }

    /// The offset of the end of each chapter of the spine. The places of a book count in these
    /// lengths, not in the lengths of the texts: a book of pictures has no text.
    pub fn chapter_ends(&self) -> Vec<u32> {
        let end = |path: &String| self.chapter(path).map_or(0, |c| c.end() as u32);
        self.spine.iter().map(end).collect()
    }

    pub fn chapter_by_text(&self, chapter: &ChapterText) -> Option<&str> {
        let wanted = chapter.chars();
        let mut best: Option<(usize, &str)> = None;
        let mut compared: HashSet<*const ChapterText> = HashSet::new();
        for path in &self.spine {
            let Some(candidate) = self.stored(path) else {
                continue;
            };
            if !compared.insert(candidate as *const ChapterText) {
                continue;
            }
            let text = candidate.chars();
            if text == wanted {
                return Some(path);
            }
            let prefix = text.iter().zip(wanted).take_while(|(a, b)| a == b).count();
            let limit = text.len().min(wanted.len()) - prefix;
            let suffix = text
                .iter()
                .rev()
                .zip(wanted.iter().rev())
                .take(limit)
                .take_while(|(a, b)| a == b)
                .count();
            let shared = prefix + suffix;
            let enough = shared >= 32.min(text.len().min(wanted.len())) && shared > 0;
            if enough && best.is_none_or(|(b, _)| shared > b) {
                best = Some((shared, path));
            }
        }
        best.map(|(_, p)| p)
    }

    pub fn location(&self, path: &str, position: usize) -> Option<AnnotationLocation> {
        let index = self.spine_index(self.chapter_path(path)?)?;
        let at = self.offsets[index].saturating_add(position);
        let page_index = self.page_spine.get(index).copied().unwrap_or(index);
        let after = self
            .pages
            .partition_point(|(i, p, _)| (*i, *p) <= (page_index, position));
        let print_page = after
            .checked_sub(1)
            .and_then(|last| self.pages.get(last))
            .map(|(_, _, label)| label.clone());
        Some(AnnotationLocation {
            position: if self.total == 0 {
                0.0
            } else {
                (at as f64 / self.total as f64).min(1.0) as f32
            },
            print_page,
        })
    }

    pub fn context(&self, path: &str, range: Range<usize>) -> Option<AnnotationContext> {
        let path = self.chapter_path(path)?;
        let chapter = self.stored(path)?;
        let note = |link: &Link| {
            let (file, fragment) = target(path, &link.href);
            self.chapter(&file)?.note(&fragment?, link.id.as_deref())
        };
        Some(chapter.context(range, &note))
    }
}

#[cfg(test)]
#[path = "booktext_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "booktext_notes_spine_and_aliases_tests.rs"]
mod booktext_notes_spine_and_aliases_tests;

#[cfg(test)]
#[path = "booktext_budget_and_lookups_tests.rs"]
mod booktext_budget_and_lookups_tests;

#[cfg(test)]
#[path = "booktext_binary_documents_tests.rs"]
mod booktext_binary_documents_tests;

#[cfg(test)]
#[path = "booktext_formulas_tests.rs"]
mod booktext_formulas_tests;

#[cfg(test)]
#[path = "booktext_read_faults_tests.rs"]
mod booktext_read_faults_tests;
