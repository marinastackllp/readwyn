//! Every character of a run comes from a `WalkEvent::Char`, so its offset is its position in the
//! canonical text of the chapter.

use std::cell::Cell;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;

use ryn_api::{
    BlockBorder, BlockPlace, BlockRole, CellPlace, Formula, ImageBlock, Inline, InlinePicture,
    Length, LinkTarget, ListPlace, MAX_LETTER_SPACE, MAX_RUBY_CHARS, PictureEnd, RenderBlock,
    RunStyle, StyledRun, TableStyle, TextAlignment, TextBlock, font_scale,
};
use ryn_formats::{ChapterText, NoteText, WalkEvent, walk};
use ryn_parse::escape;

use crate::css::{
    Declarations, Display, LinePlace, ListStyle, ParsedSheets, Styles, Stylesheet, WhiteSpace,
    media_holds, parse_declarations,
};
use crate::selector::Ancestry;

#[derive(Debug, Clone, PartialEq)]
pub struct ImageInfo {
    pub path: PathBuf,
    pub width: Option<u32>,
    pub height: Option<u32>,
}

pub struct Resolver<'a> {
    pub style_sheet: &'a dyn Fn(&str) -> Option<String>,
    pub link: &'a dyn Fn(&str) -> Option<LinkTarget>,
    pub footnote: &'a dyn Fn(&str, Option<&str>) -> Option<NoteText>,
    pub image: &'a dyn Fn(&str) -> Option<ImageInfo>,
}

const BLOCK_TAGS: [&str; 37] = [
    "address",
    "details",
    "dir",
    "fieldset",
    "hgroup",
    "legend",
    "menu",
    "summary",
    "article",
    "aside",
    "blockquote",
    "body",
    "caption",
    "center",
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
    "li",
    "main",
    "nav",
    "ol",
    "p",
    "pre",
    "section",
    "ul",
    "table",
];

const TABLE_PARTS: [&str; 5] = ["tr", "td", "th", "thead", "tbody"];

const NOTE_SCALE: f32 = 14.5 / 19.0;

/// In ems of the text of the chapter.
const NOTE_LABEL_ROOM: f32 = 1.4;

/// A longer text of a reference ("see the note") gives the number of the note as the label.
const MAX_NOTE_LABEL_CHARS: usize = 4;

/// Each run of a link has its own copy of the note in the reply, and one link can have thousands of
/// runs. After this sum for a chapter, a note has only the words of its formulas.
const MAX_NOTE_MATHML_BYTES: usize = 4 * 1024 * 1024;

/// A deeper element takes the style of the element at this depth. The deepest real chapter of
/// `corpus/` nests 17 elements.
const MAX_DEPTH: usize = 1_000;

/// A block in deeper lists keeps the outer ones, so that it stays in the item that a screen reader
/// has open. Each block holds its places: without a limit, their sum grows with blocks × depth.
const MAX_LIST_PLACES: usize = 16;

/// In ems. A taller picture after the text of a paragraph is a plate and not a sign.
const MAX_INLINE_PICTURE: f32 = 3.0;

#[derive(Debug, Clone)]
struct List {
    ordered: bool,
    style: ListStyle,
    next: i64,
    step: i64,
    id: u32,
    items: u32,
}

#[derive(Debug, Clone, PartialEq)]
struct Ink {
    style: RunStyle,
    link: Option<usize>,
    lang: Option<Arc<str>>,
    formula: Option<u32>,
}

struct MathBuild {
    index: usize,
    depth: usize,
    annotation: Option<String>,
}

#[derive(Debug, Clone)]
struct Frame {
    name: Arc<str>,
    block: bool,
    hidden: bool,
    run: RunStyle,
    align: TextAlignment,
    align_last: Option<TextAlignment>,
    book_align: bool,
    height: Option<Length>,
    text_indent: f32,
    margin_left: f32,
    margin_bottom: f32,
    padding_bottom: f32,
    role: BlockRole,
    scale: f32,
    marker: Option<String>,
    out_at: usize,
    cell_blocks_at: usize,
    inline_block: bool,
    link: Option<usize>,
    list: Option<List>,
    white_space: WhiteSpace,
    margin_right: f32,
    width: Option<Length>,
    place: BlockPlace,
    float: Option<BlockPlace>,
    shrink: Option<u32>,
    list_style: Option<ListStyle>,
    list_inside: bool,
    after: Option<String>,
    generated_at: u64,
    rtl: bool,
    border_left: bool,
    border_right: bool,
    border_bottom: bool,
    border_at: Option<f32>,
    border_right_at: Option<f32>,
    block_at: usize,
    lang: Option<Arc<str>>,
    ink_lang: Option<Arc<str>>,
    formula: Option<u32>,
    note: bool,
    /// In ems of the text of the default size, as a browser inherits a length.
    /// `RunStyle::letter_space` is in ems of the element.
    letter_body: f32,
    /// The ink of a frame does not change after the frame is on the stack, so runs of one number
    /// have one ink.
    ink_id: u64,
}

struct LinkBuild {
    target: LinkTarget,
    href: String,
    id: Option<String>,
    noteref: bool,
    backlink: bool,
    text: String,
}

struct NoteLink {
    drawn: Arc<LinkTarget>,
    words: Arc<LinkTarget>,
    mathml: usize,
}

#[derive(Debug, Clone)]
struct RunBuild {
    text: String,
    start: usize,
    chars: usize,
    ink: Ink,
    frame: u64,
    before: Option<String>,
    after: Option<String>,
    ruby: Option<String>,
    picture: Option<Box<InlinePicture>>,
}

#[derive(Default)]
struct Generated {
    text: String,
    ended: bool,
}

struct RubyBuild {
    at: usize,
    start: usize,
    base: usize,
    reading: Option<(usize, String)>,
    rb: bool,
}

const UNKNOWN_FRAME: u64 = u64::MAX;

#[derive(Debug, Clone, Default)]
struct BlockBuild {
    block: TextBlock,
    runs: Vec<Option<RunBuild>>,
    last_reading: Option<usize>,
}

enum Out {
    Text(BlockBuild),
    Image(ImageBlock, Option<usize>),
    Rule {
        offset: u32,
        width: Option<Length>,
        space: Option<[f32; 2]>,
        before_notes: bool,
    },
    Table(Vec<Vec<Vec<BlockBuild>>>, Vec<Vec<bool>>, TableStyle),
}

#[derive(Default)]
struct TableBuild {
    rows: Vec<Vec<Vec<BlockBuild>>>,
    row: Option<Vec<Vec<BlockBuild>>>,
    cell: Option<Vec<BlockBuild>>,
    headers: Vec<Vec<bool>>,
    row_headers: Vec<bool>,
    cell_header: bool,
    cols: Vec<Option<Length>>,
    widths: Vec<Vec<Option<Length>>>,
    row_widths: Vec<Option<Length>>,
    cell_width: Option<Length>,
    spans: Vec<Vec<u32>>,
    row_spans: Vec<u32>,
    cell_span: u32,
    downs: Vec<Vec<u32>>,
    row_downs: Vec<u32>,
    cell_down: u32,
    cell_places: Vec<Vec<CellPlace>>,
    row_places: Vec<CellPlace>,
    cell_place: CellPlace,
    row_place: Option<CellPlace>,
    group_place: Option<CellPlace>,
    edges: Vec<Vec<u8>>,
    row_edges: Vec<u8>,
    cell_edge: u8,
    row_edge: u8,
    group: Option<(usize, u8)>,
    cell_sides: u8,
    frame: u8,
    collapse: bool,
    padded: bool,
    width: Option<Length>,
    place: BlockPlace,
    margins: Option<[f32; 2]>,
    space: [f32; 2],
    border: BlockBorder,
}

fn rule_space(style: &Declarations) -> Option<[Option<f32>; 2]> {
    let side = |margin: Option<f32>, padding: Option<f32>| {
        (margin.is_some() || padding.is_some())
            .then(|| margin.unwrap_or(0.0).max(0.0) + padding.unwrap_or(0.0).max(0.0))
    };
    let top = side(style.margin_top, style.padding_top);
    let bottom = side(style.margin_bottom, style.padding_bottom);
    (top.is_some() || bottom.is_some()).then_some([top, bottom])
}

/// More `br` elements before a text give no more empty lines.
const MAX_EMPTY_LINES: u32 = 16;

/// The most columns of a `colspan` or a `span`, as in a browser.
const MAX_SPAN: u32 = 1000;

impl TableBuild {
    fn style(&self) -> TableStyle {
        let widths = if self.cols.iter().any(Option::is_some) {
            self.cols.clone()
        } else {
            self.widths
                .iter()
                .zip(&self.spans)
                .find(|(row, _)| row.iter().any(Option::is_some))
                .map(|(row, spans)| {
                    row.iter()
                        .zip(spans)
                        .flat_map(|(width, span)| {
                            std::iter::once(width.filter(|_| *span == 1))
                                .chain(std::iter::repeat_n(None, *span as usize - 1))
                        })
                        .take(MAX_SPAN as usize)
                        .collect()
                })
                .unwrap_or_default()
        };
        let spans = if self.spans.iter().flatten().any(|s| *s > 1) {
            self.spans.clone()
        } else {
            Vec::new()
        };
        let row_spans = if self.downs.iter().flatten().any(|s| *s > 1) {
            self.downs.clone()
        } else {
            Vec::new()
        };
        let cell_places = if self
            .cell_places
            .iter()
            .flatten()
            .any(|p| *p != CellPlace::Top)
        {
            self.cell_places.clone()
        } else {
            Vec::new()
        };
        let edges = if self.edges.iter().flatten().any(|e| *e != 0) {
            self.edges.clone()
        } else {
            Vec::new()
        };
        TableStyle {
            widths,
            spans,
            row_spans,
            cell_places,
            rules: Some(self.frame != 0 || !edges.is_empty()),
            edges,
            padded: self.padded,
            frame: self.frame,
            width: self.width,
            place: self.place,
            margins: self.margins,
            // The margins of a table in `tag_defaults`.
            space: Some(self.space).filter(|space| *space != [0.6, 0.6]),
            border: self.border,
        }
    }

    fn end_group(&mut self) {
        self.end_row();
        if let Some((first, sides)) = self.group.take()
            && first < self.edges.len()
        {
            if sides & TableStyle::TOP != 0 {
                for edge in &mut self.edges[first] {
                    *edge |= TableStyle::TOP;
                }
            }
            if sides & TableStyle::BOTTOM != 0
                && let Some(last) = self.edges.last_mut()
            {
                for edge in last {
                    *edge |= TableStyle::BOTTOM;
                }
            }
        }
        self.group_place = None;
    }

    fn end_row(&mut self) {
        if let Some(row) = self.row.take().filter(|r| !r.is_empty()) {
            self.rows.push(row);
            self.headers.push(std::mem::take(&mut self.row_headers));
            self.widths.push(std::mem::take(&mut self.row_widths));
            self.spans.push(std::mem::take(&mut self.row_spans));
            self.downs.push(std::mem::take(&mut self.row_downs));
            self.cell_places.push(std::mem::take(&mut self.row_places));
            self.edges.push(std::mem::take(&mut self.row_edges));
        }
        self.row_places.clear();
        self.row_edges.clear();
        self.row_edge = 0;
        self.row_place = None;
        self.row_headers.clear();
        self.row_widths.clear();
        self.row_spans.clear();
        self.row_downs.clear();
    }
}

