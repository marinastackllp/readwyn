//! One chapter of a book, ready for the reader to lay out: its blocks of text, its images,
//! and its highlights.

use std::path::PathBuf;
use std::sync::Arc;

use serde::{Deserialize, Serialize};

use crate::HighlightColor;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum TextAlignment {
    #[default]
    Start,
    Center,
    End,
    Justify,
}

/// A length of the style of a book: ems of the text of the block, or a percentage of the
/// width of the column (or of the cell that holds the block).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Length {
    Em(f32),
    Percent(f32),
}

impl Length {
    /// The length in pixels, for text of `em` pixels in a column `width` pixels wide.
    pub fn resolve(self, em: f32, width: f32) -> f32 {
        match self {
            Length::Em(value) => value * em,
            Length::Percent(value) => value / 100.0 * width,
        }
    }
}

/// The case of the letters of a run, from `text-transform`. The canonical text keeps the
/// letters of the book: only the shown letters change.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum TextTransform {
    #[default]
    None,
    Uppercase,
    Lowercase,
    /// The first letter of each word in upper case.
    Capitalize,
}

impl TextTransform {
    pub fn is_none(&self) -> bool {
        *self == TextTransform::None
    }
}

/// Where a block that is narrower than its column goes: from `margin: auto`, or an
/// `inline-block` in a centred parent.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum BlockPlace {
    #[default]
    Start,
    Center,
    End,
}

impl BlockPlace {
    pub fn is_start(&self) -> bool {
        *self == BlockPlace::Start
    }
}

/// The role of a text block. The renderer gives each role its own spacing and size.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum BlockRole {
    #[default]
    Paragraph,
    /// A heading of level 1 to 6.
    Heading(u8),
    ListItem,
    Preformatted,
    Caption,
}

#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
pub struct RunStyle {
    pub italic: bool,
    pub bold: bool,
    /// The weight 500 (`font-weight: 500` to 599), between the regular weight and `bold`.
    /// The run draws in the medium face of the family (`FontWeight::MEDIUM`): Literata has
    /// `Literata-Medium`, the chapter title of `.prose h2`. A family without a medium face
    /// shows the nearest face. A run that is also `bold` is bold.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub medium: bool,
    pub small_caps: bool,
    pub monospace: bool,
    pub superscript: bool,
    pub subscript: bool,
    pub underline: bool,
    pub strikethrough: bool,
    /// A line over the text (`text-decoration: overline`): the vinculum of a formula.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub overline: bool,
    /// The size relative to the block's text, for example 0.85 for `small`. 1 is normal.
    pub scale: f32,
    /// The case of the shown letters (`text-transform`).
    #[serde(default, skip_serializing_if = "TextTransform::is_none")]
    pub transform: TextTransform,
    /// The run is raised by a line (`vertical-align: 100%`), as the first part of a
    /// dropped line of a poem: the line ends after it, and the text after it goes on in
    /// the next line, where the run ends.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub drop: bool,
    /// The book turns off the hyphenation of the reader (`hyphens: none` or `manual`, also
    /// `-webkit-hyphens` and `-epub-hyphens`): a word of the run breaks only after its own
    /// hyphen.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub no_hyphenation: bool,
    /// The extra space after each letter that the book gives (`letter-spacing`), in
    /// hundredths of an em of the run, at most [`MAX_LETTER_SPACE`]. The reader adds it
    /// to the letter space of the Text panel. 0 if the book gives none.
    #[serde(default, skip_serializing_if = "no_letter_space")]
    pub letter_space: u8,
    /// White space of the book that does not collapse (`white-space: pre`), at the start of
    /// a line or after another space: it keeps its room, and the line does not break there.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub keep_spaces: bool,
}

/// The largest letter space of a book (`RunStyle::letter_space`): 0.5 em. A larger
/// space tears the words of a heading apart (a decision of the owner). The space of the
/// book adds to the letter space of the Text panel.
pub const MAX_LETTER_SPACE: u8 = 50;

fn no_letter_space(value: &u8) -> bool {
    *value == 0
}

/// The smallest font scale of a run or a block (`RunStyle::scale`, `TextBlock::scale`).
pub const MIN_FONT_SCALE: f32 = 0.125;

