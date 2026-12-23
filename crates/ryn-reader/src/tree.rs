//! Builds the render tree of a chapter from the walk of `ryn_formats`.
//!
//! Every character of a run comes from a [`WalkEvent::Char`], so its offset is its
//! position in the chapter's canonical text. Whitespace collapses as in HTML: a
//! whitespace run between words shows as one space, at the canonical position of that
//! space. Whitespace at the start or the end of a block does not show.

use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::Arc;

use ryn_api::{
    BlockBorder, BlockPlace, BlockRole, Formula, ImageBlock, Inline, Length, LinkTarget, ListPlace,
    MAX_LETTER_SPACE, MAX_RUBY_CHARS, PictureEnd, RenderBlock, RunStyle, StyledRun, TableStyle,
    TextAlignment, TextBlock, font_scale,
};
use ryn_formats::{WalkEvent, walk};
use ryn_parse::escape;

use crate::css::{
    Declarations, Display, ListStyle, ParsedSheets, Styles, Stylesheet, WhiteSpace,
    parse_declarations,
};
use crate::selector::Ancestry;

#[derive(Debug, Clone, PartialEq)]
pub struct ImageInfo {
    pub path: PathBuf,
    pub width: Option<u32>,
    pub height: Option<u32>,
}

/// What the builder asks the book for.
pub struct Resolver<'a> {
    /// The content of a linked style sheet, by its `href`.
    pub style_sheet: &'a dyn Fn(&str) -> Option<String>,
    /// The target of a link, by its `href`: a place inside the book, or the address of a
    /// link that leaves it (`LinkTarget::web`). `None` for a link that the reader does not
    /// follow.
    pub link: &'a dyn Fn(&str) -> Option<LinkTarget>,
    /// The text of the footnote that a link (`href`, and the link's own `id`) points to.
    pub footnote: &'a dyn Fn(&str, Option<&str>) -> Option<String>,
    /// The image file of a `src`.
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

/// The size of the text of a footnote that the reader prints, relative to the text of its
/// chapter: 14.5 px to 19 px (`ReaderFootnoteEnd.dc.html`).
const NOTE_SCALE: f32 = 14.5 / 19.0;

/// The room of the label of a printed footnote, in ems of the text of the chapter: the label
/// is at least 14 px wide, and 10 px come after it (`ReaderFootnoteEnd.dc.html`).
const NOTE_LABEL_ROOM: f32 = 1.4;

/// The longest text of a footnote reference that labels its printed note. A longer text
/// ("see the note") gives the number of the note in the chapter.
const MAX_NOTE_LABEL_CHARS: usize = 4;

/// The most open elements that the builder keeps a frame for. The
/// deepest chapter of the real books of `corpus/` nests 17 elements. An element deeper
/// than this takes the style of the element at this depth; its images, rules, and line
/// breaks still show.
const MAX_DEPTH: usize = 1_000;

#[derive(Debug, Clone)]
struct List {
    ordered: bool,
    /// The marker of the items of the list, if an item does not set its own.
    style: ListStyle,
    next: i64,
    /// The number of the list in the chapter.
    id: u32,
    /// The items that started so far.
    items: u32,
}

/// What a run shares with its neighbour if the two are one run: the style, the link, the
/// language, and the formula.
#[derive(Debug, Clone, PartialEq)]
struct Ink {
    style: RunStyle,
    link: Option<usize>,
    lang: Option<Arc<str>>,
    formula: Option<u32>,
}

/// The `math` element that is open: the index of its formula, and the depth of the
/// elements in it.
struct MathBuild {
    index: usize,
    depth: usize,
    /// The text of the `annotation` of plain text that is open, if any.
    annotation: Option<String>,
}

#[derive(Debug, Clone)]
struct Frame {
    /// Shared: each element clones the frame of its parent.
    name: Arc<str>,
    block: bool,
    hidden: bool,
    run: RunStyle,
    align: TextAlignment,
    /// The alignment of the last line (`text-align-last`, inherited).
    align_last: Option<TextAlignment>,
    /// The book gives `align` (a `text-align` of the element or of one around it): a
    /// picture in a line takes it.
    book_align: bool,
    /// The `height` of the element, for a height in percent of a picture in it.
    height: Option<Length>,
    text_indent: f32,
    margin_left: f32,
    /// The bottom margin and the bottom padding of a block.
    margin_bottom: f32,
    padding_bottom: f32,
    role: BlockRole,
    scale: f32,
    marker: Option<String>,
    /// The number of the blocks of the chapter when the element opened: an item of a list
    /// that adds none is empty.
    out_at: usize,
    /// The element is an `inline-block`: a block of the reader in a line of a browser.
    inline_block: bool,
    link: Option<usize>,
    list: Option<List>,
    white_space: WhiteSpace,
    /// The indent from the right, in ems, as `margin_left`.
    margin_right: f32,
    /// The largest width of the blocks of the element, and where they go.
    width: Option<Length>,
    place: BlockPlace,
    /// The `float` of the element: the side of a picture in it.
    float: Option<BlockPlace>,
    /// The group of the element as wide as its text that the element is in
    /// (`TextBlock::shrink`).
    shrink: Option<u32>,
    /// The marker of the items of a list in the element (`list-style-type`, inherited).
    list_style: Option<ListStyle>,
    /// The markers of the items are inside their first line (`list-style-position`,
    /// inherited).
    list_inside: bool,
    /// The text of the `::after` of the element.
    after: Option<String>,
    /// The text runs from right to left (`dir="rtl"`, `direction: rtl`): the start of a
    /// line is at its right.
    rtl: bool,
    /// The sides of a border around the blocks of the element (its own, or of an element
    /// around it), and the bottom of its own border.
    border_left: bool,
    border_right: bool,
    border_bottom: bool,
    /// The left edge of the box of the element of the left border, in ems: its margin,
    /// before its padding (`BlockBorder::left_at`).
    border_at: Option<f32>,
    /// The right edge of the box of the element of the right border, in ems from the
    /// right of the column (`BlockBorder::right_at`).
    border_right_at: Option<f32>,
    /// The index in the stack of the innermost block frame: this frame if it is a block.
    block_at: usize,
    /// The language of the element: its own `xml:lang` or `lang`, else its parent's.
    lang: Option<Arc<str>>,
    /// The language of the text of the element (`Ink::lang`): `lang` if it is not the
    /// language of the chapter. Each character takes it, so it is found once.
    ink_lang: Option<Arc<str>>,
    /// The formula that the element is a part of.
    formula: Option<u32>,
    /// The element is a footnote that the reader prints as a small note, or is inside one.
    note: bool,
    /// The letter space of the book (`letter-spacing`), in ems of the text of the default
    /// size: a length, as a browser inherits it. `RunStyle::letter_space` is this length in
    /// the ems of the text of the element.
    letter_body: f32,
    /// The number of the frame in the chapter. The ink of a frame does not change after
    /// the frame is on the stack, so a run with this number has the ink of this frame.
    ink_id: u64,
}