struct Builder<'a> {
    resolver: &'a Resolver<'a>,
    sheet: Stylesheet,
    style_applies: bool,
    pending_css: Option<Vec<String>>,
    parsed: Option<&'a ParsedSheets>,
    text: Option<&'a ChapterText>,
    pictures_after_text: usize,
    stack: Vec<Frame>,
    ancestry: Ancestry,
    out: Vec<Out>,
    current: Option<BlockBuild>,
    pending_space: Option<(usize, Ink)>,
    frames_made: u64,
    pending_generated: Option<Generated>,
    generated_made: u64,
    rubies: Vec<RubyBuild>,
    empty_markers: Vec<String>,
    empty_margin: f32,
    /// The next block starts a border: the space outside its top line, in ems.
    pending_top: Option<f32>,
    shrinks: u32,
    /// The last block ends a box: its index in `out`, and the part of its `space_after` inside the
    /// box, in ems.
    fixed_after: Option<(usize, f32)>,
    /// The space before the next block, in ems: `pending_before` joins the next margin,
    /// `pending_fixed` does not.
    pending_before: f32,
    pending_fixed: f32,
    pending_breaks: u32,
    breaks_at: usize,
    position: usize,
    /// A `br` right after an `inline-block` ends its line, as in a browser, and is no empty line.
    after_inline_block: bool,
    links: Vec<LinkBuild>,
    first_links: HashMap<String, usize>,
    table: Option<TableBuild>,
    table_depth: usize,
    sheets: HashMap<String, Option<String>>,
    markers: Vec<usize>,
    lists: Vec<usize>,
    deep: Vec<String>,
    chapter_lang: Option<Arc<str>>,
    formulas: Vec<Formula>,
    math: Option<MathBuild>,
    after_display: Option<usize>,
    space_after_picture: bool,
    list_items: Vec<u32>,
    list_counts: Option<Vec<u32>>,
    counts_items: bool,
    notes: u32,
    note_end: Option<usize>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Built {
    pub blocks: Vec<RenderBlock>,
    pub lang: Option<String>,
    pub formulas: Vec<Formula>,
}

fn same_language(a: Option<&str>, b: Option<&str>) -> bool {
    match (a, b) {
        (Some(a), Some(b)) => a.eq_ignore_ascii_case(b),
        (None, None) => true,
        _ => false,
    }
}

fn mirrored(align: TextAlignment) -> TextAlignment {
    match align {
        TextAlignment::Start => TextAlignment::End,
        TextAlignment::End => TextAlignment::Start,
        align => align,
    }
}

fn attribute<'a>(attrs: &'a [(&str, String)], name: &str) -> Option<&'a str> {
    attrs
        .iter()
        .find(|(n, _)| n.eq_ignore_ascii_case(name))
        .map(|(_, v)| v.trim())
        .filter(|v| !v.is_empty())
}

/// An empty `alt` stays: it marks a decoration.
fn alt_of(attrs: &[(&str, String)]) -> Option<String> {
    let alt = attrs.iter().find(|(n, _)| n.eq_ignore_ascii_case("alt"));
    alt.map(|(_, v)| v.trim().to_owned())
}

fn write_start(source: &mut String, name: &str, attrs: &[(&str, String)]) {
    source.push('<');
    source.push_str(name);
    for (key, value) in attrs {
        source.push(' ');
        source.push_str(key);
        source.push_str("=\"");
        escape::write_attr(value, source);
        source.push('"');
    }
    source.push('>');
}

fn tag_defaults(tag: &str) -> Declarations {
    let mut d = Declarations::default();
    let heading = |d: &mut Declarations, scale: f32| {
        d.bold = Some(true);
        d.font_scale = Some(scale);
        d.margin_top = Some(1.1);
        d.margin_bottom = Some(0.6);
        d.text_indent = Some(0.0);
    };
    match tag {
        "h1" => heading(&mut d, 1.6),
        "h2" => heading(&mut d, 1.4),
        "h3" => heading(&mut d, 1.2),
        "h4" => heading(&mut d, 1.1),
        "h5" => heading(&mut d, 1.0),
        "h6" => heading(&mut d, 0.9),
        "p" | "dl" | "pre" | "figure" | "table" | "address" => {
            d.margin_top = Some(0.6);
            d.margin_bottom = Some(0.6);
            if tag == "pre" {
                d.white_space = Some(WhiteSpace::Pre);
            }
            if tag == "figure" {
                d.margin_left = Some(2.5);
                d.margin_right = Some(2.5);
            }
        }
        "blockquote" => {
            d.margin_left = Some(2.0);
            d.margin_right = Some(2.0);
            d.margin_top = Some(0.8);
            d.margin_bottom = Some(0.8);
        }
        "ul" | "ol" => {
            // 40 px, as in a browser: a book's `padding-left` replaces it.
            d.padding_left = Some(2.5);
            d.margin_top = Some(0.6);
            d.margin_bottom = Some(0.6);
        }
        "dd" => d.margin_left = Some(2.0),
        "dt" | "strong" | "b" | "th" => d.bold = Some(true),
        "em" | "i" | "cite" | "var" | "dfn" | "address-em" => d.italic = Some(true),
        "figcaption" | "caption" => {
            d.align = Some(TextAlignment::Center);
            d.font_scale = Some(0.9);
        }
        "center" => d.align = Some(TextAlignment::Center),
        "sup" => {
            d.superscript = Some(true);
            d.font_scale = Some(0.7);
        }
        "sub" => {
            d.subscript = Some(true);
            d.font_scale = Some(0.7);
        }
        "small" => d.font_scale = Some(0.85),
        "big" => d.font_scale = Some(1.15),
        _ => {}
    }
    if tag == "th" {
        d.align = Some(TextAlignment::Center);
    }
    d
}

impl<'a> Builder<'a> {
    fn top(&self) -> &Frame {
        self.stack.last().expect("the root frame stays")
    }

    fn hidden(&self) -> bool {
        self.top().hidden
    }

    fn cell_blocks(&self) -> usize {
        let cell = self.table.as_ref().and_then(|table| table.cell.as_ref());
        cell.map_or(0, Vec::len)
    }

    fn emit(&mut self, out: Out) {
        if !matches!(out, Out::Text(_)) && self.pending_breaks > 0 && self.table.is_none() {
            self.flush();
            let breaks = std::mem::take(&mut self.pending_breaks);
            let ink = self.ink();
            let position = self.position;
            let block = self.start_block();
            block.block.lines_before = breaks;
            block.runs.push(Some(RunBuild {
                text: String::new(),
                start: position,
                chars: 0,
                ink,
                frame: UNKNOWN_FRAME,
                before: None,
                after: None,
                ruby: None,
                picture: None,
            }));
            self.flush();
        }
        if let Some(table) = &mut self.table
            && let Some(cell) = &mut table.cell
        {
            if let Out::Text(block) = out {
                cell.push(block);
            }
            return;
        }
        self.out.push(out);
    }

    fn css_full(&self) -> bool {
        match &self.pending_css {
            Some(pending) => {
                pending.iter().map(String::len).sum::<usize>() >= crate::css::MAX_CSS_BYTES
            }
            None => self.sheet.is_full(),
        }
    }

    fn add_css(&mut self, css: String) {
        match &mut self.pending_css {
            Some(pending) => pending.push(css),
            None => self.sheet.add(&css),
        }
    }

    fn ready_sheet(&mut self) {
        let Some(pending) = self.pending_css.take() else {
            return;
        };
        self.sheet = match self.parsed {
            Some(parsed) => parsed.sheet_of(&pending),
            None => {
                let mut sheet = Stylesheet::default();
                for css in &pending {
                    sheet.add(css);
                }
                sheet
            }
        };
    }

    /// The layout joins the space after a block and the space before the next one to the larger of
    /// the two, which is right for two margins only.
    /// So the space after the last block moves to the next block, where the part inside a box joins
    /// no margin.
    fn split_line_below(&mut self, fixed_start: bool) {
        let record = self.fixed_after.take();
        if self.pending_fixed != 0.0 || self.pending_before != 0.0 {
            return;
        }
        let count = self.out.len();
        let record = record.filter(|(index, _)| index + 1 == count);
        if record.is_none() && !fixed_start {
            return;
        }
        match self.out.last_mut() {
            Some(Out::Text(last)) => {
                let after = std::mem::take(&mut last.block.space_after);
                let inside = record.map_or(0.0, |(_, inside)| inside.clamp(0.0, after));
                self.pending_fixed = inside;
                self.pending_before = after - inside;
            }
            Some(Out::Rule {
                space: Some(space), ..
            }) => {
                self.pending_before = std::mem::take(&mut space[1]);
            }
            Some(Out::Image(image, _)) => {
                self.pending_before = image.space_after.take().unwrap_or(0.0);
            }
            _ => {}
        }
    }

    fn take_before(&mut self) -> f32 {
        std::mem::take(&mut self.pending_fixed) + std::mem::take(&mut self.pending_before)
    }

    fn flush(&mut self) {
        self.pending_space = None;
        if let Some(block) = self.current.take()
            && block.runs.iter().any(|r| r.is_some())
        {
            self.emit(Out::Text(block));
        }
    }