/// The largest font scale of a run or a block. The style of a book multiplies the font
/// size of each nested element, so without a limit 100 nested elements of `font-size:
/// 250%` give a scale that overflows `f32`.
pub const MAX_FONT_SCALE: f32 = 8.0;

/// `scale` inside [`MIN_FONT_SCALE`]..=[`MAX_FONT_SCALE`]: an infinite scale is the
/// largest one. A scale that is not a positive number (NaN, 0, or a negative scale) is 1.
pub fn font_scale(scale: f32) -> f32 {
    if scale > 0.0 {
        scale.clamp(MIN_FONT_SCALE, MAX_FONT_SCALE)
    } else {
        1.0
    }
}

/// Where a link goes: a place inside the book, or an address outside it.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct LinkTarget {
    /// The spine index of the target chapter.
    pub chapter: u32,
    /// The canonical-text offset of the target in that chapter.
    pub offset: u32,
    /// The text of the footnote, if the link is a footnote reference.
    pub footnote: Option<String>,
    /// The address of a link that leaves the book: an `http:`, `https:`, or `mailto:`
    /// address, as the book gives it. The system opens it, and `chapter` and
    /// `offset` do not count.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub web: Option<String>,
}

/// The longest address of a link that leaves the book, in bytes.
pub const MAX_WEB_LINK_BYTES: usize = 2048;

/// The address that a link of a book to `href` opens outside the book, if the reader
/// opens one: an `http:`, `https:`, or `mailto:` address (the scheme in any case), with
/// something after the scheme, without white space or control characters inside, and at
/// most [`MAX_WEB_LINK_BYTES`] long. The white space around `href` does not count. Another
/// scheme (`javascript:`, `file:`, `data:`, ...) gives `None`: such a link stays text.
pub fn web_link_address(href: &str) -> Option<&str> {
    let address = href.trim();
    if address.len() > MAX_WEB_LINK_BYTES
        || address.chars().any(|c| c.is_whitespace() || c.is_control())
    {
        return None;
    }
    let (scheme, rest) = address.split_once(':')?;
    let rest = match scheme.to_ascii_lowercase().as_str() {
        "http" | "https" => rest.strip_prefix("//")?,
        "mailto" => rest,
        _ => return None,
    };
    (!rest.is_empty()).then_some(address)
}

/// A run of text with one style. The characters of `text` are the characters of the
/// chapter's canonical text from `start` on, one by one.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct StyledRun {
    pub text: String,
    pub start: u32,
    pub style: RunStyle,
    /// The target of the link that the run is a part of. The runs of one link share it,
    /// with the text of its footnote: a link of many runs holds one copy.
    pub link: Option<Arc<LinkTarget>>,
    /// The language of the run (`xml:lang`, else `lang`, of the nearest element that has
    /// one), if it is not the language of the chapter ([`RenderChapter::lang`]). The case of
    /// a tag does not matter. A run ends where the language changes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lang: Option<String>,
    /// The index in [`RenderChapter::formulas`] of the formula that the run is a part of.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub formula: Option<u32>,
    /// The text that the style of the book shows before the run (`::before` and its
    /// `content`). It is no character of the canonical text: a hit test, a selection, and
    /// a highlight do not reach it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub before: Option<String>,
    /// The text that the style of the book shows after the run (`::after`), as `before`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub after: Option<String>,
    /// The reading of ruby over the base that starts with the run: the text of the `rt`
    /// after the base, at most [`MAX_RUBY_CHARS`] characters. An empty reading marks a run
    /// that goes on with the base of the run before it (a base of two styles, `2H<sub>2</sub>`).
    /// The reading is no character of the canonical text, as `before`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ruby: Option<String>,
}

/// The most characters of the reading of one ruby base (`StyledRun::ruby`): a longer
/// reading is cut.
pub const MAX_RUBY_CHARS: usize = 64;

/// The place of a text block in one list: the block is a part of item `item` (from 1)
/// of a list of `items` items.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ListPlace {
    /// The number of the list in the chapter, from 0, in the order of the starts.
    pub list: u32,
    pub item: u32,
    pub items: u32,
    pub ordered: bool,
}

