//! The part of CSS that the reader reads from the style sheets of a book.
//!
//! The reader keeps its own typography (`docs/reading/reader.md`, "The styles of a
//! book"): a book does not set the font, the text size of the body, the line spacing, the
//! page colour, or the colour of the text. The reader reads the styles that carry the
//! form of the text: the lines and indents of a poem, a table, small capitals, the
//! alignment, the space around a block, the size of a picture, and generated text.
//!
//! - Selectors: the selectors of [`crate::selector`], with `::before` and `::after`.
//!   Rules inside `@media` (for a screen in the light scheme, 560 px wide) and
//!   `@supports` count. Other at-rules are skipped.
//! - Properties: `text-align`, `text-align-last`, `text-indent`, `margin` and `padding`
//!   and their sides, `width`, `max-width`, `height`, `font-style`, `font-weight`,
//!   `font-variant`, `font-variant-caps`, `font-size` (0.5 to 2.5 times the size of the
//!   parent), the shorthand `font` (only its style, weight, variant, and size),
//!   `vertical-align`, `display`, `white-space`, `list-style`, `list-style-type`, and
//!   `list-style-position`, `text-transform`, `letter-spacing` (0 to 0.5 em of each run, on top
//!   of the letter space of the Text panel), `text-decoration` and
//!   `text-decoration-line`, `float`, `border` and its sides, `border-style`,
//!   `border-width`, `border-collapse`, `direction`, `hyphens` (also with `-webkit-` and
//!   `-epub-`), `visibility`, `all` (`initial`, `inherit`, `unset`, `revert`), and
//!   `content` of `::before` and `::after`. `background`, `background-color`, and
//!   `background-image` only tell if an `hr` without borders shows. `position` with an
//!   offset of -50 em or more, or `clip: rect(0 0 0 0)`, hides an element that only a
//!   screen reader of a browser would read.
//! - Lengths: `em`, `ex`, `rem`, `px` (16 to the em), `pt` (12 to the em), `pc`, `in`,
//!   `cm`, `mm`, and `%`. A margin or an indent in `%` takes a column of 29.5 em. A
//!   length is at most 16 em from zero. A width keeps its `%`. A margin or a padding in
//!   `em`, `ex`, or `ch` is in the text size of its element
//!   ([`Declarations::scale_font_lengths`]).
//!
//! Any other property, and a value that the reader does not know, is skipped: the text
//! keeps the style of the reader.
//!
//! A book controls its style sheets, so the work of one [`Stylesheet`] is bounded
//! (`docs/security.md`): it keeps at most [`MAX_RULES`] rules from at most
//! [`MAX_CSS_BYTES`] of CSS, and it checks at most [`MAX_MATCH_WORK`] class rules for the
//! elements of a chapter.

use std::cell::{Cell, RefCell};
use std::collections::{HashMap, HashSet};
use std::sync::Mutex;

use ryn_api::{BlockPlace, Length, TextAlignment, TextTransform};

use crate::selector::{self, Ancestry, PseudoElement, Selector};

/// The most rules (selectors with declarations) that one [`Stylesheet`] keeps, over all
/// of its sheets. The largest style sheet of the real books of `corpus/` has 340
/// selectors. The rules after this many are dropped.
pub const MAX_RULES: usize = 50_000;

/// The most bytes of CSS that one [`Stylesheet`] reads, over all of its sheets. The
/// largest style sheet of the real books of `corpus/` has about 16 KB. A sheet that comes
/// after this many bytes is skipped.
pub const MAX_CSS_BYTES: usize = 16 * 1024 * 1024;

/// The most work of matching class rules for one [`Stylesheet`]: one step for each class
/// rule that an element checks, and one for each class of that rule. A chapter of a real
/// book takes far less: its elements check only the rules of their own classes, and the
/// largest sheet of `corpus/` has 340 selectors. After this many steps, the class rules
/// no longer apply; the rules for every element and the rules of a tag still do.
pub const MAX_MATCH_WORK: usize = 100_000_000;

/// How an element lays out (`display`). A value that the reader does not know changes
/// nothing, so `display: none; display: oeb-page-head` stays hidden.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Display {
    /// `display: none`.
    None,
    /// A block of its own: `block`, `list-item`, `flex`, `grid`, `table`, `flow-root`.
    Block,
    /// A block of its own inside a line, as wide as its text: `inline-block`,
    /// `inline-flex`, `inline-table`.
    InlineBlock,
    /// A part of a line: `inline`.
    Inline,
    /// `table-cell`, `table-row`, and the other parts of a table, and `contents`: the
    /// element keeps the layout of its tag, and it shows.
    Shown,
}

/// How the white space of an element shows (`white-space`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum WhiteSpace {
    /// White space collapses, and lines break where they fill.
    #[default]
    Normal,
    /// Each space and each line break of the text shows (`pre`, `pre-wrap`,
    /// `break-spaces`).
    Pre,
    /// Each line break of the text shows; spaces collapse (`pre-line`).
    PreLine,
}

/// The marker of a list item (`list-style-type`, the `type` attribute of `ol`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ListStyle {
    None,
    Disc,
    Circle,
    Square,
    Decimal,
    LowerAlpha,
    UpperAlpha,
    LowerRoman,
    UpperRoman,
    LowerGreek,
}

impl ListStyle {
    fn parse(value: &str) -> Option<ListStyle> {
        Some(match value {
            "none" => ListStyle::None,
            "disc" => ListStyle::Disc,
            "circle" => ListStyle::Circle,
            "square" => ListStyle::Square,
            "decimal" | "decimal-leading-zero" => ListStyle::Decimal,
            "lower-alpha" | "lower-latin" => ListStyle::LowerAlpha,
            "upper-alpha" | "upper-latin" => ListStyle::UpperAlpha,
            "lower-roman" => ListStyle::LowerRoman,
            "upper-roman" => ListStyle::UpperRoman,
            "lower-greek" => ListStyle::LowerGreek,
            _ => return None,
        })
    }

    /// The style of the `type` attribute of an `ol` or a `li` (`1`, `a`, `A`, `i`, `I`).
    pub fn of_type(value: &str) -> Option<ListStyle> {
        Some(match value {
            "1" => ListStyle::Decimal,
            "a" => ListStyle::LowerAlpha,
            "A" => ListStyle::UpperAlpha,
            "i" => ListStyle::LowerRoman,
            "I" => ListStyle::UpperRoman,
            "disc" => ListStyle::Disc,
            "circle" => ListStyle::Circle,
            "square" => ListStyle::Square,
            "none" => ListStyle::None,
            _ => return None,
        })
    }