    fn open(&mut self, name: &str, attrs: &[(&str, String)], position: usize, in_head: bool) {
        self.position = position;
        let of_screen = || attribute(attrs, "media").is_none_or(media_holds);
        if name == "style" {
            self.style_applies = of_screen();
        }
        if in_head {
            if name == "link"
                && attribute(attrs, "rel").is_some_and(|r| {
                    let r = r.to_ascii_lowercase();
                    let mut tokens = r.split_ascii_whitespace();
                    tokens.clone().any(|t| t == "stylesheet") && !tokens.any(|t| t == "alternate")
                })
                && of_screen()
                && !self.css_full()
                && let Some(href) = attribute(attrs, "href")
                && !self.sheets.contains_key(href)
            {
                let css = (self.resolver.style_sheet)(href);
                self.sheets.insert(href.to_owned(), css.clone());
                if let Some(css) = css {
                    self.add_css(css);
                }
            }
            return;
        }
        if name != "html" {
            self.ready_sheet();
        }
        self.end_table_parts(name, position);
        if !self.deep.is_empty() || self.stack.len() >= MAX_DEPTH {
            self.deep.push(name.to_owned());
            if !self.hidden() && matches!(name, "img" | "image" | "hr" | "br") {
                self.open_special(name, attrs, position, &Declarations::default());
            }
            return;
        }
        let parent = self.top().clone();
        let in_math = parent.formula.is_some() && self.math.is_some();
        if in_math {
            self.math_source(|source| write_start(source, name, attrs));
            if let Some(math) = &mut self.math {
                math.depth += 1;
                let plain = attribute(attrs, "encoding")
                    .is_some_and(|e| e.eq_ignore_ascii_case("text/plain"));
                if name == "annotation" && plain {
                    math.annotation = Some(String::new());
                }
            }
        }
        let types: Vec<&str> = attribute(attrs, "epub:type")
            .map(|t| t.split_whitespace().collect())
            .unwrap_or_default();
        self.ancestry.keep_siblings(self.sheet.siblings());
        self.ancestry.keep_types(self.sheet.types());
        let sheet = &self.sheet;
        // A style sheet can come after the start of these two.
        let all_attributes = matches!(name, "html" | "body");
        self.ancestry
            .open_with(name, attrs, |n| all_attributes || sheet.tests_attribute(n));
        let Styles {
            element,
            before,
            after,
        } = self.sheet.styles_in(&self.ancestry);
        let mut declarations = tag_defaults(name);
        if matches!(name, "ul" | "ol") && !self.lists.is_empty() {
            declarations.margin_top = None;
            declarations.margin_bottom = None;
        }
        declarations.apply(&element);
        if let Some(style) = attribute(attrs, "style") {
            declarations.apply(&parse_declarations(style));
        }
        declarations.take_origins(&tag_defaults(name));
        if matches!(name, "html" | "body") {
            declarations.font_scale = None;
            declarations.width = None;
            declarations.max_width = None;
            declarations.margin_left = None;
            declarations.margin_right = None;
            declarations.padding_left = None;
            declarations.padding_right = None;
        }
        // A footnote `aside` prints where the chapter has it, also if a style sheet hides it for a
        // popup: the caret, Say All, flat review, and Find of a screen reader reach it.
        let note = !parent.hidden && !parent.note && ryn_formats::footnote_aside(name, attrs);
        let not_displayed = parent.hidden
            || (declarations.hidden == Some(true) && !note)
            || ryn_formats::hidden_by_markup(name, attrs, in_math);
        let hidden = not_displayed
            || ((declarations.offscreen == Some(true) || declarations.invisible == Some(true))
                && !note);
        let in_table_part = self.table_depth > 0 && TABLE_PARTS.contains(&name);
        let table_part = in_table_part && self.table_depth == 1;
        let starts_math = name == "math" && !in_math && !hidden;
        let display_math = starts_math
            && attribute(attrs, "display").is_some_and(|d| d.eq_ignore_ascii_case("block"));
        let keeps_layout = in_table_part
            || display_math
            || in_math
            || matches!(
                name,
                "html"
                    | "body"
                    | "table"
                    | "li"
                    | "ul"
                    | "ol"
                    | "dl"
                    | "img"
                    | "image"
                    | "br"
                    | "hr"
                    | "math"
                    | "svg"
            );
        let block = match declarations.display {
            Some(Display::Block | Display::InlineBlock) if !keeps_layout => true,
            Some(Display::Inline) if !keeps_layout => false,
            _ => BLOCK_TAGS.contains(&name) || in_table_part || display_math,
        };
        let lang = attribute(attrs, "xml:lang")
            .or_else(|| attribute(attrs, "lang"))
            .map(Arc::from)
            .or_else(|| parent.lang.clone());
        if matches!(name, "html" | "body") {
            self.chapter_lang = lang.clone();
        }
        let ink_lang = lang
            .as_ref()
            .filter(|lang| !same_language(Some(lang), self.chapter_lang.as_deref()))
            .cloned();
        let formula = if starts_math {
            let description = ["aria-label", "alttext"]
                .iter()
                .find_map(|key| attribute(attrs, key))
                .map(str::to_owned);
            self.math = Some(MathBuild {
                index: self.formulas.len(),
                depth: 0,
                annotation: None,
            });
            self.formulas.push(Formula {
                start: position as u32,
                end: position as u32,
                mathml: String::new(),
                description,
                block: display_math,
            });
            self.math_source(|source| write_start(source, name, attrs));
            Some(self.formulas.len() as u32 - 1)
        } else {
            parent.formula
        };
        let rtl = match attribute(attrs, "dir")
            .map(str::to_ascii_lowercase)
            .as_deref()
        {
            Some("rtl") => true,
            Some("ltr") => false,
            _ => declarations.rtl.unwrap_or(parent.rtl),
        };
        let of_text = |align: TextAlignment, side: Option<bool>| match side {
            Some(true) if rtl => mirrored(align),
            _ => align,
        };
        let mut frame = Frame {
            name: Arc::from(name),
            block,
            hidden,
            run: parent.run,
            align: declarations
                .align
                .map_or(parent.align, |a| of_text(a, declarations.align_side)),
            align_last: declarations.align_last.map_or(parent.align_last, |a| {
                a.map(|a| of_text(a, declarations.align_last_side))
            }),
            book_align: declarations.align.is_some() || parent.book_align,
            height: declarations.height,
            text_indent: declarations.text_indent.unwrap_or(parent.text_indent),
            margin_left: parent.margin_left,
            margin_bottom: 0.0,
            padding_bottom: 0.0,
            out_at: self.out.len(),
            cell_blocks_at: self.cell_blocks(),
            inline_block: block && declarations.display == Some(Display::InlineBlock),
            role: parent.role,
            scale: parent.scale,
            letter_body: parent.letter_body,
            marker: None,
            link: parent.link,
            list: None,
            white_space: declarations.white_space.unwrap_or(parent.white_space),
            margin_right: parent.margin_right,
            width: parent.width,
            place: parent.place,
            float: None,
            shrink: parent.shrink,
            list_style: declarations.list_style.or(parent.list_style),
            list_inside: declarations.list_inside.unwrap_or(parent.list_inside),
            after: None,
            generated_at: self.generated_made,
            rtl,
            border_left: parent.border_left,
            border_right: parent.border_right,
            border_bottom: false,
            border_at: parent.border_at,
            border_right_at: parent.border_right_at,
            block_at: if block || name == "hr" {
                self.stack.len()
            } else {
                parent.block_at
            },
            lang,
            ink_lang,
            formula,
            ink_id: 0,
            note: parent.note || note,
        };
        if name == "svg" {
            frame.width = declarations
                .width
                .or_else(|| attribute(attrs, "width").and_then(crate::css::width_attribute));
        }
        let run = &mut frame.run;
        if let Some(italic) = declarations.italic {
            run.italic = italic;
        }
        if let Some(bold) = declarations.bold {
            run.bold = bold;
        }
        if let Some(medium) = declarations.medium {
            run.medium = medium;
        }
        if let Some(small_caps) = declarations.small_caps {
            run.small_caps = small_caps;
        }
        if let Some(superscript) = declarations.superscript {
            run.superscript = superscript;
        }
        if let Some(subscript) = declarations.subscript {
            run.subscript = subscript;
        }
        // An element inside a raised run is raised with it, whatever its own `vertical-align`.
        if declarations.drop == Some(true) {
            run.drop = true;
        }
        if let Some(transform) = declarations.transform {
            run.transform = transform;
        }
        if matches!(name, "code" | "kbd" | "samp" | "tt" | "pre") {
            run.monospace = true;
        }
        // As in a browser, an element cannot take back the line of an element around it.
        let bottom_line = !block && declarations.border_bottom == Some(true);
        if bottom_line
            || declarations
                .underline
                .unwrap_or(matches!(name, "u" | "ins"))
        {
            run.underline = true;
        }
        if declarations
            .strikethrough
            .unwrap_or(matches!(name, "s" | "strike" | "del"))
        {
            run.strikethrough = true;
        }
        if declarations.overline == Some(true) {
            run.overline = true;
        }
        if let Some(hyphens) = declarations.hyphens {
            run.no_hyphenation = !hyphens;
        }
        if in_table_part && !table_part {
            declarations.padding_top = None;
        }
        if block {
            let base = if declarations.font_root == Some(true) {
                1.0
            } else {
                frame.scale
            };
            frame.scale = font_scale(base * declarations.font_scale.unwrap_or(1.0));
            declarations.scale_font_lengths(frame.scale);
            declarations.scale_percent_lengths(
                (crate::css::COLUMN_EM
                    - parent.margin_left.max(0.0)
                    - parent.margin_right.max(0.0))
                .max(0.0),
            );
            if let Some(indent) = declarations.text_indent {
                frame.text_indent = if declarations.text_indent_font == Some(false) {
                    (indent / frame.scale).clamp(-crate::css::MAX_EM, crate::css::MAX_EM)
                } else {
                    indent
                };
            }
            if declarations.all_initial == Some(false) {
                let count = self.stack.len();
                let own = |side: fn(&Frame) -> f32| {
                    let parent = self.stack.get(count.wrapping_sub(1)).map_or(0.0, side);
                    let above = self.stack.get(count.wrapping_sub(2)).map_or(0.0, side);
                    Some(parent - above)
                };
                if declarations.margin_left.is_none() {
                    declarations.margin_left = own(|f| f.margin_left);
                }
                if declarations.margin_right.is_none() {
                    declarations.margin_right = own(|f| f.margin_right);
                }
            }
            frame.margin_left +=
                declarations.margin_left.unwrap_or(0.0) + declarations.padding_left.unwrap_or(0.0);
            frame.margin_right += declarations.margin_right.unwrap_or(0.0)
                + declarations.padding_right.unwrap_or(0.0);
            frame.margin_bottom = declarations.margin_bottom.unwrap_or(0.0).max(0.0);
            frame.padding_bottom = declarations.padding_bottom.unwrap_or(0.0).max(0.0);
            frame.float = declarations.float.flatten();
            let width = crate::css::used_width(declarations.width, declarations.max_width)
                .filter(|_| !TABLE_PARTS.contains(&name));
            let shrink = declarations.shrink == Some(true)
                && declarations.width.is_none()
                && (!keeps_layout || matches!(name, "ul" | "ol" | "dl"))
                && !hidden;
            if width.is_some() || shrink {
                frame.width = width.or(frame.width);
                let auto = (
                    declarations.auto_left == Some(true),
                    declarations.auto_right == Some(true),
                );
                frame.place = match auto {
                    (true, true) => BlockPlace::Center,
                    (true, false) => BlockPlace::End,
                    (false, true) => BlockPlace::Start,
                    _ if declarations.display == Some(Display::InlineBlock) => match parent.align {
                        TextAlignment::Center => BlockPlace::Center,
                        TextAlignment::End => BlockPlace::End,
                        _ => BlockPlace::Start,
                    },
                    _ => BlockPlace::Start,
                };
            }
            if shrink {
                self.shrinks += 1;
                frame.shrink = Some(self.shrinks);
            }
            frame.role = match name {
                "h1" | "h2" | "h3" | "h4" | "h5" | "h6" => {
                    BlockRole::Heading(name[1..].parse().unwrap_or(1))
                }
                "li" => BlockRole::ListItem,
                "pre" => BlockRole::Preformatted,
                "figcaption" | "caption" => BlockRole::Caption,
                _ if parent.role == BlockRole::ListItem => BlockRole::ListItem,
                _ => BlockRole::Paragraph,
            };
            if !hidden {
                if self.pending_generated.as_ref().is_some_and(|g| g.ended) {
                    self.show_generated(position);
                }
                self.flush();
                // Again after `flush`: the blocks before the element are not its blocks.
                frame.out_at = self.out.len();
                frame.cell_blocks_at = self.cell_blocks();
                let before = if table_part && matches!(name, "td" | "th") {
                    self.pending_fixed = 0.0;
                    0.0
                } else {
                    let fixed_start = declarations.padding_top.is_some_and(|p| p > 0.0)
                        || shrink
                        || (!keeps_layout
                            && !TABLE_PARTS.contains(&name)
                            && declarations.border_top == Some(true));
                    self.split_line_below(fixed_start);
                    self.pending_before
                };
                let margin = if shrink {
                    let prior = match self.out.last_mut() {
                        Some(Out::Text(last)) => std::mem::take(&mut last.block.space_after),
                        _ => 0.0,
                    };
                    before.max(prior) + declarations.margin_top.unwrap_or(0.0).max(0.0)
                } else {
                    match declarations.margin_top.unwrap_or(0.0) {
                        up if up < 0.0 => before + up,
                        margin => before.max(margin),
                    }
                };
                let outside = self.pending_fixed + margin;
                let side = |s: Option<bool>| s == Some(true);
                let borders = !keeps_layout && !TABLE_PARTS.contains(&name);
                let top_line = borders && side(declarations.border_top);
                match declarations.padding_top.filter(|p| *p > 0.0) {
                    Some(padding) => {
                        self.pending_fixed += margin + padding;
                        self.pending_before = 0.0;
                    }
                    None if top_line || shrink => {
                        self.pending_fixed += margin;
                        self.pending_before = 0.0;
                    }
                    None => self.pending_before = margin,
                }
                if borders {
                    let edge =
                        frame.margin_left - declarations.padding_left.unwrap_or(0.0).max(0.0);
                    if side(declarations.border_left) {
                        frame.border_left = true;
                        frame.border_at = Some(edge);
                    } else if !frame.border_left && (top_line || side(declarations.border_bottom)) {
                        frame.border_at = Some(edge);
                    }
                    if side(declarations.border_right) {
                        frame.border_right = true;
                        // A box of a width has no right edge in the margins of the column: its
                        // right line is beside its text.
                        frame.border_right_at = frame.width.is_none().then(|| {
                            frame.margin_right - declarations.padding_right.unwrap_or(0.0).max(0.0)
                        });
                    }
                    frame.border_bottom = side(declarations.border_bottom);
                    if top_line {
                        self.pending_top.get_or_insert(outside);
                    }
                }
            }
            if note && !hidden {
                self.open_note(&mut frame, attrs, position);
            }
        } else {
            frame.run.scale = match (declarations.font_scale, declarations.font_root) {
                (Some(scale), Some(true)) => font_scale(scale / frame.scale),
                (scale, _) => font_scale(frame.run.scale * scale.unwrap_or(1.0)),
            };
            let room =
                declarations.margin_left.unwrap_or(0.0) + declarations.padding_left.unwrap_or(0.0);
            let halves = (room * 2.0).round().clamp(0.0, 40.0) as usize;
            if halves > 0 && !hidden && !keeps_layout {
                let mut room = "\u{2003}".repeat(halves / 2);
                if halves % 2 == 1 {
                    room.push('\u{2002}');
                }
                self.generate(&room);
            }
        }
        match name {
            "ul" | "ol" => {
                let default = match (name, self.lists.len()) {
                    ("ol", _) => ListStyle::Decimal,
                    (_, 0) => ListStyle::Disc,
                    (_, 1) => ListStyle::Circle,
                    _ => ListStyle::Square,
                };
                let style = declarations
                    .list_style
                    .or_else(|| attribute(attrs, "type").and_then(ListStyle::of_type))
                    .unwrap_or(default);
                frame.list_style = Some(style);
                let reversed = name == "ol"
                    && attrs
                        .iter()
                        .any(|(n, _)| n.eq_ignore_ascii_case("reversed"));
                let start = attribute(attrs, "start").and_then(|s| s.parse().ok());
                self.counts_items |= reversed && start.is_none();
                let count = self
                    .list_counts
                    .as_ref()
                    .and_then(|counts| counts.get(self.list_items.len()))
                    .filter(|_| reversed);
                frame.list = Some(List {
                    ordered: name == "ol",
                    style,
                    next: start.unwrap_or(count.map_or(1, |&count| i64::from(count))),
                    step: if reversed { -1 } else { 1 },
                    id: self.list_items.len() as u32,
                    items: 0,
                });
                self.list_items.push(0);
            }
            "li" if not_displayed || declarations.list_item == Some(false) => {}
            "li" => {
                let own = declarations
                    .list_style
                    .or_else(|| attribute(attrs, "type").and_then(ListStyle::of_type));
                if let Some(&at) = self.lists.last()
                    && let Some(list) = self.stack[at].list.as_mut()
                {
                    if let Some(value) = attribute(attrs, "value").and_then(|v| v.parse().ok()) {
                        list.next = value;
                    }
                    let style = own.or(parent.list_style).unwrap_or(list.style);
                    frame.marker = style.marker(list.next);
                    list.next = list.next.saturating_add(list.step);
                    list.items = list.items.saturating_add(1);
                    if let Some(count) = self.list_items.get_mut(list.id as usize) {
                        *count = list.items;
                    }
                } else {
                    frame.marker = own.unwrap_or(ListStyle::Disc).marker(1);
                }
                if frame.list_inside
                    && !hidden
                    && let Some(marker) = frame.marker.take()
                {
                    self.generate(&format!("{marker} "));
                }
            }
            "a" => {
                if let Some(href) = attribute(attrs, "href")
                    && let Some(target) = (self.resolver.link)(href)
                {
                    let role = attribute(attrs, "role").unwrap_or_default();
                    if let Some((_, fragment)) = href.rsplit_once('#') {
                        self.first_links
                            .entry(ryn_parse::percent::decode(fragment))
                            .or_insert(self.links.len());
                    }
                    self.links.push(LinkBuild {
                        target,
                        href: href.to_owned(),
                        id: attribute(attrs, "id")
                            .or_else(|| attribute(attrs, "name"))
                            .map(str::to_owned),
                        noteref: types.contains(&"noteref") || role == "doc-noteref",
                        backlink: types.contains(&"backlink") || role == "doc-backlink",
                        text: String::new(),
                    });
                    frame.link = Some(self.links.len() - 1);
                }
            }
            _ => {}
        }
        if !hidden {
            self.open_special(name, attrs, position, &declarations);
            self.open_generated(block, before, after, &mut frame, position);
            self.open_table_part(name, attrs, &declarations, &mut frame);
        }
        let at = self.stack.len();
        if frame.marker.is_some() {
            self.markers.push(at);
        }
        if frame.list.is_some() {
            self.lists.push(at);
        }
        let scale = frame.scale * frame.run.scale;
        if let Some((space, font)) = declarations.letter_space {
            frame.letter_body = if font { space * scale } else { space };
        }
        frame.run.letter_space = (frame.letter_body / scale * 100.0)
            .round()
            .clamp(0.0, f32::from(MAX_LETTER_SPACE)) as u8;
        if !self.hidden() {
            if name == "ruby" && !frame.hidden {
                self.rubies.push(RubyBuild {
                    at,
                    start: position,
                    base: position,
                    reading: None,
                    rb: false,
                });
            } else if let Some(ruby) = self.rubies.last_mut()
                && ruby.reading.is_none()
            {
                let in_rtc = self
                    .stack
                    .last()
                    .is_some_and(|parent| &*parent.name == "rtc");
                if name == "rt" && !in_rtc {
                    ruby.reading = Some((at, String::new()));
                }
                ruby.rb |= name == "rb";
            }
        }
        self.frames_made += 1;
        frame.ink_id = self.frames_made;
        self.stack.push(frame);
    }