/// A formula of a chapter: a MathML `math` element (`RenderChapter::formulas`). The runs
/// of its text name it ([`StyledRun::formula`]), so a run ends at the edges of a formula.
/// The canonical text of the formula is the text of its elements, without its
/// `annotation` and `annotation-xml`. The reader draws the formula in place of that text,
/// and a screen reader and Listen speak its words.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct Formula {
    /// The canonical-text range of the formula.
    pub start: u32,
    pub end: u32,
    /// The markup of the `math` element, with its annotations, as XML. Element and
    /// attribute names lose their namespace prefix.
    pub mathml: String,
    /// The description from the publisher: `aria-label`, else `alttext`, else the text of
    /// an `annotation` with `encoding="text/plain"`.
    pub description: Option<String>,
    /// True for a formula of its own (`display="block"`), false for one in a line.
    pub block: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Inline {
    Text(StyledRun),
    LineBreak,
}

/// A block of text: a paragraph, a heading, a list item, or a table cell.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct TextBlock {
    pub role: BlockRole,
    pub align: TextAlignment,
    /// The alignment of the last line, and of each line before a forced break
    /// (`text-align-last`); `None` follows `align`, with a justified block's last line at
    /// the start.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub align_last: Option<TextAlignment>,
    /// The indent of the first line, in ems.
    pub text_indent: f32,
    /// The indent of the whole block from the left, in ems (block quotes and lists).
    pub margin_left: f32,
    /// The space before and after the block, in ems.
    pub space_before: f32,
    pub space_after: f32,
    /// The empty lines above the block, each one line of the text: the `br` elements
    /// between it and the block before, which end no text. A `br` that ends no text is an
    /// empty line, as in a browser. A paragraph of only `br` elements gives its empty lines
    /// to the next block, above it. The `br` elements of a table cell stay in the cell. A
    /// block has at most 16 such empty lines (`MAX_EMPTY_LINES` in
    /// `crates/ryn-reader/src/tree.rs`).
    #[serde(default, skip_serializing_if = "no_lines")]
    pub lines_before: u32,
    /// The text size relative to the body text, for example 1.6 for a top heading.
    pub scale: f32,
    /// A list marker, for example `•` or `3.`.
    pub marker: Option<String>,
    /// The left margin of the list item of the marker, in ems, if the block is deeper in
    /// the item (a quotation that starts an item): the marker goes before the item, not
    /// before the block.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub marker_indent: Option<f32>,
    pub inlines: Vec<Inline>,
    /// The list items that hold the block, the outermost list first. Empty outside a list.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub lists: Vec<ListPlace>,
    /// The indent of the whole block from the right, in ems.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub margin_right: f32,
    /// The largest width of the block (`width`, `max-width`), if the book gives one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub width: Option<Length>,
    /// Where the block goes if it is narrower than its column.
    #[serde(default, skip_serializing_if = "BlockPlace::is_start")]
    pub place: BlockPlace,
    /// The lines of a border of the book around the block: a box of a note, a line at the
    /// side of a quotation.
    #[serde(default, skip_serializing_if = "BlockBorder::is_none")]
    pub border: BlockBorder,
    /// The side that the block floats to (`float`): the block after it starts beside it,
    /// as the label of a note beside its text.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub float: Option<BlockPlace>,
    /// The block is a part of an element as wide as its text (`display: inline-block`,
    /// `display: table`): the blocks of one number share one column, as wide as their
    /// widest line and at most `width`, in their `place`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shrink: Option<u32>,
}

/// The sides of a text block that have a line of a border (`TextBlock::border`). The blocks
/// of one element of a border share its sides: its first block has its top, and its last
/// block its bottom.
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
pub struct BlockBorder {
    pub top: bool,
    pub bottom: bool,
    pub left: bool,
    pub right: bool,
    /// The left edge of the box of the element of the border, in ems from the left of the
    /// column: its margin, before its padding. The left line of each block of the box is
    /// there, also of a block of a larger margin. `None`: the line is
    /// 0.5 em left of the text of the block.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub left_at: Option<f32>,
    /// The right edge of the box of the element of the border, in ems from the right of
    /// the column: its right margin, before its padding. The right line of each block of
    /// the box is there. `None`: the line is 0.5 em right of the text of the block.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub right_at: Option<f32>,
    /// The space between the top line and the text, in ems: the padding of the box and the
    /// margins of the blocks in it (a margin does not join through a border). 0 keeps the
    /// small gap of the reader.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub pad_top: f32,
    /// The space between the text and the bottom line, in ems, as `pad_top`.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub pad_bottom: f32,
}