struct LinkBuild {
    target: LinkTarget,
    href: String,
    id: Option<String>,
    noteref: bool,
    text: String,
}

#[derive(Debug, Clone)]
struct RunBuild {
    text: String,
    start: usize,
    chars: usize,
    ink: Ink,
    /// The `Frame::ink_id` of a frame of the same ink, or `UNKNOWN_FRAME`: then
    /// `Builder::extend_run` compares the ink.
    frame: u64,
    /// The text of a `::before` and an `::after` around the run.
    before: Option<String>,
    after: Option<String>,
    /// The reading of ruby over the run (`StyledRun::ruby`): no character goes on the run.
    ruby: Option<String>,
}

/// A `ruby` element that is open.
struct RubyBuild {
    /// The index in the stack of the frame of the `ruby`.
    at: usize,
    /// The canonical place of the start of the `ruby`.
    start: usize,
    /// The canonical place where the next base starts: the start of the `ruby`, or the end
    /// of the base of the last `rt`.
    base: usize,
    /// The `rt` that is open: the index in the stack of its frame, and its text.
    reading: Option<(usize, String)>,
    /// The `ruby` has `rb` elements: the readings of its `rt` elements after the first go
    /// on the reading of the bases before them.
    rb: bool,
}

/// A `RunBuild::frame` that names no frame.
const UNKNOWN_FRAME: u64 = u64::MAX;

#[derive(Debug, Clone, Default)]
struct BlockBuild {
    block: TextBlock,
    runs: Vec<Option<RunBuild>>,
}

enum Out {
    Text(BlockBuild),
    Image(ImageBlock),
    Rule(u32, Option<Length>, Option<[f32; 2]>),
    Table(Vec<Vec<Vec<BlockBuild>>>, Vec<Vec<bool>>, TableStyle),
}

#[derive(Default)]
struct TableBuild {
    rows: Vec<Vec<Vec<BlockBuild>>>,
    row: Option<Vec<Vec<BlockBuild>>>,
    cell: Option<Vec<BlockBuild>>,
    /// The header flags of `rows`, of `row`, and of `cell`.
    headers: Vec<Vec<bool>>,
    row_headers: Vec<bool>,
    cell_header: bool,
    /// The widths of the `col` elements, one for each column.
    cols: Vec<Option<Length>>,
    /// The widths and the spans of the cells of `rows`, of `row`, and of `cell`.
    widths: Vec<Vec<Option<Length>>>,
    row_widths: Vec<Option<Length>>,
    cell_width: Option<Length>,
    spans: Vec<Vec<u32>>,
    row_spans: Vec<u32>,
    cell_span: u32,
    /// The `rowspan` of the cells of `rows`, of `row`, and of `cell`.
    downs: Vec<Vec<u32>>,
    row_downs: Vec<u32>,
    cell_down: u32,
    /// The `vertical-align: middle` of the cells of `rows`, of `row`, and of `cell`, and
    /// the `vertical-align` of the open row and of the open row group, which a cell takes
    /// if it has none.
    middles: Vec<Vec<bool>>,
    row_middles: Vec<bool>,
    cell_middle: bool,
    row_middle: Option<bool>,
    group_middle: Option<bool>,
    /// The sides of the cells of `rows`, of `row`, and of `cell` that have a line
    /// (`TableStyle::edges`), the sides of the open row (its top and bottom), and the
    /// first row and the sides of the open row group.
    edges: Vec<Vec<u8>>,
    row_edges: Vec<u8>,
    cell_edge: u8,
    row_edge: u8,
    group: Option<(usize, u8)>,
    /// The sides of each cell that the `border` and `rules` attributes of the table give.
    cell_sides: u8,
    /// The sides of the table that have a line (`TableStyle::frame`).
    frame: u8,
    /// The borders of the rows and of the row groups show (`border-collapse: collapse`).
    collapse: bool,
    /// A cell has a padding of the book (`TableStyle::padded`).
    padded: bool,
    width: Option<Length>,
    place: BlockPlace,
    /// The left and the right margin of the table, in ems (`TableStyle::margins`).
    margins: Option<[f32; 2]>,
    /// The space above and below the table, in ems (`TableStyle::space`).
    space: [f32; 2],
    /// The lines of a box of a border around the table (`TableStyle::border`).
    border: BlockBorder,
}

/// The space above and below a rule (an `hr`, or a `::before` with a border): the margin
/// and the padding of each side, in ems. `None` if the book gives neither side; a side
/// without a margin and a padding is `None`.
fn rule_space(style: &Declarations) -> Option<[Option<f32>; 2]> {
    let side = |margin: Option<f32>, padding: Option<f32>| {
        (margin.is_some() || padding.is_some())
            .then(|| margin.unwrap_or(0.0).max(0.0) + padding.unwrap_or(0.0).max(0.0))
    };
    let top = side(style.margin_top, style.padding_top);
    let bottom = side(style.margin_bottom, style.padding_bottom);
    (top.is_some() || bottom.is_some()).then_some([top, bottom])
}

/// The most empty lines that `br` elements before a text give it.
const MAX_EMPTY_LINES: u32 = 16;

/// The most columns that a `colspan` or a `span` takes: the most of a browser.
const MAX_SPAN: u32 = 1000;