    /// The walk gives no end for a table part without its end tag until an element around it ends.
    fn end_table_parts(&mut self, next: &str, position: usize) {
        let ended: &[&str] = match next {
            "td" | "th" => &["td", "th"],
            "tr" => &["td", "th", "tr"],
            "thead" | "tbody" | "tfoot" => &["td", "th", "tr", "thead", "tbody", "tfoot"],
            _ => return,
        };
        if !self.deep.is_empty() {
            return;
        }
        let Some(table) = self.stack.iter().rposition(|f| &*f.name == "table") else {
            return;
        };
        let Some(first) = self.stack[table..]
            .iter()
            .position(|f| ended.contains(&&*f.name))
        else {
            return;
        };
        while self.stack.len() > table + first {
            let name = self.top().name.clone();
            self.close(&name, position);
        }
    }

    /// A note stays at its place in the markup, because the pages, Find, and the selection need the
    /// canonical offsets in order.
    fn open_note(&mut self, frame: &mut Frame, attrs: &[(&str, String)], position: usize) {
        self.notes = self.notes.saturating_add(1);
        if self.table.is_none() && !self.out.is_empty() && self.note_end != Some(self.out.len()) {
            self.out.push(Out::Rule {
                offset: position as u32,
                width: None,
                space: None,
                before_notes: true,
            });
        }
        frame.scale = font_scale(frame.scale * NOTE_SCALE);
        frame.align = TextAlignment::Start;
        frame.align_last = None;
        frame.text_indent = 0.0;
        frame.margin_left += NOTE_LABEL_ROOM;
        let id = attribute(attrs, "id");
        let label = id
            .and_then(|id| {
                #[cfg(test)]
                LABEL_LOOKS.set(LABEL_LOOKS.get() + 1);
                self.links.get(*self.first_links.get(id)?)
            })
            .map(|link| link.text.trim().to_owned())
            .filter(|text| !text.is_empty() && text.chars().count() <= MAX_NOTE_LABEL_CHARS)
            .unwrap_or_else(|| self.notes.to_string());
        frame.marker = Some(label);
    }

    fn open_generated(
        &mut self,
        block: bool,
        before: Option<Declarations>,
        after: Option<Declarations>,
        frame: &mut Frame,
        position: usize,
    ) {
        let shown = |d: &Declarations| d.hidden != Some(true) && d.content.is_some();
        if let Some(before) = before.filter(shown) {
            let rule = before.display == Some(Display::Block)
                && (before.border_top == Some(true) || before.border_bottom == Some(true));
            if rule && block {
                self.flush();
                let element = self.take_before();
                let space = match rule_space(&before) {
                    Some([top, bottom]) => {
                        Some([element + top.unwrap_or(0.0), bottom.unwrap_or(0.0)])
                    }
                    None if element > 0.0 => Some([element.max(0.8), 0.8]),
                    None => None,
                };
                self.emit(Out::Rule {
                    offset: position as u32,
                    width: crate::css::used_width(before.width, before.max_width),
                    space,
                    before_notes: false,
                });
            } else if let Some(text) = before.content.filter(|t| !t.is_empty()) {
                self.generate(&text);
            }
        }
        frame.after = after
            .filter(shown)
            .and_then(|after| after.content)
            .filter(|t| !t.is_empty());
    }

    fn generate(&mut self, text: &str) {
        self.pending_generated
            .get_or_insert_with(Generated::default)
            .text
            .push_str(text);
        self.generated_made += 1;
    }

    fn show_generated(&mut self, position: usize) {
        let Some(mut text) = self
            .pending_generated
            .take()
            .map(|generated| generated.text)
            .filter(|text| !text.trim().is_empty())
        else {
            return;
        };
        if self.pending_space.take().is_some() {
            text.insert(0, ' ');
        }
        let ink = self.ink();
        self.start_line().runs.push(Some(RunBuild {
            text: String::new(),
            start: position,
            chars: 0,
            ink,
            frame: UNKNOWN_FRAME,
            before: Some(text),
            after: None,
            ruby: None,
            picture: None,
        }));
    }

    /// The element that ends must still be on top of the stack.
    fn end_generated(&mut self, position: usize) {
        let frame = self.top();
        if frame.hidden || self.generated_made == frame.generated_at {
            return;
        }
        match &*frame.name {
            "table" | "thead" | "tbody" | "tr" => self.pending_generated = None,
            "hr" => {
                let below = std::mem::take(&mut self.pending_before);
                self.show_generated(position);
                match &mut self.current {
                    Some(line) => line.block.space_after = below,
                    None => self.pending_before = below,
                }
            }
            _ if frame.block => self.show_generated(position),
            _ => {
                if let Some(generated) = &mut self.pending_generated {
                    generated.ended = true;
                }
            }
        }
    }