    /// The marker of item `number`: `None` for no marker.
    pub fn marker(self, number: i64) -> Option<String> {
        let letters = |alphabet: &[char]| {
            // 1 is the first letter, 27 is "aa", as a browser counts.
            let mut n = number;
            if n < 1 {
                return number.to_string();
            }
            let mut out = Vec::new();
            while n > 0 {
                n -= 1;
                out.push(alphabet[(n % alphabet.len() as i64) as usize]);
                n /= alphabet.len() as i64;
            }
            out.iter().rev().collect()
        };
        let latin: Vec<char> = ('a'..='z').collect();
        let greek: Vec<char> = ('α'..='ω').filter(|c| *c != 'ς').collect();
        Some(match self {
            ListStyle::None => return None,
            ListStyle::Disc => "•".to_owned(),
            ListStyle::Circle => "◦".to_owned(),
            ListStyle::Square => "▪".to_owned(),
            ListStyle::Decimal => format!("{number}."),
            ListStyle::LowerAlpha => format!("{}.", letters(&latin)),
            ListStyle::UpperAlpha => format!("{}.", letters(&latin).to_uppercase()),
            ListStyle::LowerGreek => format!("{}.", letters(&greek)),
            ListStyle::LowerRoman => format!("{}.", roman(number).to_lowercase()),
            ListStyle::UpperRoman => format!("{}.", roman(number)),
        })
    }
}

/// The Roman number of `number`, in capitals. A number outside 1 to 3999 has no Roman
/// number: it stays in digits, as a browser shows it.
fn roman(number: i64) -> String {
    if !(1..4000).contains(&number) {
        return number.to_string();
    }
    let mut n = number;
    let mut out = String::new();
    for (value, letters) in [
        (1000, "M"),
        (900, "CM"),
        (500, "D"),
        (400, "CD"),
        (100, "C"),
        (90, "XC"),
        (50, "L"),
        (40, "XL"),
        (10, "X"),
        (9, "IX"),
        (5, "V"),
        (4, "IV"),
        (1, "I"),
    ] {
        while n >= value {
            out.push_str(letters);
            n -= value;
        }
    }
    out
}

/// The declarations of one element that the reader uses. `None` means "not set".
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Declarations {
    pub align: Option<TextAlignment>,
    /// `text-align-last`: `Some(None)` for `auto`.
    pub align_last: Option<Option<TextAlignment>>,
    /// `align` is a side of the page (`left`, `right`), not of the text (`start`, `end`):
    /// a line of right-to-left text keeps it.
    pub align_side: Option<bool>,
    /// `align_last` is a side of the page, as `align_side`.
    pub align_last_side: Option<bool>,
    /// In ems.
    pub text_indent: Option<f32>,
    pub margin_left: Option<f32>,
    pub margin_right: Option<f32>,
    pub margin_top: Option<f32>,
    pub margin_bottom: Option<f32>,
    /// `margin-left: auto` and `margin-right: auto`: a narrower block goes to the other
    /// side, or to the centre if both are `auto`.
    pub auto_left: Option<bool>,
    pub auto_right: Option<bool>,
    /// In ems. A padding adds to the margin of its side.
    pub padding_left: Option<f32>,
    pub padding_right: Option<f32>,
    pub padding_top: Option<f32>,
    pub padding_bottom: Option<f32>,
    pub italic: Option<bool>,
    pub bold: Option<bool>,
    /// The weight 500 (`font-weight: 500`). `font-weight` sets it with `bold`.
    pub medium: Option<bool>,
    pub small_caps: Option<bool>,
    /// `text-decoration`: a line under the text (`underline`) and a line through it
    /// (`line-through`). Each is of the element and the elements in it.
    pub underline: Option<bool>,
    pub strikethrough: Option<bool>,
    pub overline: Option<bool>,
    /// Relative to the parent's size, or to the root if `font_root` is true.
    pub font_scale: Option<f32>,
    /// True if `font_scale` is a size of the root (a keyword of a size: `x-large`).
    pub font_root: Option<bool>,
    pub superscript: Option<bool>,
    /// `vertical-align: middle`: a table cell is centred in the height of its row.
    pub middle: Option<bool>,
    pub subscript: Option<bool>,
    /// `vertical-align` of a line or more in percent (`100%`): the first part of a dropped
    /// line (`RunStyle::drop`). A length (`1.5em`) raises words in their line: no drop.
    pub drop: Option<bool>,
    pub hidden: Option<bool>,
    /// `visibility: hidden` or `collapse`; false for `visible`. The element does not show.
    pub invisible: Option<bool>,
    pub display: Option<Display>,
    pub white_space: Option<WhiteSpace>,
    pub list_style: Option<ListStyle>,
    /// `list-style-position: inside`: the marker is the first text of the item.
    pub list_inside: Option<bool>,
    /// `display: list-item`; false for another `display`: an item of `display: block`
    /// has no marker.
    pub list_item: Option<bool>,
    /// `all`: true for `initial`, false for `inherit`, `unset`, and `revert`. Each
    /// declaration of the rules before it, and each default of the reader, is taken back
    /// (`Declarations::apply`).
    pub all_initial: Option<bool>,
    pub transform: Option<TextTransform>,
    /// `letter-spacing` in ems, 0 for `normal` and for a space below 0, and true if the
    /// length is in the units of the text size of the element (`em`, `ex`, `ch`): a `px`
    /// is a length of the page, as in a browser.
    pub letter_space: Option<(f32, bool)>,
    pub width: Option<Length>,
    /// True for a `width` of 0: an `hr` of no width shows no line.
    pub width_zero: Option<bool>,
    /// True for a `background` or a `background-color` that paints: an `hr` of no border
    /// keeps its line.
    pub background: Option<bool>,
    pub max_width: Option<Length>,
    pub height: Option<Length>,
    /// `float: left` (start) and `float: right` (end). `float: none` is `Some(None)`.
    pub float: Option<Option<BlockPlace>>,
    /// `position: absolute` or `fixed`, with an offset far outside the page: the
    /// element does not show (`left: -999em`, `clip: rect(0 0 0 0)`).
    pub offscreen: Option<bool>,
    /// The `content` of a `::before` or an `::after`: the text, or empty for `none`.
    pub content: Option<String>,
    /// A border on the top or the bottom (`border`, `border-top`, `border-bottom`).
    pub border_top: Option<bool>,
    pub border_bottom: Option<bool>,
    pub border_left: Option<bool>,
    pub border_right: Option<bool>,
    /// The borders of a table are one grid (`border-collapse: collapse`): the borders of
    /// its rows and its row groups show.
    pub collapse: Option<bool>,
    /// `direction: rtl`.
    pub rtl: Option<bool>,
    /// The element is as wide as its text: `display: inline-block`, `inline-table`, or
    /// `table`.
    pub shrink: Option<bool>,
    /// `hyphens`: false for `none` and `manual`, true for `auto`.
    pub hyphens: Option<bool>,
    /// True for each margin and padding that the book gave in the units of the text size
    /// of the element (`em`, `ex`, `ch`): [`Declarations::scale_font_lengths`] turns them
    /// into ems of the body text. A margin in `px`, `pt`, `rem`, or `%` stays.
    pub margin_top_font: Option<bool>,
    pub margin_bottom_font: Option<bool>,
    pub margin_left_font: Option<bool>,
    pub margin_right_font: Option<bool>,
    pub padding_top_font: Option<bool>,
    pub padding_bottom_font: Option<bool>,
    pub padding_left_font: Option<bool>,
    pub padding_right_font: Option<bool>,
    /// True for a `text-indent` in the units of the text size of the element. The layout
    /// takes an indent in the ems of its block, so an indent in another unit is divided by
    /// the text size of the block.
    pub text_indent_font: Option<bool>,
    /// True for each side margin, side padding, and `text-indent` that the book gave in
    /// percent: [`Declarations::scale_percent_lengths`] turns them into parts of the
    /// containing block. Until then, a percentage is a part of [`COLUMN_EM`].
    pub margin_left_pct: Option<bool>,
    pub margin_right_pct: Option<bool>,
    pub padding_left_pct: Option<bool>,
    pub padding_right_pct: Option<bool>,
    pub text_indent_pct: Option<bool>,
}

