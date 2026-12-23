//! The canonical text of a book.
//!
//! The canonical text of a chapter is its body text with all tags ignored. A block
//! boundary and every run of whitespace become one space. It is the same for an EPUB and
//! for Kobo's KEPUB of it, because the KEPUB conversion only wraps text in `koboSpan`
//! elements and adds wrapper `div`s. Positions in a book are character offsets in this
//! text, so a position taken from one file applies to the other.

use std::collections::{BTreeSet, HashMap, HashSet};
use std::ops::Range;
use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::thread;

use parking_lot::Mutex;
use ryn_api::{AnnotationContext, AnnotationLocation, Footnote, LabelPlace};
use ryn_parse::percent;
use unicode_normalization::UnicodeNormalization;

use crate::FormatError;
use crate::epub::{Book, MAX_ENTRY_SIZE, ReadBudget, resolve_href};
use crate::markup::{Token, Tokenizer, local_name};
use crate::meta::decode_text_file;

/// The version of the canonical-text rules. Anchors record it. Raise it whenever a rule
/// changes (for example, a tag joins [`BLOCKS`]), because the offsets of stored anchors
/// then move. The frozen test `canonical_text_rules_are_frozen` fails until the version
/// and the expected texts are updated together: it fixes the canonical text, the element
/// positions (`koboSpan` offsets), the page breaks, and the paragraph breaks of sample
/// chapters, because Kobo positions depend on them.
pub const CANONICAL_RULES: u32 = 1;

/// The most characters of each side of the context of a highlight: the text before the
/// highlight, and the text after it (`ChapterText::context`). A longer side is cut at the
/// start or the end of a word near the limit.
pub const MAX_CONTEXT: usize = 700;

/// The most characters of the text of one footnote (`ChapterText::note`). A longer note
/// is cut at the last space before the limit, and it ends with "…".
const MAX_NOTE: usize = 1000;

/// The most steps of work for the text of one footnote: a character, a link that the
/// text passes or leaves out, or a character of the label of a footnote reference. A
/// real footnote takes about one step for each character and a few for each link, so
/// it reaches [`MAX_NOTE`] characters within a few thousand steps. The reader asks for
/// the note of each footnote reference of a chapter, so without this bound a crafted
/// note full of links that it leaves out would cost its whole length on each call.
/// If the steps run out, the note ends there with "…", or is empty if it has no text yet.
const NOTE_STEPS: usize = 64 * MAX_NOTE;

/// The most bytes of documents that [`BookText`] reads from one book, after
/// decompression. One ZIP entry can have up to 256 MB, so without a total a small
/// archive of many compressed entries makes the reader allocate without end. The book
/// of `corpus/` with the most text has about 20 MB of documents, so this is about six
/// times that. The text of a document takes about 16 bytes for each character with the
/// text as the file has it ([`BookText::open`]: about 2 GiB at this limit) and about 4
/// bytes without it ([`BookText::open_for_reading`]: about 512 MiB), so the limit also
/// bounds the memory of one open. A book with one document of more
/// than this many bytes does not open.
const MAX_BOOK_TEXT_BYTES: usize = 128 * 1024 * 1024;

/// The most bytes of documents that [`BookText::open`] reads from one book, after
/// decompression: it keeps the text as the file has it, about 16 bytes for each character,
/// so this bounds the memory of one open to about 512 MiB. Only the capture of the
/// highlights of an e-reader opens a book so; the book of `corpus/` with the most text has
/// about 20 MB of documents. A larger book does not open, and its highlights come in
/// without a capture.
const MAX_FILE_TEXT_BYTES: usize = 32 * 1024 * 1024;

/// The most characters of the label of a page break marker that takes its label from
/// its text. A printed page label is a number or a short word ("xii", "12"). Without a
/// bound, many page break markers nested around a long text would each copy all of it.
const MAX_PAGE_LABEL: usize = 100;

/// The most entries of the page list of a navigation document or of an NCX that the text
/// of a book keeps. A printed book has some hundred pages, and a long reference work some
/// thousand. Without a bound, a page list of many long labels in a small compressed file
/// takes the memory of the reader. The entries after this many are
/// left out. A label of the page list keeps at most [`MAX_PAGE_LABEL`] characters too.
const MAX_PAGE_LIST: usize = 100_000;

/// A label of the page list, on one line and at most [`MAX_PAGE_LABEL`] characters.
fn page_label(label: &str) -> String {
    spaced(label).chars().take(MAX_PAGE_LABEL).collect()
}

/// Adds the text of a label of the page list, while the label holds fewer than four times
/// [`MAX_PAGE_LABEL`] characters, so a long text in one entry is not copied. The room
/// above [`MAX_PAGE_LABEL`] is for the whitespace that [`page_label`] collapses.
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
}

#[derive(Debug, Clone, PartialEq)]
pub struct Link {
    /// The link text in the canonical text.
    pub range: Range<usize>,
    pub href: String,
    pub id: Option<String>,
    /// A footnote reference (`epub:type="noteref"` or `role="doc-noteref"`).
    pub noteref: bool,
    pub backlink: bool,
}