    fn open_table_part(
        &mut self,
        name: &str,
        attrs: &[(&str, String)],
        style: &Declarations,
        frame: &mut Frame,
    ) {
        if self.table_depth != 1 {
            return;
        }
        let before = (name == "table").then(|| self.take_before());
        let Some(table) = &mut self.table else {
            return;
        };
        if let Some(before) = before {
            table.space[0] = before;
        }
        let sides = [
            (style.border_top, TableStyle::TOP),
            (style.border_right, TableStyle::RIGHT),
            (style.border_bottom, TableStyle::BOTTOM),
            (style.border_left, TableStyle::LEFT),
        ]
        .into_iter()
        .filter(|(shows, _)| *shows == Some(true))
        .fold(0, |sides, (_, side)| sides | side);
        let across = if table.collapse {
            sides & (TableStyle::TOP | TableStyle::BOTTOM)
        } else {
            0
        };
        let span = |name: &str| {
            attribute(attrs, name)
                .and_then(|v| v.parse::<u32>().ok())
                .unwrap_or(1)
                .clamp(1, MAX_SPAN)
        };
        let width = style
            .width
            .or_else(|| attribute(attrs, "width").and_then(crate::css::width_attribute));
        match name {
            "table" => {
                table.collapse = style.collapse == Some(true);
                let bordered =
                    attribute(attrs, "border").is_some_and(|b| !matches!(b.trim(), "0" | "0px"));
                table.frame = sides | if bordered { TableStyle::ALL } else { 0 };
                table.cell_sides = match attribute(attrs, "rules").map(|r| r.to_ascii_lowercase()) {
                    Some(rules) => match rules.trim() {
                        "all" => TableStyle::ALL,
                        "rows" => TableStyle::TOP | TableStyle::BOTTOM,
                        "cols" => TableStyle::LEFT | TableStyle::RIGHT,
                        _ => 0,
                    },
                    None if bordered => TableStyle::ALL,
                    None => 0,
                };
                table.width = crate::css::used_width(width, style.max_width);
                table.place = match (
                    style.auto_left == Some(true),
                    style.auto_right == Some(true),
                ) {
                    (true, true) => BlockPlace::Center,
                    (true, false) => BlockPlace::End,
                    _ => BlockPlace::Start,
                };
                frame.width = None;
                frame.place = BlockPlace::Start;
                let margins = [frame.margin_left.max(0.0), frame.margin_right.max(0.0)];
                table.margins = Some(margins).filter(|m| *m != [0.0, 0.0]);
                frame.margin_left = 0.0;
                frame.margin_right = 0.0;
                let top = self.pending_top.take();
                table.border = BlockBorder {
                    top: top.is_some(),
                    bottom: false,
                    left: frame.border_left,
                    right: frame.border_right,
                    left_at: frame.border_at.filter(|_| frame.border_left),
                    right_at: frame.border_right_at.filter(|_| frame.border_right),
                    pad_top: top.map_or(0.0, |outside| (table.space[0] - outside).max(0.0)),
                    pad_bottom: 0.0,
                };
                frame.border_left = false;
                frame.border_right = false;
            }
            "tr" => {
                table.row_edge = across;
                table.row_place = style.cell_place;
            }
            "thead" | "tbody" | "tfoot" => {
                table.end_group();
                table.group = Some((table.rows.len(), across));
                // The style of a browser centres the rows of a row group (`tbody { vertical-align:
                // middle }`).
                table.group_place = Some(style.cell_place.unwrap_or(CellPlace::Middle));
            }
            "td" | "th" => {
                table.cell_edge = sides | table.cell_sides | table.row_edge;
                table.padded |= [
                    style.padding_top,
                    style.padding_right,
                    style.padding_bottom,
                    style.padding_left,
                ]
                .iter()
                .any(Option::is_some);
                table.cell_width = width;
                table.cell_span = span("colspan");
                table.cell_down = span("rowspan");
                table.cell_place = style
                    .cell_place
                    .or(table.row_place)
                    .or(table.group_place)
                    .unwrap_or_default();
            }
            "col" => {
                let count = span("span") as usize;
                if table.cols.len() + count <= MAX_SPAN as usize {
                    table.cols.extend(std::iter::repeat_n(width, count));
                }
            }
            _ => {}
        }
    }

    fn image_style(&self, attrs: &[(&str, String)], style: &Declarations) -> ImageBlock {
        let pixels = |name: &str| {
            attribute(attrs, name)
                .and_then(|v| v.trim_end_matches("px").parse::<f32>().ok())
                .filter(|px| *px > 0.0 && px.is_finite())
                .map(|px| Length::Em(px / 16.0))
        };
        let block = self
            .stack
            .get(self.top().block_at)
            .unwrap_or_else(|| self.top());
        // An `image` of an `svg` of a width (a cover of Project Gutenberg, `width="100%"`) takes
        // that width, not the units of its own `width`.
        let svg_width = (&*self.top().name == "svg")
            .then_some(self.top().width)
            .flatten();
        let own = style.width.or(svg_width).or_else(|| pixels("width"));
        let width = match (own, block.width) {
            (Some(Length::Percent(part)), Some(Length::Percent(whole))) => {
                Some(Length::Percent(part * whole / 100.0))
            }
            (Some(Length::Percent(part)), Some(Length::Em(whole))) => {
                Some(Length::Em(part * whole / 100.0))
            }
            (width, _) => width,
        };
        ImageBlock {
            css_width: width,
            css_height: match (style.height, self.top().height) {
                (Some(Length::Percent(part)), Some(Length::Em(whole))) => {
                    Some(Length::Em(part * whole / 100.0))
                }
                (height, _) => height,
            }
            .or_else(|| svg_width.is_none().then(|| pixels("height")).flatten()),
            max_width: match (style.max_width, block.width) {
                (Some(Length::Percent(part)), Some(Length::Percent(whole))) => {
                    Some(Length::Percent(part * whole / 100.0))
                }
                (Some(Length::Percent(part)), Some(Length::Em(whole))) => {
                    Some(Length::Em(part * whole / 100.0))
                }
                (max_width, _) => max_width,
            },
            place: style.float.flatten().or(block.float).or_else(|| {
                let inline = !matches!(style.display, Some(Display::Block));
                (inline && block.book_align).then_some(match (block.align, block.rtl) {
                    (TextAlignment::Center, _) => BlockPlace::Center,
                    (TextAlignment::End, false)
                    | (TextAlignment::Start | TextAlignment::Justify, true) => BlockPlace::End,
                    _ => BlockPlace::Start,
                })
            }),
            ..ImageBlock::default()
        }
    }

    /// `None`: the picture is a block of its own.
    fn inline_picture(
        &self,
        info: &ImageInfo,
        attrs: &[(&str, String)],
        style: &Declarations,
    ) -> Option<InlinePicture> {
        let after_text = self.current.as_ref().is_some_and(|block| {
            let mut runs = block.runs.iter().flatten();
            runs.any(|run| run.chars > 0)
        });
        let in_line = after_text
            && style.float.flatten().is_none()
            && !matches!(style.display, Some(Display::Block | Display::None));
        if !in_line {
            return None;
        }
        let top = self.top();
        let block = self.stack.get(top.block_at).unwrap_or(top);
        let px = 1.0 / (16.0 * block.scale * font_scale(top.run.scale));
        let size = |length: Option<Length>, name: &str| match length {
            Some(Length::Em(em)) => Some(em),
            Some(Length::Percent(_)) => None,
            None => attribute(attrs, name)
                .and_then(|v| v.trim_end_matches("px").parse::<f32>().ok())
                .map(|v| v * px),
        };
        let own = match (info.width, info.height) {
            (Some(w), Some(h)) if w > 0 && h > 0 => Some((w as f32, h as f32)),
            _ => None,
        };
        let (mut width, mut height) =
            match (size(style.width, "width"), size(style.height, "height")) {
                (Some(width), Some(height)) => (width, height),
                (Some(width), None) => own.map(|(w, h)| (width, width * h / w))?,
                (None, Some(height)) => own.map(|(w, h)| (height * w / h, height))?,
                (None, None) if matches!(style.width, Some(Length::Percent(_))) => return None,
                (None, None) => own.map(|(w, h)| (w * px, h * px))?,
            };
        if let Some(Length::Em(most)) = style.max_width
            && width > most
        {
            height *= most / width;
            width = most;
        }
        if !(width > 0.0 && width.is_finite() && height > 0.0 && height <= MAX_INLINE_PICTURE) {
            return None;
        }
        let raise = match style.line_place {
            Some(LinePlace::Raised(em)) => em,
            Some(LinePlace::Top) => 0.8 - height,
            Some(LinePlace::Middle) => 0.25 - height / 2.0,
            Some(LinePlace::Bottom) => -0.2,
            None => match (top.run.superscript, top.run.subscript) {
                (true, _) => 0.4,
                (_, true) => -0.2,
                _ => 0.0,
            },
        };
        Some(InlinePicture {
            path: info.path.clone(),
            width,
            height,
            raise: raise.clamp(-MAX_INLINE_PICTURE, MAX_INLINE_PICTURE),
            alt: alt_of(attrs),
            space_after: false,
        })
    }

    fn push_picture(&mut self, picture: InlinePicture, position: usize) {
        if let Some((space, ink)) = self.pending_space.take() {
            self.push_char(' ', space, ink, None);
        }
        let ink = self.ink();
        let start = self.text_end().map_or(position, |end| end.max(position));
        self.start_line().runs.push(Some(RunBuild {
            text: String::new(),
            start,
            chars: 0,
            ink,
            frame: UNKNOWN_FRAME,
            before: None,
            after: None,
            ruby: None,
            picture: Some(Box::new(picture)),
        }));
    }

    /// A picture whose file is missing takes its offset too: the places of the others stay if it
    /// shows later.
    fn next_picture_offset(&mut self, position: usize) -> usize {
        let Some(text) = self.text.filter(|text| position >= text.len()) else {
            return position;
        };
        self.pictures_after_text += 1;
        text.offset_after_text() + self.pictures_after_text - 1
    }

    /// An empty line after a picture has the offset of the next picture, or of the end. At the end
    /// of the text, its place would be before the picture.
    fn empty_line_offset(&self, position: usize) -> usize {
        match self.text {
            Some(text) if self.pictures_after_text > 0 => {
                text.offset_after_text() + self.pictures_after_text
            }
            _ => position,
        }
    }