impl Declarations {
    /// Sets every field that `other` sets. An `all` of `other` first takes back every
    /// field of `self`.
    pub fn apply(&mut self, other: &Declarations) {
        if other.all_initial.is_some() {
            *self = Declarations::default();
        }
        macro_rules! take {
            ($($field:ident),*) => {$(
                if other.$field.is_some() {
                    self.$field = other.$field.clone();
                }
            )*};
        }
        take!(
            align,
            align_last,
            align_side,
            align_last_side,
            text_indent,
            margin_left,
            margin_right,
            margin_top,
            margin_bottom,
            auto_left,
            auto_right,
            padding_left,
            padding_right,
            padding_top,
            padding_bottom,
            italic,
            bold,
            medium,
            small_caps,
            underline,
            strikethrough,
            overline,
            font_scale,
            font_root,
            superscript,
            middle,
            subscript,
            drop,
            hidden,
            invisible,
            display,
            white_space,
            list_style,
            list_inside,
            list_item,
            all_initial,
            transform,
            letter_space,
            width,
            max_width,
            height,
            float,
            offscreen,
            content,
            border_top,
            border_bottom,
            border_left,
            border_right,
            collapse,
            rtl,
            hyphens,
            shrink,
            margin_top_font,
            margin_bottom_font,
            margin_left_font,
            margin_right_font,
            padding_top_font,
            padding_bottom_font,
            padding_left_font,
            padding_right_font,
            margin_left_pct,
            margin_right_pct,
            padding_left_pct,
            padding_right_pct,
            text_indent_pct,
            text_indent_font,
            width_zero,
            background
        );
    }

    /// Multiplies each margin and padding in the units of the text size of the element by
    /// `scale`, the text size of the element relative to the body text, and marks it done:
    /// `3em` of a heading of 1.5 times the body text is 4.5 ems of the body text, as in a
    /// browser.
    /// Turns the percentages of the side margins and paddings into parts of `room`, the
    /// width of the containing block in ems, and the percentage of `text-indent` into a
    /// part of the width of the block itself.
    pub fn scale_percent_lengths(&mut self, room: f32) {
        let factor = (room / COLUMN_EM).clamp(0.0, 1.0);
        macro_rules! scale {
            ($($field:ident / $pct:ident),*) => {$(
                if self.$pct == Some(true) {
                    if let Some(value) = &mut self.$field {
                        *value *= factor;
                    }
                    self.$pct = Some(false);
                }
            )*};
        }
        scale!(
            margin_left / margin_left_pct,
            margin_right / margin_right_pct,
            padding_left / padding_left_pct,
            padding_right / padding_right_pct
        );
        if self.text_indent_pct == Some(true) {
            let sides: f32 = [
                self.margin_left,
                self.margin_right,
                self.padding_left,
                self.padding_right,
            ]
            .iter()
            .map(|side| side.unwrap_or(0.0).max(0.0))
            .sum();
            let own = ((room - sides) / COLUMN_EM).clamp(0.0, 1.0);
            if let Some(indent) = &mut self.text_indent {
                *indent *= own;
            }
            self.text_indent_pct = Some(false);
        }
    }

    pub fn scale_font_lengths(&mut self, scale: f32) {
        macro_rules! scale {
            ($($field:ident / $font:ident),*) => {$(
                if self.$font == Some(true) {
                    if let Some(value) = &mut self.$field {
                        *value = (*value * scale).clamp(-MAX_EM, MAX_EM);
                    }
                    self.$font = Some(false);
                }
            )*};
        }
        scale!(
            margin_top / margin_top_font,
            margin_bottom / margin_bottom_font,
            margin_left / margin_left_font,
            margin_right / margin_right_font,
            padding_top / padding_top_font,
            padding_bottom / padding_bottom_font,
            padding_left / padding_left_font,
            padding_right / padding_right_font
        );
    }
}

#[derive(Debug, Clone)]
struct Rule {
    selector: Selector,
    pseudo: Option<PseudoElement>,
    declarations: Declarations,
    /// The order of the rule: its specificity, then its place in the sheets.
    rank: (usize, usize),
}

/// The declarations of an element, and of its `::before` and its `::after`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Styles {
    pub element: Declarations,
    pub before: Option<Declarations>,
    pub after: Option<Declarations>,
}

/// The deepest nesting of the conditional rules (`@media`, `@supports`) that the sheet
/// reads. The rules of a deeper block are skipped.
const MAX_NESTING: usize = 8;

/// The rules of a book's style sheets.
///
/// The rules apply in order of specificity and position: the rules for every element
/// (`*`), then the rules of a tag, then the other rules by their specificity. Rules of one
/// specificity apply in their order, so a later rule wins. The rules of `*` alone and of a
/// tag alone are merged as they come, so an element costs one lookup for them; a rule
/// with a combinator of the same specificity as a tag alone (`section > *`) therefore
/// wins over a tag rule also if it comes first. The other rules, and every rule of a
/// `::before` or an `::after`, are kept by the ID, else the first class, else the tag of
/// the compound of the element itself, so an element checks only the rules that can match
/// it, and the rules of no ID, class, or tag.
#[derive(Debug, Clone, Default)]
pub struct Stylesheet {
    universal: Declarations,
    tags: HashMap<String, Declarations>,
    rules: Vec<Rule>,
    by_id: HashMap<String, Vec<usize>>,
    by_class: HashMap<String, Vec<usize>>,
    by_tag: HashMap<String, Vec<usize>>,
    /// The rules whose element compound tests an attribute, by the name of the attribute.
    by_attribute: HashMap<String, Vec<usize>>,
    any: Vec<usize>,
    /// The names of the attributes that the selectors test, in lower case.
    attribute_names: HashSet<String>,
    /// The earlier siblings that the selectors test ([`Selector::siblings`]).
    siblings: usize,
    /// A selector tests the place of an element among the siblings of its tag
    /// ([`Selector::tests_types`]).
    types: bool,
    /// The candidate rules of an element, kept for the next element.
    candidates: RefCell<Vec<usize>>,
    /// The rules of the element that match, kept for the next element.
    matched: RefCell<Vec<usize>>,
    /// The [`Selector::ancestor_keys`] of each rule, one after another: a rule whose
    /// ancestors are not open is not tested. `ancestor_spans` gives the start and the
    /// length of the keys of each rule, by its index in `rules`.
    ancestor_keys: Vec<u32>,
    ancestor_spans: Vec<(usize, usize)>,
    /// The rules that the sheets gave so far. The order of the next rule.
    count: usize,
    bytes: usize,
    work: Cell<usize>,
}

fn strip_comments(css: &str) -> String {
    let mut out = String::with_capacity(css.len());
    let mut rest = css;
    while let Some(start) = rest.find("/*") {
        out.push_str(&rest[..start]);
        rest = match rest[start + 2..].find("*/") {
            Some(end) => &rest[start + 2 + end + 2..],
            None => "",
        };
    }
    out.push_str(rest);
    out
}