/// The canonical text of one chapter file, with the positions of its elements.
#[derive(Debug, Clone, Default)]
pub struct ChapterText {
    chars: Vec<char>,
    /// The spaces that separate blocks (paragraphs).
    breaks: BTreeSet<usize>,
    /// The body text as the file has it, entities decoded.
    raw: Vec<char>,
    /// For each raw character, its position in the canonical text. One more entry for
    /// the end.
    raw_to_text: Vec<usize>,
    /// For each raw character, its byte offset in the source. Only
    /// [`ChapterText::parse_with_bytes`] keeps them.
    raw_bytes: Vec<usize>,
    elements: HashMap<String, Extent>,
    duplicated: HashSet<String>,
    links: Vec<Link>,
    page_breaks: Vec<(usize, String)>,
    /// The text of the elements that the markup hides ([`hidden_by_markup`]): sorted
    /// ranges that do not touch or overlap.
    hidden: Vec<Range<usize>>,
    /// The formulas of the chapter, in document order ([`ChapterText::formulas`]).
    formulas: Vec<ChapterFormula>,
}

/// A formula of a chapter: a `math` element that is not inside another one.
#[derive(Debug, Clone, PartialEq)]
pub struct ChapterFormula {
    /// The range of the formula in the canonical text, with its annotations (hidden text:
    /// [`hidden_by_markup`]).
    pub range: Range<usize>,
    /// The markup of the `math` element, with its annotations, as XML. Element names lose
    /// their namespace prefix. It is the source of the formula of the render tree of the
    /// reader, so `ryn_math::parse` gives the same words for it.
    pub mathml: String,
    /// The description from the publisher: `aria-label`, else `alttext`, else the text of
    /// an `annotation` with `encoding="text/plain"`, each run of whitespace as one space.
    pub description: Option<String>,
}

/// The formula that is open in the walk of a chapter.
struct OpenFormula {
    /// Its index in [`ChapterText::formulas`].
    index: usize,
    /// The text of the `annotation` of plain text that is open in it, if any.
    annotation: Option<String>,
}

/// The text with each run of whitespace as one space, trimmed; `None` if it is empty.
fn collapsed(text: &str) -> Option<String> {
    Some(text.split_whitespace().collect::<Vec<_>>().join(" ")).filter(|t| !t.is_empty())
}

/// Writes the start tag of an element of a formula.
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
    start: usize,
    raw_start: usize,
    block: bool,
    link: Option<usize>,
    /// For a page break marker: the label from its attributes, if any.
    page_break: Option<Option<String>>,
    /// The element hides its text ([`hidden_by_markup`]).
    hides: bool,
    /// The element starts a formula ([`ChapterFormula`]).
    formula: bool,
}

/// What [`walk`] reports about a chapter, in document order.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum WalkEvent<'a> {
    /// An element starts. `position` is the canonical-text position of its first
    /// character. Elements inside `head` are reported with `in_head` true; they have no
    /// text.
    Open {
        name: &'a str,
        attrs: &'a [(&'a str, String)],
        position: usize,
        in_head: bool,
    },
    /// An element ends. A void element ends right after it starts. An end tag first ends
    /// the elements that are still open inside it. `position` is the canonical-text
    /// position after the element's last character.
    Close {
        name: &'a str,
        position: usize,
    },
    /// One character of body text. A non-whitespace character is at `position` in the
    /// canonical text. A whitespace character gets the position that a space there would
    /// have; the canonical text keeps one space for a whitespace run, or none at the
    /// start of a block.
    Char {
        c: char,
        position: usize,
    },
    Style(&'a str),
}

type Visitor<'v> = &'v mut dyn FnMut(WalkEvent);

struct Builder<'v> {
    out: ChapterText,
    /// False if the chapter keeps no text as the file has it: see
    /// [`ChapterText::parse_for_reading`].
    file_text: bool,
    /// True if the chapter keeps the source byte offset of each raw character.
    bytes: bool,
    gap: Gap,
    skip: usize,
    stack: Vec<Open>,
    /// The number of elements of each name in `stack`. An end tag whose name no open
    /// element has then costs no search of the stack, so a deep stack and many stray end
    /// tags cannot make the walk quadratic.
    open_names: HashMap<String, usize>,
    visit: Option<Visitor<'v>>,
    /// The formula that is open, if any.
    math: Option<OpenFormula>,
}

/// True if the reader hides an element by its markup alone: the readings of ruby (`rt`,
/// `rp`; the reader shows the text of an `rt` over its base, outside the shown text), an element with the attribute `hidden`, a script, a style, the annotations of a
/// formula (`in_math`: inside a `math` element), and the `epub:case` of an `epub:switch`,
/// whose `epub:default` shows instead (`case`: the walk gives local names). The reader
/// also hides an element that a style sheet hides (`display: none`); the canonical text
/// does not read the style sheets. A footnote `aside` is shown text ([`footnote_aside`]).
pub fn hidden_by_markup(name: &str, attrs: &[(&str, String)], in_math: bool) -> bool {
    attrs.iter().any(|(n, _)| n.eq_ignore_ascii_case("hidden"))
        || matches!(name, "script" | "style" | "rt" | "rp" | "case")
        || (in_math && matches!(name, "annotation" | "annotation-xml"))
}