    fn open_special(
        &mut self,
        name: &str,
        attrs: &[(&str, String)],
        position: usize,
        style: &Declarations,
    ) {
        match name {
            "img" | "image" => {
                let offset = self.next_picture_offset(position);
                let src = attribute(attrs, "src")
                    .or_else(|| attribute(attrs, "xlink:href"))
                    .or_else(|| attribute(attrs, "href"));
                if let Some(info) = src.and_then(|s| (self.resolver.image)(s)) {
                    if name == "img"
                        && let Some(picture) = self.inline_picture(&info, attrs, style)
                    {
                        self.show_generated(position);
                        self.push_picture(picture, position);
                        return;
                    }
                    let sized = self.image_style(attrs, style);
                    self.show_generated(position);
                    if self
                        .current
                        .as_ref()
                        .is_some_and(|b| b.runs.iter().any(|r| r.is_some()))
                    {
                        self.after_display = Some(self.top().block_at);
                    }
                    let after_text = (self.after_display == Some(self.top().block_at))
                        .then_some(PictureEnd::Nothing);
                    self.space_after_picture = false;
                    self.flush();
                    let around = self
                        .stack
                        .get(self.top().block_at)
                        .unwrap_or_else(|| self.top());
                    let margins = Some([around.margin_left.max(0.0), around.margin_right.max(0.0)])
                        .filter(|m| *m != [0.0, 0.0]);
                    let before = self.take_before()
                        + style.margin_top.unwrap_or(0.0).max(0.0)
                        + style.padding_top.unwrap_or(0.0).max(0.0);
                    let link = self.top().link;
                    let image = ImageBlock {
                        path: info.path,
                        width: info.width,
                        height: info.height,
                        alt: alt_of(attrs),
                        offset: offset as u32,
                        after_text,
                        space_before: Some(before).filter(|b| *b > 0.0),
                        space_after: Some(
                            style.margin_bottom.unwrap_or(0.0).max(0.0)
                                + style.padding_bottom.unwrap_or(0.0).max(0.0),
                        )
                        .filter(|a| *a > 0.0),
                        margins,
                        ..sized
                    };
                    self.emit(Out::Image(image, link));
                }
            }
            "hr" => {
                self.show_generated(position);
                self.flush();
                // In a browser, an `hr` that shows no line keeps its margins, and they do not join
                // each other.
                let borders = [
                    style.border_top,
                    style.border_right,
                    style.border_bottom,
                    style.border_left,
                ];
                let unstyled = borders.iter().all(|side| *side == Some(false))
                    && style.background != Some(true);
                if style.width_zero == Some(true) || unstyled {
                    let [top, bottom] = rule_space(style).unwrap_or([None, None]);
                    self.pending_fixed += self.pending_before.max(top.unwrap_or(0.5));
                    self.pending_before = bottom.unwrap_or(0.5);
                    return;
                }
                let around = self.take_before();
                let space = match rule_space(style) {
                    Some([top, bottom]) => {
                        Some([around.max(top.unwrap_or(0.8)), bottom.unwrap_or(0.8)])
                    }
                    None if around > 0.0 => Some([around.max(0.8), 0.8]),
                    None => None,
                };
                self.emit(Out::Rule {
                    offset: position as u32,
                    width: crate::css::used_width(style.width, style.max_width),
                    space,
                    before_notes: false,
                });
            }
            "br" => {
                self.show_generated(position);
                self.pending_space = None;
                if std::mem::take(&mut self.after_inline_block) && self.current.is_none() {
                    return;
                }
                match &mut self.current {
                    Some(block) if block.runs.iter().any(|r| r.is_some()) => {
                        block.runs.push(None);
                    }
                    _ => {
                        self.space_after_picture = true;
                        self.pending_breaks = (self.pending_breaks + 1).min(MAX_EMPTY_LINES);
                        let block = self.top().block_at;
                        let after_block = self
                            .stack
                            .get(block)
                            .is_some_and(|frame| frame.out_at < self.out.len());
                        self.breaks_at = if after_block { usize::MAX } else { block };
                    }
                }
            }
            "table" => {
                self.pending_breaks = 0;
                self.table_depth += 1;
                if self.table_depth == 1 {
                    self.table = Some(TableBuild::default());
                }
            }
            "tr" if self.table_depth == 1 => {
                if let Some(table) = &mut self.table {
                    table.end_row();
                    table.row = Some(Vec::new());
                }
            }
            "td" | "th" if self.table_depth == 1 => {
                self.pending_breaks = 0;
                if let Some(table) = &mut self.table {
                    table.cell = Some(Vec::new());
                    table.cell_header = name == "th";
                }
            }
            _ => {}
        }
    }

    /// In a browser, a table of a width in percent fills the `max-width` of the box around it (an
    /// epigraph of Standard Ebooks).
    fn fill_box_of_table(
        &mut self,
        out_at: usize,
        shrink: Option<u32>,
        width: Option<Length>,
        place: BlockPlace,
    ) {
        let blocks = self.out.get_mut(out_at..).unwrap_or_default();
        if !blocks.iter().any(|out| matches!(out, Out::Table(..))) {
            return;
        }
        for out in blocks {
            match out {
                Out::Text(text) if text.block.shrink == shrink => text.block.shrink = None,
                Out::Table(_, _, style) => {
                    style.width = match (style.width, width) {
                        (Some(Length::Percent(part)), Some(Length::Percent(whole))) => {
                            Some(Length::Percent(part * whole / 100.0))
                        }
                        (Some(Length::Percent(part)), Some(Length::Em(whole))) => {
                            Some(Length::Em(part * whole / 100.0))
                        }
                        (width, _) => width,
                    };
                    style.place = place;
                }
                _ => {}
            }
        }
    }

    fn close(&mut self, name: &str, position: usize) {
        if self.stack.len() <= 1 {
            return;
        }
        self.end_generated(position);
        let frame = self
            .stack
            .pop()
            .expect("`close` returned above for a stack of one frame");
        self.ancestry.close();
        if frame.formula.is_some() {
            self.close_math(name, position);
        }
        let at = self.stack.len();
        if self.after_display == Some(at) {
            self.after_display = None;
        }
        if self.markers.last() == Some(&at) {
            self.markers.pop();
        }
        if self.lists.last() == Some(&at) {
            self.lists.pop();
        }
        self.close_ruby(at);
        // A hidden element did not start a table (`open_special`), so its end does not end one.
        if frame.hidden {
            return;
        }
        if let Some(text) = frame.after {
            let waits =
                self.pending_generated.is_some() && self.generated_made > frame.generated_at;
            let last = self.current.as_mut().and_then(|b| b.runs.last_mut());
            match last {
                _ if waits => self.generate(&text),
                Some(Some(run)) => run.after.get_or_insert_with(String::new).push_str(&text),
                Some(None) => {
                    self.generate(&text);
                    self.show_generated(position);
                }
                None => {}
            }
        }
        if name == "hr" {
            self.flush();
        }
        if frame.block {
            self.flush();
            self.after_inline_block = frame.inline_block;
            let only_lines = self.pending_breaks > 0 && self.breaks_at == at;
            if only_lines {
                self.breaks_at = usize::MAX;
                self.pending_fixed += std::mem::take(&mut self.pending_before);
                self.pending_before = frame.margin_bottom;
            }
            let own_box = frame.shrink.is_some() && frame.shrink != self.top().shrink;
            let in_cell = self
                .table
                .as_mut()
                .filter(|_| self.table_depth == 1)
                .and_then(|table| table.cell.as_mut())
                .and_then(|cell| cell.last_mut())
                .map(|last| &mut last.block);
            let in_table = self.table_depth > 0;
            let in_out = in_cell.is_none() && !in_table;
            let out_index = self.out.len().checked_sub(1);
            let mut fixed = None;
            let last = match in_cell {
                Some(block) => Some(block),
                None if in_table => None,
                None => match self.out.last_mut() {
                    Some(Out::Text(last)) => Some(&mut last.block),
                    _ => None,
                },
            };
            let mut carry = None;
            if let Some(last) = last.filter(|_| !only_lines) {
                let inside = last.space_after + frame.padding_bottom;
                if own_box && !frame.border_bottom {
                    carry = Some(inside + frame.margin_bottom);
                }
                last.space_after = if carry.is_some() {
                    0.0
                } else if frame.padding_bottom > 0.0 || frame.border_bottom {
                    fixed = Some(inside);
                    inside + frame.margin_bottom
                } else {
                    last.space_after.max(frame.margin_bottom)
                };
                if frame.border_bottom && !last.border.bottom {
                    last.border.bottom = true;
                    last.border.pad_bottom = inside;
                    last.border.left_at = last.border.left_at.or(frame.border_at);
                }
            }
            if let Some(inside) = fixed
                && in_out
            {
                self.fixed_after = out_index.map(|index| (index, inside));
            }
            if frame.border_bottom
                && !in_table
                && !only_lines
                && frame.out_at < self.out.len()
                && let Some(Out::Table(_, _, style)) = self.out.last_mut()
                && !style.border.bottom
            {
                let [above, below] = style.space.unwrap_or([0.6, 0.6]);
                let inside = below + frame.padding_bottom;
                style.border.bottom = true;
                style.border.pad_bottom = inside;
                style.space = Some([above, inside + frame.margin_bottom]);
            }
            if let Some(space) = carry {
                self.pending_fixed += space;
                self.pending_before = 0.0;
            }
            if own_box {
                self.fill_box_of_table(frame.out_at, frame.shrink, frame.width, frame.place);
            }
            if frame.margin_bottom > 0.0
                && self.table.is_none()
                && frame.out_at < self.out.len()
                && let Some(Out::Rule { space, .. }) = self.out.last_mut()
            {
                let [top, bottom] = space.unwrap_or([0.8, 0.8]);
                *space = Some([top, bottom.max(frame.margin_bottom)]);
            }
            if self.table.is_none()
                && !only_lines
                && frame.out_at < self.out.len()
                && let Some(Out::Image(image, _)) = self.out.last_mut()
            {
                let inside = image.space_after.unwrap_or(0.0);
                let after = if frame.padding_bottom > 0.0 {
                    inside + frame.padding_bottom + frame.margin_bottom
                } else {
                    inside.max(frame.margin_bottom)
                };
                image.space_after = Some(after).filter(|a| *a > 0.0);
            }
        }
        if let Some(marker) = &frame.marker
            && frame.out_at == self.out.len()
            && self.current.is_none()
        {
            if self.empty_markers.is_empty() {
                self.empty_margin = frame.margin_left;
            }
            self.empty_markers.insert(0, marker.clone());
            let waits = self
                .markers
                .last()
                .and_then(|&at| self.stack.get(at))
                .is_some_and(|item| item.marker.is_some());
            if !waits {
                let ink = self.ink();
                let margin = self.empty_margin;
                let block = self.start_block();
                block.block.margin_left = block.block.margin_left.max(margin);
                block.runs.push(Some(RunBuild {
                    text: String::new(),
                    start: position,
                    chars: 0,
                    ink,
                    frame: UNKNOWN_FRAME,
                    before: None,
                    after: None,
                    ruby: None,
                    picture: None,
                }));
                self.flush();
            }
        }
        if frame.note && !self.stack.last().is_some_and(|parent| parent.note) {
            self.note_end = Some(self.out.len());
        }
        match name {
            "td" | "th" if self.table_depth == 1 => {
                self.pending_breaks = 0;
                if let Some(table) = &mut self.table
                    && let Some(cell) = table.cell.take()
                {
                    table.row.get_or_insert_with(Vec::new).push(cell);
                    table
                        .row_headers
                        .push(std::mem::take(&mut table.cell_header));
                    table.row_widths.push(table.cell_width.take());
                    table
                        .row_spans
                        .push(std::mem::replace(&mut table.cell_span, 1).max(1));
                    table
                        .row_downs
                        .push(std::mem::replace(&mut table.cell_down, 1).max(1));
                    table.row_places.push(std::mem::take(&mut table.cell_place));
                    table.row_edges.push(std::mem::take(&mut table.cell_edge));
                }
            }
            "tr" if self.table_depth == 1 => {
                if let Some(table) = &mut self.table {
                    table.end_row();
                }
            }
            "thead" | "tbody" | "tfoot" if self.table_depth == 1 => {
                if let Some(table) = &mut self.table {
                    table.end_group();
                }
            }
            "table" => {
                self.pending_breaks = 0;
                self.table_depth = self.table_depth.saturating_sub(1);
                if self.table_depth == 0
                    && let Some(mut table) = self.table.take()
                {
                    table.end_row();
                    table.space[1] = frame.margin_bottom + frame.padding_bottom;
                    if !table.rows.is_empty() {
                        let style = table.style();
                        let headers = if table.headers.iter().flatten().any(|h| *h) {
                            table.headers
                        } else {
                            Vec::new()
                        };
                        self.out.push(Out::Table(table.rows, headers, style));
                    }
                }
            }
            _ => {}
        }
    }