/// The width of the column, in ems, for a percentage of a margin or an indent: the
/// column of the default settings, 560 px of text of 19 px.
pub const COLUMN_EM: f32 = 29.5;

/// The largest length in ems that the reader takes from a book: a longer length is cut
/// to it.
pub(crate) const MAX_EM: f32 = 16.0;

/// A length of a book: `em`, `rem`, `ex`, `px` (16 per em), `pt` (12 per em), `in`, `cm`,
/// `mm`, or a percentage. `0` without a unit is `0em`. `auto` and an unknown unit give
/// `None`.
fn length_of(value: &str) -> Option<Length> {
    let value = value.trim();
    let split = value
        .find(|c: char| !(c.is_ascii_digit() || c == '.' || c == '-' || c == '+'))
        .unwrap_or(value.len());
    let (number, unit) = value.split_at(split);
    let number: f32 = number.parse().ok()?;
    if !number.is_finite() {
        return None;
    }
    let em = match unit.trim() {
        "%" => return Some(Length::Percent(number)),
        "em" | "rem" => number,
        "px" => number / 16.0,
        "pt" => number / 12.0,
        "pc" => number,
        "ex" | "ch" => number / 2.0,
        "in" => number * 6.0,
        "cm" => number * 6.0 / 2.54,
        "mm" => number * 0.6 / 2.54,
        "" if number == 0.0 => 0.0,
        _ => return None,
    };
    Some(Length::Em(em))
}

/// A length in ems, for a margin, a padding, or an indent. A percentage takes the column
/// of the default settings ([`COLUMN_EM`]). `auto` gives 0.
fn length(value: &str) -> Option<f32> {
    let value = value.trim().to_ascii_lowercase();
    if value == "auto" {
        return Some(0.0);
    }
    let em = match length_of(&value)? {
        Length::Em(em) => em,
        Length::Percent(percent) => percent / 100.0 * COLUMN_EM,
    };
    Some(em.clamp(-MAX_EM, MAX_EM))
}

/// A `letter-spacing` in ems, and true if it is in the units of the text size: 0 for
/// `normal` and for a space below 0 (the reader keeps its own spacing of the letters). A
/// percentage and an unknown value give `None`.
fn letter_space(value: &str) -> Option<(f32, bool)> {
    let value = value.trim().to_ascii_lowercase();
    if value == "normal" {
        return Some((0.0, true));
    }
    let Length::Em(em) = length_of(&value)? else {
        return None;
    };
    Some((em.clamp(0.0, MAX_EM), font_length(&value) == Some(true)))
}

/// `Some(true)` for a `list-style` or a `list-style-position` of `inside`, `Some(false)`
/// for `outside`, else `None`.
fn list_position(value: &str) -> Option<bool> {
    value.split_whitespace().find_map(|word| match word {
        "inside" => Some(true),
        "outside" => Some(false),
        _ => None,
    })
}

/// True if a length is in the units of the text size of the element (`em`, `ex`, `ch`),
/// false for another length, `None` for no length.
/// `Some(true)` for a length in percent, `Some(false)` for another length, `None` for no
/// length.
fn percent_length(value: &str) -> Option<bool> {
    length_of(value).map(|length| matches!(length, Length::Percent(_)))
}

fn font_length(value: &str) -> Option<bool> {
    length(value)?;
    let unit = value
        .trim()
        .trim_start_matches(|c: char| c.is_ascii_digit() || matches!(c, '.' | '-' | '+'))
        .trim()
        .to_ascii_lowercase();
    Some(matches!(unit.as_str(), "em" | "ex" | "ch"))
}

/// A width of a book (`width`, `max-width`, `height`): a positive length, else `None`.
/// `auto`, `none`, and `100%` of a block set no width.
fn width(value: &str) -> Option<Length> {
    match length_of(value)? {
        Length::Em(em) if em > 0.0 => Some(Length::Em(em.min(MAX_EM * 10.0))),
        Length::Percent(percent) if percent > 0.0 => Some(Length::Percent(percent.min(100.0))),
        _ => None,
    }
}

/// The width of a box with a `width` and a `max-width`: the smaller of the two, as in a
/// browser. Two lengths of different units compare in the column of the default settings
/// ([`COLUMN_EM`]): a picture of `width: 10%` and `max-width: 29.75em` (its own size, the
/// figures of Project Gutenberg) is 10 % of the column. A `width: 100%` keeps its
/// `max-width` of `em`: the box is at most that wide in a wider column.
pub fn used_width(width: Option<Length>, max_width: Option<Length>) -> Option<Length> {
    match (width, max_width) {
        (Some(Length::Em(w)), Some(Length::Em(m))) => Some(Length::Em(w.min(m))),
        (Some(Length::Percent(w)), Some(Length::Percent(m))) => Some(Length::Percent(w.min(m))),
        // A `max-width` of the whole column limits nothing.
        (width, Some(Length::Percent(m))) if m >= 100.0 => width,
        (Some(Length::Percent(w)), Some(Length::Em(m)))
            if w < 100.0 && w * COLUMN_EM < m * 100.0 =>
        {
            width
        }
        (Some(Length::Em(w)), Some(Length::Percent(m))) if w * 100.0 < m * COLUMN_EM => width,
        (width, max_width) => max_width.or(width),
    }
}

/// The width of an HTML attribute `width` (`100%`, `480`): a number is in pixels.
pub fn width_attribute(value: &str) -> Option<Length> {
    let value = value.trim();
    if value.bytes().all(|b| b.is_ascii_digit() || b == b'.') {
        // Pixels, 16 to the em.
        let px: f32 = value.parse().ok()?;
        (px.is_finite() && px > 0.0).then(|| Length::Em((px / 16.0).min(MAX_EM * 10.0)))
    } else {
        width(value)
    }
}

/// The scale of a `font-size`, and true if it is a size of the root: a keyword of a size
/// (`large`, `medium`), as in a browser, where `medium` is the text size of the reader.
/// Else the scale is relative to the size of the parent. A size in `px` or `pt` takes the
/// default text size of a browser, 16 px.
fn font_size(value: &str) -> Option<(f32, bool)> {
    let value = value.trim().to_ascii_lowercase();
    let (scale, root) = match value.as_str() {
        "xx-small" => (9.0 / 16.0, true),
        "x-small" => (10.0 / 16.0, true),
        "small" => (13.0 / 16.0, true),
        "smaller" => (0.83, false),
        "medium" => (1.0, true),
        "large" => (18.0 / 16.0, true),
        "larger" => (1.2, false),
        "x-large" => (1.5, true),
        "xx-large" => (2.0, true),
        _ => match length_of(&value)? {
            Length::Percent(percent) => (percent / 100.0, false),
            Length::Em(em) => (em, false),
        },
    };
    (scale > 0.0).then(|| (scale.clamp(0.5, 2.5), root))
}

/// The sides of a shorthand of four sides (`margin`, `padding`): top, right, bottom, and
/// left. A fifth value makes it invalid, so no more are read (`docs/security.md`).
fn sides(value: &str) -> Option<[&str; 4]> {
    let values: Vec<&str> = value.split_whitespace().take(5).collect();
    Some(match values.as_slice() {
        [all] => [all, all, all, all],
        [vertical, horizontal] => [vertical, horizontal, vertical, horizontal],
        [top, horizontal, bottom] => [top, horizontal, bottom, horizontal],
        [top, right, bottom, left] => [top, right, bottom, left],
        _ => return None,
    })
}