impl TableBuild {
    /// The style of the table: the widths of its `col` elements, else of the cells of its
    /// first row that gives a width; the spans of its cells; and its lines.
    fn style(&self) -> TableStyle {
        let widths = if self.cols.iter().any(Option::is_some) {
            self.cols.clone()
        } else {
            self.widths
                .iter()
                .zip(&self.spans)
                .find(|(row, _)| row.iter().any(Option::is_some))
                .map(|(row, spans)| {
                    let mut columns = Vec::new();
                    for (width, span) in row.iter().zip(spans) {
                        // A cell of more columns gives no width to one of them.
                        columns.push(width.filter(|_| *span == 1));
                        columns.extend(std::iter::repeat_n(None, *span as usize - 1));
                    }
                    columns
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
        let middles = if self.middles.iter().flatten().any(|m| *m) {
            self.middles.clone()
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
            middles,
            rules: Some(self.frame != 0 || !edges.is_empty()),
            edges,
            padded: self.padded,
            frame: self.frame,
            width: self.width,
            place: self.place,
            margins: self.margins,
            // The space of the reader is the space of a table of the margins of the
            // reader.
            space: Some(self.space).filter(|space| *space != [0.6, 0.6]),
            border: self.border,
        }
    }

    /// Ends the open row group: the line at its top goes to the cells of its first row,
    /// the line at its bottom to the cells of its last row.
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
        self.group_middle = None;
    }

    /// Ends the row that is open, if it has a cell.
    fn end_row(&mut self) {
        if let Some(row) = self.row.take().filter(|r| !r.is_empty()) {
            self.rows.push(row);
            self.headers.push(std::mem::take(&mut self.row_headers));
            self.widths.push(std::mem::take(&mut self.row_widths));
            self.spans.push(std::mem::take(&mut self.row_spans));
            self.downs.push(std::mem::take(&mut self.row_downs));
            self.middles.push(std::mem::take(&mut self.row_middles));
            self.edges.push(std::mem::take(&mut self.row_edges));
        }
        self.row_middles.clear();
        self.row_edges.clear();
        self.row_edge = 0;
        self.row_middle = None;
        self.row_headers.clear();
        self.row_widths.clear();
        self.row_spans.clear();
        self.row_downs.clear();
    }
}

struct Builder<'a> {
    resolver: &'a Resolver<'a>,
    sheet: Stylesheet,
    /// The CSS of the head, in its order, until the first element of the body: then
    /// `parsed` gives `sheet` (`Builder::ready_sheet`).
    pending_css: Option<Vec<String>>,
    parsed: Option<&'a ParsedSheets>,
    stack: Vec<Frame>,
    /// The elements of `stack` (without its root frame) for the selectors, with their
    /// earlier siblings.
    ancestry: Ancestry,
    out: Vec<Out>,
    current: Option<BlockBuild>,
    /// A collapsed whitespace run: its canonical position, and the ink where it was.
    pending_space: Option<(usize, Ink)>,
    /// The frames made in the chapter, for `Frame::ink_id`. The root frame is 0.
    frames_made: u64,
    /// The text of a `::before` that waits for the first character of its element.
    pending_generated: Option<String>,
    /// The `ruby` elements that are open, innermost last.
    rubies: Vec<RubyBuild>,
    /// The markers of the empty items of a list that wait for the items around them: the
    /// markers show on one line (`close`).
    empty_markers: Vec<String>,
    /// The left margin of the innermost empty item of `empty_markers`, in ems: the line of
    /// the markers stands before it, so that each marker stays in the column.
    empty_margin: f32,
    /// The next block starts a border of the book: it has the top line. The space before
    /// the line, in ems: the margins outside the box.
    pending_top: Option<f32>,
    /// The number of the last group of an element as wide as its text.
    shrinks: u32,
    /// The last block of the chapter ends a box of a bottom padding or a bottom line: its
    /// index in `out`, and the part of its `space_after` inside the box, in ems.
    fixed_after: Option<(usize, f32)>,
    /// The space before the next block, in ems: the margins that join (`pending_before`)
    /// after the paddings and the margins that a padding ends (`pending_fixed`).
    pending_before: f32,
    pending_fixed: f32,
    /// The `br` elements that ended no text: empty lines at the start of the next text,
    /// and the block element that holds them (`Frame::block_at`).
    pending_breaks: u32,
    breaks_at: usize,
    /// The place of the last element that started: the place of a block of empty lines.
    position: usize,
    /// The last block that ended is an `inline-block`, and no text came after it: a `br`
    /// ends its line, as in a browser, and is no empty line.
    after_inline_block: bool,
    links: Vec<LinkBuild>,
    /// The index in `links` of the first link to each fragment, by the decoded fragment.
    first_links: HashMap<String, usize>,
    table: Option<TableBuild>,
    table_depth: usize,
    /// The `href` of each linked style sheet that was asked for, so that a sheet that
    /// many links name is read and added once.
    sheets: HashSet<String>,
    /// The stack indices of the frames whose marker is not taken yet, innermost last.
    markers: Vec<usize>,
    /// The stack indices of the frames of a list, innermost last.
    lists: Vec<usize>,
    /// The names of the open elements deeper than `MAX_DEPTH`, which have no frame.
    deep: Vec<String>,
    /// The language of `body`, else of `html`.
    chapter_lang: Option<Arc<str>>,
    formulas: Vec<Formula>,
    math: Option<MathBuild>,
    /// The frame of the block element that holds a display formula that just ended: the
    /// next block of that element goes on its text, without the indent of a first line.
    after_display: Option<usize>,
    /// White space or a line break came after the last picture.
    space_after_picture: bool,
    /// The number of items of each list, by its number.
    list_items: Vec<u32>,
    /// The number of the footnotes that the chapter printed so far.
    notes: u32,
    /// The length of `out` after the last printed footnote: a footnote right after it
    /// follows it under the same rule.
    note_end: Option<usize>,
}

/// The render tree of a chapter, with what applies to the whole chapter.
#[derive(Debug, Clone, PartialEq)]
pub struct Built {
    pub blocks: Vec<RenderBlock>,
    pub lang: Option<String>,
    pub formulas: Vec<Formula>,
}

/// True if `a` and `b` name the same language: the case of a tag does not matter.
fn same_language(a: Option<&str>, b: Option<&str>) -> bool {
    match (a, b) {
        (Some(a), Some(b)) => a.eq_ignore_ascii_case(b),
        (None, None) => true,
        _ => false,
    }
}

/// The alignment of the other side: `start` for `end`, and `end` for `start`.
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

/// Writes the start tag of an element into the source of a formula.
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
            // The side margins of a browser, 40 px (`figure { margin: 1em 40px }`).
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
            // The padding of a browser, 40 px: a book's `padding-left` replaces it.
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