/// True for a footnote `aside` (`epub:type` footnote, rearnote, endnote, or note): the
/// reader prints it as a small note of its chapter (`ReaderFootnoteEnd.dc.html`).
pub fn footnote_aside(name: &str, attrs: &[(&str, String)]) -> bool {
    name == "aside"
        && attribute(attrs, "epub:type").is_some_and(|types| {
            types
                .split_whitespace()
                .any(|t| matches!(t, "footnote" | "rearnote" | "endnote" | "note"))
        })
}

/// Sorted ranges, with the ranges that touch or overlap joined.
fn joined(mut ranges: Vec<Range<usize>>) -> Vec<Range<usize>> {
    ranges.sort_by_key(|r| r.start);
    let mut out: Vec<Range<usize>> = Vec::with_capacity(ranges.len());
    for range in ranges {
        match out.last_mut() {
            Some(last) if range.start <= last.end => last.end = last.end.max(range.end),
            _ => out.push(range),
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
                    start: 0,
                    raw_start: 0,
                    block: false,
                    link: None,
                    page_break: None,
                    hides: false,
                    formula: false,
                });
            }
            return;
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
        let link = match (name.as_str(), attribute(attrs, "href")) {
            ("a", Some(href)) => {
                self.out.links.push(Link {
                    range: start..start,
                    href: href.to_owned(),
                    id: id.clone(),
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
            start,
            raw_start: self.out.raw.len(),
            block,
            link,
            page_break,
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
        self.stack.push(open);
    }

    fn close(&mut self, name: &str) {
        if self.open_names.get(name).is_none_or(|&count| count == 0) {
            return;
        }
        // The search stops at the element that it closes, so it costs no more than the
        // elements that it takes off the stack.
        if let Some(pos) = self.stack.iter().rposition(|o| o.name == name) {
            let closed: Vec<Open> = self.stack.drain(pos..).collect();
            for open in &closed {
                if let Some(count) = self.open_names.get_mut(open.name.as_str()) {
                    *count = count.saturating_sub(1);
                }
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
        // An empty element starts where the next character will be.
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
        if let Some(id) = open.id {
            let extent = Extent {
                start,
                end,
                raw_start: open.raw_start,
                raw_end: self.out.raw.len(),
                block: open.block,
            };
            if self.out.elements.insert(id.clone(), extent).is_some() {
                self.out.duplicated.insert(id);
            }
        }
        if let Some(index) = open.link {
            self.out.links[index].range = start..end;
        }
        if open.hides && start < end {
            self.out.hidden.push(start..end);
        }
        if let Some(label) = open.page_break {
            // Only the start of the text: see `MAX_PAGE_LABEL`.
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

    /// Adds a text token. `offsets` gives the byte offset in `source` of each character
    /// of `text` (see [`text_offsets`]); without them, each CR stays.
    fn text(&mut self, text: &str, offsets: &[usize], source: &[u8]) {
        if self.skip > 0 {
            return;
        }
        let mut chars = text.chars().enumerate().peekable();
        while let Some((i, c)) = chars.next() {
            // A CR LF of the file is one LF, as an XML or HTML parser reads it (XML 1.0,
            // section 2.11): a Kobo offset and an EPUB CFI count it once. A CR from a
            // character reference (`&#13;`) stays.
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
            if let Some(visit) = self.visit.as_mut() {
                visit(WalkEvent::Char { c, position });
            }
        }
    }
}

/// Composed form, with every run of whitespace as one space, trimmed.
fn spaced(text: &str) -> String {
    text.nfc()
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

/// The label of a footnote reference: its digits as superscript, or its text.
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
    /// The characters of `text` from its first non-whitespace character on.
    kept: usize,
    /// The render stops at a non-whitespace character once `kept` is more than this. The
    /// text without its outer whitespace then has more than `limit` characters, and its
    /// first `limit` characters are those of the whole text.
    limit: usize,
    steps: usize,
    more: bool,
    /// The render leaves out the text that the markup hides ([`ChapterText::shown`]).
    shown: bool,
    /// The text so far ends with a space or a line break. A shown render starts with it
    /// true unless text that is not a space comes before the range.
    last_space: bool,
    /// The text of each footnote reference in the chapter, and the start of its label in
    /// `text`, in bytes.
    labels: Vec<(Range<usize>, usize)>,
}

impl Rendered {
    fn new(limit: usize, steps: usize) -> Rendered {
        Rendered {
            text: String::new(),
            kept: 0,
            limit,
            steps,
            more: false,
            shown: false,
            last_space: false,
            labels: Vec::new(),
        }
    }

    /// A render of the shown text, without limits. `after_text` counts the text before
    /// the range as shown text that ends with a character that is not a space, as in
    /// [`ChapterText::shown`].
    fn shown(after_text: bool) -> Rendered {
        Rendered {
            shown: true,
            last_space: !after_text,
            ..Rendered::new(usize::MAX, usize::MAX)
        }
    }

    /// Takes one step of work. True if no step is left: the render stops.
    fn step(&mut self) -> bool {
        if self.steps == 0 {
            self.more = true;
            return true;
        }
        self.steps -= 1;
        false
    }

    /// Adds a character. True if the text is long enough: the render stops.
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

/// Reads a chapter and reports its elements and characters with their canonical-text
/// positions. [`ChapterText::parse`] runs the same walk, so the positions are the same as
/// the positions of the canonical text.
pub fn walk(html: &str, visit: &mut dyn FnMut(WalkEvent)) {
    build(html, Some(visit), false);
}

fn build(html: &str, visit: Option<Visitor<'_>>, file_text: bool) -> ChapterText {
    build_with(html, visit, file_text, false)
}

/// The source byte offset of each character of a text token at `range`: a CDATA section
/// is as the file has it, other text has its references decoded.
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
        visit,
        math: None,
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
    if file_text {
        out.raw_to_text.push(out.chars.len());
    }
    out.hidden = joined(std::mem::take(&mut out.hidden));
    out
}

impl ChapterText {
    pub fn parse(html: &str) -> ChapterText {
        build(html, None, true)
    }

    /// Reads the body of a chapter, and keeps the byte offset in `html` of each character
    /// of its text: see [`ChapterText::position_at_byte`]. A Kindle counts positions in
    /// bytes of the book's text.
    pub fn parse_with_bytes(html: &str) -> ChapterText {
        build_with(html, None, true, true)
    }

    /// The canonical-text position of the source byte offset `byte`: the position of the
    /// first character of text at or after `byte` (whitespace counts where its space
    /// would be). After the last character, the length of the text. `None` without byte
    /// offsets ([`ChapterText::parse_with_bytes`]).
    pub fn position_at_byte(&self, byte: usize) -> Option<usize> {
        if self.raw_bytes.is_empty() {
            return None;
        }
        let raw = self.raw_bytes.partition_point(|&b| b < byte);
        self.raw_to_text.get(raw).copied()
    }

    /// The source byte offset of the character at the canonical-text `position`: the
    /// first non-whitespace character there. `None` without byte offsets.
    pub fn byte_at_position(&self, position: usize) -> Option<usize> {
        if self.raw_bytes.is_empty() {
            return None;
        }
        (0..self.raw.len())
            .find(|&r| self.raw_to_text[r] >= position && !self.raw[r].is_whitespace())
            .map(|r| self.raw_bytes[r])
    }

    /// Reads the body of a chapter for the reader. The chapter keeps no text as the file
    /// has it, which takes 12 bytes for each character: [`ChapterText::position_in_element`]
    /// and [`ChapterText::span_position`] (the Kobo positions) give `None`.
    pub fn parse_for_reading(html: &str) -> ChapterText {
        build(html, None, false)
    }

    pub fn text(&self) -> String {
        self.chars.iter().collect()
    }

    /// The canonical text, one `char` for each position.
    pub fn chars(&self) -> &[char] {
        &self.chars
    }

    pub fn len(&self) -> usize {
        self.chars.len()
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

    /// The formulas of the chapter, in document order. Find in the book speaks a formula
    /// in the context of a match with the words that the reader speaks for it.
    pub fn formulas(&self) -> &[ChapterFormula] {
        &self.formulas
    }

    pub fn links(&self) -> &[Link] {
        &self.links
    }

    /// The text of the element with this ID, if exactly one element has it.
    pub fn element(&self, id: &str) -> Option<Range<usize>> {
        if self.duplicated.contains(id) {
            return None;
        }
        self.elements.get(id).map(|e| e.start..e.end)
    }

    /// The position `units` UTF-16 units into the text of the element with this ID, as
    /// the file has it. Kobo counts highlight offsets this way. `None` if the ID is
    /// missing or duplicated, or if the offset is past the element's text.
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

    /// The Kobo position of a canonical-text position: the `kobo.*` span and the offset in
    /// it, counted in UTF-16 units of the span's text as the file has it. This is the
    /// inverse of [`ChapterText::position_in_element`]. For a start, `position` is the
    /// first character; for an end (`end` true), the position after the last character,
    /// so the offset is after that character in its span.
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

    /// The shown text of `range`: the canonical text without the text of the elements
    /// that the markup hides ([`hidden_by_markup`]), without outer spaces. A hidden element
    /// between two spaces leaves one space. Without hidden text in the range, it is the
    /// canonical text of the range without its outer spaces. A highlight stores this text:
    /// the reader does not show the hidden text.
    pub fn shown_slice(&self, range: Range<usize>) -> String {
        let mut text: String = self
            .shown(range, false, usize::MAX)
            .into_iter()
            .map(|(_, c)| c)
            .collect();
        text.truncate(text.trim_end_matches(' ').len());
        text
    }

    /// Up to `count` characters of the shown text from `start` on
    /// ([`ChapterText::shown_slice`], without the trim of the end). A bookmark keeps this text at its
    /// place.
    pub fn shown_from(&self, start: usize, count: usize) -> String {
        self.shown(start..self.chars.len(), false, count)
            .into_iter()
            .map(|(_, c)| c)
            .collect()
    }

    /// True if the markup hides some text of the chapter.
    pub fn has_hidden(&self) -> bool {
        !self.hidden.is_empty()
    }

    /// The shown text of the whole chapter, each character with its position, if the
    /// markup hides some text of it ([`ChapterText::shown_slice`], without the trim of
    /// the end). `None` if the markup hides no text: the shown text is then the canonical
    /// text. Find in the book searches this text.
    pub fn shown_chars(&self) -> Option<Vec<(usize, char)>> {
        self.has_hidden()
            .then(|| self.shown(0..self.chars.len(), false, usize::MAX))
    }

    /// The characters of the shown text of `range`, each with its position, up to `limit`
    /// of them. A space is left out where the shown text before it is empty or ends with a
    /// space; `after_text` counts the text before `range` as shown text that ends with a
    /// character that is not a space. The work is linear in the range and its hidden
    /// ranges.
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

    /// Up to `count` characters of the shown text before `position`, as the shown text of
    /// the whole chapter has them ([`ChapterText::shown`] from the start).
    /// A position past the chapter has none.
    pub(crate) fn shown_before(&self, position: usize, count: usize) -> String {
        if position > self.chars.len() {
            return String::new();
        }
        let mut at = position;
        // The hidden ranges that start before `at`: the one before `next` is the last.
        let mut next = self.hidden.partition_point(|h| h.start < at);
        let mut out: Vec<char> = Vec::new();
        // The shown text has a character before `at` that is not a space.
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
        // The shown text leaves out a space that no character comes before.
        if out.last() == Some(&' ') && !text_before(at, next) {
            out.pop();
        }
        out.iter().rev().collect()
    }

    /// The range without its outer spaces, if its text equals `quote` in composed form
    /// with whitespace runs as one space, or if its shown text does
    /// ([`ChapterText::shown_slice`]). Nothing else matches.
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
        let quote = spaced(quote);
        let matches = spaced(&self.slice(start..end)) == quote
            || (self.has_hidden() && spaced(&self.shown_slice(start..end)) == quote);
        (start < end && matches).then_some(start..end)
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

    /// From the start of the paragraph of `range.start` to the end of the paragraph of
    /// `range.end`. A paragraph break in the text that the markup hides does not count.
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

    /// The text of a range ([`ChapterText::render_into`] without limits). The tests read it.
    #[cfg(test)]
    fn render(&self, range: Range<usize>, skip: &dyn Fn(&Link) -> bool) -> String {
        let mut out = Rendered::new(usize::MAX, usize::MAX);
        self.render_into(range, skip, &mut out);
        out.text
    }

    /// The text of a range into `out`, until `out` stops it: block boundaries as line
    /// breaks, footnote references as their labels, and links that `skip` names left out.
    /// For a [`Rendered::shown`], the text that the markup hides is left out too, with
    /// the spaces of [`ChapterText::shown`]. The work is linear in the characters, the
    /// links, and the hidden ranges of the range.
    fn render_into(&self, range: Range<usize>, skip: &dyn Fn(&Link) -> bool, out: &mut Rendered) {
        let end = range.end.min(self.chars.len());
        let mut at = range.start;
        // The links are in document order, so their starts never decrease: the links
        // that start at `at` follow each other, and `next` only moves forward.
        let mut next = self.links.partition_point(|l| l.range.start < at);
        // The first hidden range that ends after `at`; past the end if nothing is hidden
        // from `out`.
        let mut hidden = if out.shown {
            self.hidden.partition_point(|h| h.end <= at)
        } else {
            self.hidden.len()
        };
        while at < end {
            if out.step() {
                return;
            }
            while self.hidden.get(hidden).is_some_and(|h| h.end <= at) {
                hidden += 1;
            }
            if let Some(h) = self.hidden.get(hidden)
                && h.start <= at
            {
                at = h.end;
                hidden += 1;
                continue;
            }
            while next < self.links.len() && self.links[next].range.start < at {
                next += 1;
                if out.step() {
                    return;
                }
            }
            // The first link in document order that starts here and ends in the range.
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
            let c = self.chars[at];
            let line = c == ' ' && self.breaks.contains(&at);
            if out.shown && c == ' ' && out.last_space {
                // A hidden range between two spaces leaves one space, and a line break
                // wins over a space.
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

    /// Adds the label of the footnote reference with the text at `range`, as
    /// [`note_label`] gives it, one character at a time. True if `out` stops the render.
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

    /// The paragraph before, the highlight's own paragraph, and the paragraph after, in
    /// the shown text ([`ChapterText::shown_slice`]): the text that the markup hides is
    /// not in it, and a hidden block (an element with the attribute `hidden`) is no
    /// paragraph. Each side is shortened at a word to [`MAX_CONTEXT`] characters. `note`
    /// gives the text of a footnote reference.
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
        self.render_into(before_start..start, &keep, &mut out);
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
        self.render_into(end..after_end, &keep, &mut out);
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

    /// The hidden range with the character at `at`, if the markup hides it.
    fn hidden_at(&self, at: usize) -> Option<&Range<usize>> {
        let next = self.hidden.partition_point(|h| h.end <= at);
        self.hidden.get(next).filter(|h| h.start <= at)
    }

    /// True if the markup hides the character at `at`.
    fn in_hidden(&self, at: usize) -> bool {
        self.hidden_at(at).is_some()
    }

    /// True if `at` is a space that the markup does not hide, after which a word of the
    /// context can start or before which it can end.
    fn shown_space(&self, at: usize) -> bool {
        self.chars[at] == ' ' && !self.in_hidden(at)
    }

    /// The start of the context before `start`: the start of the paragraph before the
    /// paragraph of `start`, and false; or, if more than [`MAX_CONTEXT`] characters come
    /// before `start` from there, the start of a word near that limit, and true. The walk
    /// goes back over the shown text: it skips the hidden ranges, and a paragraph without
    /// a shown character that is not a space is no paragraph. The work is linear in the
    /// characters of the context and the hidden ranges in it.
    fn context_start(&self, start: usize) -> (usize, bool) {
        let mut at = start;
        // The hidden ranges that start before `at`: the one before `next` is the last.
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
                let word = (from..start)
                    .find(|&i| self.shown_space(i))
                    .map_or(from, |i| i + 1);
                return (word, true);
            }
            last = p;
            at = p;
        }
        (0, false)
    }

    /// The end of the context after `end`: the end of the paragraph after the paragraph
    /// of `end`, and false; or, if more than [`MAX_CONTEXT`] characters come after `end`
    /// up to there, the end of a word near that limit, and true. The walk goes over the
    /// shown text as in [`ChapterText::context_start`].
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
                let word = (end + 1..=to)
                    .rev()
                    .find(|&i| self.shown_space(i))
                    .unwrap_or(to);
                return (word, true);
            }
            at += 1;
        }
        (len, false)
    }

    /// The text of the footnote with this ID, without the link back to `reference` (the
    /// ID of the footnote reference) or any other backlink. If the ID names an inline
    /// element, the footnote is the paragraph that holds it.
    pub fn note(&self, id: &str, reference: Option<&str>) -> Option<String> {
        let mut steps = NOTE_STEPS;
        self.note_within(id, reference, &mut steps)
    }

    /// [`ChapterText::note`] with the steps of work that are left to the caller in
    /// `steps`: the note takes at most [`NOTE_STEPS`] of them, and `steps` loses the steps
    /// that the note took. The caller that asks for many notes, for example the render of
    /// a chapter with a footnote reference for each note, then bounds the work of all of
    /// them together. With no step left, the note is `None`.
    pub fn note_within(
        &self,
        id: &str,
        reference: Option<&str>,
        steps: &mut usize,
    ) -> Option<String> {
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
        // The render stops once the note is sure to be cut, so the work of one note
        // does not grow with the size of its target.
        let given = NOTE_STEPS.min(*steps);
        let mut out = Rendered::new(MAX_NOTE, given);
        self.render_into(range, &back, &mut out);
        *steps -= given - out.steps;
        let text = out.text.trim();
        if text.is_empty() {
            return None;
        }
        if !out.more && text.chars().count() <= MAX_NOTE {
            return Some(text.to_owned());
        }
        let head: String = text.chars().take(MAX_NOTE).collect();
        let head = head.rfind(' ').map_or(head.as_str(), |i| &head[..i]);
        Some(format!("{head}…"))
    }
}

/// Carries a range from one version of a chapter to another. If the texts are equal, the
/// range stays. Otherwise the range must lie in the text that both versions share at
/// their start, or in the text that both share at their end. The caller checks the text
/// at the result. A reversed range (start after end) gives `None`.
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
        // `p` is at least `a.len() - suffix`, and `suffix` is at most `b.len()`, so the
        // shift stays in `0..=b.len()`.
        let shift = |p: usize| (p + b.len()).checked_sub(a.len());
        Some(shift(range.start)?..shift(range.end)?)
    } else {
        None
    }
}

/// The canonical text of every document of a book, the reading order, and the printed
/// page numbers.
#[derive(Debug, Default)]
pub struct BookText {
    spine: Vec<String>,
    spine_lookup: PathIndex,
    /// The text before each spine document.
    offsets: Vec<usize>,
    total: usize,
    /// The text of each document, under the first path of the book that names its
    /// archive entry.
    chapters: HashMap<String, ChapterText>,
    /// The other paths of the book that name the archive entry of a document in
    /// `chapters` (in another ASCII case), with the path that `chapters` has.
    aliases: HashMap<String, String>,
    /// The paths of `chapters` and then of `aliases`, in the order of the book, and their
    /// index, for [`BookText::chapter_path`].
    chapter_names: Vec<String>,
    chapter_lookup: PathIndex,
    /// For each spine index, the first spine index of the same document. A spine can
    /// name one document many times (also through an alias). The pages of a document are
    /// at its first spine index only, so a repeated document does not repeat its page
    /// breaks once for each spine entry.
    page_spine: Vec<usize>,
    /// Page starts: the first spine index of the document (see `page_spine`), position,
    /// label. Sorted.
    pages: Vec<(usize, usize, String)>,
}

/// The most threads that parse the documents of one book (`parse_documents_within`).
/// The threads are also at most the parallelism of the computer and the number of
/// documents.
const MAX_PARSE_THREADS: usize = 4;

/// The first index of each path in a list (the spine, the paths of the chapters), so that
/// a page list of many entries over a long spine, or a spine of many paths that no chapter
/// has, does not compare each path with each path of the list.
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

    /// The first index of `path` in the list, else the first index of a path that is the
    /// same in composed form (NFC) or in other ASCII case.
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

/// The names of the entries of an archive, to find the entry that [`Book::read_entry`]
/// reads for a path: the entry of that name, else the first entry whose name differs
/// only in ASCII case.
#[derive(Default)]
struct EntryNames {
    exact: HashSet<String>,
    /// The first name of each name in ASCII lower case.
    folded: HashMap<String, String>,
}

impl EntryNames {
    fn read(path: &Path) -> EntryNames {
        let mut names = EntryNames::default();
        let Ok(file) = std::fs::File::open(path) else {
            return names;
        };
        let Ok(archive) = zip::ZipArchive::new(std::io::BufReader::new(file)) else {
            return names;
        };
        for name in archive.file_names() {
            names.exact.insert(name.to_owned());
            names
                .folded
                .entry(name.to_ascii_lowercase())
                .or_insert_with(|| name.to_owned());
        }
        names
    }

    /// The name of the entry that `path` reads, or `path` if no entry matches.
    fn entry(&self, path: &str) -> String {
        if self.exact.contains(path) {
            return path.to_owned();
        }
        self.folded
            .get(&path.to_ascii_lowercase())
            .cloned()
            .unwrap_or_else(|| path.to_owned())
    }
}

/// Parses the documents of the book at `path`. The documents are independent, so several
/// threads parse them, and each thread reads its own handle on the archive. A book of 60
/// chapters of 70 KB took 22 ms on one thread. An error if the documents have more than
/// [`MAX_BOOK_TEXT_BYTES`] bytes together, or with the text as the file has it, more than
/// [`MAX_FILE_TEXT_BYTES`] bytes.
fn parse_documents(
    path: &Path,
    documents: &[String],
    file_text: bool,
) -> Result<HashMap<String, ChapterText>, FormatError> {
    let limit = if file_text {
        MAX_FILE_TEXT_BYTES
    } else {
        MAX_BOOK_TEXT_BYTES
    };
    parse_documents_within(path, documents, file_text, limit as u64)
}

/// [`parse_documents`] with a budget of `limit` bytes of documents. A read that fails
/// takes the bytes that it decompressed too, so that many documents that each fail after
/// a large decompression cannot get around the budget. A document
/// whose header gives a size over `MAX_ENTRY_SIZE` is left out before it decompresses.
fn parse_documents_within(
    path: &Path,
    documents: &[String],
    file_text: bool,
    limit: u64,
) -> Result<HashMap<String, ChapterText>, FormatError> {
    let next = AtomicUsize::new(0);
    let read = AtomicU64::new(0);
    let too_large = AtomicBool::new(false);
    let chapters = Mutex::new(HashMap::new());
    let work = || {
        // A thread reads entries only: the package file was parsed once, by the caller.
        let Ok(mut book) = Book::open_entries(path) else {
            return;
        };
        loop {
            if too_large.load(Ordering::Relaxed) {
                return;
            }
            let Some(href) = documents.get(next.fetch_add(1, Ordering::Relaxed)) else {
                return;
            };
            let mut budget = ReadBudget::new(limit.saturating_sub(read.load(Ordering::Relaxed)));
            let result = book.read_entry_charged(href, MAX_ENTRY_SIZE, &mut budget);
            let before = read.fetch_add(budget.spent(), Ordering::Relaxed);
            if budget.is_spent() || before.saturating_add(budget.spent()) > limit {
                too_large.store(true, Ordering::Relaxed);
                return;
            }
            // A document whose bytes are another kind of file has no text
            // (`is_binary_document`): it reads as a missing document.
            if let Ok(Some(bytes)) = result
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
        // If a thread does not start, the threads that run take its documents.
        thread::scope(|scope| {
            for _ in 1..threads {
                let _ = thread::Builder::new().spawn_scoped(scope, work);
            }
            work();
        });
    }
    if too_large.load(Ordering::Relaxed) {
        return Err(FormatError::Unsupported(format!(
            // Not UI text: an error of the reader of the file format, for developers.
            "the documents of the book have more than {limit} bytes"
        )));
    }
    Ok(chapters.into_inner())
}

/// The directory of a path inside the archive, with a final `/`, or empty.
fn directory(path: &str) -> &str {
    path.rfind('/').map_or("", |i| &path[..=i])
}

/// An href relative to `document`: the full path and the decoded fragment.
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

/// The rule of [`PathIndex::find`]: the same path, or the same path in composed form (NFC) or
/// in other ASCII case. The tests compare the index with it.
#[cfg(test)]
fn same_path(a: &str, b: &str) -> bool {
    a == b || a.nfc().eq(b.nfc()) || a.eq_ignore_ascii_case(b)
}

/// The `(href, label)` pairs of the `page-list` navigation of an EPUB 3 nav document.
fn nav_page_list(src: &str) -> Vec<(String, String)> {
    let mut pages = Vec::new();
    let mut depth = 0usize;
    let mut list_depth = None;
    let mut link: Option<(String, String)> = None;
    for token in Tokenizer::new(src) {
        if pages.len() >= MAX_PAGE_LIST {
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

/// The `(src, label)` pairs of the `pageList` of an NCX.
fn ncx_page_list(src: &str) -> Vec<(String, String)> {
    let mut pages = Vec::new();
    let mut in_list = false;
    let mut in_label = false;
    let mut current: Option<(Option<String>, String)> = None;
    for token in Tokenizer::new(src) {
        if pages.len() >= MAX_PAGE_LIST {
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
    /// Reads every document of an EPUB (or KEPUB) for the reader: see
    /// [`ChapterText::parse_for_reading`].
    pub fn open_for_reading(path: &Path) -> Result<BookText, FormatError> {
        BookText::read(path, false)
    }

    pub fn open(path: &Path) -> Result<BookText, FormatError> {
        BookText::read(path, true)
    }

    fn read(path: &Path, file_text: bool) -> Result<BookText, FormatError> {
        let mut book = Book::open(path)?;
        let spine = book.spine_documents();
        let mut hrefs = book.html_documents();
        hrefs.extend(spine.iter().cloned());
        // One document for each archive entry. `Book::read_entry` also reads an entry
        // for a path in another ASCII case, so several paths can name one entry: the
        // first one reads it, and the others are aliases of it. Without this, a book
        // could make the reader read and keep one large entry once for each path.
        let entries = EntryNames::read(path);
        let mut documents = Vec::new();
        let mut aliases = HashMap::new();
        let mut alias_names = Vec::new();
        let mut first_path: HashMap<String, String> = HashMap::new();
        for href in hrefs {
            let entry = entries.entry(&href);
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
        let chapters = parse_documents(path, &documents, file_text)?;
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
            && let Ok(Some(bytes)) = book.read_entry(&nav)
        {
            list = nav_page_list(&decode_text_file(&bytes))
                .into_iter()
                .map(|(href, label)| (target(&nav, &href), label))
                .collect();
        }
        if list.is_empty()
            && let Some(ncx) = book.ncx_document()
            && let Ok(Some(bytes)) = book.read_entry(&ncx)
        {
            list = ncx_page_list(&decode_text_file(&bytes))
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
            // No page list: the page break markers in the text, once for each document.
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

    /// The first spine index of `path`, else of a path that [`PathIndex::find`] matches.
    fn spine_index(&self, path: &str) -> Option<usize> {
        self.spine_lookup.find(path)
    }

    /// The text of the document that the book names with exactly this path.
    fn stored(&self, path: &str) -> Option<&ChapterText> {
        self.chapters
            .get(path)
            .or_else(|| self.chapters.get(self.aliases.get(path)?))
    }

    /// The document's path as the book names it. A path in another Unicode form or ASCII
    /// case matches. A map finds it, so a path that the book does not have costs one
    /// lookup.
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

    /// The spine document whose canonical text matches `chapter` best: an equal text,
    /// else the most text that both share at their start and at their end (at least 32
    /// characters, or the whole of the shorter text). Two editions of a book can name
    /// their chapter files differently; this finds a chapter by its text.
    pub fn chapter_by_text(&self, chapter: &ChapterText) -> Option<&str> {
        let wanted = chapter.chars();
        let mut best: Option<(usize, &str)> = None;
        // A spine can name one document many times. Its text gives the same result each
        // time, and the first path wins, so each document is compared once.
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
        // A position past the end of the chapter must not overflow: the share is at
        // most 1 anyway.
        let at = self.offsets[index].saturating_add(position);
        // The pages of a document are at its first spine index. They are sorted, so the
        // last page that starts at or before the position is found by a binary search.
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

    /// The context of a range in a chapter, with the footnotes that it refers to.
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
#[path = "booktext_case_variant_hrefs_tests.rs"]
mod booktext_case_variant_hrefs_tests;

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
#[path = "booktext_file_text_budget_tests.rs"]
mod booktext_file_text_budget_tests;

#[cfg(test)]
#[path = "booktext_formulas_tests.rs"]
mod booktext_formulas_tests;