/// The alignment of a value of `text-align` or `text-align-last`.
fn alignment(value: &str) -> Option<TextAlignment> {
    match value {
        "left" | "start" => Some(TextAlignment::Start),
        "center" => Some(TextAlignment::Center),
        "right" | "end" => Some(TextAlignment::End),
        "justify" => Some(TextAlignment::Justify),
        _ => None,
    }
}

/// True if a border value draws a line: it has a style other than `none` or `hidden`, and
/// a width other than 0.
fn border_shows(value: &str) -> bool {
    const STYLES: [&str; 8] = [
        "solid", "dotted", "dashed", "double", "groove", "ridge", "inset", "outset",
    ];
    let words: Vec<&str> = value.split_whitespace().take(8).collect();
    words.iter().any(|w| STYLES.contains(w))
        && !words
            .iter()
            .any(|w| matches!(*w, "none" | "hidden") || zero_width(w))
}

/// True if a border width is 0 (`0`, `0px`, `0.0em`).
fn zero_width(value: &str) -> bool {
    value
        .trim_end_matches(|c: char| c.is_ascii_alphabetic())
        .parse::<f32>()
        .is_ok_and(|width| width == 0.0)
}

/// The text of `content`: its strings, joined, with their escapes (`"\201C"`). `none`,
/// `normal`, and a value of no string give an empty text. A counter or an attribute
/// adds nothing.
fn content(value: &str) -> String {
    let mut out = String::new();
    let mut chars = value.chars().peekable();
    while let Some(c) = chars.next() {
        if c != '"' && c != '\'' {
            continue;
        }
        let quote = c;
        while let Some(c) = chars.next() {
            if c == quote {
                break;
            }
            if c != '\\' {
                out.push(c);
                continue;
            }
            let mut hex = String::new();
            while hex.len() < 6
                && let Some(d) = chars.peek().filter(|d| d.is_ascii_hexdigit())
            {
                hex.push(*d);
                chars.next();
            }
            if hex.is_empty() {
                if let Some(next) = chars.next()
                    && next != '\n'
                {
                    out.push(next);
                }
                continue;
            }
            // One white space ends an escape.
            if chars.peek().is_some_and(|c| c.is_whitespace()) {
                chars.next();
            }
            if let Some(c) = u32::from_str_radix(&hex, 16).ok().and_then(char::from_u32) {
                out.push(c);
            }
        }
        if out.len() > MAX_CONTENT_BYTES {
            break;
        }
    }
    let mut end = out.len().min(MAX_CONTENT_BYTES);
    while !out.is_char_boundary(end) {
        end -= 1;
    }
    out.truncate(end);
    out
}

/// The longest text of a `content`, in bytes. The longest of the books of the measure is
/// one character; a longer text is cut.
const MAX_CONTENT_BYTES: usize = 64;

fn weight(value: &str) -> u32 {
    match value {
        "bold" | "bolder" => 700,
        "normal" | "lighter" => 400,
        number => number.parse::<u32>().unwrap_or(400),
    }
}

/// The rank of a rule of `!important` declarations: above each specificity
/// (`Selector::specificity` is below 1 000 000). A declaration of `!important` wins over
/// each declaration without it: the important declarations of a rule are a rule of their
/// own, and it counts in [`MAX_RULES`].
const IMPORTANT: usize = 1_000_000;

/// The declarations of a rule body without `!important`, and those of `!important` if it
/// has one.
fn split_important(body: &str) -> (std::borrow::Cow<'_, str>, Option<String>) {
    if !body.contains('!') {
        return (std::borrow::Cow::Borrowed(body), None);
    }
    let mut normal = String::new();
    let mut important = String::new();
    for declaration in body.split(';') {
        let trimmed = declaration.trim_end();
        match trimmed.strip_suffix("important").map(str::trim_end) {
            Some(rest) if rest.ends_with('!') => {
                important.push_str(&rest[..rest.len() - 1]);
                important.push(';');
            }
            _ => {
                normal.push_str(declaration);
                normal.push(';');
            }
        }
    }
    let important = (!important.is_empty()).then_some(important);
    (std::borrow::Cow::Owned(normal), important)
}

