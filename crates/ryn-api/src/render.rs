use std::fmt::Write;
use std::path::PathBuf;
use std::sync::Arc;

use serde::{Deserialize, Serialize};
use url::{Position, Url};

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

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Length {
    Em(f32),
    Percent(f32),
}

impl Length {
    pub fn resolve(self, em: f32, width: f32) -> f32 {
        match self {
            Length::Em(value) => value * em,
            Length::Percent(value) => value / 100.0 * width,
        }
    }
}

/// The canonical text keeps the letters of the book: only the shown letters change.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum TextTransform {
    #[default]
    None,
    Uppercase,
    Lowercase,
    Capitalize,
}

impl TextTransform {
    pub fn is_none(&self) -> bool {
        *self == TextTransform::None
    }
}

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

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum BlockRole {
    #[default]
    Paragraph,
    Heading(u8),
    ListItem,
    Preformatted,
    Caption,
}

#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
pub struct RunStyle {
    pub italic: bool,
    pub bold: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub medium: bool,
    pub small_caps: bool,
    pub monospace: bool,
    pub superscript: bool,
    pub subscript: bool,
    pub underline: bool,
    pub strikethrough: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub overline: bool,
    /// Relative to the text of the block.
    pub scale: f32,
    #[serde(default, skip_serializing_if = "TextTransform::is_none")]
    pub transform: TextTransform,
    /// Raised by a line (`vertical-align: 100%`): the line ends after the run, and the text after
    /// it goes on in the next line, where the run ends.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub drop: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub no_hyphenation: bool,
    /// In hundredths of an em of the run.
    #[serde(default, skip_serializing_if = "no_letter_space")]
    pub letter_space: u8,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub keep_spaces: bool,
}

/// 0.5 em. A larger space tears the words of a heading apart.
pub const MAX_LETTER_SPACE: u8 = 50;

fn no_letter_space(value: &u8) -> bool {
    *value == 0
}

pub const MIN_FONT_SCALE: f32 = 0.125;

/// The style of a book multiplies the font size of each nested element: without a limit, 100 nested
/// elements of `font-size: 250%` overflow `f32`.
pub const MAX_FONT_SCALE: f32 = 8.0;

pub fn font_scale(scale: f32) -> f32 {
    if scale > 0.0 {
        scale.clamp(MIN_FONT_SCALE, MAX_FONT_SCALE)
    } else {
        1.0
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct LinkTarget {
    pub chapter: u32,
    pub offset: u32,
    pub footnote: Option<String>,
    /// The places count the characters of `footnote`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub note_formulas: Vec<Formula>,
    /// If it is set, `chapter` and `offset` do not count.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub web: Option<String>,
}

/// The longest address of a link that leaves the book.
pub const MAX_WEB_LINK_BYTES: usize = 2048;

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

/// macOS before version 14 opens nothing for an address with a character that RFC 3986 forbids.
/// `Url` keeps some of them, for example `|`.
pub fn encoded_web_address(address: &str) -> String {
    let Ok(url) = Url::parse(address) else {
        return address.to_owned();
    };
    let mut out = url[..Position::BeforePath].to_owned();
    let rest = url[Position::BeforePath..].as_bytes();
    let mut in_fragment = false;
    for (at, byte) in rest.iter().enumerate() {
        let legal = match byte {
            b'%' => rest
                .get(at + 1..at + 3)
                .is_some_and(|hex| hex.iter().all(u8::is_ascii_hexdigit)),
            b'#' => !std::mem::replace(&mut in_fragment, true),
            _ => byte.is_ascii_alphanumeric() || b"-._~:/?@!$&'()*+,;=".contains(byte),
        };
        if legal {
            out.push(char::from(*byte));
        } else {
            let _ = write!(out, "%{byte:02X}");
        }
    }
    out
}

/// The characters of `text` are the characters of the canonical text of the chapter from `start`
/// on, one by one.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct StyledRun {
    pub text: String,
    pub start: u32,
    pub style: RunStyle,
    pub link: Option<Arc<LinkTarget>>,
    /// `None`: the language of the chapter ([`RenderChapter::lang`]).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lang: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub formula: Option<u32>,
    /// Not in the canonical text: a hit test, a selection, and a highlight do not reach it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub before: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub after: Option<String>,
    /// An empty reading marks a run that goes on with the base of the run before it (a base of two
    /// styles, `2H<sub>2</sub>`). The reading is not in the canonical text.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ruby: Option<String>,
    /// A run with a picture has no text. Its `start` is the offset of the text after the picture.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub picture: Option<Box<InlinePicture>>,
}

/// The sizes are in ems of the text of the run.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct InlinePicture {
    pub path: PathBuf,
    pub width: f32,
    pub height: f32,
    /// From the baseline up to the lower edge of the picture.
    pub raise: f32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub alt: Option<String>,
    /// The book has a space on each side of the picture, but the canonical text has only the first.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub space_after: bool,
}

/// A longer reading of a ruby base is cut.
pub const MAX_RUBY_CHARS: usize = 64;

