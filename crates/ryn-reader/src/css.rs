use std::cell::{Cell, RefCell};
use std::collections::{HashMap, HashSet};
use std::sync::Mutex;

use ryn_api::{BlockPlace, CellPlace, Length, TextAlignment, TextTransform};
use ryn_formats::safe_markup::{css_marks, replace_comments, split_css};

use crate::selector::{self, Ancestry, PseudoElement, Selector};

/// The rules after this many are dropped. The largest real sheet of `corpus/` has 340 selectors.
const MAX_RULES: usize = 50_000;

/// The CSS after this many bytes, over all sheets, is skipped. The largest real sheet of `corpus/`
/// has about 16 KB.
pub const MAX_CSS_BYTES: usize = 16 * 1024 * 1024;

/// The most steps of matching for one [`Stylesheet`], against a hostile book. After them, only the
/// rules of a bare tag or of `*` without `!important` still apply.
const MAX_MATCH_WORK: usize = 100_000_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Display {
    None,
    Block,
    InlineBlock,
    Inline,
    Shown,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum LinePlace {
    /// In ems above the baseline.
    Raised(f32),
    Top,
    Middle,
    Bottom,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum WhiteSpace {
    #[default]
    Normal,
    Pre,
    PreLine,
}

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

    pub fn marker(self, number: i64) -> Option<String> {
        let letters = |alphabet: &[char]| {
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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Origin {
    Book,
    Parent,
    Tag,
}

impl Origin {
    fn of(value: &str) -> Origin {
        match value {
            "inherit" | "unset" => Origin::Parent,
            "revert" => Origin::Tag,
            _ => Origin::Book,
        }
    }

    fn book(self, value: bool) -> Option<bool> {
        (self == Origin::Book).then_some(value)
    }
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Declarations {
    pub align: Option<TextAlignment>,
    pub align_last: Option<Option<TextAlignment>>,
    pub align_side: Option<bool>,
    pub align_last_side: Option<bool>,
    /// In ems.
    pub text_indent: Option<f32>,
    pub margin_left: Option<f32>,
    pub margin_right: Option<f32>,
    pub margin_top: Option<f32>,
    pub margin_bottom: Option<f32>,
    pub auto_left: Option<bool>,
    pub auto_right: Option<bool>,
    pub padding_left: Option<f32>,
    pub padding_right: Option<f32>,
    pub padding_top: Option<f32>,
    pub padding_bottom: Option<f32>,
    pub italic: Option<bool>,
    pub bold: Option<bool>,
    pub medium: Option<bool>,
    pub small_caps: Option<bool>,
    pub underline: Option<bool>,
    pub strikethrough: Option<bool>,
    pub overline: Option<bool>,
    /// Relative to the size of the parent, or to the root if `font_root` is true.
    pub font_scale: Option<f32>,
    pub font_root: Option<bool>,
    pub superscript: Option<bool>,
    pub cell_place: Option<CellPlace>,
    pub line_place: Option<LinePlace>,
    pub subscript: Option<bool>,
    /// A `vertical-align` of `100%` or more starts a dropped line. A length (`1.5em`) only raises
    /// words in their line.
    pub drop: Option<bool>,
    pub hidden: Option<bool>,
    pub invisible: Option<bool>,
    pub display: Option<Display>,
    pub white_space: Option<WhiteSpace>,
    pub list_style: Option<ListStyle>,
    pub list_inside: Option<bool>,
    pub list_item: Option<bool>,
    pub all_initial: Option<bool>,
    pub transform: Option<TextTransform>,
    /// In ems, and true if the unit was `em`, `ex`, or `ch`: a `px` does not scale with the text
    /// size of the element.
    pub letter_space: Option<(f32, bool)>,
    pub width: Option<Length>,
    pub width_zero: Option<bool>,
    pub background: Option<bool>,
    pub max_width: Option<Length>,
    pub height: Option<Length>,
    pub float: Option<Option<BlockPlace>>,
    pub offscreen: Option<bool>,
    pub content: Option<String>,
    pub border_top: Option<bool>,
    pub border_bottom: Option<bool>,
    pub border_left: Option<bool>,
    pub border_right: Option<bool>,
    pub collapse: Option<bool>,
    pub rtl: Option<bool>,
    pub shrink: Option<bool>,
    pub hyphens: Option<bool>,
    pub margin_top_font: Option<bool>,
    pub margin_bottom_font: Option<bool>,
    pub margin_left_font: Option<bool>,
    pub margin_right_font: Option<bool>,
    pub padding_top_font: Option<bool>,
    pub padding_bottom_font: Option<bool>,
    pub padding_left_font: Option<bool>,
    pub padding_right_font: Option<bool>,
    /// The layout takes an indent in the ems of its block, so an indent in another unit is divided
    /// by the text size of the block.
    pub text_indent_font: Option<bool>,
    /// Until `scale_percent_lengths`, a length in percent is a part of `COLUMN_EM`.
    pub margin_left_pct: Option<bool>,
    pub margin_right_pct: Option<bool>,
    pub padding_left_pct: Option<bool>,
    pub padding_right_pct: Option<bool>,
    pub text_indent_pct: Option<bool>,
    pub italic_origin: Option<Origin>,
    pub weight_origin: Option<Origin>,
    pub small_caps_origin: Option<Origin>,
    pub rtl_origin: Option<Origin>,
}

impl Declarations {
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
            cell_place,
            line_place,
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
            background,
            italic_origin,
            weight_origin,
            small_caps_origin,
            rtl_origin
        );
    }

    pub fn take_origins(&mut self, tag: &Declarations) {
        macro_rules! take {
            ($($field:ident / $origin:ident),*) => {$(
                match self.$origin {
                    Some(Origin::Parent) => self.$field = None,
                    Some(Origin::Tag) => self.$field = tag.$field,
                    Some(Origin::Book) | None => {}
                }
            )*};
        }
        take!(
            italic / italic_origin,
            bold / weight_origin,
            medium / weight_origin,
            small_caps / small_caps_origin,
            rtl / rtl_origin
        );
    }

    /// `room` is the width of the containing block, in ems.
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
    rank: (usize, usize),
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Styles {
    pub element: Declarations,
    pub before: Option<Declarations>,
    pub after: Option<Declarations>,
}

/// The rules of a deeper `@media` or `@supports` are skipped.
const MAX_NESTING: usize = 8;

/// What one [`Stylesheet`] takes from a book. The app uses the limits above; a test can use smaller
/// ones.
#[derive(Debug, Clone, Copy)]
struct Limits {
    rules: usize,
    bytes: usize,
    work: usize,
}

impl Default for Limits {
    fn default() -> Limits {
        Limits {
            rules: MAX_RULES,
            bytes: MAX_CSS_BYTES,
            work: MAX_MATCH_WORK,
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct Stylesheet {
    limits: Limits,
    universal: Declarations,
    tags: HashMap<String, Declarations>,
    rules: Vec<Rule>,
    by_id: HashMap<String, Vec<usize>>,
    by_class: HashMap<String, Vec<usize>>,
    by_tag: HashMap<String, Vec<usize>>,
    by_attribute: HashMap<String, Vec<usize>>,
    any: Vec<usize>,
    attribute_names: HashSet<String>,
    siblings: usize,
    types: bool,
    last_child: bool,
    candidates: RefCell<Vec<usize>>,
    matched: RefCell<Vec<usize>>,
    ancestor_keys: Vec<u32>,
    ancestor_spans: Vec<(usize, usize)>,
    count: usize,
    bytes: usize,
    work: Cell<usize>,
}

/// The column of the default settings: 560 px of text of 19 px.
pub const COLUMN_EM: f32 = 29.5;
/// The height of a line of `line-height: normal`.
const LINE_EM: f32 = 1.2;

/// A longer length of a book is cut to this.
pub(crate) const MAX_EM: f32 = 16.0;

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

fn list_position(value: &str) -> Option<bool> {
    value.split_whitespace().find_map(|word| match word {
        "inside" => Some(true),
        "outside" => Some(false),
        _ => None,
    })
}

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

fn width(value: &str) -> Option<Length> {
    match length_of(value)? {
        Length::Em(em) if em > 0.0 => Some(Length::Em(em.min(MAX_EM * 10.0))),
        Length::Percent(percent) if percent > 0.0 => Some(Length::Percent(percent.min(100.0))),
        _ => None,
    }
}

pub fn used_width(width: Option<Length>, max_width: Option<Length>) -> Option<Length> {
    match (width, max_width) {
        (Some(Length::Em(w)), Some(Length::Em(m))) => Some(Length::Em(w.min(m))),
        (Some(Length::Percent(w)), Some(Length::Percent(m))) => Some(Length::Percent(w.min(m))),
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

pub fn width_attribute(value: &str) -> Option<Length> {
    let value = value.trim();
    if value.bytes().all(|b| b.is_ascii_digit() || b == b'.') {
        let px: f32 = value.parse().ok()?;
        (px.is_finite() && px > 0.0).then(|| Length::Em((px / 16.0).min(MAX_EM * 10.0)))
    } else {
        width(value)
    }
}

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

fn alignment(value: &str) -> Option<TextAlignment> {
    match value {
        "left" | "start" => Some(TextAlignment::Start),
        "center" => Some(TextAlignment::Center),
        "right" | "end" => Some(TextAlignment::End),
        "justify" => Some(TextAlignment::Justify),
        _ => None,
    }
}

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

fn zero_width(value: &str) -> bool {
    value
        .trim_end_matches(|c: char| c.is_ascii_alphabetic())
        .parse::<f32>()
        .is_ok_and(|width| width == 0.0)
}

fn content(value: &str) -> String {
    let mut out = String::new();
    let mut chars = value.chars().peekable();
    let mut depth = 0usize;
    while let Some(c) = chars.next() {
        match c {
            '(' => depth += 1,
            ')' => depth = depth.saturating_sub(1),
            _ => {}
        }
        if c != '"' && c != '\'' {
            continue;
        }
        let quote = c;
        let start = out.len();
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
            if chars.peek().is_some_and(|c| c.is_whitespace()) {
                chars.next();
            }
            if let Some(c) = u32::from_str_radix(&hex, 16).ok().and_then(char::from_u32) {
                out.push(c);
            }
        }
        if depth > 0 {
            out.truncate(start);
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

/// A longer text is cut. The longest of the measured books is one character.
const MAX_CONTENT_BYTES: usize = 64;

fn weight(value: &str) -> u32 {
    match value {
        "bold" | "bolder" => 700,
        "normal" | "lighter" => 400,
        number => number.parse::<u32>().unwrap_or(400),
    }
}

/// Above each specificity: `Selector::specificity` is below 1 000 000.
const IMPORTANT: usize = 1_000_000;

fn split_important(body: &str) -> (std::borrow::Cow<'_, str>, Option<String>) {
    if !body.contains('!') {
        return (std::borrow::Cow::Borrowed(body), None);
    }
    let mut normal = String::new();
    let mut important = String::new();
    for declaration in split_css(body, b';') {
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

pub fn parse_declarations(body: &str) -> Declarations {
    let mut out = Declarations::default();
    let mut absolute = None;
    let mut far = false;
    for declaration in split_css(body, b';') {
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
            "font-style" => {
                let origin = Origin::of(&value);
                out.italic_origin = Some(origin);
                out.italic = origin.book(matches!(value.as_str(), "italic" | "oblique"));
            }
            "font-weight" => {
                let origin = Origin::of(&value);
                let weight = weight(&value);
                out.weight_origin = Some(origin);
                out.bold = origin.book(weight >= 600);
                out.medium = origin.book((500..600).contains(&weight));
            }
            "font-variant" | "font-variant-caps" => {
                let origin = Origin::of(&value);
                out.small_caps_origin = Some(origin);
                out.small_caps = origin.book(value.contains("small-caps"));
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
                    out.italic_origin = Some(Origin::Book);
                    out.weight_origin = Some(Origin::Book);
                    out.small_caps_origin = Some(Origin::Book);
                }
            }
            // `superscript` stays as it is: a `sup` with `top` or `text-top` is still raised.
            "vertical-align" if matches!(value.as_str(), "top" | "text-top") => {
                out.subscript = Some(false);
                out.cell_place = Some(CellPlace::Top);
                out.line_place = Some(LinePlace::Top);
                out.drop = Some(false);
            }
            "vertical-align" => {
                out.superscript = Some(value == "super");
                out.subscript = Some(value == "sub");
                out.cell_place = Some(match value.as_str() {
                    "middle" => CellPlace::Middle,
                    "bottom" => CellPlace::Bottom,
                    _ => CellPlace::Top,
                });
                out.line_place = Some(match value.as_str() {
                    "middle" => LinePlace::Middle,
                    "bottom" | "text-bottom" => LinePlace::Bottom,
                    "super" => LinePlace::Raised(0.4),
                    "sub" => LinePlace::Raised(-0.2),
                    _ => LinePlace::Raised(match length_of(&value) {
                        Some(Length::Em(em)) => em,
                        Some(Length::Percent(percent)) => percent / 100.0 * LINE_EM,
                        None => 0.0,
                    }),
                });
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
                    "inline" | "initial" | "unset" => Some(Display::Inline),
                    "inherit" | "revert" => Some(Display::Shown),
                    _ if value.starts_with("table-") || value == "contents" => Some(Display::Shown),
                    _ => None,
                };
                if let Some(display) = display {
                    out.display = Some(display);
                    out.list_item = Some(matches!(value.as_str(), "list-item" | "revert"));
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
            // Not `None`: `none` takes back the `max-width` of an earlier rule.
            "max-width" if value == "none" => out.max_width = Some(Length::Percent(100.0)),
            "max-width" => out.max_width = width(&value),
            "border-collapse" => out.collapse = Some(value == "collapse"),
            "all" if matches!(value.as_str(), "initial" | "inherit" | "unset" | "revert") => {
                let initial = value == "initial";
                out = Declarations {
                    all_initial: Some(initial),
                    ..Declarations::default()
                };
                if matches!(value.as_str(), "unset" | "revert") {
                    out.margin_left = Some(0.0);
                    out.margin_right = Some(0.0);
                }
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
            "direction" => {
                let origin = Origin::of(&value);
                out.rtl_origin = Some(origin);
                out.rtl = origin.book(value == "rtl");
            }
            "visibility" => {
                out.invisible = match value.as_str() {
                    "hidden" | "collapse" => Some(true),
                    "visible" | "initial" | "inherit" | "unset" | "revert" => Some(false),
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
            "border-style" => {
                if let Some([top, right, bottom, left]) = sides(&value) {
                    out.border_top = Some(border_shows(top));
                    out.border_right = Some(border_shows(right));
                    out.border_bottom = Some(border_shows(bottom));
                    out.border_left = Some(border_shows(left));
                }
            }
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

/// The column of the default settings is 560 px wide: 35 em in a media query.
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

pub fn supports_holds(condition: &str) -> bool {
    !condition
        .to_ascii_lowercase()
        .split(|c: char| !c.is_alphanumeric())
        .any(|w| w == "not")
}

fn split_block(after: &str) -> (&str, &str) {
    let mut depth = 1;
    for (i, mark) in css_marks(after) {
        match mark {
            b'{' => depth += 1,
            b'}' => {
                depth -= 1;
                if depth == 0 {
                    return (&after[..i], &after[i + 1..]);
                }
            }
            _ => {}
        }
    }
    (after, "")
}

fn find_mark(css: &str, wanted: u8) -> Option<usize> {
    css_marks(css).find_map(|(at, mark)| (mark == wanted).then_some(at))
}

impl Stylesheet {
    pub fn add(&mut self, css: &str) {
        if self.is_full() {
            return;
        }
        let room = self.limits.bytes - self.bytes;
        let mut end = css.len().min(room);
        while !css.is_char_boundary(end) {
            end -= 1;
        }
        let css = &css[..end];
        self.bytes = self.bytes.saturating_add(css.len());
        let css = replace_comments(css, "");
        self.add_block(&css, 0);
    }

    fn add_block(&mut self, css: &str, depth: usize) {
        let mut rest = css;
        while let Some(open) = find_mark(rest, b'{') {
            let before = &rest[..open];
            let statements = css_marks(before).filter(|(_, mark)| *mark == b';').last();
            let prelude = before[statements.map_or(0, |(at, _)| at + 1)..].trim();
            let after = &rest[open + 1..];
            if let Some(at_rule) = prelude.strip_prefix('@') {
                let (inside, following) = split_block(after);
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
                rest = following;
                continue;
            }
            let close = find_mark(after, b'}').unwrap_or(after.len());
            let (body, important) = split_important(&after[..close]);
            let declarations = parse_declarations(&body);
            let important = important
                .map(|body| parse_declarations(&body))
                .filter(|d| *d != Declarations::default());
            if declarations != Declarations::default() || important.is_some() {
                for (selector, pseudo) in
                    split_css(prelude, b',').filter_map(selector::parse_with_pseudo)
                {
                    if self.count >= self.limits.rules {
                        return;
                    }
                    let order = self.count;
                    if let Some(important) = &important {
                        self.count += 1;
                        self.insert(selector.clone(), pseudo, important, order, true);
                        if self.count >= self.limits.rules {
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

    pub fn is_full(&self) -> bool {
        self.count >= self.limits.rules || self.bytes >= self.limits.bytes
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
            // Merging in order is right only because the rules of one tag have one specificity.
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
        self.last_child |= selector.tests_last_child();
        self.rules.push(Rule {
            rank: (
                selector.specificity() + if important { IMPORTANT } else { 0 },
                order,
            ),
            selector,
            pseudo,
            declarations: declarations.clone(),
        });
    }

    pub fn tests_attribute(&self, name: &str) -> bool {
        self.attribute_names.contains(name)
    }

    pub fn siblings(&self) -> usize {
        self.siblings
    }

    pub fn types(&self) -> bool {
        self.types
    }

    pub fn tests_last_child(&self) -> bool {
        self.last_child
    }

    pub fn declarations(&self, tag: &str, classes: &[&str]) -> Declarations {
        let mut ancestry = Ancestry::default();
        ancestry.open(tag, &[("class", classes.join(" "))]);
        self.declarations_in(&ancestry)
    }

    pub fn declarations_in(&self, ancestry: &Ancestry) -> Declarations {
        self.styles_in(ancestry).element
    }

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
        let mut work = self.work.get();
        if self.rules.is_empty() || work >= self.limits.work {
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
        work += candidates.len();
        let mut matched = self.matched.borrow_mut();
        matched.clear();
        for &index in candidates.iter() {
            if work >= self.limits.work {
                break;
            }
            let (start, len) = self.ancestor_spans[index];
            work += len;
            if ancestry.may_have(&self.ancestor_keys[start..start + len])
                && self.rules[index]
                    .selector
                    .matches(ancestry, &mut work, self.limits.work)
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

#[derive(Debug, Default)]
pub struct ParsedSheets {
    last: Mutex<Option<(Vec<String>, Stylesheet)>>,
}

impl ParsedSheets {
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

#[cfg(test)]
#[path = "css_panic_tests.rs"]
mod panic_tests;