/// Reads the declarations of a rule body or a `style` attribute.
pub fn parse_declarations(body: &str) -> Declarations {
    let mut out = Declarations::default();
    // `position` and the offsets can come in any order.
    let mut absolute = None;
    let mut far = false;
    for declaration in body.split(';') {
        let Some((property, value)) = declaration.split_once(':') else {
            continue;
        };
        let property = property.trim().to_ascii_lowercase();
        let raw = value.trim().trim_end_matches("!important").trim();
        let value = raw.to_ascii_lowercase();
        match property.as_str() {
            "text-align" => {
                out.align = alignment(&value);
                out.align_side = out
                    .align
                    .map(|_| matches!(value.as_str(), "left" | "right"));
            }
            "text-align-last" => {
                out.align_last = match value.as_str() {
                    "auto" => Some(None),
                    _ => alignment(&value).map(Some),
                };
                out.align_last_side = out
                    .align_last
                    .map(|_| matches!(value.as_str(), "left" | "right"));
            }
            "text-indent" => {
                out.text_indent = length(&value);
                out.text_indent_pct = percent_length(&value);
                out.text_indent_font = font_length(&value);
            }
            "margin-left" => {
                out.margin_left = length(&value);
                out.margin_left_font = font_length(&value);
                out.margin_left_pct = percent_length(&value);
                out.auto_left = Some(value == "auto");
            }
            "margin-right" => {
                out.margin_right = length(&value);
                out.margin_right_font = font_length(&value);
                out.margin_right_pct = percent_length(&value);
                out.auto_right = Some(value == "auto");
            }
            "margin-top" => {
                out.margin_top = length(&value);
                out.margin_top_font = font_length(&value);
            }
            "margin-bottom" => {
                out.margin_bottom = length(&value);
                out.margin_bottom_font = font_length(&value);
            }
            "margin" => {
                if let Some([top, right, bottom, left]) = sides(&value) {
                    out.margin_top = length(top);
                    out.margin_top_font = font_length(top);
                    out.margin_right = length(right);
                    out.margin_right_font = font_length(right);
                    out.margin_right_pct = percent_length(right);
                    out.margin_bottom = length(bottom);
                    out.margin_bottom_font = font_length(bottom);
                    out.margin_left = length(left);
                    out.margin_left_font = font_length(left);
                    out.margin_left_pct = percent_length(left);
                    out.auto_left = Some(left == "auto");
                    out.auto_right = Some(right == "auto");
                }
            }
            "padding-left" => {
                out.padding_left = length(&value);
                out.padding_left_font = font_length(&value);
                out.padding_left_pct = percent_length(&value);
            }
            "padding-right" => {
                out.padding_right = length(&value);
                out.padding_right_font = font_length(&value);
                out.padding_right_pct = percent_length(&value);
            }
            "padding-top" => {
                out.padding_top = length(&value);
                out.padding_top_font = font_length(&value);
            }
            "padding-bottom" => {
                out.padding_bottom = length(&value);
                out.padding_bottom_font = font_length(&value);
            }
            "padding" => {
                if let Some([top, right, bottom, left]) = sides(&value) {
                    out.padding_top = length(top);
                    out.padding_top_font = font_length(top);
                    out.padding_right = length(right);
                    out.padding_right_font = font_length(right);
                    out.padding_right_pct = percent_length(right);
                    out.padding_bottom = length(bottom);
                    out.padding_bottom_font = font_length(bottom);
                    out.padding_left = length(left);
                    out.padding_left_font = font_length(left);
                    out.padding_left_pct = percent_length(left);
                }
            }
            "font-style" => out.italic = Some(matches!(value.as_str(), "italic" | "oblique")),
            "font-weight" => {
                // Bold from 600, medium from 500 (`.prose h2`), else regular.
                let weight = weight(&value);
                out.bold = Some(weight >= 600);
                out.medium = Some((500..600).contains(&weight));
            }
            "font-variant" | "font-variant-caps" => {
                out.small_caps = Some(value.contains("small-caps"))
            }
            "text-decoration" | "text-decoration-line" => {
                let lines = |line: &str| value.split_whitespace().any(|v| v == line);
                out.underline = Some(lines("underline"));
                out.strikethrough = Some(lines("line-through"));
                out.overline = Some(lines("overline"));
            }
            "font-size" => {
                let size = font_size(&value);
                out.font_scale = size.map(|(scale, _)| scale);
                out.font_root = size.map(|(_, root)| root);
            }
            "font" => {
                // `font: italic bold 120%/1.4 Georgia, serif`: the shorthand sets each of
                // its parts, and the parts that it does not name to their first value. The
                // reader keeps its own font and line height.
                let mut italic = false;
                let mut weight_of = 400;
                let mut small_caps = false;
                let mut size = None;
                for word in value.split_whitespace().take(8) {
                    match word {
                        "italic" | "oblique" => italic = true,
                        "small-caps" => small_caps = true,
                        "bold" | "bolder" | "lighter" => weight_of = weight(word),
                        _ if word.len() == 3 && word.ends_with("00") => weight_of = weight(word),
                        _ => {
                            if size.is_none() {
                                size = font_size(word.split('/').next().unwrap_or(word));
                            }
                        }
                    }
                }
                if let Some((size, root)) = size {
                    out.font_scale = Some(size);
                    out.font_root = Some(root);
                    out.italic = Some(italic);
                    out.bold = Some(weight_of >= 600);
                    out.medium = Some((500..600).contains(&weight_of));
                    out.small_caps = Some(small_caps);
                }
            }
            // `top` and `text-top` put the top of a small run at the top of the line: a
            // `sup` stays raised, and other text does not move.
            "vertical-align" if matches!(value.as_str(), "top" | "text-top") => {
                out.subscript = Some(false);
                out.middle = Some(false);
                out.drop = Some(false);
            }
            "vertical-align" => {
                out.superscript = Some(value == "super");
                out.subscript = Some(value == "sub");
                out.middle = Some(value == "middle");
                out.drop = Some(matches!(
                    length_of(&value),
                    Some(Length::Percent(percent)) if percent >= 100.0
                ));
            }
            "display" => {
                let display = match value.as_str() {
                    "none" => Some(Display::None),
                    "block" | "list-item" | "flex" | "grid" | "table" | "flow-root" => {
                        Some(Display::Block)
                    }
                    "inline-block" | "inline-flex" | "inline-table" | "inline-grid" => {
                        Some(Display::InlineBlock)
                    }
                    "inline" => Some(Display::Inline),
                    _ if value.starts_with("table-") || value == "contents" => Some(Display::Shown),
                    // An unknown value (`oeb-page-head`) is invalid: the earlier value
                    // stays.
                    _ => None,
                };
                if let Some(display) = display {
                    out.display = Some(display);
                    out.list_item = Some(value == "list-item");
                    out.hidden = Some(display == Display::None);
                    out.shrink = Some(matches!(
                        value.as_str(),
                        "inline-block" | "inline-flex" | "inline-table" | "inline-grid" | "table"
                    ));
                }
            }
            "white-space" => {
                out.white_space = match value.as_str() {
                    "pre" | "pre-wrap" | "break-spaces" => Some(WhiteSpace::Pre),
                    "pre-line" => Some(WhiteSpace::PreLine),
                    "normal" | "nowrap" => Some(WhiteSpace::Normal),
                    _ => out.white_space,
                }
            }
            "list-style-type" => out.list_style = ListStyle::parse(&value).or(out.list_style),
            "list-style" => {
                if let Some(style) = value.split_whitespace().take(4).find_map(ListStyle::parse) {
                    out.list_style = Some(style);
                }
                out.list_inside = list_position(&value).or(out.list_inside);
            }
            "list-style-position" => out.list_inside = list_position(&value).or(out.list_inside),
            "text-transform" => {
                out.transform = match value.as_str() {
                    "uppercase" => Some(TextTransform::Uppercase),
                    "lowercase" => Some(TextTransform::Lowercase),
                    "capitalize" => Some(TextTransform::Capitalize),
                    "none" => Some(TextTransform::None),
                    _ => out.transform,
                }
            }
            "letter-spacing" => out.letter_space = letter_space(&value).or(out.letter_space),
            "width" => {
                out.width = width(&value);
                out.width_zero = Some(zero_width(&value));
            }
            "background" | "background-color" | "background-image" => {
                out.background = Some(value.split_whitespace().any(|word| {
                    !matches!(
                        word,
                        "none" | "transparent" | "initial" | "unset" | "inherit"
                    )
                }));
            }
            // `none` takes back a `max-width` of a rule before: a box as wide as its
            // column (`used_width`).
            "max-width" if value == "none" => out.max_width = Some(Length::Percent(100.0)),
            "max-width" => out.max_width = width(&value),
            "border-collapse" => out.collapse = Some(value == "collapse"),
            // `all` takes back the declarations before it in its rule; `initial` gives
            // the inherited properties their first values.
            "all" if matches!(value.as_str(), "initial" | "inherit" | "unset" | "revert") => {
                let initial = value == "initial";
                out = Declarations {
                    all_initial: Some(initial),
                    ..Declarations::default()
                };
                if initial {
                    out.align = Some(TextAlignment::Start);
                    out.text_indent = Some(0.0);
                    out.italic = Some(false);
                    out.bold = Some(false);
                    out.medium = Some(false);
                    out.small_caps = Some(false);
                    out.transform = Some(TextTransform::None);
                    out.letter_space = Some((0.0, true));
                    out.white_space = Some(WhiteSpace::Normal);
                    out.display = Some(Display::Inline);
                    out.list_item = Some(false);
                    out.rtl = Some(false);
                }
            }
            "height" => out.height = width(&value),
            "float" => {
                out.float = match value.as_str() {
                    "left" | "inline-start" => Some(Some(BlockPlace::Start)),
                    "right" | "inline-end" => Some(Some(BlockPlace::End)),
                    "none" => Some(None),
                    _ => out.float,
                }
            }
            "position" => absolute = Some(matches!(value.as_str(), "absolute" | "fixed")),
            "left" | "top" | "right" => {
                far |= length_of(&value).is_some_and(|l| match l {
                    Length::Em(em) => em <= -50.0,
                    Length::Percent(_) => false,
                })
            }
            "clip" => far |= value.replace([' ', ','], "") == "rect(0000)",
            "content" => out.content = Some(content(raw)),
            "border" => {
                let shows = border_shows(&value);
                out.border_top = Some(shows);
                out.border_bottom = Some(shows);
                out.border_left = Some(shows);
                out.border_right = Some(shows);
            }
            "border-left" => out.border_left = Some(border_shows(&value)),
            "border-right" => out.border_right = Some(border_shows(&value)),
            "direction" => out.rtl = Some(value == "rtl"),
            "visibility" => {
                out.invisible = match value.as_str() {
                    "hidden" | "collapse" => Some(true),
                    "visible" => Some(false),
                    _ => out.invisible,
                }
            }
            "hyphens" | "-webkit-hyphens" | "-epub-hyphens" => {
                out.hyphens = match value.as_str() {
                    "none" | "manual" => Some(false),
                    "auto" => Some(true),
                    _ => out.hyphens,
                }
            }
            "border-top" => out.border_top = Some(border_shows(&value)),
            "border-bottom" => out.border_bottom = Some(border_shows(&value)),
            // `border-style` of one to four sides: top, right, bottom, left.
            "border-style" => {
                if let Some([top, right, bottom, left]) = sides(&value) {
                    out.border_top = Some(border_shows(top));
                    out.border_right = Some(border_shows(right));
                    out.border_bottom = Some(border_shows(bottom));
                    out.border_left = Some(border_shows(left));
                }
            }
            // A side of width 0 draws no line; another width keeps the style of its side.
            "border-width" => {
                if let Some(widths) = sides(&value) {
                    let lines = [
                        &mut out.border_top,
                        &mut out.border_right,
                        &mut out.border_bottom,
                        &mut out.border_left,
                    ];
                    for (line, width) in lines.into_iter().zip(widths) {
                        if zero_width(width) {
                            *line = Some(false);
                        }
                    }
                }
            }
            "border-top-width" if zero_width(&value) => out.border_top = Some(false),
            "border-right-width" if zero_width(&value) => out.border_right = Some(false),
            "border-bottom-width" if zero_width(&value) => out.border_bottom = Some(false),
            "border-left-width" if zero_width(&value) => out.border_left = Some(false),
            "border-top-style" => out.border_top = Some(border_shows(&value)),
            "border-right-style" => out.border_right = Some(border_shows(&value)),
            "border-bottom-style" => out.border_bottom = Some(border_shows(&value)),
            "border-left-style" => out.border_left = Some(border_shows(&value)),
            _ => {}
        }
    }
    if let Some(absolute) = absolute {
        out.offscreen = Some(absolute && far);
    }
    out
}