    fn start_block(&mut self) -> &mut BlockBuild {
        if self.current.is_none() {
            let block_frame = self
                .stack
                .get(self.top().block_at)
                .unwrap_or_else(|| self.top())
                .clone();
            let (marker, marker_indent) = match self.markers.pop() {
                Some(at) => match self.stack.get_mut(at) {
                    Some(item) => (
                        item.marker.take(),
                        Some(item.margin_left).filter(|m| *m < block_frame.margin_left),
                    ),
                    None => (None, None),
                },
                None => (None, None),
            };
            let mut marker = marker;
            if marker.is_some() {
                while let Some(&outer) = self.markers.last()
                    && let Some(text) = self.stack.get_mut(outer).and_then(|o| o.marker.take())
                {
                    self.markers.pop();
                    marker = marker.map(|inner| format!("{text} {inner}"));
                }
            }
            if !self.empty_markers.is_empty() {
                let empty = std::mem::take(&mut self.empty_markers).join(" ");
                marker = Some(match marker {
                    Some(marker) => format!("{marker} {empty}"),
                    None => empty,
                });
            }
            let before = self.take_before();
            let lists = self
                .lists
                .iter()
                .filter_map(|&at| self.stack.get(at)?.list.as_ref())
                .filter(|list| list.items > 0)
                .take(MAX_LIST_PLACES)
                .map(|list| ListPlace {
                    list: list.id,
                    item: list.items,
                    // `finish` sets the count: it is known when the chapter ends.
                    items: 0,
                    ordered: list.ordered,
                })
                .collect();
            let after_display = self.after_display.take() == Some(self.top().block_at);
            if after_display
                && self.table.is_none()
                && let Some(Out::Image(image, _)) = self.out.last_mut()
                && image.after_text.is_some()
            {
                image.after_text = Some(match self.space_after_picture {
                    true => PictureEnd::Space,
                    false => PictureEnd::Letter,
                });
            }
            let goes_on = after_display
                || block_frame.out_at < self.out.len()
                || block_frame.cell_blocks_at < self.cell_blocks();
            let note = block_frame.note;
            self.current = Some(BlockBuild {
                block: TextBlock {
                    lines_before: 0,
                    role: block_frame.role,
                    align: match (note, block_frame.rtl, block_frame.align) {
                        (true, _, _) => TextAlignment::Start,
                        (false, true, align) => mirrored(align),
                        (false, false, align) => align,
                    },
                    align_last: match (note, block_frame.rtl, block_frame.align_last) {
                        (true, _, _) => None,
                        (false, true, align) => align.map(mirrored),
                        (false, false, align) => align,
                    },
                    text_indent: if goes_on || note {
                        0.0
                    } else {
                        block_frame.text_indent
                    },
                    margin_left: block_frame.margin_left,
                    space_before: before,
                    space_after: 0.0,
                    scale: block_frame.scale,
                    marker,
                    marker_indent,
                    inlines: Vec::new(),
                    lists,
                    margin_right: block_frame.margin_right,
                    width: block_frame.width,
                    place: block_frame.place,
                    border: BlockBorder {
                        top: self.pending_top.is_some(),
                        bottom: false,
                        left: block_frame.border_left,
                        right: block_frame.border_right,
                        left_at: block_frame
                            .border_at
                            .filter(|_| block_frame.border_left || self.pending_top.is_some()),
                        right_at: block_frame
                            .border_right_at
                            .filter(|_| block_frame.border_right),
                        pad_top: self
                            .pending_top
                            .take()
                            .map_or(0.0, |outside| (before - outside).max(0.0)),
                        pad_bottom: 0.0,
                    },
                    float: block_frame.float,
                    shrink: block_frame.shrink,
                },
                runs: Vec::new(),
                last_reading: None,
            });
        }
        self.current
            .as_mut()
            .expect("the branch above fills `current`")
    }

    fn start_line(&mut self) -> &mut BlockBuild {
        let breaks = std::mem::take(&mut self.pending_breaks);
        let inside = breaks > 0 && self.top().block_at == self.breaks_at;
        let block = self.start_block();
        if inside {
            block
                .runs
                .extend(std::iter::repeat_n(None, breaks as usize));
        } else if breaks > 0 {
            block.block.lines_before = (block.block.lines_before + breaks).min(MAX_EMPTY_LINES);
        }
        block
    }

    fn ink(&self) -> Ink {
        let top = self.top();
        Ink {
            style: top.run,
            link: top.link,
            lang: top.ink_lang.clone(),
            formula: top.formula,
        }
    }

    fn push_char(&mut self, c: char, position: usize, ink: Ink, before: Option<String>) {
        if let Some(index) = ink.link {
            self.links[index].text.push(c);
        }
        self.after_inline_block = false;
        let block = self.start_line();
        if before.is_none()
            && let Some(Some(run)) = block.runs.last_mut()
            && run.ink == ink
            && run.after.is_none()
            && run.ruby.is_none()
            && run.picture.is_none()
            && run.start + run.chars == position
        {
            run.text.push(c);
            run.chars += 1;
            return;
        }
        block.runs.push(Some(RunBuild {
            text: c.to_string(),
            start: position,
            chars: 1,
            ink,
            frame: UNKNOWN_FRAME,
            before,
            after: None,
            ruby: None,
            picture: None,
        }));
    }

    fn math_source(&mut self, write: impl FnOnce(&mut String)) {
        if let Some(math) = &self.math
            && let Some(formula) = self.formulas.get_mut(math.index)
        {
            write(&mut formula.mathml);
        }
    }

    fn close_math(&mut self, name: &str, position: usize) {
        self.math_source(|source| {
            source.push_str("</");
            source.push_str(name);
            source.push('>');
        });
        let Some(math) = &mut self.math else {
            return;
        };
        if math.depth > 0 {
            math.depth -= 1;
            if name == "annotation"
                && let Some(text) = math.annotation.take()
                && let Some(formula) = self.formulas.get_mut(math.index)
                && formula.description.is_none()
            {
                let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
                formula.description = Some(text).filter(|t| !t.is_empty());
            }
            return;
        }
        let index = math.index;
        if self
            .pending_space
            .as_ref()
            .is_some_and(|(_, ink)| ink.formula == Some(index as u32))
        {
            self.pending_space = None;
        }
        if let Some(formula) = self.formulas.get_mut(index) {
            formula.end = (position as u32).max(formula.start);
            if formula.block {
                // `close` popped the frame of the formula: the top is its parent.
                self.after_display = Some(self.top().block_at);
            }
        }
        self.math = None;
    }

    fn char(&mut self, c: char, position: usize) {
        if let Some(math) = &mut self.math {
            if let Some(annotation) = &mut math.annotation {
                annotation.push(c);
            }
            let mut buffer = [0u8; 4];
            let text: &str = c.encode_utf8(&mut buffer);
            self.math_source(|source| escape::write_text(text, source));
        }
        if let Some(ruby) = self.rubies.last_mut()
            && let Some((_, reading)) = &mut ruby.reading
            && reading.chars().count() < MAX_RUBY_CHARS
        {
            reading.push(c);
        }
        if self.hidden() {
            return;
        }
        let has_text = self
            .current
            .as_ref()
            .is_some_and(|b| matches!(b.runs.last(), Some(Some(_))));
        // Only the white space of CSS collapses: a no-break space (the indent of a line of verse)
        // and a hair space (before an ellipsis) stay.
        let collapses = matches!(c, ' ' | '\t' | '\n' | '\r' | '\u{c}');
        if collapses {
            self.space_after_picture |= !has_text;
            let top = self.top();
            // CSS drops the white space between the parts of a table, whatever its
            // `white-space`.
            let white_space = match &*top.name {
                "table" | "thead" | "tbody" | "tfoot" | "tr" | "colgroup" => WhiteSpace::Normal,
                _ => top.white_space,
            };
            if white_space != WhiteSpace::Normal && c == '\n' {
                self.show_generated(position);
                if let Some(block) = &mut self.current
                    && !block.runs.is_empty()
                {
                    block.runs.push(None);
                }
                self.pending_space = None;
            } else if white_space == WhiteSpace::Pre {
                if c != '\r' {
                    self.pending_space = None;
                    let after_word = self.current.as_ref().is_some_and(|b| {
                        matches!(b.runs.last(), Some(Some(run))
                            if run.text.ends_with(|last: char| !last.is_whitespace()))
                    });
                    let mut ink = self.ink();
                    ink.style.keep_spaces = !after_word;
                    let before = self.pending_generated.take().map(|g| g.text);
                    self.push_char(c, position, ink, before);
                }
            } else if let Some(Some(run)) = self.current.as_mut().and_then(|b| b.runs.last_mut())
                && let Some(picture) = &mut run.picture
                && position < run.start
            {
                picture.space_after = true;
            } else if has_text && self.pending_space.is_none() {
                self.pending_space = Some((position, self.ink()));
            }
            return;
        }
        if let Some((space, ink)) = self.pending_space.take() {
            self.push_char(' ', space, ink, None);
        }
        let position = if c.is_whitespace() {
            self.empty_line_offset(position)
        } else {
            position
        };
        let before = self.pending_generated.take().map(|g| g.text);
        if before.is_none() && self.extend_run(c, position) {
            return;
        }
        let ink = self.ink();
        self.push_char(c, position, ink, before);
    }

    fn text_end(&self) -> Option<usize> {
        self.current
            .as_ref()?
            .runs
            .last()?
            .as_ref()
            .map(|run| run.start + run.chars)
    }

    fn close_ruby(&mut self, at: usize) {
        let end = self.text_end();
        let Some(ruby) = self.rubies.last_mut() else {
            return;
        };
        if ruby.at == at {
            self.rubies.pop();
            return;
        }
        if !ruby.reading.as_ref().is_some_and(|(rt, _)| *rt == at) {
            return;
        }
        let Some((_, reading)) = ruby.reading.take() else {
            return;
        };
        let (start, open, rb) = (ruby.base, ruby.start, ruby.rb);
        if let Some(end) = end {
            ruby.base = end;
        }
        let reading = reading.split_whitespace().collect::<Vec<_>>().join(" ");
        let (Some(end), false) = (end, reading.is_empty()) else {
            return;
        };
        let Some(BlockBuild {
            runs, last_reading, ..
        }) = &mut self.current
        else {
            return;
        };
        if end <= start {
            let ends_base = rb
                && matches!(runs.last(), Some(Some(run))
                    if run.ruby.is_some() && run.start + run.chars == end && run.start >= open);
            if ends_base
                && let Some(Some(head)) = last_reading.and_then(|at| runs.get_mut(at))
                && let Some(before) = &mut head.ruby
            {
                let room = MAX_RUBY_CHARS.saturating_sub(before.chars().count());
                before.extend(reading.chars().take(room));
            }
            return;
        }
        let mut first = runs.len();
        while first > 0 && matches!(&runs[first - 1], Some(run) if run.start + run.chars > start) {
            first -= 1;
        }
        if runs[first..].iter().flatten().any(|run| run.ruby.is_some()) {
            if let Some(Some(run)) = runs.last_mut() {
                run.after
                    .get_or_insert_with(String::new)
                    .push_str(&format!("({reading})"));
            }
            return;
        }
        let mut head = 0;
        while let Some(Some(run)) = runs.get(first) {
            head = start.saturating_sub(run.start);
            head += run
                .text
                .chars()
                .skip(head)
                .take_while(|c| matches!(c, ' ' | '\t'))
                .count();
            if head < run.chars {
                break;
            }
            first += 1;
        }
        let Some(Some(run)) = runs.get_mut(first) else {
            return;
        };
        let split = run
            .text
            .char_indices()
            .nth(head)
            .map_or(run.text.len(), |(byte, _)| byte);
        let between = start > open && run.text[..split].chars().all(|c| matches!(c, ' ' | '\t'));
        if head > 0 && between {
            run.text.drain(..split);
            run.start += head;
            run.chars -= head;
            run.before = None;
        } else if head > 0 {
            let base = RunBuild {
                text: run.text[split..].to_owned(),
                start: run.start + head,
                chars: run.chars - head,
                ink: run.ink.clone(),
                frame: run.frame,
                before: None,
                after: run.after.take(),
                ruby: None,
                picture: None,
            };
            run.text.truncate(split);
            run.chars = head;
            first += 1;
            runs.insert(first, Some(base));
        }
        *last_reading = Some(first);
        for (index, run) in runs[first..].iter_mut().flatten().enumerate() {
            run.ruby = Some(if index == 0 {
                reading.clone()
            } else {
                String::new()
            });
        }
    }