    /// Where finished blocks go: the current table cell, or the chapter.
    fn emit(&mut self, out: Out) {
        // The empty lines of `br` elements before a picture, a rule, or a table are above
        // it: a block of no text of their own.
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

    /// True if the sheet takes no more CSS ([`Stylesheet::is_full`]).
    fn css_full(&self) -> bool {
        match &self.pending_css {
            Some(pending) => {
                pending.iter().map(String::len).sum::<usize>() >= crate::css::MAX_CSS_BYTES
            }
            None => self.sheet.is_full(),
        }
    }

    /// Adds the CSS of a sheet: to the CSS of the head before the body, else to the sheet.
    fn add_css(&mut self, css: String) {
        match &mut self.pending_css {
            Some(pending) => pending.push(css),
            None => self.sheet.add(&css),
        }
    }

    /// Makes the sheet of the CSS of the head, at the first element of the body.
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

    /// The layout joins the space after a block and the space before the next block: the
    /// larger of the two. That join is right for two margins only. So the space after the
    /// last block goes to the space before the next block, where the tree joins it:
    ///
    /// - The part inside a box (`fixed_after`: its bottom padding, the margins in its
    ///   bottom line) joins no margin: two boxes of a padding and a line are their joined
    ///   margin apart between their lines.
    /// - If the next block starts with a space that joins no margin (`fixed_start`: a
    ///   padding, a top line), the margin after the last block or rule joins the margin of
    ///   the next block, and the padding adds to them (a box of `padding-top: 0.5em` under
    ///   a rule of `margin-bottom: 2em`).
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
            Some(Out::Rule(_, _, Some(space))) => {
                self.pending_before = std::mem::take(&mut space[1]);
            }
            _ => {}
        }
    }

    /// The space before the next block, which the next block takes.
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
        if in_head {
            if name == "link"
                && attribute(attrs, "rel").is_some_and(|r| {
                    // An alternate style sheet is a choice that a browser leaves off.
                    let r = r.to_ascii_lowercase();
                    let mut tokens = r.split_ascii_whitespace();
                    tokens.clone().any(|t| t == "stylesheet") && !tokens.any(|t| t == "alternate")
                })
                && !self.css_full()
                && let Some(href) = attribute(attrs, "href")
                && self.sheets.insert(href.to_owned())
                && let Some(css) = (self.resolver.style_sheet)(href)
            {
                self.add_css(css);
            }
            return;
        }
        if name != "html" {
            self.ready_sheet();
        }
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
        self.ancestry
            .open_with(name, attrs, |n| sheet.tests_attribute(n));
        let Styles {
            element,
            before,
            after,
        } = self.sheet.styles_in(&self.ancestry);
        let mut declarations = tag_defaults(name);
        // A list in a list has no top and no bottom margin in the style of a browser
        // (`ul ol { margin-block: 0 }`).
        if matches!(name, "ul" | "ol") && !self.lists.is_empty() {
            declarations.margin_top = None;
            declarations.margin_bottom = None;
        }
        declarations.apply(&element);
        // A `style` attribute applies after the rules.
        if let Some(style) = attribute(attrs, "style") {
            declarations.apply(&parse_declarations(style));
        }
        if matches!(name, "html" | "body") {
            // The reader keeps its own text size and its own margins.
            declarations.font_scale = None;
            declarations.width = None;
            declarations.max_width = None;
            declarations.margin_left = None;
            declarations.margin_right = None;
            declarations.padding_left = None;
            declarations.padding_right = None;
        }
        // A footnote `aside` prints as a small note, where the chapter has it: the caret,
        // Say All, flat review, and Find of a screen reader reach it
        // (`ReaderFootnoteEnd.dc.html`). A style
        // sheet that hides it for a popup does not hide it.
        let note = !parent.hidden && !parent.note && ryn_formats::footnote_aside(name, attrs);
        // The markup rule is the one of the shown text of a highlight
        // (`ryn_formats::ChapterText::shown_slice`), which shows a footnote `aside` too; a
        // style sheet can hide more.
        let hidden = parent.hidden
            || ((declarations.hidden == Some(true)
                || declarations.offscreen == Some(true)
                || declarations.invisible == Some(true))
                && !note)
            || ryn_formats::hidden_by_markup(name, attrs, in_math);
        let table_part = self.table_depth == 1 && TABLE_PARTS.contains(&name);
        let starts_math = name == "math" && !in_math && !hidden;
        let display_math = starts_math
            && attribute(attrs, "display").is_some_and(|d| d.eq_ignore_ascii_case("block"));
        // `display` makes an inline element a block, and a block a part of a line. The
        // elements of a table, a list, a picture, and the root keep their layout.
        let keeps_layout = table_part
            || display_math
            || in_math
            || self.table_depth > 0 && TABLE_PARTS.contains(&name)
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
            _ => BLOCK_TAGS.contains(&name) || table_part || display_math,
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
        // The frame keeps the alignment of the text: `start` and `end`. In a right-to-left
        // text, `right` is its start and `left` its end.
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
            rtl,
            border_left: parent.border_left,
            border_right: parent.border_right,
            border_bottom: false,
            border_at: parent.border_at,
            border_right_at: parent.border_right_at,
            block_at: if block {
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
        // An element inside a raised run is raised with it, whatever its own
        // `vertical-align`.
        if declarations.drop == Some(true) {
            run.drop = true;
        }
        if let Some(transform) = declarations.transform {
            run.transform = transform;
        }
        if matches!(name, "code" | "kbd" | "samp" | "tt" | "pre") {
            run.monospace = true;
        }
        // A line of an element (`text-decoration`) is under the text of the elements in it
        // too: an element in it cannot take it back. The bottom border of an element in a
        // line (`ins { border-bottom: thin dotted }`, the corrections of a transcriber) is
        // a line under its text too.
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
        if block {
            // A keyword of a size (`x-large`) is of the root, not of the parent.
            let base = if declarations.font_root == Some(true) {
                1.0
            } else {
                frame.scale
            };
            frame.scale = font_scale(base * declarations.font_scale.unwrap_or(1.0));
            // The ems of the book are of the text size of the block.
            declarations.scale_font_lengths(frame.scale);
            // A percentage is a part of the containing block: the column less the side
            // margins of the blocks around.
            declarations.scale_percent_lengths(
                (crate::css::COLUMN_EM
                    - parent.margin_left.max(0.0)
                    - parent.margin_right.max(0.0))
                .max(0.0),
            );
            if let Some(indent) = declarations.text_indent {
                // The layout takes the indent in the ems of the block: an indent in `pt`,
                // `px`, or `%` is a length of the page, as a margin is.
                frame.text_indent = if declarations.text_indent_font == Some(false) {
                    (indent / frame.scale).clamp(-crate::css::MAX_EM, crate::css::MAX_EM)
                } else {
                    indent
                };
            }
            // `all: inherit` gives the element the side margins of its parent.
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
            // A table cell takes its width from its column (`TableBuild`). An element as
            // wide as its text has no `width` of the book.
            let width = crate::css::used_width(declarations.width, declarations.max_width)
                .filter(|_| !TABLE_PARTS.contains(&name));
            // A list keeps its layout, but a list of `inline-block` is as wide as its
            // text, as a paragraph is.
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
                    // An `inline-block` goes where the text of its parent goes.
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
                self.flush();
                // The blocks before the element are not its blocks.
                frame.out_at = self.out.len();
                // A cell starts its own space: the margins of the table are outside it.
                let before = if table_part && matches!(name, "td" | "th") {
                    self.pending_fixed = 0.0;
                    0.0
                } else {
                    // A padding, a line at the top, and a box as wide as its text start
                    // a space that joins no margin.
                    let fixed_start = declarations.padding_top.is_some_and(|p| p > 0.0)
                        || shrink
                        || (!keeps_layout
                            && !TABLE_PARTS.contains(&name)
                            && declarations.border_top == Some(true));
                    self.split_line_below(fixed_start);
                    self.pending_before
                };
                let margin = if shrink {
                    // The margins of a box as wide as its text do not join the margins
                    // around it: its top margin adds to the bottom margin of the block
                    // before it.
                    let prior = match self.out.last_mut() {
                        Some(Out::Text(last)) => std::mem::take(&mut last.block.space_after),
                        _ => 0.0,
                    };
                    before.max(prior) + declarations.margin_top.unwrap_or(0.0).max(0.0)
                } else {
                    before.max(declarations.margin_top.unwrap_or(0.0))
                };
                let outside = self.pending_fixed + margin;
                // A border of a block of the book: a table draws its own lines.
                let side = |s: Option<bool>| s == Some(true);
                let borders = !keeps_layout && !TABLE_PARTS.contains(&name);
                let top_line = borders && side(declarations.border_top);
                // A padding, a line at the top, and a box as wide as its text do not join a
                // margin: the margins before them and after them add up.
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
                        // The top and the bottom line of a box without side lines start
                        // at its edge too, not at the margin of a paragraph in it.
                        frame.border_at = Some(edge);
                    }
                    if side(declarations.border_right) {
                        frame.border_right = true;
                        // A box of a width has no right edge in the margins of the column:
                        // its right line is beside its text.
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
            if note {
                self.open_note(&mut frame, attrs, position);
            }
        } else {
            // The product of the scales of the nested elements stays in its limits.
            // A keyword of a size (`x-large`) is of the root: a run of the scale of the
            // block gets the part of it that the block lacks.
            frame.run.scale = match (declarations.font_scale, declarations.font_root) {
                (Some(scale), Some(true)) => font_scale(scale / frame.scale),
                (scale, _) => font_scale(frame.run.scale * scale.unwrap_or(1.0)),
            };
            // The left margin of an element in a line (the indent of a line of verse after a
            // `br`) is room before its text: em spaces and an en space, which are no text.
            let room =
                declarations.margin_left.unwrap_or(0.0) + declarations.padding_left.unwrap_or(0.0);
            let halves = (room * 2.0).round().clamp(0.0, 40.0) as usize;
            if halves > 0 && !hidden && !keeps_layout {
                let generated = self.pending_generated.get_or_insert_with(String::new);
                generated.extend(std::iter::repeat_n('\u{2003}', halves / 2));
                if halves % 2 == 1 {
                    generated.push('\u{2002}');
                }
            }
        }
        match name {
            "ul" | "ol" => {
                // The marker of a browser: numbers in an `ol`, a disc in a `ul`, a circle in
                // a `ul` in a list, and a square in a `ul` in two lists.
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
                frame.list = Some(List {
                    ordered: name == "ol",
                    style,
                    next: attribute(attrs, "start")
                        .and_then(|s| s.parse().ok())
                        .unwrap_or(1),
                    id: self.list_items.len() as u32,
                    items: 0,
                });
                self.list_items.push(0);
            }
            // An item of another `display` than `list-item` has no marker.
            "li" if declarations.list_item == Some(false) => {}
            "li" => {
                // The style of the item itself, else of its list.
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
                    list.next = list.next.saturating_add(1);
                    list.items = list.items.saturating_add(1);
                    if let Some(count) = self.list_items.get_mut(list.id as usize) {
                        *count = list.items;
                    }
                } else {
                    frame.marker = own.unwrap_or(ListStyle::Disc).marker(1);
                }
                // A marker inside its item is the first text of the item: no text of the
                // book.
                if frame.list_inside
                    && let Some(marker) = frame.marker.take()
                {
                    let generated = self.pending_generated.get_or_insert_with(String::new);
                    generated.push_str(&marker);
                    generated.push(' ');
                }
            }
            "a" => {
                if let Some(href) = attribute(attrs, "href")
                    && let Some(target) = (self.resolver.link)(href)
                {
                    let role = attribute(attrs, "role").unwrap_or_default();
                    // The first link to each fragment labels the printed note of the
                    // fragment (`open_note`): a map, so that many notes do not search the
                    // links.
                    if let Some((_, fragment)) = href.rsplit_once('#') {
                        self.first_links
                            .entry(ryn_parse::percent::decode(fragment))
                            .or_insert(self.links.len());
                    }
                    self.links.push(LinkBuild {
                        target,
                        href: href.to_owned(),
                        id: attribute(attrs, "id").map(str::to_owned),
                        noteref: types.contains(&"noteref") || role == "doc-noteref",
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
        // The letter space of the element is a length of its text size, or of the page.
        let scale = frame.scale * frame.run.scale;
        if let Some((space, font)) = declarations.letter_space {
            frame.letter_body = if font { space * scale } else { space };
        }
        frame.run.letter_space = (frame.letter_body / scale * 100.0)
            .round()
            .clamp(0.0, f32::from(MAX_LETTER_SPACE)) as u8;
        // The text of an `rt` is the reading of the base before it in its `ruby`
        // (`close_ruby`); `rt` stays hidden text.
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
                // The `rt` of an `rtc` is a second annotation: the reader shows only the
                // first.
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

    /// The start of a footnote that the chapter prints (`ReaderFootnoteEnd.dc.html`): a
    /// short rule before the first note of a group, the small left-aligned text of the note,
    /// and its label as the marker of its first block: the text of the reference that points
    /// to the note in the chapter ("1"; at most [`MAX_NOTE_LABEL_CHARS`] characters), else
    /// the number of the note in the chapter. The text of the note has no indent. No rule
    /// comes at the top of a chapter or in a table. A note stays at its place in the markup,
    /// because the pages, Find, and the selection need the canonical offsets in order. The
    /// usual EPUB has its asides at the end of the chapter, so the notes print there.
    fn open_note(&mut self, frame: &mut Frame, attrs: &[(&str, String)], position: usize) {
        self.notes = self.notes.saturating_add(1);
        if self.table.is_none() && !self.out.is_empty() && self.note_end != Some(self.out.len()) {
            self.out.push(Out::Rule(position as u32, None, None));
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

    /// The `::before` and the `::after` of an element that opens. A `::before` of no
    /// text, with a border, of a block element is a rule before the element (the rules
    /// between the paragraphs of a colophon). A text of a `::before` shows before the first
    /// character of the element; a text of an `::after`, after the last. The text is the
    /// strings and the escapes of `content`, at most 64 bytes (`MAX_CONTENT_BYTES` of
    /// `css.rs`). It is not in the canonical text of the chapter: a selection, a highlight,
    /// the find, and Listen do not see it.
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
                // The rule is inside its element: the top margin of the element is above
                // it, and the text of the element starts after it. A `::before` has no
                // margin in the style of a browser.
                let element = self.take_before();
                let space = match rule_space(&before) {
                    Some([top, bottom]) => {
                        Some([element + top.unwrap_or(0.0), bottom.unwrap_or(0.0)])
                    }
                    None if element > 0.0 => Some([element.max(0.8), 0.8]),
                    None => None,
                };
                self.emit(Out::Rule(
                    position as u32,
                    crate::css::used_width(before.width, before.max_width),
                    space,
                ));
            } else if let Some(text) = before.content.filter(|t| !t.is_empty()) {
                self.pending_generated
                    .get_or_insert_with(String::new)
                    .push_str(&text);
            }
        }
        frame.after = after
            .filter(shown)
            .and_then(|after| after.content)
            .filter(|t| !t.is_empty());
    }

    /// What the style of the book gives a table, its rows, its cells, and its `col`
    /// elements: the widths, the spans, the borders, and the place of the table.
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
        // The space before the table: its top margin and the margins that join it.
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
        // The top and the bottom line of a row or a row group, which show in a table of
        // one grid of borders.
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
                // `border="1"` draws the sides of the table and of each cell; `rules`
                // chooses the sides of the cells.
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
                // The blocks of the cells take their widths from their columns, and the
                // table takes the margins: a cell starts at its column.
                frame.width = None;
                frame.place = BlockPlace::Start;
                let margins = [frame.margin_left.max(0.0), frame.margin_right.max(0.0)];
                table.margins = Some(margins).filter(|m| *m != [0.0, 0.0]);
                frame.margin_left = 0.0;
                frame.margin_right = 0.0;
                // The table is inside the lines of a box of a border around it: the top
                // line of the box is over a table at its start, and the sides go on
                // beside it. The blocks of the cells draw no line.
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
                table.row_middle = style.middle;
            }
            "thead" | "tbody" | "tfoot" => {
                table.end_group();
                table.group = Some((table.rows.len(), across));
                // The style of a browser centres the rows of a row group
                // (`tbody { vertical-align: middle }`).
                table.group_middle = Some(style.middle.unwrap_or(true));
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
                // A cell takes the `vertical-align` of its row, as the style of a browser
                // gives it (`td { vertical-align: inherit }`).
                table.cell_middle = style
                    .middle
                    .or(table.row_middle)
                    .or(table.group_middle)
                    .unwrap_or(false);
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

    /// The size and the place that the style of the book gives a picture: its own
    /// `width`, `height`, `max-width`, and `float`, else the `float` of its block. The HTML
    /// attributes `width` and `height` count as sizes in pixels. A percentage of a block
    /// of a known width is a part of that width.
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
        // An `image` of an `svg` of a width (the cover of a book of Project Gutenberg,
        // `width="100%"`) takes the width of the `svg`, not the units of its own `width`.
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
                // A height in percent is a part of the height of the parent.
                (Some(Length::Percent(part)), Some(Length::Em(whole))) => {
                    Some(Length::Em(part * whole / 100.0))
                }
                (height, _) => height,
            }
            .or_else(|| svg_width.is_none().then(|| pixels("height")).flatten()),
            // A `max-width` in percent is a part of the width of the block of the picture
            // (`figure img { max-width: 100% }` in a figure of `width: 45%`).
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
                // A picture in a line goes where the alignment of the book puts the line;
                // without one, the reader centres it.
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

    /// Images, rules, line breaks, and table structure.
    fn open_special(
        &mut self,
        name: &str,
        attrs: &[(&str, String)],
        position: usize,
        style: &Declarations,
    ) {
        match name {
            "img" | "image" => {
                let src = attribute(attrs, "src")
                    .or_else(|| attribute(attrs, "xlink:href"))
                    .or_else(|| attribute(attrs, "href"));
                if let Some(info) = src.and_then(|s| (self.resolver.image)(s)) {
                    let sized = self.image_style(attrs, style);
                    // The text after a picture in its paragraph goes on: no indent.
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
                    // The picture is between the side margins of the blocks around it.
                    let around = self
                        .stack
                        .get(self.top().block_at)
                        .unwrap_or_else(|| self.top());
                    let margins = Some([around.margin_left.max(0.0), around.margin_right.max(0.0)])
                        .filter(|m| *m != [0.0, 0.0]);
                    // The margins above the picture are above it, not under it.
                    let before = self.take_before()
                        + style.margin_top.unwrap_or(0.0).max(0.0)
                        + style.padding_top.unwrap_or(0.0).max(0.0);
                    self.emit(Out::Image(ImageBlock {
                        path: info.path,
                        width: info.width,
                        height: info.height,
                        // An empty `alt` stays: it marks a decoration.
                        alt: attrs
                            .iter()
                            .find(|(n, _)| n.eq_ignore_ascii_case("alt"))
                            .map(|(_, v)| v.trim().to_owned()),
                        offset: position as u32,
                        after_text,
                        space_before: Some(before).filter(|b| *b > 0.0),
                        margins,
                        ..sized
                    }));
                }
            }
            "hr" => {
                self.flush();
                // An `hr` of no width, or of borders of no style and no background, shows
                // no line in a browser: only its margins stay. They do not join each other
                // (the `overflow: hidden` of an `hr` of a browser): each joins the margin
                // of the block on its side.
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
                // The margin of the book, else the space of the reader. The top margins of
                // the elements that start with the rule join its own (a rule in a `div` of
                // `margin: 2em 0`).
                let around = self.take_before();
                let space = match rule_space(style) {
                    Some([top, bottom]) => {
                        Some([around.max(top.unwrap_or(0.8)), bottom.unwrap_or(0.8)])
                    }
                    None if around > 0.0 => Some([around.max(0.8), 0.8]),
                    None => None,
                };
                self.emit(Out::Rule(
                    position as u32,
                    crate::css::used_width(style.width, style.max_width),
                    space,
                ));
            }
            "br" => {
                self.pending_space = None;
                if std::mem::take(&mut self.after_inline_block) && self.current.is_none() {
                    return;
                }
                match &mut self.current {
                    Some(block) if block.runs.iter().any(|r| r.is_some()) => {
                        block.runs.push(None);
                    }
                    // A `br` that ends no text is an empty line at the start of the next
                    // text, as in a browser: a `br` between two blocks, or at the start
                    // of a block.
                    _ => {
                        self.space_after_picture = true;
                        self.pending_breaks = (self.pending_breaks + 1).min(MAX_EMPTY_LINES);
                        // A `br` after a block in its element is between two blocks.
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
                    table.row = Some(Vec::new());
                }
            }
            "td" | "th" if self.table_depth == 1 => {
                // The `br` elements of a cell stay in it.
                self.pending_breaks = 0;
                if let Some(table) = &mut self.table {
                    table.cell = Some(Vec::new());
                    table.cell_header = name == "th";
                }
            }
            _ => {}
        }
    }

    /// Makes the box as wide as its text `shrink`, whose blocks start at `out_at`, as wide as
    /// its `max-width` (`width`) if it holds a table (a play in the epigraph of a chapter of
    /// Standard Ebooks, `display: table` of `max-width: 80%` around a table of
    /// `width: 100%`): a table of a width in percent fills the box, as in a browser, and the
    /// text blocks of the box take its width, so a citation of `text-align: right` is at
    /// the right edge of the table.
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
        // A hidden element did not start a table (`open_special`), so its end does not
        // end one: a hidden table in a cell keeps the outer table.
        if frame.hidden {
            return;
        }
        if let Some(text) = frame.after
            && let Some(block) = &mut self.current
            && let Some(Some(run)) = block.runs.last_mut()
        {
            run.after.get_or_insert_with(String::new).push_str(&text);
        }
        if frame.block {
            self.flush();
            self.after_inline_block = frame.inline_block;
            // The `br` elements of a block of no text (`<p><br/></p>`) are empty lines
            // between the blocks around it, not the first lines of the next block. Its
            // margins do not join across its lines: its top margin is above them, and its
            // bottom margin joins the margin of the next block.
            let only_lines = self.pending_breaks > 0 && self.breaks_at == at;
            if only_lines {
                self.breaks_at = usize::MAX;
                self.pending_fixed += std::mem::take(&mut self.pending_before);
                self.pending_before = frame.margin_bottom;
            }
            // The element is a box as wide as its text of its own, not a block in one.
            let own_box = frame.shrink.is_some() && frame.shrink != self.top().shrink;
            // The last block of an open cell, else of the chapter.
            let in_cell = self
                .table
                .as_mut()
                .filter(|_| self.table_depth == 1)
                .and_then(|table| table.cell.as_mut())
                .and_then(|cell| cell.last_mut())
                .map(|last| &mut last.block);
            // In a table, a cell of no block gives its space to no block outside it.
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
                // A padding and a line at the bottom do not join a margin: the margin of
                // the last block is inside them.
                let inside = last.space_after + frame.padding_bottom;
                // A box as wide as its text joins no margin: its margins and the margins
                // in it add to the space before the next block.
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
            // A table at the end of a box of a border: the bottom line of the box is
            // under it, below its bottom margin and the padding of the box.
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
            // The bottom margin of an element that ends with a rule joins the space below
            // the rule (a rule in a `div` of `margin: 2em 0`), as its top margin joins the
            // space above it.
            if frame.margin_bottom > 0.0
                && self.table.is_none()
                && frame.out_at < self.out.len()
                && let Some(Out::Rule(_, _, space)) = self.out.last_mut()
            {
                let [top, bottom] = space.unwrap_or([0.8, 0.8]);
                *space = Some([top, bottom.max(frame.margin_bottom)]);
            }
        }
        // An item of a list that adds no block shows its marker on a line of its own, after
        // the markers of the empty items around it (`ol` lists of one empty item each,
        // whose markers are a signature).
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
                }));
                self.flush();
            }
        }
        if frame.note && !self.stack.last().is_some_and(|parent| parent.note) {
            self.note_end = Some(self.out.len());
        }
        match name {
            "td" | "th" if self.table_depth == 1 => {
                // The `br` elements of a cell stay in it.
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
                    table
                        .row_middles
                        .push(std::mem::take(&mut table.cell_middle));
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
            // The block takes its properties from the innermost block element, and the
            // marker of the innermost element whose marker is not taken yet. Both are kept
            // as the frames open, so a deep stack is not searched for each block.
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
            // The first text of an item is the first text of the items around it whose
            // markers are not taken: their markers go before its marker, on its line, as
            // the markers of the empty items in it go after.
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
                .map(|list| ListPlace {
                    list: list.id,
                    item: list.items,
                    // The count is known when the chapter ends (`finish`).
                    items: 0,
                    ordered: list.ordered,
                })
                .collect();
            // The text after a display formula goes on its paragraph: no indent. A printed
            // footnote is left-aligned, without an indent, whatever its paragraphs ask.
            // The text after a block in its element (a centred equation of `display:
            // block` in a paragraph) is not the first line of the element: no indent.
            let after_display = self.after_display.take() == Some(self.top().block_at);
            if after_display
                && self.table.is_none()
                && let Some(Out::Image(image)) = self.out.last_mut()
                && image.after_text.is_some()
            {
                image.after_text = Some(match self.space_after_picture {
                    true => PictureEnd::Space,
                    false => PictureEnd::Letter,
                });
            }
            let goes_on = after_display || block_frame.out_at < self.out.len();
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
                        // The padding and the margins inside the box are inside its line.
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
            });
        }
        self.current
            .as_mut()
            .expect("the branch above fills `current`")
    }

    /// The ink of the text of the innermost element. A language is kept only if it is not
    /// the language of the chapter.
    fn ink(&self) -> Ink {
        let top = self.top();
        Ink {
            style: top.run,
            link: top.link,
            lang: top.ink_lang.clone(),
            formula: top.formula,
        }
    }

    /// Adds a character to the block. `before` is the text of a `::before` that shows
    /// before it: the character then starts a run.
    fn push_char(&mut self, c: char, position: usize, ink: Ink, before: Option<String>) {
        if let Some(index) = ink.link {
            self.links[index].text.push(c);
        }
        self.after_inline_block = false;
        let breaks = std::mem::take(&mut self.pending_breaks);
        // The empty lines of a `br` in the block of the text are its first lines; the
        // empty lines of a `br` outside it (between two blocks) are above it.
        let inside = breaks > 0 && self.top().block_at == self.breaks_at;
        let block = self.start_block();
        if inside {
            block
                .runs
                .extend(std::iter::repeat_n(None, breaks as usize));
        } else if breaks > 0 {
            block.block.lines_before = (block.block.lines_before + breaks).min(MAX_EMPTY_LINES);
        }
        if before.is_none()
            && let Some(Some(run)) = block.runs.last_mut()
            && run.ink == ink
            && run.after.is_none()
            && run.ruby.is_none()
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
        }));
    }

    /// Adds to the source of the formula that is open, if any.
    fn math_source(&mut self, write: impl FnOnce(&mut String)) {
        if let Some(math) = &self.math
            && let Some(formula) = self.formulas.get_mut(math.index)
        {
            write(&mut formula.mathml);
        }
    }

    /// The end of an element of a formula. The end of the `math` element ends the
    /// formula: its range, and its description from an annotation of plain text.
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
        // White space between the elements of a formula is no text of MathML: a space at
        // the end of the formula is no part of it. The white space after the `math`
        // element gives the space between the formula and the next word.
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
        // Only the white space of CSS collapses: a no-break space (a run of them indents
        // a line of verse) and a hair space (before an ellipsis) stay.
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
                // Each line break shows, also the second of a blank line; a line break at
                // the start of a block does not.
                if let Some(block) = &mut self.current
                    && !block.runs.is_empty()
                {
                    block.runs.push(None);
                }
                self.pending_space = None;
            } else if white_space == WhiteSpace::Pre {
                // A space between two words can break the line; the layout keeps the room
                // of a space at the start of a line or after another space.
                if c != '\r' {
                    self.pending_space = None;
                    let after_word = self.current.as_ref().is_some_and(|b| {
                        matches!(b.runs.last(), Some(Some(run))
                            if run.text.ends_with(|last: char| !last.is_whitespace()))
                    });
                    let mut ink = self.ink();
                    ink.style.keep_spaces = !after_word;
                    self.push_char(c, position, ink, None);
                }
            } else if has_text && self.pending_space.is_none() {
                self.pending_space = Some((position, self.ink()));
            }
            return;
        }
        if let Some((space, ink)) = self.pending_space.take() {
            self.push_char(' ', space, ink, None);
        }
        let before = self.pending_generated.take();
        if before.is_none() && self.extend_run(c, position) {
            return;
        }
        let ink = self.ink();
        self.push_char(c, position, ink, before);
    }

    /// The canonical end of the text of the block that is open, if it has text.
    fn text_end(&self) -> Option<usize> {
        self.current
            .as_ref()?
            .runs
            .last()?
            .as_ref()
            .map(|run| run.start + run.chars)
    }

    /// Ends the frame at `at` of the stack for ruby: the end of an `rt` gives its reading
    /// to the base before it; the end of a `ruby` ends it.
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
        let Some(runs) = self.current.as_mut().map(|b| &mut b.runs) else {
            return;
        };
        if end <= start {
            // An `rt` after the `rt` of the bases of `rb` elements: its reading goes on the
            // reading of those bases. Another `rt` without a base of its own does not show.
            let ends_base = rb
                && matches!(runs.last(), Some(Some(run))
                    if run.ruby.is_some() && run.start + run.chars == end && run.start >= open);
            let head = runs
                .iter_mut()
                .rev()
                .map_while(Option::as_mut)
                .find(|run| run.ruby.as_ref().is_none_or(|r| !r.is_empty()));
            if ends_base && let Some(before) = head.and_then(|run| run.ruby.as_mut()) {
                let room = MAX_RUBY_CHARS.saturating_sub(before.chars().count());
                before.extend(reading.chars().take(room));
            }
            return;
        }
        // The runs of the base: the runs after the last line break that end after its
        // start.
        let mut first = runs.len();
        while first > 0 && matches!(&runs[first - 1], Some(run) if run.start + run.chars > start) {
            first -= 1;
        }
        if runs[first..].iter().flatten().any(|run| run.ruby.is_some()) {
            // A base that a reading has already shows the reading after it, in
            // parentheses, as a browser without ruby does.
            if let Some(Some(run)) = runs.last_mut() {
                run.after
                    .get_or_insert_with(String::new)
                    .push_str(&format!("({reading})"));
            }
            return;
        }
        // The base starts inside its first run, after the space of the markup before it.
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
        // The space of the markup between two bases of one `ruby` does not show, as in a
        // browser.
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
            };
            run.text.truncate(split);
            run.chars = head;
            first += 1;
            runs.insert(first, Some(base));
        }
        // The first run of the base holds the reading; the other runs of the base go on
        // under it (`StyledRun::ruby`).
        for (index, run) in runs[first..].iter_mut().flatten().enumerate() {
            run.ruby = Some(if index == 0 {
                reading.clone()
            } else {
                String::new()
            });
        }
    }

    /// Adds `c` to the last run if the run goes on with the ink of the innermost element:
    /// the common case of `push_char`, without a copy of the ink for each character.
    /// Returns false if `push_char` must add the character.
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
        if run.after.is_some() || run.ruby.is_some() || run.start + run.chars != position {
            return false;
        }
        // The run that the frame made or extended last has its ink: the ink is compared
        // once for each run and frame, not for each character.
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
        // A link is a footnote reference if the book marks it as one, or if its text is a
        // short number or symbol; either way only if its target has note text.
        let footnotes: Vec<Option<String>> = self
            .links
            .iter()
            .map(|link| {
                let text = link.text.trim();
                let short_mark = text.chars().count() <= 4
                    && !text.is_empty()
                    && text
                        .chars()
                        .all(|c| c.is_ascii_digit() || "*†‡§¶[]()".contains(c));
                if link.noteref || short_mark {
                    (self.resolver.footnote)(&link.href, link.id.as_deref())
                } else {
                    None
                }
            })
            .collect();
        // One target for each link, with its footnote: the runs of the link share it.
        let targets: Vec<Arc<LinkTarget>> = self
            .links
            .iter()
            .zip(footnotes)
            .map(|(link, footnote)| {
                Arc::new(LinkTarget {
                    footnote,
                    ..link.target.clone()
                })
            })
            .collect();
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
                        link: run.ink.link.and_then(|i| targets.get(i)).cloned(),
                        lang: run.ink.lang.map(|lang| lang.to_string()),
                        formula: run.ink.formula,
                        before: run.before,
                        after: run.after,
                        ruby: run.ruby,
                    }),
                })
                .collect();
            // The last `br` of a block ends its last line; a `br` before it is an empty
            // line, as in a browser.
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
                Out::Image(image) => RenderBlock::Image(image),
                Out::Rule(offset, width, space) => RenderBlock::Rule {
                    offset,
                    width,
                    space,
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

/// The render tree of a chapter, with its language and its formulas.
pub fn build_chapter(html: &str, resolver: &Resolver) -> Built {
    build_chapter_with(html, resolver, None)
}

/// [`build_chapter`], with the sheets of the chapters before (`parsed`): a chapter with
/// the sheets of the chapter before does not read their CSS again.
pub fn build_chapter_with(html: &str, resolver: &Resolver, parsed: Option<&ParsedSheets>) -> Built {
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
        pending_css: Some(Vec::new()),
        parsed,
        stack: vec![root],
        ancestry: Ancestry::default(),
        out: Vec::new(),
        current: None,
        pending_space: None,
        frames_made: 0,
        pending_generated: None,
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
        sheets: HashSet::new(),
        markers: Vec::new(),
        lists: Vec::new(),
        deep: Vec::new(),
        chapter_lang: None,
        formulas: Vec::new(),
        math: None,
        after_display: None,
        space_after_picture: false,
        list_items: Vec::new(),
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
            // The walk ends the elements in the reverse order of their start, so the
            // elements deeper than `MAX_DEPTH` end before any element with a frame.
            if !builder.deep.is_empty() {
                if builder.deep.last().is_some_and(|n| n.as_str() == name) {
                    builder.deep.pop();
                }
            } else if builder.stack.last().is_some_and(|f| &*f.name == name) {
                builder.close(name, position);
            }
        }
        WalkEvent::Char { c, position } => builder.char(c, position),
        // The CSS of an XHTML chapter can have references, for example `&gt;` for the `>`
        // of a child selector.
        WalkEvent::Style(css) => builder.add_css(ryn_parse::entities::decode_sheet(css)),
    });
    builder.finish()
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
    /// The links that the labels of the printed notes looked at, for a test of their cost.
    static LABEL_LOOKS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}