/// True if a media query list of `@media` holds for the reader: a screen in the light
/// scheme, in the column of the default settings (560 px, 35 em). A query of the type
/// `print`, of an e-reader (`amzn-kf8`), or of a feature that the reader does not know
/// does not hold.
pub fn media_holds(query: &str) -> bool {
    let query = query.to_ascii_lowercase();
    query.split(',').any(|one| {
        let one = one.trim();
        let (negated, one) = match one.strip_prefix("not ") {
            Some(rest) => (true, rest.trim()),
            None => (false, one.strip_prefix("only ").unwrap_or(one).trim()),
        };
        let mut holds = true;
        for part in one.split(" and ") {
            let part = part.trim();
            holds &= match part {
                "" | "all" | "screen" => true,
                _ if part.starts_with('(') => feature_holds(part.trim_matches(['(', ')'])),
                _ => false,
            };
        }
        holds != negated
    })
}

fn feature_holds(feature: &str) -> bool {
    const WIDTH_EM: f32 = 35.0;
    let Some((name, value)) = feature.split_once(':') else {
        return matches!(feature.trim(), "color" | "prefers-color-scheme");
    };
    let value = value.trim();
    let em = || match length_of(value)? {
        Length::Em(em) => Some(em),
        Length::Percent(_) => None,
    };
    match name.trim() {
        "prefers-color-scheme" => value == "light",
        "orientation" => value == "portrait",
        "min-width" | "min-device-width" => em().is_some_and(|v| WIDTH_EM >= v),
        "max-width" | "max-device-width" => em().is_some_and(|v| WIDTH_EM <= v),
        _ => false,
    }
}

/// True if the condition of `@supports` holds: the reader takes a condition without `not`
/// as true, as a browser does for the declarations of the books.
pub fn supports_holds(condition: &str) -> bool {
    !condition
        .to_ascii_lowercase()
        .split(|c: char| !c.is_alphanumeric())
        .any(|w| w == "not")
}

/// The end of the block that starts after its `{`: the index after its `}`.
fn block_end(after: &str) -> usize {
    let mut depth = 1;
    for (i, c) in after.char_indices() {
        match c {
            '{' => depth += 1,
            '}' => {
                depth -= 1;
                if depth == 0 {
                    return i + 1;
                }
            }
            _ => {}
        }
    }
    after.len()
}

impl Stylesheet {
    /// Adds the rules of one style sheet. Later rules win over earlier ones of the same
    /// specificity.
    ///
    /// A sheet that comes after [`MAX_CSS_BYTES`] of CSS is skipped, and the rules after
    /// [`MAX_RULES`] are dropped.
    pub fn add(&mut self, css: &str) {
        if self.is_full() {
            return;
        }
        // Only the part of the sheet that fits in what is left of `MAX_CSS_BYTES` is read:
        // the limit counts the CSS before its copies, not after.
        let room = MAX_CSS_BYTES - self.bytes;
        let mut end = css.len().min(room);
        while !css.is_char_boundary(end) {
            end -= 1;
        }
        let css = &css[..end];
        self.bytes = self.bytes.saturating_add(css.len());
        let css = strip_comments(css);
        self.add_block(&css, 0);
    }

    /// Adds the rules of `css`, a sheet or the inside of a conditional rule at `depth`.
    fn add_block(&mut self, css: &str, depth: usize) {
        let mut rest = css;
        while let Some(open) = rest.find('{') {
            // A statement at-rule (for example `@import`) can come before the selector.
            let prelude = rest[..open].rsplit(';').next().unwrap_or_default().trim();
            let after = &rest[open + 1..];
            if let Some(at_rule) = prelude.strip_prefix('@') {
                let end = block_end(after);
                let inside = &after[..end.saturating_sub(1)];
                let (name, condition) = at_rule
                    .split_once(char::is_whitespace)
                    .unwrap_or((at_rule, ""));
                let name = name.to_ascii_lowercase();
                let holds = match name.as_str() {
                    "media" => media_holds(condition),
                    // `@supports(font-size: 0)` has no space after its name.
                    _ if name.starts_with("supports") => {
                        supports_holds(&format!("{} {condition}", &name["supports".len()..]))
                    }
                    _ => false,
                };
                if holds && depth < MAX_NESTING {
                    self.add_block(inside, depth + 1);
                }
                if self.is_full() {
                    return;
                }
                rest = &after[end..];
                continue;
            }
            let close = after.find('}').unwrap_or(after.len());
            let (body, important) = split_important(&after[..close]);
            let declarations = parse_declarations(&body);
            let important = important
                .map(|body| parse_declarations(&body))
                .filter(|d| *d != Declarations::default());
            // A rule without a declaration that the reader reads changes nothing.
            if declarations != Declarations::default() || important.is_some() {
                for (selector, pseudo) in prelude.split(',').filter_map(selector::parse_with_pseudo)
                {
                    if self.count >= MAX_RULES {
                        return;
                    }
                    // The declarations of `!important` are a rule of their own, and it
                    // counts in `MAX_RULES`.
                    let order = self.count;
                    if let Some(important) = &important {
                        self.count += 1;
                        self.insert(selector.clone(), pseudo, important, order, true);
                        if self.count >= MAX_RULES {
                            return;
                        }
                    }
                    if declarations != Declarations::default() {
                        self.count += 1;
                        self.insert(selector, pseudo, &declarations, order, false);
                    }
                }
            }
            rest = after.get(close + 1..).unwrap_or("");
        }
    }