    /// The common case of `push_char`, without a copy of the ink for each character.
    fn extend_run(&mut self, c: char, position: usize) -> bool {
        if self.pending_breaks > 0 {
            return false;
        }
        let (Some(top), Some(block)) = (self.stack.last(), self.current.as_mut()) else {
            return false;
        };
        let Some(Some(run)) = block.runs.last_mut() else {
            return false;
        };
        if run.after.is_some()
            || run.ruby.is_some()
            || run.picture.is_some()
            || run.start + run.chars != position
        {
            return false;
        }
        if run.frame != top.ink_id {
            let ink = &run.ink;
            if ink.style != top.run
                || ink.link != top.link
                || ink.formula != top.formula
                || ink.lang != top.ink_lang
            {
                return false;
            }
            run.frame = top.ink_id;
        }
        run.text.push(c);
        run.chars += 1;
        if let Some(index) = top.link {
            self.links[index].text.push(c);
        }
        self.after_inline_block = false;
        true
    }

    fn finish(mut self) -> Built {
        self.flush();
        let footnotes: Vec<Option<NoteText>> = self
            .links
            .iter()
            .map(|link| {
                let text = link.text.trim();
                let short_mark = text.chars().count() <= 4
                    && !text.is_empty()
                    && text
                        .chars()
                        .all(|c| c.is_ascii_digit() || "*†‡§¶[]()".contains(c));
                if link.noteref || short_mark && !link.backlink {
                    (self.resolver.footnote)(&link.href, link.id.as_deref())
                } else {
                    None
                }
            })
            .collect();
        let targets: Vec<NoteLink> = self
            .links
            .iter()
            .zip(footnotes)
            .map(|(link, footnote)| {
                let (footnote, note_formulas) =
                    footnote.map(|note| (note.text, note.formulas)).unzip();
                let note_formulas: Vec<Formula> = note_formulas.unwrap_or_default();
                let mathml = note_formulas.iter().map(|f| f.mathml.len()).sum();
                let words = Arc::new(LinkTarget {
                    footnote,
                    ..link.target.clone()
                });
                let drawn = if note_formulas.is_empty() {
                    words.clone()
                } else {
                    Arc::new(LinkTarget {
                        note_formulas,
                        ..(*words).clone()
                    })
                };
                NoteLink {
                    drawn,
                    words,
                    mathml,
                }
            })
            .collect();
        let room = Cell::new(MAX_NOTE_MATHML_BYTES);
        let link_of = |index: Option<usize>| {
            let link = targets.get(index?)?;
            let Some(left) = room.get().checked_sub(link.mathml) else {
                return Some(link.words.clone());
            };
            room.set(left);
            Some(link.drawn.clone())
        };
        let finish_block = |build: BlockBuild| -> TextBlock {
            let mut block = build.block;
            block.inlines = build
                .runs
                .into_iter()
                .map(|run| match run {
                    None => Inline::LineBreak,
                    Some(run) => Inline::Text(StyledRun {
                        text: run.text,
                        start: run.start as u32,
                        style: run.ink.style,
                        link: link_of(run.ink.link),
                        lang: run.ink.lang.map(|lang| lang.to_string()),
                        formula: run.ink.formula,
                        before: run.before,
                        after: run.after,
                        ruby: run.ruby,
                        picture: run.picture,
                    }),
                })
                .collect();
            if matches!(block.inlines.last(), Some(Inline::LineBreak)) {
                block.inlines.pop();
            }
            for place in &mut block.lists {
                place.items = self
                    .list_items
                    .get(place.list as usize)
                    .copied()
                    .unwrap_or(0);
            }
            block
        };
        let blocks = self
            .out
            .into_iter()
            .map(|out| match out {
                Out::Text(build) => RenderBlock::Text(finish_block(build)),
                Out::Image(image, link) => RenderBlock::Image(ImageBlock {
                    link: link_of(link),
                    ..image
                }),
                Out::Rule {
                    offset,
                    width,
                    space,
                    before_notes,
                } => RenderBlock::Rule {
                    offset,
                    width,
                    space,
                    before_notes,
                },
                Out::Table(rows, headers, style) => RenderBlock::Table {
                    rows: rows
                        .into_iter()
                        .map(|row| {
                            row.into_iter()
                                .map(|cell| cell.into_iter().map(finish_block).collect())
                                .collect()
                        })
                        .collect(),
                    headers,
                    style,
                },
            })
            .collect();
        Built {
            blocks,
            lang: self.chapter_lang.map(|lang| lang.to_string()),
            formulas: self.formulas,
        }
    }
}

pub fn build_chapter(html: &str, resolver: &Resolver) -> Built {
    build_chapter_with(html, resolver, None, None)
}

pub fn build_chapter_with(
    html: &str,
    resolver: &Resolver,
    parsed: Option<&ParsedSheets>,
    text: Option<&ChapterText>,
) -> Built {
    let builder = walk_chapter(html, resolver, parsed, text, None);
    if !builder.counts_items && !builder.sheet.tests_last_child() {
        return builder.finish();
    }
    // A reversed list starts at the count of its items, and an element is the last child of its
    // parent. Both are known only at the end of the parent.
    let Builder {
        list_items,
        ancestry,
        sheets,
        ..
    } = builder;
    let ahead = Ahead {
        list_counts: list_items,
        last_children: ancestry.last_children(),
    };
    // The resolver gives a style sheet only once.
    let style_sheet = |href: &str| sheets.get(href).cloned().flatten();
    let resolver = Resolver {
        style_sheet: &style_sheet,
        ..*resolver
    };
    walk_chapter(html, &resolver, parsed, text, Some(ahead)).finish()
}

struct Ahead {
    list_counts: Vec<u32>,
    last_children: Vec<u32>,
}

fn walk_chapter<'a>(
    html: &str,
    resolver: &'a Resolver<'a>,
    parsed: Option<&'a ParsedSheets>,
    text: Option<&'a ChapterText>,
    ahead: Option<Ahead>,
) -> Builder<'a> {
    let (list_counts, last_children) = match ahead {
        Some(ahead) => (Some(ahead.list_counts), ahead.last_children),
        None => (None, Vec::new()),
    };
    let root = Frame {
        name: Arc::from(""),
        block: true,
        hidden: false,
        run: RunStyle {
            scale: 1.0,
            ..RunStyle::default()
        },
        align: TextAlignment::Start,
        align_last: None,
        book_align: false,
        height: None,
        text_indent: 0.0,
        margin_left: 0.0,
        margin_bottom: 0.0,
        padding_bottom: 0.0,
        role: BlockRole::Paragraph,
        scale: 1.0,
        letter_body: 0.0,
        marker: None,
        out_at: 0,
        cell_blocks_at: 0,
        inline_block: false,
        link: None,
        list: None,
        white_space: WhiteSpace::Normal,
        margin_right: 0.0,
        width: None,
        place: BlockPlace::Start,
        float: None,
        shrink: None,
        list_style: None,
        list_inside: false,
        after: None,
        generated_at: 0,
        rtl: false,
        border_left: false,
        border_right: false,
        border_bottom: false,
        border_at: None,
        border_right_at: None,
        block_at: 0,
        lang: None,
        ink_lang: None,
        formula: None,
        note: false,
        ink_id: 0,
    };
    let mut builder = Builder {
        resolver,
        sheet: Stylesheet::default(),
        style_applies: true,
        pending_css: Some(Vec::new()),
        parsed,
        text,
        pictures_after_text: 0,
        stack: vec![root],
        ancestry: Ancestry::with_last_children(last_children),
        out: Vec::new(),
        current: None,
        pending_space: None,
        frames_made: 0,
        pending_generated: None,
        generated_made: 0,
        rubies: Vec::new(),
        empty_markers: Vec::new(),
        empty_margin: 0.0,
        pending_top: None,
        shrinks: 0,
        pending_before: 0.0,
        pending_fixed: 0.0,
        fixed_after: None,
        pending_breaks: 0,
        breaks_at: 0,
        position: 0,
        after_inline_block: false,
        links: Vec::new(),
        first_links: HashMap::new(),
        table: None,
        table_depth: 0,
        sheets: HashMap::new(),
        markers: Vec::new(),
        lists: Vec::new(),
        deep: Vec::new(),
        chapter_lang: None,
        formulas: Vec::new(),
        math: None,
        after_display: None,
        space_after_picture: false,
        list_items: Vec::new(),
        list_counts,
        counts_items: false,
        notes: 0,
        note_end: None,
    };
    walk(html, &mut |event| match event {
        WalkEvent::Open {
            name,
            attrs,
            position,
            in_head,
        } => builder.open(name, attrs, position, in_head),
        WalkEvent::Close { name, position } => {
            if !builder.deep.is_empty() {
                if builder.deep.last().is_some_and(|n| n.as_str() == name) {
                    builder.deep.pop();
                }
            } else if builder.stack.last().is_some_and(|f| &*f.name == name) {
                builder.close(name, position);
            }
        }
        WalkEvent::Char { c, position } => builder.char(c, position),
        // The CSS of an XHTML chapter can have references, for example `&gt;` for the `>` of a
        // child selector.
        WalkEvent::Style(css) => {
            if builder.style_applies {
                builder.add_css(ryn_parse::entities::decode_sheet(css));
            }
        }
    });
    builder
}

#[cfg(test)]
#[path = "tree_stylesheet_links_read_once_tests.rs"]
mod tree_stylesheet_links_read_once_tests;

#[cfg(test)]
#[path = "tree_deep_nesting_time_tests.rs"]
mod tree_deep_nesting_time_tests;

#[cfg(test)]
#[path = "tree_list_start_panic_tests.rs"]
mod tree_list_start_panic_tests;

#[cfg(test)]
#[path = "tree_structure_tests.rs"]
mod tree_structure_tests;

#[cfg(test)]
#[path = "tree_printed_footnotes_tests.rs"]
mod tree_printed_footnotes_tests;

#[cfg(test)]
#[path = "tree_nested_font_sizes_tests.rs"]
mod tree_nested_font_sizes_tests;

#[cfg(test)]
#[path = "tree_escaped_style_element_tests.rs"]
mod tree_escaped_style_element_tests;

#[cfg(test)]
#[path = "tree_medium_weight_tests.rs"]
mod tree_medium_weight_tests;

#[cfg(test)]
#[path = "tree_hidden_table_in_table_tests.rs"]
mod tree_hidden_table_in_table_tests;

#[cfg(test)]
#[path = "tree_many_footnotes_linear_tests.rs"]
mod tree_many_footnotes_linear_tests;

#[cfg(test)]
#[path = "tree_book_styles_tests.rs"]
mod tree_book_styles_tests;

#[cfg(test)]
thread_local! {
    static LABEL_LOOKS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}