impl BlockBorder {
    pub fn is_none(&self) -> bool {
        !(self.top || self.bottom || self.left || self.right)
    }
}

fn is_zero(value: &f32) -> bool {
    *value == 0.0
}

impl TextBlock {
    /// The canonical-text offset of the block's first character, if it has text.
    pub fn start(&self) -> Option<u32> {
        self.inlines.iter().find_map(|i| match i {
            Inline::Text(run) => Some(run.start),
            Inline::LineBreak => None,
        })
    }
}

/// What follows a picture in the text of a paragraph.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum PictureEnd {
    Letter,
    /// White space or a line break, and then text.
    Space,
    /// No text: the paragraph ends.
    Nothing,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct ImageBlock {
    /// The image file, extracted from the book. The UI only draws it.
    pub path: PathBuf,
    /// The size in pixels, if the file tells.
    pub width: Option<u32>,
    pub height: Option<u32>,
    /// The description of the image (`alt`). An empty description marks a decoration:
    /// a screen reader skips it. `None` if the book gives no `alt`.
    pub alt: Option<String>,
    /// The canonical-text offset where the image is: the offset of the text after it. In
    /// `<p>Before.</p><img/><p>After.</p>`, the image and "After" have the same offset.
    pub offset: u32,
    /// What follows the picture in its paragraph. `None` if no text of the paragraph comes
    /// before the picture.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub after_text: Option<PictureEnd>,
    /// The width and the height that the style of the book gives the picture. The
    /// picture keeps its proportions if the book gives one of them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub css_width: Option<Length>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub css_height: Option<Length>,
    /// The largest width that the style of the book gives the picture (`max-width`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_width: Option<Length>,
    /// Where the picture goes if it is narrower than its column (`float: left` or `right`).
    /// `None` puts it in the centre, as the reader does for any picture.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub place: Option<BlockPlace>,
    /// The space above the picture, in ems of the body text, if the book gives one: the
    /// top margin of the picture and of the elements that start with it (the `header` of
    /// a logo). `None` keeps the space of the reader.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub space_before: Option<f32>,
    /// The left and the right margin of the blocks around the picture, in ems (a
    /// `figure` with side margins, a quotation): the picture is between them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub margins: Option<[f32; 2]>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum RenderBlock {
    Text(TextBlock),
    Image(ImageBlock),
    Rule {
        offset: u32,
        /// The width of the rule (`width` of an `hr`), if the book gives one. The rule is
        /// in the centre of its column.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        width: Option<Length>,
        /// The space above and below the rule, in ems of the body text (the `margin` of
        /// an `hr`), if the book gives one. Else the reader keeps its own space.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        space: Option<[f32; 2]>,
    },
    /// A simple table: rows of cells, each cell one or more text blocks.
    Table {
        rows: Vec<Vec<Vec<TextBlock>>>,
        /// For each cell of `rows`, true if it is a header cell (`th`). Empty if the
        /// table has no header cell.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        headers: Vec<Vec<bool>>,
        /// The widths, spans, lines, and place that the style of the book gives the table.
        #[serde(default, skip_serializing_if = "TableStyle::is_default")]
        style: TableStyle,
    },
}