    /// True if the sheet takes no more CSS: it has [`MAX_RULES`] rules, or it read
    /// [`MAX_CSS_BYTES`] of CSS.
    pub fn is_full(&self) -> bool {
        self.count >= MAX_RULES || self.bytes >= MAX_CSS_BYTES
    }

    fn insert(
        &mut self,
        selector: Selector,
        pseudo: Option<PseudoElement>,
        declarations: &Declarations,
        order: usize,
        important: bool,
    ) {
        let last = &selector.last;
        if !important && pseudo.is_none() && selector.is_plain() && last.classes.is_empty() {
            // The rules of one tag have one specificity, so merging them in order gives
            // what applying them one by one gives.
            match &last.tag {
                Some(tag) => self
                    .tags
                    .entry(tag.clone())
                    .or_default()
                    .apply(declarations),
                None => self.universal.apply(declarations),
            }
            return;
        }
        let index = self.rules.len();
        let list = if let Some(id) = &last.id {
            self.by_id.entry(id.clone()).or_default()
        } else if let Some(class) = last.classes.first() {
            self.by_class.entry(class.clone()).or_default()
        } else if let Some(name) = last.first_attribute() {
            self.by_attribute.entry(name.to_owned()).or_default()
        } else if let Some(tag) = &last.tag {
            self.by_tag.entry(tag.clone()).or_default()
        } else {
            &mut self.any
        };
        list.push(index);
        let keys = selector.ancestor_keys();
        self.ancestor_spans
            .push((self.ancestor_keys.len(), keys.len()));
        self.ancestor_keys.extend(keys);
        self.attribute_names.extend(selector.attribute_names());
        self.siblings = self.siblings.max(selector.siblings());
        self.types |= selector.tests_types();
        self.rules.push(Rule {
            // A declaration of `!important` wins over each declaration without it.
            rank: (
                selector.specificity() + if important { IMPORTANT } else { 0 },
                order,
            ),
            selector,
            pseudo,
            declarations: declarations.clone(),
        });
    }

    /// True if a selector of the sheet tests the attribute `name` (in lower case).
    pub fn tests_attribute(&self, name: &str) -> bool {
        self.attribute_names.contains(name)
    }

    /// The earlier siblings that the selectors of the sheet test.
    pub fn siblings(&self) -> usize {
        self.siblings
    }

    /// True if a selector of the sheet tests the place of an element among the siblings
    /// of its tag.
    pub fn types(&self) -> bool {
        self.types
    }

    /// The declarations of an element of `tag` with `classes` alone: without a parent
    /// and without siblings.
    pub fn declarations(&self, tag: &str, classes: &[&str]) -> Declarations {
        let mut ancestry = Ancestry::default();
        ancestry.open(tag, &[("class", classes.join(" "))]);
        self.declarations_in(&ancestry)
    }

    /// The declarations of the innermost open element of `ancestry`.
    pub fn declarations_in(&self, ancestry: &Ancestry) -> Declarations {
        self.styles_in(ancestry).element
    }

    /// The declarations of the innermost open element of `ancestry`, and of its
    /// `::before` and its `::after`.
    pub fn styles_in(&self, ancestry: &Ancestry) -> Styles {
        let Some(element) = ancestry.current() else {
            return Styles::default();
        };
        let mut out = Styles {
            element: self.universal.clone(),
            ..Styles::default()
        };
        if let Some(declarations) = self.tags.get(&element.tag) {
            out.element.apply(declarations);
        }
        if self.rules.is_empty() {
            return out;
        }
        let mut candidates = self.candidates.borrow_mut();
        candidates.clear();
        if let Some(id) = &element.id
            && let Some(list) = self.by_id.get(id)
        {
            candidates.extend(list);
        }
        for class in &element.classes {
            if let Some(list) = self.by_class.get(class) {
                candidates.extend(list);
            }
        }
        if let Some(list) = self.by_tag.get(&element.tag) {
            candidates.extend(list);
        }
        if !self.by_attribute.is_empty() {
            for name in element.attribute_names() {
                if let Some(list) = self.by_attribute.get(name) {
                    candidates.extend(list);
                }
            }
        }
        candidates.extend(&self.any);
        // A rule is under one key only, and the classes of an element are without
        // duplicates (`selector::Element::classes`): no rule is twice in `candidates`. The rules
        // that match apply in the order of their rank.
        let mut work = self.work.get();
        let mut matched = self.matched.borrow_mut();
        matched.clear();
        for &index in candidates.iter() {
            if work >= MAX_MATCH_WORK {
                break;
            }
            let (start, len) = self.ancestor_spans[index];
            if ancestry.may_have(&self.ancestor_keys[start..start + len])
                && self.rules[index]
                    .selector
                    .matches(ancestry, &mut work, MAX_MATCH_WORK)
            {
                matched.push(index);
            }
        }
        self.work.set(work);
        matched.sort_by_key(|&index| self.rules[index].rank);
        for &index in matched.iter() {
            let rule = &self.rules[index];
            let target = match rule.pseudo {
                None => &mut out.element,
                Some(PseudoElement::Before) => out.before.get_or_insert_with(Declarations::default),
                Some(PseudoElement::After) => out.after.get_or_insert_with(Declarations::default),
            };
            target.apply(&rule.declarations);
        }
        out
    }
}

/// The sheet of the style sheets that the last chapter read. The chapters of a book link
/// the same sheets, so the next chapter with the same sheets takes a copy of the sheet,
/// without reading its CSS again.
#[derive(Debug, Default)]
pub struct ParsedSheets {
    last: Mutex<Option<(Vec<String>, Stylesheet)>>,
}

impl ParsedSheets {
    /// The sheet of the CSS of `sources`, in their order: what adding each one to an empty
    /// sheet gives.
    pub fn sheet_of(&self, sources: &[String]) -> Stylesheet {
        if let Ok(last) = self.last.lock()
            && let Some((key, sheet)) = last.as_ref()
            && key.as_slice() == sources
        {
            return sheet.clone();
        }
        let mut sheet = Stylesheet::default();
        for css in sources {
            sheet.add(css);
        }
        if let Ok(mut last) = self.last.lock() {
            *last = Some((sources.to_vec(), sheet.clone()));
        }
        sheet
    }
}

#[cfg(test)]
#[path = "css_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "css_room_tests.rs"]
mod room_tests;