/// `item` counts from 1.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ListPlace {
    pub list: u32,
    pub item: u32,
    pub items: u32,
    pub ordered: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Formula {
    pub start: u32,
    pub end: u32,
    pub mathml: String,
    pub description: Option<String>,
    pub block: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Inline {
    Text(StyledRun),
    LineBreak,
}

/// The indents, the margins, and the spaces are in ems.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct TextBlock {
    pub role: BlockRole,
    pub align: TextAlignment,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub align_last: Option<TextAlignment>,
    pub text_indent: f32,
    pub margin_left: f32,
    pub space_before: f32,
    pub space_after: f32,
    #[serde(default, skip_serializing_if = "no_lines")]
    pub lines_before: u32,
    /// Relative to the body text.
    pub scale: f32,
    pub marker: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub marker_indent: Option<f32>,
    pub inlines: Vec<Inline>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub lists: Vec<ListPlace>,
    #[serde(default, skip_serializing_if = "is_zero")]
    pub margin_right: f32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub width: Option<Length>,
    #[serde(default, skip_serializing_if = "BlockPlace::is_start")]
    pub place: BlockPlace,
    #[serde(default, skip_serializing_if = "BlockBorder::is_none")]
    pub border: BlockBorder,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub float: Option<BlockPlace>,
    /// The blocks of one number share one column, as wide as their widest line and at most `width`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shrink: Option<u32>,
}

#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
pub struct BlockBorder {
    pub top: bool,
    pub bottom: bool,
    pub left: bool,
    pub right: bool,
    /// In ems from the left of the column. `None`: 0.5 em left of the text of the block.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub left_at: Option<f32>,
    /// In ems from the right of the column. `None`: 0.5 em right of the text of the block.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub right_at: Option<f32>,
    /// In ems. 0 keeps the small gap of the reader.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub pad_top: f32,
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
    pub fn start(&self) -> Option<u32> {
        self.inlines.iter().find_map(|i| match i {
            Inline::Text(run) => Some(run.start),
            Inline::LineBreak => None,
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum PictureEnd {
    Letter,
    Space,
    Nothing,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct ImageBlock {
    pub path: PathBuf,
    pub width: Option<u32>,
    pub height: Option<u32>,
    /// An empty description marks a decoration: a screen reader skips it. `None` if the book gives
    /// no `alt`.
    pub alt: Option<String>,
    /// The canonical offset of the text after the image. After the last text, each image has an
    /// offset of its own: `RenderChapter::length` or more.
    pub offset: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub link: Option<Arc<LinkTarget>>,
    /// `None`: no text of the paragraph comes before the picture.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub after_text: Option<PictureEnd>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub css_width: Option<Length>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub css_height: Option<Length>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_width: Option<Length>,
    /// `None`: the centre.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub place: Option<BlockPlace>,
    /// In ems of the body text. `None`: the space of the reader.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub space_before: Option<f32>,
    /// In ems of the body text. `None`: the space of the reader.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub space_after: Option<f32>,
    /// Left and right, in ems.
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
        #[serde(default, skip_serializing_if = "Option::is_none")]
        width: Option<Length>,
        /// Above and below, in ems of the body text.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        space: Option<[f32; 2]>,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        before_notes: bool,
    },
    Table {
        rows: Vec<Vec<Vec<TextBlock>>>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        headers: Vec<Vec<bool>>,
        #[serde(default, skip_serializing_if = "TableStyle::is_default")]
        style: TableStyle,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum CellPlace {
    #[default]
    Top,
    Middle,
    Bottom,
}

/// An empty list means that each cell takes one column and one row, is at the top of its row, and
/// has no line.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct TableStyle {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub widths: Vec<Option<Length>>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub spans: Vec<Vec<u32>>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub row_spans: Vec<Vec<u32>>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub cell_places: Vec<Vec<CellPlace>>,
    /// `None` draws the lines of the reader, `false` draws none. If true, `edges` and `frame` give
    /// the lines; without either, each row has a line above and below.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rules: Option<bool>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub edges: Vec<Vec<u8>>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub padded: bool,
    #[serde(default, skip_serializing_if = "no_sides")]
    pub frame: u8,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub width: Option<Length>,
    #[serde(default, skip_serializing_if = "BlockPlace::is_start")]
    pub place: BlockPlace,
    /// Left and right, in ems.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub margins: Option<[f32; 2]>,
    /// Above and below, in ems. `None`: the space of the reader.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub space: Option<[f32; 2]>,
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
    pub const TOP: u8 = 1;
    pub const RIGHT: u8 = 2;
    pub const BOTTOM: u8 = 4;
    pub const LEFT: u8 = 8;
    pub const ALL: u8 = 15;

    pub fn is_default(&self) -> bool {
        TableStyle {
            space: None,
            ..self.clone()
        } == TableStyle::default()
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PlacedHighlight {
    pub id: String,
    pub start: u32,
    pub end: u32,
    pub color: HighlightColor,
    pub note: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct NewHighlight {
    pub chapter: u32,
    pub start: u32,
    pub end: u32,
    pub color: HighlightColor,
    pub note: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct RenderChapter {
    pub index: u32,
    pub path: String,
    pub blocks: Vec<RenderBlock>,
    pub highlights: Vec<PlacedHighlight>,
    pub length: u32,
    /// `None`: the language of the book applies.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lang: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub formulas: Vec<Formula>,
}

impl RenderChapter {
    pub fn picture_paths_mut(&mut self) -> Vec<&mut PathBuf> {
        fn in_lines(block: &mut TextBlock) -> impl Iterator<Item = &mut PathBuf> {
            block.inlines.iter_mut().filter_map(|inline| match inline {
                Inline::Text(run) => Some(&mut run.picture.as_mut()?.path),
                Inline::LineBreak => None,
            })
        }
        let mut paths = Vec::new();
        for block in &mut self.blocks {
            match block {
                RenderBlock::Text(text) => paths.extend(in_lines(text)),
                RenderBlock::Image(image) => paths.push(&mut image.path),
                RenderBlock::Table { rows, .. } => {
                    paths.extend(rows.iter_mut().flatten().flatten().flat_map(in_lines));
                }
                RenderBlock::Rule { .. } => {}
            }
        }
        paths
    }
}

#[cfg(test)]
#[path = "render_tests.rs"]
mod tests;