/// What the style of a book gives a table (`RenderBlock::Table`). A table that the book
/// gives no style has the default: equal columns, and the lines of the reader between the
/// rows.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct TableStyle {
    /// The width of each column (`width` of a cell or a `col`), if the book gives one. A
    /// column without a width takes the room that its text needs.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub widths: Vec<Option<Length>>,
    /// For each cell of the rows, the number of columns that it takes (`colspan`). Empty
    /// if each cell takes one column.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub spans: Vec<Vec<u32>>,
    /// For each cell of the rows, the number of rows that it takes (`rowspan`). Empty if
    /// each cell takes one row. The cells of the next rows skip its columns.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub row_spans: Vec<Vec<u32>>,
    /// For each cell of the rows, true if it is centred in the height of its row
    /// (`vertical-align: middle`). Empty if each cell is at the top of its row.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub middles: Vec<Vec<bool>>,
    /// True if the book draws lines between the rows (a border of the table, its rows, or
    /// its cells), false if it draws none. `None` draws the lines of the reader. If the
    /// book draws lines, `edges` and `frame` give them; a style without either draws a
    /// line above and below each row.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rules: Option<bool>,
    /// For each cell of the rows, the sides that have a line (`TableStyle::TOP`,
    /// `RIGHT`, `BOTTOM`, `LEFT`): its own borders, the borders of its row, and the
    /// borders of its row group. Empty if no cell has a line.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub edges: Vec<Vec<u8>>,
    /// True if the book gives a cell a padding: the padding of the book (in the space and
    /// the margins of the blocks of the cell) replaces the small padding of a browser.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub padded: bool,
    /// The sides of the table that have a line, as in `edges`.
    #[serde(default, skip_serializing_if = "no_sides")]
    pub frame: u8,
    /// The width of the table, if the book gives one. A table without one is as wide as
    /// its text needs, at most its column.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub width: Option<Length>,
    /// Where a table that is narrower than its column goes (`margin: auto`).
    #[serde(default, skip_serializing_if = "BlockPlace::is_start")]
    pub place: BlockPlace,
    /// The left and the right margin of the table, in ems: its own and those of the blocks
    /// around it (a play in a quotation). The table and its place are between them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub margins: Option<[f32; 2]>,
    /// The space above and below the table, in ems: its top and its bottom margin, and the
    /// margins of the blocks around it that join them. `None` keeps the space of the reader
    /// (0.6 em).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub space: Option<[f32; 2]>,
    /// The lines of a box of a border around the table (`div.boxed` of a transcriber's
    /// note that holds a table): its sides beside the table, its top line over a table at
    /// the start of the box, and its bottom line under a table at its end.
    #[serde(default, skip_serializing_if = "BlockBorder::is_none")]
    pub border: BlockBorder,
}

fn no_lines(lines: &u32) -> bool {
    *lines == 0
}

fn no_sides(sides: &u8) -> bool {
    *sides == 0
}

impl TableStyle {
    /// The sides of a cell or of the table in `edges` and `frame`.
    pub const TOP: u8 = 1;
    pub const RIGHT: u8 = 2;
    pub const BOTTOM: u8 = 4;
    pub const LEFT: u8 = 8;
    pub const ALL: u8 = 15;

    /// True if the book gives the table no style of its cells and its lines: its space
    /// does not count.
    pub fn is_default(&self) -> bool {
        TableStyle {
            space: None,
            ..self.clone()
        } == TableStyle::default()
    }
}

/// A highlight that the reader shows at its place in a chapter.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PlacedHighlight {
    pub id: String,
    /// The canonical-text range in the chapter.
    pub start: u32,
    pub end: u32,
    pub color: HighlightColor,
    pub note: Option<String>,
}

/// A highlight that the user makes in the reader: a canonical-text range of a chapter.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct NewHighlight {
    /// The spine index of the chapter.
    pub chapter: u32,
    pub start: u32,
    pub end: u32,
    pub color: HighlightColor,
    /// A note makes the highlight a highlight with a note.
    pub note: Option<String>,
}

/// One chapter of a book, ready for the reader to lay out. `ryn_reader::tree::build_chapter`
/// makes it.
///
/// `RenderChapter` crosses the protocol of the server (`reader_chapter`). Each new field
/// has a serde default and is left out when it is empty, so a Mac of an older version reads
/// a chapter of a newer server, and the other way round. `crates/ryn-api/src/render_tests.rs`
/// checks it.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct RenderChapter {
    /// The spine index.
    pub index: u32,
    pub path: String,
    pub blocks: Vec<RenderBlock>,
    pub highlights: Vec<PlacedHighlight>,
    /// The canonical-text length.
    pub length: u32,
    /// The language of the chapter: `xml:lang`, else `lang`, of its `body`, else of its
    /// `html`. `None` if neither has one: the language of the book applies.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lang: Option<String>,
    /// The formulas of the chapter, in their order.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub formulas: Vec<Formula>,
}

#[cfg(test)]
#[path = "render_tests.rs"]
mod tests;
