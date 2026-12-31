use std::borrow::Cow;
use std::collections::{BTreeMap, HashMap, VecDeque};
use std::ops::Range;
use std::path::PathBuf;
use std::sync::Arc;

use ryn_api::math::layout::{GlyphStyle, MathBox, MathMeasure};
use ryn_api::{
    BlockBorder, BlockPlace, BlockRole, CellPlace, ImageBlock, Inline, InlinePicture, Length,
    LinkTarget, RenderBlock, RenderChapter, RunStyle, StyledRun, TableStyle, TextAlignment,
    TextBlock, TextTransform, font_scale,
};

use super::blocks::{BlockCount, Mark, Spot, group_reaches, opening, page_of_block};
use super::picture::LargePicture;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct FragmentFont {
    pub bold: bool,
    pub medium: bool,
    pub italic: bool,
    pub monospace: bool,
    /// In hundredths of an em.
    pub letter_space: u8,
}

impl FragmentFont {
    pub fn of(style: &RunStyle) -> FragmentFont {
        FragmentFont {
            bold: style.bold,
            medium: style.medium && !style.bold,
            italic: style.italic,
            monospace: style.monospace,
            letter_space: style.letter_space,
        }
    }

    pub fn of_math(style: GlyphStyle) -> FragmentFont {
        FragmentFont {
            bold: style.bold,
            italic: style.italic,
            ..FragmentFont::default()
        }
    }
}

pub trait Measure {
    fn width(&self, text: &str, font: FragmentFont, size: f32) -> f32;
    fn metrics(&self, font: FragmentFont, size: f32) -> (f32, f32);
    fn x_for_char(&self, text: &str, font: FragmentFont, size: f32, index: usize) -> f32;
    fn char_at_x(&self, text: &str, font: FragmentFont, size: f32, x: f32) -> usize;

    /// Without the extra space of [`Spacing`]: a formula draws its glyphs without it.
    fn natural_width(&self, text: &str, font: FragmentFont, size: f32) -> f32 {
        self.width(text, font, size)
    }

    fn ink(&self, _text: &str, _font: FragmentFont, _size: f32) -> Option<(f32, f32)> {
        None
    }
}

struct MathMeasures<'a>(&'a dyn Measure);

impl MathMeasure for MathMeasures<'_> {
    fn width(&self, text: &str, style: GlyphStyle, size: f32) -> f32 {
        self.0
            .natural_width(text, FragmentFont::of_math(style), size)
    }

    fn metrics(&self, style: GlyphStyle, size: f32) -> (f32, f32) {
        self.0.metrics(FragmentFont::of_math(style), size)
    }

    fn ink(&self, text: &str, style: GlyphStyle, size: f32) -> Option<(f32, f32)> {
        self.0.ink(text, FragmentFont::of_math(style), size)
    }
}

#[derive(Debug, Clone, Default)]
pub struct Formulas {
    parsed: Vec<Option<ryn_api::math::Formula>>,
    block: Vec<bool>,
}

impl Formulas {
    pub fn of(chapter: &RenderChapter) -> Formulas {
        Formulas {
            parsed: chapter
                .formulas
                .iter()
                .map(|f| ryn_api::math::parse(&f.mathml).ok())
                .collect(),
            block: chapter.formulas.iter().map(|f| f.block).collect(),
        }
    }

    fn get(&self, index: Option<u32>) -> Option<&ryn_api::math::Formula> {
        self.parsed.get(usize::try_from(index?).ok()?)?.as_ref()
    }

    fn drawn_runs<'a>(&self, inlines: &'a [Inline], at: usize) -> Vec<&'a StyledRun> {
        let mut runs: Vec<&StyledRun> = Vec::new();
        let mut end = 0;
        for inline in &inlines[at..] {
            let Inline::Text(run) = inline else {
                break;
            };
            let goes_on = match runs.first() {
                None => self.get(run.formula).is_some(),
                Some(first) => run.formula == first.formula && run.start == end,
            };
            if !goes_on {
                break;
            }
            end = run.start + run.text.chars().count() as u32;
            runs.push(run);
        }
        runs
    }

    /// A wide formula scales down and does not break at a relation: it keeps its form at each
    /// width, and a screen reader says it once.
    fn drawing(
        &self,
        index: Option<u32>,
        size: f32,
        room: f32,
        measure: &dyn Measure,
    ) -> Option<MathBox> {
        let formula = self.get(index)?;
        let drawing = ryn_api::math::layout::layout(formula, size, &MathMeasures(measure));
        Some(scaled_to(&drawing, room).unwrap_or(drawing))
    }

    fn is_display(&self, block: &TextBlock) -> bool {
        let mut formulas = block.inlines.iter().filter_map(|inline| match inline {
            Inline::Text(run) => Some(run.formula),
            Inline::LineBreak => None,
        });
        let Some(Some(first)) = formulas.next() else {
            return false;
        };
        formulas.all(|f| f == Some(first))
            && self.block.get(first as usize).copied().unwrap_or(false)
            && self.get(Some(first)).is_some()
    }
}

fn scaled_to(drawing: &MathBox, room: f32) -> Option<MathBox> {
    (drawing.width > room && room > 0.0).then(|| drawing.scaled(room / drawing.width))
}

/// In ems of the size of each piece of text.
/// GPUI has no letter spacing, and a hair space would add a character that the canonical text does
/// not have. So the space is only a position.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Spacing {
    pub letter: f32,
    pub word: f32,
}

impl Spacing {
    pub const NONE: Spacing = Spacing {
        letter: 0.0,
        word: 0.0,
    };

    pub fn is_none(self) -> bool {
        self == Spacing::NONE
    }

    pub fn of(self, font: FragmentFont) -> Spacing {
        Spacing {
            letter: self.letter + f32::from(font.letter_space) / 100.0,
            word: self.word,
        }
    }

    /// For each letter: the byte where it ends, and the space after it in pixels.
    pub fn gaps(self, text: &str, size: f32) -> Vec<(usize, f32)> {
        use unicode_segmentation::UnicodeSegmentation;
        if self.is_none() {
            return Vec::new();
        }
        text.grapheme_indices(true)
            .filter_map(|(at, letter)| {
                let first = letter.chars().next()?;
                let mut em = 0.0;
                if has_letter_space(first) {
                    em += self.letter;
                }
                if matches!(first, ' ' | '\u{a0}') {
                    em += self.word;
                }
                (em != 0.0).then_some((at + letter.len(), em * size))
            })
            .collect()
    }

    pub fn before(gaps: &[(usize, f32)], byte: usize) -> f32 {
        gaps.iter()
            .take_while(|(end, _)| *end <= byte)
            .map(|(_, gap)| gap)
            .sum()
    }
}

/// A space tears the letters of a cursive script apart, and the glyphs of a right-to-left script do
/// not run in the order of their characters.
fn has_letter_space(c: char) -> bool {
    !matches!(c,
        '\u{0590}'..='\u{08ff}'
        | '\u{1800}'..='\u{18af}'
        | '\u{fb1d}'..='\u{fdff}'
        | '\u{fe70}'..='\u{feff}')
}

pub struct Spaced<M> {
    pub natural: M,
    pub spacing: Spacing,
}

impl<M: Measure> Spaced<M> {
    pub fn new(natural: M, spacing: Spacing) -> Spaced<M> {
        Spaced { natural, spacing }
    }
}

impl<M: Measure> Measure for Spaced<M> {
    fn width(&self, text: &str, font: FragmentFont, size: f32) -> f32 {
        let gaps = self.spacing.of(font).gaps(text, size);
        self.natural.width(text, font, size) + gaps.iter().map(|(_, gap)| gap).sum::<f32>()
    }

    fn metrics(&self, font: FragmentFont, size: f32) -> (f32, f32) {
        self.natural.metrics(font, size)
    }

    fn natural_width(&self, text: &str, font: FragmentFont, size: f32) -> f32 {
        self.natural.natural_width(text, font, size)
    }

    fn ink(&self, text: &str, font: FragmentFont, size: f32) -> Option<(f32, f32)> {
        self.natural.ink(text, font, size)
    }

    fn x_for_char(&self, text: &str, font: FragmentFont, size: f32, index: usize) -> f32 {
        let natural = self.natural.x_for_char(text, font, size, index);
        let spacing = self.spacing.of(font);
        if spacing.is_none() {
            return natural;
        }
        let byte = text
            .char_indices()
            .nth(index)
            .map_or(text.len(), |(i, _)| i);
        natural + Spacing::before(&spacing.gaps(text, size), byte)
    }

    fn char_at_x(&self, text: &str, font: FragmentFont, size: f32, x: f32) -> usize {
        let spacing = self.spacing.of(font);
        if spacing.is_none() {
            return self.natural.char_at_x(text, font, size, x);
        }
        let gaps = spacing.gaps(text, size);
        let mut gaps = gaps.iter().peekable();
        let mut room = 0.0;
        let before: Vec<f32> = text
            .char_indices()
            .map(|(byte, _)| byte)
            .chain([text.len()])
            .map(|byte| {
                while let Some((_, gap)) = gaps.next_if(|(end, _)| *end <= byte) {
                    room += gap;
                }
                room
            })
            .collect();
        let place = |index: usize| self.natural.x_for_char(text, font, size, index) + before[index];
        // The places of the characters never go back, also in right-to-left text.
        let first_from = |x: f32| {
            let (mut low, mut high) = (0, before.len());
            while low < high {
                let middle = low + (high - low) / 2;
                if place(middle) < x {
                    low = middle + 1;
                } else {
                    high = middle;
                }
            }
            low
        };
        let next = first_from(x);
        let Some(last) = next.checked_sub(1) else {
            return 0;
        };
        let left = place(last);
        if next < before.len() && place(next) - x < x - left {
            next
        } else {
            first_from(left)
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LayoutConfig {
    pub width: f32,
    pub height: f32,
    pub font_size: f32,
    /// A multiple of the text size.
    pub line_spacing: f32,
    pub hyphenate: bool,
    pub scroll: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Fragment {
    pub text: String,
    /// The canonical-text offset of the first character. Each character of `text` is one character
    /// of the canonical text.
    pub start: u32,
    pub x: f32,
    pub width: f32,
    pub size: f32,
    pub font: FragmentFont,
    /// Negative for superscript.
    pub shift: f32,
    pub underline: bool,
    pub strikethrough: bool,
    pub overline: bool,
    pub link: Option<Arc<LinkTarget>>,
    /// The fragment holds the characters of the whole formula. A formula is one unit: a selection
    /// or a highlight that touches it covers all of it.
    pub math: Option<Arc<MathBox>>,
    /// No character of the canonical text. Only [`Line::generated`] holds such fragments.
    pub generated: bool,
    pub ruby: Option<Arc<str>>,
    /// Only between `tokens` and [`Page::add_line`], which puts it with the pictures of the page.
    pub picture: Option<Arc<LinePicture>>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LinePicture {
    path: PathBuf,
    alt: Option<String>,
    offset: u32,
    height: f32,
    raise: f32,
}

impl LinePicture {
    fn scaled(&self, scale: f32) -> LinePicture {
        LinePicture {
            height: self.height * scale,
            raise: self.raise * scale,
            ..self.clone()
        }
    }
}

impl Fragment {
    pub fn chars(&self) -> u32 {
        self.text.chars().count() as u32
    }

    pub fn end(&self) -> u32 {
        self.start + self.chars()
    }

    pub fn x_of(&self, index: usize, measure: &dyn Measure) -> f32 {
        if self.math.is_some() {
            return if index == 0 { 0.0 } else { self.width };
        }
        measure.x_for_char(&self.text, self.font, self.size, index)
    }

    pub fn index_at(&self, x: f32, measure: &dyn Measure) -> usize {
        if self.math.is_some() {
            return if x < self.width / 2.0 {
                0
            } else {
                self.chars() as usize
            };
        }
        measure.char_at_x(&self.text, self.font, self.size, x)
    }

    pub fn extent(&self, measure: &dyn Measure) -> (f32, f32) {
        match &self.math {
            Some(math) => (math.ascent, math.descent),
            None => measure.metrics(self.font, self.size),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Marker {
    pub text: String,
    pub x: f32,
    pub size: f32,
    pub note: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Line {
    pub top: f32,
    pub height: f32,
    /// From the top of the line.
    pub baseline: f32,
    pub fragments: Vec<Fragment>,
    pub marker: Option<Marker>,
    pub hyphen: Option<Fragment>,
    /// The next line goes on without a space of the book. False at the end of a block: the offsets
    /// of two blocks can touch.
    pub goes_on: bool,
    pub generated: Vec<Fragment>,
}

impl Line {
    pub fn has_text(&self) -> bool {
        self.fragments.iter().any(|f| !f.text.trim().is_empty())
    }

    pub fn rule_gap(&self, index: usize) -> f32 {
        let (Some(this), Some(next)) = (self.fragments.get(index), self.fragments.get(index + 1))
        else {
            return 0.0;
        };
        let ruled = this.underline || this.strikethrough || this.overline;
        let same = this.underline == next.underline
            && this.strikethrough == next.strikethrough
            && this.overline == next.overline
            && this.shift == next.shift
            && this.link == next.link
            && this.math.is_none()
            && next.math.is_none();
        let end = this.start + this.text.chars().count() as u32;
        let gap = next.x - (this.x + this.width);
        if ruled && same && next.start == end + 1 && gap > 0.0 {
            gap
        } else {
            0.0
        }
    }

    /// The room of a justified line, of a note mark, and of a reading is no space of the book.
    pub fn space_between(&self, gap: Range<f32>, end: u32, start: u32) -> bool {
        gap.end > gap.start + 0.5 && (start > end || self.adds_text(gap))
    }

    fn adds_text(&self, part: Range<f32>) -> bool {
        self.generated
            .iter()
            .any(|f| !f.text.is_empty() && part.contains(&(f.x + f.width / 2.0)))
    }

    fn goes_on_into(&self, next: &Line) -> bool {
        let (Some(last), Some(first)) = (self.fragments.last(), next.fragments.first()) else {
            return false;
        };
        last.end() == first.start
            && !self.adds_text(last.x + last.width..f32::INFINITY)
            && !next.adds_text(f32::NEG_INFINITY..first.x)
    }

    pub fn breaks_word_into(&self, next: &Line) -> bool {
        let (Some(last), Some(first)) = (self.fragments.last(), next.fragments.first()) else {
            return false;
        };
        self.hyphen.is_some()
            && last.math.is_none()
            && first.math.is_none()
            && last.link == first.link
            && last.end() == first.start
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

impl Rect {
    pub fn contains(&self, x: f32, y: f32) -> bool {
        x >= self.x && x < self.x + self.width && y >= self.y && y < self.y + self.height
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct PlacedImage {
    pub path: PathBuf,
    pub rect: Rect,
    pub offset: u32,
    pub alt: Option<String>,
    pub link: Option<Arc<LinkTarget>>,
    pub in_line: bool,
    /// In pixels of the file.
    pub natural: Option<(u32, u32)>,
}

impl PlacedImage {
    pub fn is_decoration(&self) -> bool {
        self.link.is_none() && self.has_empty_alt() && self.large().is_none()
    }

    pub(super) fn has_empty_alt(&self) -> bool {
        self.alt.as_deref().is_some_and(|alt| alt.trim().is_empty())
    }

    pub fn link_text(&self) -> String {
        self.alt.as_deref().unwrap_or_default().trim().to_owned()
    }
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Page {
    pub lines: Vec<Line>,
    pub images: Vec<PlacedImage>,
    pub rules: Vec<Rect>,
    /// In the order of the book.
    pub marks: Vec<Mark>,
    pub start: u32,
    pub end: u32,
    /// In the view Scroll: the text, and the space before the text of the next page. Pages put edge
    /// to edge are one column.
    pub height: f32,
}

impl Page {
    fn add_line(&mut self, mut line: Line) {
        for fragment in line.generated.extract_if(.., |f| f.picture.is_some()) {
            let Some(picture) = fragment.picture else {
                continue;
            };
            self.images.push(PlacedImage {
                path: picture.path.clone(),
                rect: Rect {
                    x: fragment.x,
                    y: line.top + line.baseline - picture.raise - picture.height,
                    width: fragment.width,
                    height: picture.height,
                },
                offset: picture.offset,
                alt: picture.alt.clone(),
                link: fragment.link,
                in_line: true,
                natural: None,
            });
        }
        self.lines.push(line);
    }

    fn shows_text(&self, offset: u32) -> bool {
        let mut fragments = self.lines.iter().flat_map(|l| &l.fragments);
        (self.start..self.end).contains(&offset)
            && fragments.any(|f| f.start <= offset && offset < f.end())
    }

    pub fn spot(&self, chapter: u32) -> Spot {
        Spot {
            block: opening(self).map_or(0, |mark| mark.block),
            ..Spot::text(chapter, self.start)
        }
    }

    fn is_empty(&self) -> bool {
        self.lines.is_empty() && self.images.is_empty() && self.rules.is_empty()
    }
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct ChapterLayout {
    /// Not always in the order of the offsets: in a table row that is taller than a page, the first
    /// cell goes on after the page on which the second cell starts.
    pub pages: Vec<Arc<Page>>,
    pub complete: bool,
}

fn pages_have(pages: &[Arc<Page>], need: Need) -> bool {
    match need {
        Need::Pages(n) => pages.len() >= n,
        Need::Offset(offset) => {
            pages.last().is_some_and(|page| page.start > offset)
                || pages.iter().rev().any(|page| page.shows_text(offset))
        }
        Need::Block { offset, block } => group_reaches(pages, offset, block)
            .unwrap_or_else(|| pages_have(pages, Need::Offset(offset))),
        Need::All => false,
    }
}

impl ChapterLayout {
    pub fn has(&self, need: Need) -> bool {
        self.complete || pages_have(&self.pages, need)
    }

    /// More pages of the chapter do not move `offset` to a later page.
    pub fn reaches(&self, offset: u32) -> bool {
        self.complete
            || self.page_for_offset(offset) + 1 < self.pages.len()
            || self.pages.last().is_some_and(|p| p.end > offset)
    }

    pub fn reaches_spot(&self, at: Spot) -> bool {
        match at.block {
            0 => self.reaches(at.offset),
            _ => self.has(Need::of(at)),
        }
    }

    pub fn page_of(&self, at: Spot) -> usize {
        let pages = self.pages.iter().enumerate();
        let openings = pages.filter_map(|(index, page)| Some((index, *opening(page)?)));
        let page = (at.block > 0).then(|| page_of_block(openings, at.offset, at.block));
        page.flatten()
            .unwrap_or_else(|| self.page_for_offset(at.offset))
    }

    /// `None`: the offset of `at` alone gives the place.
    pub fn block_place(&self, at: Spot) -> Option<(usize, f32)> {
        let marks = self.pages.iter().enumerate();
        marks
            .flat_map(|(index, page)| page.marks.iter().map(move |mark| (index, mark)))
            .filter(|(_, mark)| mark.is_at(at.offset) && mark.block <= at.block)
            .max_by_key(|(_, mark)| mark.block)
            .map(|(index, mark)| (index, mark.top))
    }

    /// 0 is the start, also of a chapter without text and pictures.
    pub fn ends_at(&self, offset: u32) -> bool {
        self.complete && offset > 0 && self.pages.iter().all(|page| page.end <= offset)
    }

    pub fn page_for_offset(&self, offset: u32) -> usize {
        if self.ends_at(offset) {
            return self.pages.len().saturating_sub(1);
        }
        let after = page_holding(self.pages.iter().map(|p| p.start), offset);
        let reached = self.pages.get(after).map_or(0, |p| p.start);
        if reached == offset {
            return after;
        }
        let nearest = |page: &Page| {
            let fragments = page.lines.iter().flat_map(|l| &l.fragments);
            let places = fragments
                .map(|f| f.start)
                .chain(page.images.iter().map(|i| i.offset));
            let before = places.filter(|place| *place <= offset);
            before.max().unwrap_or(page.start).max(page.start)
        };
        let starts = self.pages.iter().map(|page| {
            if page.start < offset && page.end > reached {
                nearest(page)
            } else {
                page.start
            }
        });
        page_holding(starts, offset)
    }
}

/// Two pages start at one offset if the first has no text (a page of pictures): the place of that
/// offset is the first of them.
pub fn page_holding(starts: impl Iterator<Item = u32>, offset: u32) -> usize {
    let mut before = (0, 0);
    for (index, start) in starts.enumerate() {
        if start == offset {
            return index;
        }
        if start < offset && start >= before.0 {
            before = (start, index);
        }
    }
    before.1
}

enum Token {
    Word(Vec<Fragment>),
    Space(f32),
    Break,
    Drop,
}

/// Each line of a word that is wider than the line measures the rest of its fragment again, so the
/// fragments of a very long word stay short.
const FRAGMENT_CHARS: usize = 1_000;

fn run_fragments(text: &str, start: u32, size: f32, small_caps: bool) -> Vec<(String, u32, f32)> {
    use unicode_segmentation::UnicodeSegmentation;
    let runs = same_size_runs(text, start, size, small_caps);
    if text.len() <= FRAGMENT_CHARS {
        return runs;
    }
    let mut out = Vec::new();
    for (text, start, size) in runs {
        let (mut piece, mut chars, mut at) = (String::new(), 0, start);
        for letter in text.graphemes(true) {
            let count = letter.chars().count();
            if chars > 0 && chars + count > FRAGMENT_CHARS {
                out.push((std::mem::take(&mut piece), at, size));
                at += std::mem::take(&mut chars) as u32;
            }
            piece.push_str(letter);
            chars += count;
        }
        out.push((piece, at, size));
    }
    out
}

fn same_size_runs(text: &str, start: u32, size: f32, small_caps: bool) -> Vec<(String, u32, f32)> {
    if !small_caps {
        return vec![(text.to_owned(), start, size)];
    }
    let mut out: Vec<(String, u32, f32)> = Vec::new();
    for (i, c) in text.chars().enumerate() {
        let mut upper = c.to_uppercase();
        let (shown, scale) = match (c.is_lowercase(), upper.next(), upper.next()) {
            (true, Some(u), None) => (u, 0.78),
            _ => (c, 1.0),
        };
        let piece_size = size * scale;
        match out.last_mut() {
            Some((text, _, s)) if *s == piece_size => text.push(shown),
            _ => out.push((shown.to_string(), start + i as u32, piece_size)),
        }
    }
    out
}

fn laid_text(run: &StyledRun) -> Cow<'_, str> {
    const TABS: [char; 2] = ['\t', '\u{c}'];
    if run.style.keep_spaces {
        Cow::Owned(run.text.replace(char::is_whitespace, "\u{a0}"))
    } else if run.text.contains(TABS) {
        Cow::Owned(run.text.replace(TABS, " "))
    } else {
        Cow::Borrowed(&run.text)
    }
}

/// The canonical text has one character for each shown one, so a letter without a single letter of
/// that case stays.
fn transformed(c: char, transform: TextTransform, word_start: bool) -> char {
    fn single(c: char, mut letters: impl Iterator<Item = char>) -> char {
        match (letters.next(), letters.next()) {
            (Some(letter), None) => letter,
            _ => c,
        }
    }
    let upper = transform == TextTransform::Uppercase
        || (transform == TextTransform::Capitalize && word_start);
    if upper {
        single(c, c.to_uppercase())
    } else if transform == TextTransform::Lowercase {
        single(c, c.to_lowercase())
    } else {
        c
    }
}

/// The 12 px note mark and 2 px before it.
pub const NOTE_MARK_ROOM: f32 = 14.0;

pub const RUBY_SCALE: f32 = 0.5;

const RUBY_GAP: f32 = 0.05;

fn ruby_font(base: &Fragment) -> (FragmentFont, f32) {
    let font = FragmentFont {
        letter_space: 0,
        ..base.font
    };
    (font, base.size * RUBY_SCALE)
}

/// A reading stands over its base, also where the book has `ruby-position: under`.
pub fn ruby_readings(
    fragments: &[Fragment],
    (left, right): (f32, f32),
    measure: &dyn Measure,
) -> Vec<Fragment> {
    let top = |f: &Fragment| measure.metrics(f.font, f.size).0 - f.shift;
    let mut out = Vec::new();
    for (index, base) in fragments.iter().enumerate() {
        let Some(reading) = base.ruby.as_deref().filter(|r| !r.is_empty()) else {
            continue;
        };
        let (mut end, mut ascent) = (base.x + base.width, top(base));
        for next in fragments[index + 1..].iter().filter(|f| !f.generated) {
            if next.ruby.as_deref() != Some("") {
                break;
            }
            end = next.x + next.width;
            ascent = ascent.max(top(next));
        }
        let (font, mut size) = ruby_font(base);
        let mut width = measure.width(reading, font, size);
        if width > right - left && width > 0.0 {
            size *= (right - left).max(0.0) / width;
            width = measure.width(reading, font, size);
        }
        let x = ((base.x + end - width) / 2.0).clamp(left, (right - width).max(left));
        let (_, descent) = measure.metrics(font, size);
        out.push(Fragment {
            text: reading.to_owned(),
            start: base.start,
            x,
            width,
            size,
            font,
            shift: -ascent - RUBY_GAP * base.size - descent,
            underline: false,
            strikethrough: false,
            overline: false,
            link: None,
            math: None,
            generated: true,
            ruby: None,
            picture: None,
        });
    }
    out
}

pub fn note_places(chapter: &RenderChapter) -> Vec<u32> {
    fn target(link: Option<&LinkTarget>, index: u32, out: &mut Vec<u32>) {
        if let Some(link) = link
            && link.footnote.is_some()
            && link.web.is_none()
            && link.chapter == index
        {
            out.push(link.offset);
        }
    }
    fn targets(block: &TextBlock, index: u32, out: &mut Vec<u32>) {
        for inline in &block.inlines {
            if let Inline::Text(run) = inline {
                target(run.link.as_deref(), index, out);
            }
        }
    }
    let mut places = Vec::new();
    for block in &chapter.blocks {
        match block {
            RenderBlock::Text(text) => targets(text, chapter.index, &mut places),
            RenderBlock::Table { rows, .. } => {
                for cell in rows.iter().flatten().flatten() {
                    targets(cell, chapter.index, &mut places);
                }
            }
            RenderBlock::Image(image) => {
                target(image.link.as_deref(), chapter.index, &mut places);
            }
            RenderBlock::Rule { .. } => {}
        }
    }
    places.sort_unstable();
    places.dedup();
    places
}

/// In px of the design boards (`.prose`): a length of a board is that share of the size of the text
/// of the page.
const BOARD_TEXT: f32 = 19.0;
const BOARD_LEADING: f32 = 31.0 / 19.0;
/// On the boards, `.prose h2` is 24/32 and `.fnote` is 14.5/23.
const HEADING_LEADING: f32 = (32.0 / 24.0) / BOARD_LEADING;
const NOTE_LEADING: f32 = (23.0 / 14.5) / BOARD_LEADING;
/// With the line spacing Tight, the lines of a long heading stay apart.
const HEADING_LEADING_LEAST: f32 = 1.2;

/// In px of the board `ReaderFootnoteEnd.dc.html`.
const NOTES_SPACE_BEFORE: f32 = 28.0;
const NOTES_RULE_WIDTH: f32 = 120.0;
const NOTES_RULE_SPACE_AFTER: f32 = 12.0;
const NOTES_HEADING_SIZE: f32 = 14.5;
const NOTES_HEADING_LINE: f32 = 23.0;
const NOTES_HEADING_SPACE_AFTER: f32 = 6.0;

/// In px of the board (`.fnote .lb`).
const NOTE_LABEL_SIZE: f32 = 12.0;

/// In ems of the text of the chapter: the margin that `ryn-reader` adds to a printed note.
const NOTE_LABEL_ROOM: f32 = 1.4;

pub fn wash_rect(page: &Page, range: &Range<u32>, width: f32) -> Option<Rect> {
    const PAD: f32 = 6.0;
    let mut lines = page.lines.iter().filter(|line| {
        line.fragments
            .iter()
            .any(|f| f.start < range.end && f.end() > range.start)
    });
    let first = lines.next()?;
    let last = lines.next_back().unwrap_or(first);
    Some(Rect {
        x: -PAD,
        y: first.top,
        width: width + 2.0 * PAD,
        height: last.top + last.height - first.top,
    })
}

pub fn note_ends(chapter: &RenderChapter) -> Vec<u32> {
    let mut ends: Vec<u32> = chapter
        .highlights
        .iter()
        .filter(|h| h.note.is_some())
        .map(|h| h.end)
        .collect();
    ends.sort_unstable();
    ends.dedup();
    ends
}

fn text_fragment(
    run: &StyledRun,
    text: &str,
    start: u32,
    base: f32,
    generated: bool,
    measure: &dyn Measure,
) -> Fragment {
    let style = run.style;
    let font = FragmentFont::of(&style);
    let size = base * font_scale(style.scale);
    Fragment {
        text: text.to_owned(),
        start,
        x: 0.0,
        width: measure.width(text, font, size),
        size,
        font,
        shift: run_shift(&style, base),
        underline: style.underline && !generated,
        strikethrough: style.strikethrough && !generated,
        overline: style.overline && !generated,
        link: if generated { None } else { run.link.clone() },
        math: None,
        generated,
        ruby: None,
        picture: None,
    }
}

/// The chapter can come from another computer, so each size can be any number.
fn picture_fragment(run: &StyledRun, picture: &InlinePicture, base: f32) -> Fragment {
    let size = base * font_scale(run.style.scale);
    let ems = |value: f32, most: f32| if value.is_finite() { value.clamp(-most, most) } else { 0.0 } * size;
    Fragment {
        text: String::new(),
        start: run.start,
        x: 0.0,
        width: ems(picture.width, 1000.0).max(1.0),
        size: base,
        font: FragmentFont::default(),
        shift: 0.0,
        underline: false,
        strikethrough: false,
        overline: false,
        link: run.link.clone(),
        math: None,
        generated: true,
        ruby: None,
        picture: Some(Arc::new(LinePicture {
            path: picture.path.clone(),
            alt: picture.alt.clone(),
            offset: run.start,
            height: ems(picture.height, 8.0).max(1.0),
            raise: ems(picture.raise, 8.0),
        })),
    }
}

fn run_shift(style: &RunStyle, base: f32) -> f32 {
    if style.superscript {
        -0.4 * base
    } else if style.subscript {
        0.2 * base
    } else {
        0.0
    }
}

/// A place where Japanese or Chinese breaks between characters gives a space of no width: a
/// justified line spreads its room over these places too, as a browser does with `text-justify:
/// auto`.
fn tokens(
    block: &TextBlock,
    base: f32,
    measure: &dyn Measure,
    notes: &[u32],
    formulas: &Formulas,
    room: f32,
) -> Vec<Token> {
    let mut tokens = Vec::new();
    let mut word: Vec<Fragment> = Vec::new();
    let mut before: Option<char> = None;
    let mut dropping = false;
    let mut at = 0;
    while at < block.inlines.len() {
        let inline = &block.inlines[at];
        let runs = formulas.drawn_runs(&block.inlines, at);
        at += runs.len().max(1);
        let raised = matches!(inline, Inline::Text(run) if run.style.drop);
        if dropping && !raised {
            if !word.is_empty() {
                tokens.push(Token::Word(std::mem::take(&mut word)));
            }
            tokens.push(Token::Drop);
            before = None;
        }
        dropping = raised;
        if let (Some(&first), Some(&last)) = (runs.first(), runs.last()) {
            let text: String = runs.iter().map(|run| run.text.as_str()).collect();
            let end = last.start + last.text.chars().count() as u32;
            let scale = font_scale(first.style.scale);
            let size = base * scale;
            if let Some(drawing) = formulas.drawing(first.formula, size, room, measure) {
                if let Some(text) = first.before.as_deref().filter(|t| !t.is_empty()) {
                    word.push(text_fragment(first, text, first.start, base, true, measure));
                }
                word.push(Fragment {
                    text,
                    start: first.start,
                    x: 0.0,
                    width: drawing.width,
                    size,
                    font: FragmentFont::default(),
                    shift: 0.0,
                    underline: false,
                    strikethrough: false,
                    overline: false,
                    link: first.link.clone(),
                    math: Some(Arc::new(drawing)),
                    generated: false,
                    ruby: None,
                    picture: None,
                });
                if notes.binary_search(&end).is_ok() {
                    word.push(Fragment {
                        text: String::new(),
                        start: end,
                        x: 0.0,
                        width: NOTE_MARK_ROOM,
                        size,
                        font: FragmentFont::default(),
                        shift: 0.0,
                        underline: false,
                        strikethrough: false,
                        overline: false,
                        link: None,
                        math: None,
                        generated: false,
                        ruby: None,
                        picture: None,
                    });
                }
                if let Some(text) = last.after.as_deref().filter(|t| !t.is_empty()) {
                    word.push(text_fragment(last, text, end, base, true, measure));
                }
                before = None;
                continue;
            }
        }
        if let Inline::Text(run) = inline
            && let Some(picture) = &run.picture
        {
            let generated = |text: &str| text_fragment(run, text, run.start, base, true, measure);
            word.extend(run.before.as_deref().map(generated));
            word.push(picture_fragment(run, picture, base));
            word.extend(run.after.as_deref().map(generated));
            if picture.space_after {
                tokens.push(Token::Word(std::mem::take(&mut word)));
                tokens.push(Token::Space(generated(" ").width));
            }
            before = None;
            continue;
        }
        let run = match inline {
            Inline::LineBreak => {
                before = None;
                if !word.is_empty() {
                    tokens.push(Token::Word(std::mem::take(&mut word)));
                }
                tokens.push(Token::Break);
                continue;
            }
            Inline::Text(run) => run,
        };
        let style = run.style;
        let font = FragmentFont::of(&style);
        let scale = font_scale(style.scale);
        let size = base * scale;
        let shift = run_shift(&style, base);
        let generated =
            |text: &str, start: u32| text_fragment(run, text, start, base, true, measure);
        if let Some(text) = run.before.as_deref().filter(|t| !t.is_empty()) {
            word.push(generated(text, run.start));
        }
        if let Some(reading) = run.ruby.as_deref().filter(|r| !r.is_empty())
            && let Some(first) = run.text.chars().next()
        {
            if before.is_some_and(|b| ryn_text::line_break::breaks_beside_cjk(b, first)) {
                if !word.is_empty() {
                    tokens.push(Token::Word(std::mem::take(&mut word)));
                }
                tokens.push(Token::Space(0.0));
            }
            let mut group = vec![run];
            while let Some(Inline::Text(next)) = block.inlines.get(at)
                && next.ruby.as_deref() == Some("")
                && next.formula.is_none()
            {
                group.push(next);
                at += 1;
            }
            let mut pieces = Vec::new();
            let mut letter_before = before;
            for (index, part) in group.iter().enumerate() {
                let generated = |text: &str, start: u32| Fragment {
                    ruby: None,
                    ..text_fragment(part, text, start, base, true, measure)
                };
                if index > 0
                    && let Some(text) = part.before.as_deref().filter(|t| !t.is_empty())
                {
                    pieces.push(generated(text, part.start));
                }
                let shown: String = laid_text(part)
                    .chars()
                    .map(|c| {
                        let word_start = letter_before
                            .is_none_or(|b| !(b.is_alphanumeric() || matches!(b, '\'' | '’')));
                        letter_before = Some(c);
                        transformed(c, part.style.transform, word_start)
                    })
                    .collect();
                let fragment = text_fragment(part, "", part.start, base, false, measure);
                for (text, start, size) in
                    run_fragments(&shown, part.start, fragment.size, part.style.small_caps)
                {
                    let head = pieces.iter().all(|f: &Fragment| f.generated);
                    pieces.push(Fragment {
                        width: measure.width(&text, fragment.font, size),
                        text,
                        start,
                        size,
                        ruby: Some(Arc::from(if head { reading } else { "" })),
                        ..fragment.clone()
                    });
                }
                let end = part.start + part.text.chars().count() as u32;
                if let Some(text) = part.after.as_deref().filter(|t| !t.is_empty()) {
                    pieces.push(generated(text, end));
                }
            }
            let width: f32 = pieces.iter().map(|f| f.width).sum();
            let Some(head) = pieces.iter().find(|f| !f.generated) else {
                continue;
            };
            let (font, size) = ruby_font(head);
            let room = ((measure.width(reading, font, size) - width) / 2.0)
                .min((room - width) / 2.0)
                .max(0.0);
            let last = group.last().map_or(run, |last| last);
            let end = last.start + last.text.chars().count() as u32;
            let space = |start: u32| Fragment {
                width: room,
                ..generated("", start)
            };
            if room > 0.0 {
                word.push(space(run.start));
            }
            word.extend(pieces);
            if room > 0.0 {
                word.push(space(end));
            }
            if notes.binary_search(&end).is_ok() {
                word.push(Fragment {
                    width: NOTE_MARK_ROOM,
                    shift: 0.0,
                    generated: false,
                    ..generated("", end)
                });
            }
            before = last.text.chars().last();
            continue;
        }
        let mut piece = String::new();
        let mut piece_start = run.start;
        let flush = |piece: &mut String, piece_start: u32, word: &mut Vec<Fragment>| {
            if piece.is_empty() {
                return;
            }
            for (text, start, size) in run_fragments(piece, piece_start, size, style.small_caps) {
                let width = measure.width(&text, font, size);
                word.push(Fragment {
                    text,
                    start,
                    x: 0.0,
                    width,
                    size,
                    font,
                    shift,
                    underline: style.underline,
                    strikethrough: style.strikethrough,
                    overline: style.overline,
                    link: run.link.clone(),
                    math: None,
                    generated: false,
                    ruby: None,
                    picture: None,
                });
            }
            piece.clear();
        };
        for (i, c) in laid_text(run).chars().enumerate() {
            if c == ' ' {
                flush(&mut piece, piece_start, &mut word);
                if !word.is_empty() {
                    tokens.push(Token::Word(std::mem::take(&mut word)));
                }
                tokens.push(Token::Space(measure.width(" ", font, size)));
                piece_start = run.start + i as u32 + 1;
                before = None;
            } else {
                // The break after a hyphen stays inside the word (`word_breaks`): justification
                // puts no room after a hyphen.
                if before.is_some_and(|b| ryn_text::line_break::breaks_beside_cjk(b, c)) {
                    flush(&mut piece, piece_start, &mut word);
                    if !word.is_empty() {
                        tokens.push(Token::Word(std::mem::take(&mut word)));
                    }
                    tokens.push(Token::Space(0.0));
                }
                let word_start =
                    before.is_none_or(|b| !(b.is_alphanumeric() || matches!(b, '\'' | '’')));
                before = Some(c);
                if piece.is_empty() {
                    piece_start = run.start + i as u32;
                }
                piece.push(transformed(c, style.transform, word_start));
                let after = run.start + i as u32 + 1;
                if notes.binary_search(&after).is_ok() {
                    flush(&mut piece, piece_start, &mut word);
                    word.push(Fragment {
                        text: String::new(),
                        start: after,
                        x: 0.0,
                        width: NOTE_MARK_ROOM,
                        size,
                        font,
                        shift: 0.0,
                        underline: false,
                        strikethrough: false,
                        overline: false,
                        link: None,
                        math: None,
                        generated: false,
                        ruby: None,
                        picture: None,
                    });
                }
            }
        }
        flush(&mut piece, piece_start, &mut word);
        if let Some(text) = run.after.as_deref().filter(|t| !t.is_empty()) {
            word.push(generated(text, run.start + run.text.chars().count() as u32));
        }
    }
    if !word.is_empty() {
        tokens.push(Token::Word(word));
    }
    tokens
}

fn fragment_head(fragment: &Fragment, at: usize, measure: &dyn Measure) -> Fragment {
    let text: String = fragment.text.chars().take(at).collect();
    Fragment {
        width: measure.width(&text, fragment.font, fragment.size),
        text,
        ..fragment.clone()
    }
}

fn fragment_tail(fragment: &Fragment, at: usize, measure: &dyn Measure) -> Fragment {
    let text: String = fragment.text.chars().skip(at).collect();
    Fragment {
        width: measure.width(&text, fragment.font, fragment.size),
        text,
        start: fragment.start + at as u32,
        ruby: None,
        ..fragment.clone()
    }
}

pub fn hyphenates(language: Option<&str>) -> bool {
    language.is_some_and(|l| {
        let l = l.to_ascii_lowercase();
        l == "en" || l == "eng" || l.starts_with("en-") || l.starts_with("en_")
    })
}

fn english() -> &'static hyphenation::Standard {
    use hyphenation::Load;
    static PATTERNS: std::sync::OnceLock<hyphenation::Standard> = std::sync::OnceLock::new();
    PATTERNS.get_or_init(|| {
        hyphenation::Standard::from_embedded(hyphenation::Language::EnglishUS)
            .expect("the hyphenation crate embeds valid English patterns")
    })
}

/// The character index of each break, and true if the break needs a hyphen.
fn word_breaks(word: &[char], hyphenate: bool) -> Vec<(usize, bool)> {
    use hyphenation::Hyphenator;
    let mut breaks: Vec<(usize, bool)> = word
        .windows(3)
        .enumerate()
        .filter(|&(_, three)| {
            ryn_text::line_break::breaks_after_hyphen(three[0], three[1], three[2])
                || ryn_text::line_break::breaks_after_dash(three[0], three[1], three[2])
        })
        .map(|(i, _)| (i + 2, false))
        .collect();
    let first = word.iter().position(|c| c.is_alphabetic());
    let last = word.iter().rposition(|c| c.is_alphabetic());
    if let (Some(first), Some(last)) = (first, last)
        && hyphenate
        && breaks.is_empty()
        && word[first..=last].iter().all(|c| c.is_alphabetic())
    {
        let letters: String = word[first..=last].iter().collect();
        let lower = letters.to_lowercase();
        if lower.chars().count() == letters.chars().count() {
            let (mut at, mut seen) = (first, 0);
            for byte in english().hyphenate(&lower).breaks {
                at += lower[seen..byte].chars().count();
                seen = byte;
                breaks.push((at, true));
            }
        }
    }
    breaks.sort_unstable();
    breaks
}

fn head_chars(fragment: &Fragment, room: f32, least: usize, measure: &dyn Measure) -> usize {
    let mut at = measure
        .char_at_x(&fragment.text, fragment.font, fragment.size, room)
        .clamp(least, fragment.chars() as usize - 1);
    // The nearest boundary can be past the room.
    while at > least && measure.x_for_char(&fragment.text, fragment.font, fragment.size, at) > room
    {
        at -= 1;
    }
    at
}

fn is_plain_word(word: &[char]) -> bool {
    let first = word.iter().position(|c| c.is_alphanumeric());
    let last = word.iter().rposition(|c| c.is_alphanumeric());
    let (Some(first), Some(last)) = (first, last) else {
        return false;
    };
    word[first..=last]
        .iter()
        .all(|c| c.is_alphabetic() || matches!(c, '\'' | '\u{2019}' | '-' | '\u{2010}'))
}

fn word_head(
    fragments: &VecDeque<Fragment>,
    at: usize,
    room: f32,
    measure: &dyn Measure,
) -> Option<Vec<Fragment>> {
    let mut head = Vec::new();
    let (mut left, mut width) = (at, 0.0);
    for fragment in fragments {
        let chars = fragment.chars() as usize;
        let whole = chars <= left;
        let part = if whole {
            fragment.clone()
        } else if left > 0 {
            fragment_head(fragment, left, measure)
        } else {
            break;
        };
        width += part.width;
        if width > room {
            return None;
        }
        head.push(part);
        if !whole {
            break;
        }
        left -= chars;
    }
    Some(head)
}

fn drop_word_head(fragments: &mut VecDeque<Fragment>, at: usize, measure: &dyn Measure) {
    let mut left = at;
    while let Some(fragment) = fragments.pop_front() {
        let chars = fragment.chars() as usize;
        if chars <= left {
            left -= chars;
            continue;
        }
        fragments.push_front(if left > 0 {
            fragment_tail(&fragment, left, measure)
        } else {
            fragment
        });
        break;
    }
}

/// `breaks` counts from the start of the word, of which the lines before hold `consumed` characters.
fn hyphenate_word(
    fragments: &mut VecDeque<Fragment>,
    breaks: &[(usize, bool)],
    consumed: usize,
    room: f32,
    measure: &dyn Measure,
) -> Option<(Vec<Fragment>, Option<Fragment>)> {
    let rest = &breaks[breaks.partition_point(|(at, _)| *at <= consumed)..];
    // From the shortest head: most heads of a very long word are far wider than the line.
    let heads = rest.iter().map_while(|&(at, needs_hyphen)| {
        let at = at - consumed;
        let head = word_head(fragments, at, room, measure)?;
        let last = head.last()?;
        let hyphen = needs_hyphen.then(|| {
            let width = measure.width("-", last.font, last.size);
            Fragment {
                text: "-".into(),
                start: last.end(),
                width,
                math: None,
                ..last.clone()
            }
        });
        let width: f32 =
            head.iter().map(|f| f.width).sum::<f32>() + hyphen.as_ref().map_or(0.0, |h| h.width);
        (width <= room).then_some((at, head, hyphen))
    });
    let (at, head, hyphen) = heads.last()?;
    drop_word_head(fragments, at, measure);
    Some((head, hyphen))
}

struct LineBuild {
    fragments: Vec<(Fragment, usize)>,
    x: f32,
    words: usize,
    hyphen: Option<Fragment>,
}

pub fn layout_block(
    block: &TextBlock,
    left: f32,
    width: f32,
    config: &LayoutConfig,
    measure: &dyn Measure,
) -> Vec<Line> {
    layout_lines(
        block,
        (left, width),
        false,
        config,
        measure,
        &[],
        &Formulas::default(),
    )
}

/// For the rounding of the widths: a column exactly as wide as its widest word keeps the word
/// whole.
const FIT_SLACK: f32 = 0.01;

fn leading(block: &TextBlock, config: &LayoutConfig) -> f32 {
    let spacing = config.line_spacing;
    if matches!(block.role, BlockRole::Heading(_)) && block.scale > 1.0 {
        (spacing * HEADING_LEADING).max(HEADING_LEADING_LEAST.min(spacing))
    } else {
        spacing
    }
}

fn indent_and_least_line(block: &TextBlock, width: f32, font_size: f32) -> (f32, f32) {
    // An indent never pushes the text out of its column. A box as wide as its text fits each line
    // with its indent, so 1 em is enough: the deep steps of a shaped poem keep their indents.
    let ems = if block.shrink.is_some() { 1.0 } else { 4.0 };
    let least = (font_size * font_scale(block.scale) * ems)
        .min(width)
        .max(0.0);
    ((block.margin_left * font_size).min(width - least), least)
}

/// `keeps_indent`: true only if each word fits in the column beside its whole indent.
fn layout_lines(
    block: &TextBlock,
    (left, width): (f32, f32),
    keeps_indent: bool,
    config: &LayoutConfig,
    measure: &dyn Measure,
    notes: &[u32],
    formulas: &Formulas,
) -> Vec<Line> {
    let base = config.font_size * font_scale(block.scale);
    let em = base;
    let width = width.max(0.0);
    let display = formulas.is_display(block);
    let align = if display {
        TextAlignment::Center
    } else {
        block.align
    };
    let text_indent = if display { 0.0 } else { block.text_indent };
    let unhyphenated: Vec<std::ops::Range<u32>> = block
        .inlines
        .iter()
        .filter_map(|inline| match inline {
            Inline::Text(run) if run.style.no_hyphenation => {
                Some(run.start..run.start + run.text.chars().count() as u32)
            }
            _ => None,
        })
        .collect();
    let (indent, least) = if keeps_indent {
        (block.margin_left * config.font_size, 0.0)
    } else {
        indent_and_least_line(block, width, config.font_size)
    };
    let indent_left = left + indent;
    let available = width - indent;
    let fits = available + FIT_SLACK;
    let first_indent = (text_indent * em).max(-indent);
    let first_indent = if keeps_indent {
        first_indent
    } else {
        first_indent.min(available - least)
    };
    let regular = FragmentFont::default();
    let mut lines: Vec<(LineBuild, bool)> = Vec::new();
    let mut line = LineBuild {
        fragments: Vec::new(),
        x: first_indent,
        words: 0,
        hyphen: None,
    };
    let mut pending_space = 0.0;
    let finish = |line: &mut LineBuild, lines: &mut Vec<(LineBuild, bool)>, justify: bool| {
        let done = std::mem::replace(
            line,
            LineBuild {
                fragments: Vec::new(),
                x: 0.0,
                words: 0,
                hyphen: None,
            },
        );
        lines.push((done, justify));
    };
    let mut after_break = false;
    for token in tokens(block, base, measure, notes, formulas, available) {
        after_break &= matches!(token, Token::Space(_) | Token::Break);
        match token {
            Token::Space(space) => {
                if !line.fragments.is_empty() {
                    pending_space = space;
                }
            }
            Token::Break => {
                finish(&mut line, &mut lines, false);
                pending_space = 0.0;
                after_break = true;
            }
            Token::Drop => {
                let x = line.x.min(available - least).max(0.0);
                finish(&mut line, &mut lines, false);
                line.x = x;
                pending_space = 0.0;
            }
            Token::Word(fragments) => {
                let mut fragments = VecDeque::from(fragments);
                let word_width: f32 = fragments.iter().map(|f| f.width).sum();
                let hyphenate = config.hyphenate
                    && !fragments
                        .iter()
                        .any(|f| unhyphenated.iter().any(|run| run.contains(&f.start)));
                let mut breaks: Option<Vec<(usize, bool)>> = None;
                let mut consumed = 0;
                let breaks_of = |fragments: &VecDeque<Fragment>| -> Vec<(usize, bool)> {
                    if fragments.iter().any(|f| f.math.is_some()) {
                        return Vec::new();
                    }
                    let word: Vec<char> = fragments.iter().flat_map(|f| f.text.chars()).collect();
                    let mut breaks = word_breaks(&word, hyphenate);
                    // The mark of a note stays on the line of its text ("them—²").
                    let mut at = 0;
                    for fragment in fragments {
                        if fragment.shift < 0.0 {
                            breaks.retain(|(place, _)| *place != at);
                        }
                        at += fragment.chars() as usize;
                    }
                    breaks
                };
                if !line.fragments.is_empty() && line.x + pending_space + word_width > fits {
                    let room = available - line.x - pending_space;
                    let breaks = breaks.get_or_insert_with(|| breaks_of(&fragments));
                    if let Some((head, hyphen)) =
                        hyphenate_word(&mut fragments, breaks, 0, room, measure)
                    {
                        consumed = head.iter().map(|f| f.chars() as usize).sum();
                        line.x += pending_space;
                        for mut fragment in head {
                            fragment.x = line.x;
                            line.x += fragment.width;
                            line.fragments.push((fragment, line.words));
                        }
                        if let Some(mut hyphen) = hyphen {
                            hyphen.x = line.x;
                            line.x += hyphen.width;
                            line.hyphen = Some(hyphen);
                        }
                        line.words += 1;
                    }
                    finish(&mut line, &mut lines, true);
                } else {
                    line.x += pending_space;
                }
                pending_space = 0.0;
                while hyphenate && line.x + fragments.iter().map(|f| f.width).sum::<f32>() > fits {
                    let room = available - line.x;
                    let breaks = breaks.get_or_insert_with(|| breaks_of(&fragments));
                    let Some((head, hyphen)) =
                        hyphenate_word(&mut fragments, breaks, consumed, room, measure)
                    else {
                        break;
                    };
                    consumed += head.iter().map(|f| f.chars() as usize).sum::<usize>();
                    let word = line.words;
                    for mut fragment in head {
                        fragment.x = line.x;
                        line.x += fragment.width;
                        line.fragments.push((fragment, word));
                    }
                    if let Some(mut hyphen) = hyphen {
                        hyphen.x = line.x;
                        line.x += hyphen.width;
                        line.hyphen = Some(hyphen);
                    }
                    finish(&mut line, &mut lines, false);
                }
                let word = line.words;
                let plain = hyphenate && {
                    let chars: Vec<char> = fragments.iter().flat_map(|f| f.text.chars()).collect();
                    is_plain_word(&chars)
                };
                while let Some(mut fragment) = fragments.pop_front() {
                    let mut split_hyphen = None;
                    let mut split = false;
                    if (fragment.math.is_some() || fragment.picture.is_some())
                        && line.x + fragment.width > fits
                        && !line.fragments.is_empty()
                    {
                        finish(&mut line, &mut lines, false);
                        fragments.push_front(fragment);
                        continue;
                    }
                    if let Some(drawing) = &fragment.math
                        && let Some(scaled) = scaled_to(drawing, available - line.x)
                    {
                        fragment.width = scaled.width;
                        fragment.math = Some(Arc::new(scaled));
                    }
                    let room = available - line.x;
                    if let Some(picture) = &fragment.picture
                        && fragment.width > room
                        && room > 0.0
                    {
                        fragment.picture = Some(Arc::new(picture.scaled(room / fragment.width)));
                        fragment.width = room;
                    }
                    let single = fragment.chars() == 1 && !line.fragments.is_empty();
                    if line.x + fragment.width > fits
                        && (fragment.chars() > 1 || single)
                        && fragment.math.is_none()
                    {
                        let chars: Vec<char> = fragment.text.chars().collect();
                        let room = (available - line.x).max(0.0);
                        let least = usize::from(line.fragments.is_empty());
                        let mut at = if single {
                            0
                        } else {
                            head_chars(&fragment, room, least, measure)
                        };
                        let mut hyphen_width = None;
                        if plain && !single {
                            let width = measure.width("-", fragment.font, fragment.size);
                            let mut head =
                                head_chars(&fragment, (room - width).max(0.0), least, measure);
                            while head > 0
                                && !(chars[head - 1].is_alphabetic() && chars[head].is_alphabetic())
                            {
                                head -= 1;
                            }
                            if head > 0 {
                                at = head;
                                hyphen_width = Some(width);
                            }
                        } else if let Some(after) = (at / 2 + 1..=at).rev().find(|&b| {
                            b < chars.len()
                                && ryn_text::line_break::breaks_after_in_long_word(chars[b - 1])
                        }) {
                            at = after;
                        } else if let Some(back) = line.fragments.iter().rposition(|(f, w)| {
                            *w == word
                                && f.text
                                    .chars()
                                    .next_back()
                                    .is_some_and(ryn_text::line_break::breaks_after_in_long_word)
                        }) {
                            // Small capitals make a fragment of each run of lower-case letters, and
                            // a "/" is a fragment of its own.
                            let moved: Vec<Fragment> =
                                line.fragments.drain(back + 1..).map(|(f, _)| f).collect();
                            if let Some((last, _)) = line.fragments.last() {
                                line.x = last.x + last.width;
                            }
                            fragments.push_front(fragment);
                            for moved in moved.into_iter().rev() {
                                fragments.push_front(moved);
                            }
                            finish(&mut line, &mut lines, false);
                            continue;
                        }
                        if at > 0 {
                            let head = fragment_head(&fragment, at, measure);
                            let tail = fragment_tail(&fragment, at, measure);
                            if let Some(width) = hyphen_width {
                                split_hyphen = Some(Fragment {
                                    text: "-".into(),
                                    start: head.end(),
                                    width,
                                    math: None,
                                    ..head.clone()
                                });
                            }
                            fragment = head;
                            fragments.push_front(tail);
                            split = true;
                        } else if !line.fragments.is_empty() {
                            finish(&mut line, &mut lines, false);
                            fragments.push_front(fragment);
                            continue;
                        }
                    }
                    fragment.x = line.x;
                    line.x += fragment.width;
                    line.fragments.push((fragment, word));
                    if let Some(mut hyphen) = split_hyphen {
                        hyphen.x = line.x;
                        line.x += hyphen.width;
                        line.hyphen = Some(hyphen);
                    }
                    if split || (!fragments.is_empty() && line.x >= available) {
                        finish(&mut line, &mut lines, false);
                    }
                }
                line.words = word + 1;
            }
        }
    }
    finish(&mut line, &mut lines, false);
    // `ryn-reader` drops the last `br` of a block, so a break that is still at the end is an empty
    // line of the book (`D<br/><br/>`).
    let marker_alone = lines.len() == 1 && block.marker.is_some();
    let broken = after_break && lines.len() > 1;
    if !marker_alone && !broken && lines.last().is_some_and(|(l, _)| l.fragments.is_empty()) {
        lines.pop();
    }

    let (ascent, descent) = measure.metrics(regular, base);
    let leading = leading(block, config);
    let mut out: Vec<Line> = Vec::new();
    let mut y = 0.0;
    let count = lines.len();
    for (index, (mut build, justify)) in lines.into_iter().enumerate() {
        let biggest = build
            .fragments
            .iter()
            .filter(|(f, _)| f.shift == 0.0)
            .map(|(f, _)| f.size)
            .fold(base, f32::max);
        let mut height = biggest * leading;
        let scale = biggest / base;
        let mut baseline = (height - (ascent + descent) * scale) / 2.0 + ascent * scale;
        let gap = 0.05 * em;
        if !config.scroll {
            build.scale_formulas_to(config.height, (baseline, height - baseline), gap);
        }
        for (ascent, descent) in [build.formula_extent(), build.picture_extent()] {
            if ascent > 0.0 && ascent + gap > baseline {
                let grow = ascent + gap - baseline;
                baseline += grow;
                height += grow;
            }
            if descent > 0.0 && descent + gap > height - baseline {
                height = baseline + descent + gap;
            }
        }
        let used = build.x;
        let extra = (available - used).max(0.0);
        let gaps = build.fragments.last().map_or(0, |(_, w)| *w);
        let last = !justify || index + 1 == count;
        let line_align = match (last && !display, block.align_last, align) {
            (true, Some(align_last), _) => align_last,
            (true, None, TextAlignment::Justify) => TextAlignment::Start,
            _ => align,
        };
        let spread = gaps > 0 && (!last || line_align == TextAlignment::Justify);
        let mut fragments: Vec<Fragment> = build
            .fragments
            .into_iter()
            .map(|(mut fragment, word)| {
                fragment.x += indent_left
                    + match line_align {
                        TextAlignment::Center => extra / 2.0,
                        TextAlignment::End => extra,
                        TextAlignment::Justify if spread => extra * word as f32 / gaps as f32,
                        _ => 0.0,
                    };
                fragment
            })
            .collect();
        fragments.retain(|f| !f.text.is_empty() || f.picture.is_some());
        let hyphen = build.hyphen.map(|mut hyphen| {
            hyphen.x = fragments.last().map_or(hyphen.x, |f| f.x + f.width);
            hyphen
        });
        let readings = ruby_readings(&fragments, (left, left + width), measure);
        let top = readings
            .iter()
            .map(|r| measure.metrics(r.font, r.size).0 - r.shift)
            .fold(0.0f32, f32::max);
        if top > baseline {
            height += top - baseline;
            baseline = top;
        }
        fragments.extend(readings);
        let (generated, fragments): (Vec<Fragment>, Vec<Fragment>) =
            fragments.into_iter().partition(|f| f.generated);
        let marker = (index == 0)
            .then_some(block.marker.as_ref())
            .flatten()
            .map(|text| {
                let width = measure.width(text, regular, base);
                let edge = block.marker_indent.map_or(indent_left, |item| {
                    left + (item * config.font_size).clamp(0.0, indent.max(0.0))
                });
                Marker {
                    text: text.clone(),
                    x: edge - width - em * 0.5,
                    size: base,
                    note: false,
                }
            });
        let line = Line {
            top: y,
            height,
            baseline,
            fragments,
            marker,
            hyphen,
            goes_on: false,
            generated,
        };
        if let Some(before) = out.last_mut() {
            before.goes_on = before.goes_on_into(&line);
        }
        out.push(line);
        y += height;
    }
    out
}

impl LineBuild {
    fn formula_extent(&self) -> (f32, f32) {
        self.fragments
            .iter()
            .filter_map(|(f, _)| f.math.as_ref())
            .fold((0.0f32, 0.0f32), |(a, d), m| {
                (a.max(m.ascent), d.max(m.descent))
            })
    }

    fn picture_extent(&self) -> (f32, f32) {
        self.fragments
            .iter()
            .filter_map(|(f, _)| f.picture.as_ref())
            .fold((0.0f32, 0.0f32), |(a, d), p| {
                (a.max(p.raise + p.height), d.max(-p.raise))
            })
    }

    /// `above` and `below` are the room of the text around the baseline.
    fn scale_formulas_to(&mut self, most: f32, (above, below): (f32, f32), gap: f32) {
        let (ascent, descent) = self.formula_extent();
        let scale = [
            (most - gap - below) / ascent,
            (most - gap - above) / descent,
            (most - 2.0 * gap) / (ascent + descent),
        ]
        .into_iter()
        .fold(1.0, f32::min);
        if scale <= 0.0 || scale >= 1.0 {
            return;
        }
        let mut shift = 0.0;
        for (fragment, _) in &mut self.fragments {
            fragment.x -= shift;
            if let Some(math) = &fragment.math {
                let scaled = math.scaled(scale);
                shift += fragment.width - scaled.width;
                fragment.width = scaled.width;
                fragment.math = Some(Arc::new(scaled));
            }
        }
        self.x -= shift;
    }
}

struct Pager {
    config: LayoutConfig,
    notes: Vec<u32>,
    note_places: Vec<u32>,
    placed_end: Option<u32>,
    note: Option<f32>,
    formulas: Arc<Formulas>,
    pages: Vec<Page>,
    y: f32,
    after: f32,
    floats: Option<Floats>,
    beside: Option<(usize, f32)>,
    settled: usize,
    after_picture: bool,
    blocks: BlockCount,
    shrinks: HashMap<u32, (Vec<TextBlock>, Option<f32>)>,
}

#[derive(Debug, Clone, Copy)]
struct Floats {
    /// The count of pages when the last float ended: the next block is beside them only on that
    /// page.
    page: usize,
    top: f32,
    left: Option<Float>,
    right: Option<Float>,
}

#[derive(Debug, Clone, Copy)]
struct Float {
    bottom: f32,
    width: f32,
}

impl Floats {
    fn bottom(&self) -> f32 {
        let floats = [self.left, self.right];
        floats
            .iter()
            .flatten()
            .fold(self.top, |low, f| low.max(f.bottom))
    }

    fn edges(&self, width: f32, gap: f32) -> (f32, f32) {
        (
            self.left.map_or(0.0, |f| f.width + gap),
            self.right.map_or(width, |f| width - f.width - gap),
        )
    }

    fn side(&mut self, side: BlockPlace) -> &mut Option<Float> {
        match side {
            BlockPlace::End => &mut self.right,
            _ => &mut self.left,
        }
    }

    /// `None` if a new float fits beside the others. The blocks of one floating element look like
    /// separate floats, so the floats of one side are one below the other.
    fn top_below(&self, side: BlockPlace, width: f32, page: f32) -> Option<f32> {
        let (same, other) = match side {
            BlockPlace::End => (self.right, self.left),
            _ => (self.left, self.right),
        };
        let other = other.filter(|f| f.width + width > page + FIT_SLACK);
        let bottoms = [same, other].into_iter().flatten().map(|f| f.bottom);
        bottoms.reduce(f32::max)
    }
}

impl Pager {
    fn new(config: LayoutConfig, chapter: &RenderChapter) -> Pager {
        Pager {
            config,
            notes: note_ends(chapter),
            note_places: note_places(chapter),
            placed_end: None,
            note: None,
            formulas: Arc::new(Formulas::of(chapter)),
            pages: vec![Page::default()],
            y: 0.0,
            after: 0.0,
            floats: None,
            beside: None,
            settled: 0,
            after_picture: false,
            blocks: BlockCount::new(chapter),
            shrinks: shrink_groups(chapter),
        }
    }

    fn shrink_width(&mut self, group: u32, measure: &dyn Measure) -> Option<f32> {
        let config = self.config;
        let formulas = &self.formulas;
        let (blocks, widest) = self.shrinks.get_mut(&group)?;
        Some(
            *widest
                .get_or_insert_with(|| cell_text_widths(blocks, &config, measure, formulas).widest),
        )
    }

    /// The `aside` of a note can start before its text.
    fn prints_note(&self, block: &TextBlock) -> bool {
        let Some(start) = block.start() else {
            return false;
        };
        block.marker.is_some()
            && self
                .note_places
                .iter()
                .any(|&place| place <= start && self.placed_end.is_none_or(|end| place >= end))
    }

    fn page(&mut self) -> &mut Page {
        self.pages
            .last_mut()
            .expect("`new` adds a page, and only the end of the chapter empties the list")
    }

    fn new_page(&mut self) {
        if !self.page().is_empty() {
            self.close_page();
            self.pages.push(Page::default());
        }
        self.y = 0.0;
        self.after = 0.0;
    }

    fn mark(&mut self, block: &RenderBlock) {
        let page = self.page();
        let rect = match block {
            RenderBlock::Image(_) => page.images.last().map(|image| image.rect),
            RenderBlock::Rule { .. } => page.rules.last().copied(),
            RenderBlock::Text(_) | RenderBlock::Table { .. } => None,
        };
        if let Some(rect) = rect {
            let mark = self.blocks.add(rect.y, rect.y + rect.height);
            self.page().marks.push(mark);
        }
    }

    fn page_number(&self) -> usize {
        self.settled + self.pages.len()
    }

    fn clear_float(&mut self) {
        if let Some(floats) = self.floats.take()
            && floats.page == self.page_number()
        {
            self.y = self.y.max(floats.bottom());
        }
    }

    fn close_page(&mut self) {
        self.clear_float();
        let y = match self.beside.take() {
            Some((page, bottom)) if page == self.page_number() => self.y.max(bottom),
            _ => self.y,
        };
        if let Some(page) = self.pages.last_mut() {
            page.height = y;
        }
    }

    /// Unlike in CSS, a negative space never covers the last line of the block above.
    fn space(&mut self, before: f32) {
        if !self.page().is_empty() {
            self.y += if before < 0.0 {
                (self.after + before).max(0.0)
            } else {
                self.after.max(before)
            };
        }
        self.after = 0.0;
    }

    fn room(&mut self, height: f32) {
        if self.y + height > self.config.height + 0.5 && !self.page().is_empty() {
            self.new_page();
        }
    }

    fn lines(&mut self, lines: Vec<Line>, dy: f32) {
        for mut line in lines {
            self.room(line.height);
            line.top = self.y + dy;
            self.y += line.height;
            let marks = self.blocks.add_line(&line);
            self.page().marks.extend(marks.into_iter().flatten());
            self.page().add_line(line);
        }
    }
}

pub fn paginate(
    chapter: &RenderChapter,
    config: &LayoutConfig,
    measure: &dyn Measure,
) -> ChapterLayout {
    let mut pager = Pager::new(*config, chapter);
    for block in &chapter.blocks {
        place_block(&mut pager, block, measure);
    }
    pager.close_page();
    finish(pager.pages, chapter.length)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Need {
    Pages(usize),
    Offset(u32),
    Block { offset: u32, block: u32 },
    All,
}

impl Need {
    pub fn of(at: Spot) -> Need {
        match at.block {
            0 => Need::Offset(at.offset),
            block => Need::Block {
                offset: at.offset,
                block,
            },
        }
    }
}

pub struct Paginator {
    chapter: std::sync::Arc<RenderChapter>,
    next: usize,
    pager: Pager,
    done: Vec<Arc<Page>>,
    last_end: u32,
}

impl Paginator {
    pub fn new(chapter: std::sync::Arc<RenderChapter>, config: LayoutConfig) -> Paginator {
        let mut paginator = Paginator {
            pager: Pager::new(config, &chapter),
            chapter,
            next: 0,
            done: Vec::new(),
            last_end: 0,
        };
        paginator.settle();
        paginator
    }

    pub fn is_complete(&self) -> bool {
        self.next >= self.chapter.blocks.len()
    }

    fn settle(&mut self) {
        let complete = self.is_complete();
        if complete {
            self.pager.close_page();
        }
        let count = self.pager.pages.len() - usize::from(!complete);
        self.pager.settled += count;
        let length = self.chapter.length;
        for page in self.pager.pages.drain(..count) {
            if !(complete && page.is_empty() && !self.done.is_empty()) {
                self.done
                    .push(Arc::new(with_offsets(page, length, &mut self.last_end)));
            }
        }
    }

    pub fn has(&self, need: Need) -> bool {
        self.is_complete() || pages_have(&self.done, need)
    }

    pub fn advance(
        &mut self,
        measure: &dyn Measure,
        need: Need,
        deadline: Option<std::time::Instant>,
    ) {
        let chapter = self.chapter.clone();
        let mut first = true;
        while self.next < chapter.blocks.len() {
            if !first
                && (self.has(need) || deadline.is_some_and(|d| std::time::Instant::now() >= d))
            {
                break;
            }
            first = false;
            place_block(&mut self.pager, &chapter.blocks[self.next], measure);
            self.next += 1;
            self.settle();
        }
    }

    pub fn layout(&self) -> ChapterLayout {
        ChapterLayout {
            pages: self.done.clone(),
            complete: self.is_complete(),
        }
    }
}

/// The heading "Notes" is no text of the book, so it is the marker of a line without fragments: it
/// has no canonical offset.
fn place_notes_head(pager: &mut Pager, measure: &dyn Measure, config: &LayoutConfig) {
    let unit = config.font_size / BOARD_TEXT;
    let size = NOTES_HEADING_SIZE * unit;
    let height = NOTES_HEADING_LINE * unit;
    pager.space(NOTES_SPACE_BEFORE * unit);
    pager.room(
        1.0 + NOTES_RULE_SPACE_AFTER * unit
            + height
            + NOTES_HEADING_SPACE_AFTER * unit
            + size * config.line_spacing,
    );
    let y = pager.y;
    pager.page().rules.push(Rect {
        x: 0.0,
        y,
        width: (NOTES_RULE_WIDTH * unit).min(config.width),
        height: 1.0,
    });
    pager.y += 1.0 + NOTES_RULE_SPACE_AFTER * unit;
    let (ascent, descent) = measure.metrics(FragmentFont::default(), size);
    let top = pager.y;
    pager.page().lines.push(Line {
        top,
        height,
        baseline: (height - (ascent + descent)) / 2.0 + ascent,
        fragments: Vec::new(),
        marker: Some(Marker {
            text: ryn_text::text!("reader-notes-heading").to_owned(),
            x: 0.0,
            size,
            note: false,
        }),
        hyphen: None,
        goes_on: false,
        generated: Vec::new(),
    });
    pager.y += height;
    pager.after = NOTES_HEADING_SPACE_AFTER * unit;
}

fn label_note(first: &mut Line, block: &TextBlock, config: &LayoutConfig) {
    if let Some(marker) = &mut first.marker {
        let room = NOTE_LABEL_ROOM * config.font_size;
        let indent = (block.margin_left * config.font_size).min(config.width);
        marker.x = (indent - room).max(0.0);
        marker.size = NOTE_LABEL_SIZE * config.font_size / BOARD_TEXT;
        marker.note = true;
    }
}

fn place_block(pager: &mut Pager, block: &RenderBlock, measure: &dyn Measure) {
    let config = pager.config;
    let config = &config;
    let notes = std::mem::take(&mut pager.notes);
    let formulas = pager.formulas.clone();
    place_block_with(pager, block, measure, config, &notes, &formulas);
    pager.mark(block);
    pager.notes = notes;
    if let Some(range) = super::structure::render_range(block) {
        pager.placed_end = Some(range.end);
    }
}

/// A floating block (the number of a note, a label in a margin) is narrow on purpose, so 1 em is
/// enough.
pub fn block_column(block: &TextBlock, left: f32, width: f32, font_size: f32) -> (f32, f32) {
    let ems = if block.float.is_some() { 1.0 } else { 4.0 };
    let least = (font_size * ems).min(width).max(0.0);
    let right = (block.margin_right * font_size)
        .max(0.0)
        .min((width - least).max(0.0));
    let inner = width - right;
    let Some(most) = block.width else {
        return (left, inner);
    };
    let indent = (block.margin_left * font_size).max(0.0);
    let used = (indent + most.resolve(font_size, width).max(least)).min(inner);
    let free = inner - used;
    let shift = match block.place {
        BlockPlace::Start => 0.0,
        BlockPlace::Center => free / 2.0,
        BlockPlace::End => free,
    };
    (left + shift, used)
}

/// One group gets one column, whatever the left margins of its blocks: a line of a poem with a
/// larger indent stays in the box of the poem. The 1 px is for the rounding of the measures.
pub fn fit_column(
    block: &TextBlock,
    left: f32,
    width: f32,
    font_size: f32,
    widest: f32,
) -> (f32, f32) {
    let least = font_size.min(width).max(0.0);
    let right = (block.margin_right * font_size)
        .max(0.0)
        .min((width - least).max(0.0));
    let inner = width - right;
    let most = block.width.map_or(inner, |most| {
        most.resolve(font_size, width).max(least).min(inner)
    });
    let used = (widest + 1.0).max(least).min(most);
    let free = inner - used;
    let shift = match block.place {
        BlockPlace::Start => 0.0,
        BlockPlace::Center => free / 2.0,
        BlockPlace::End => free,
    };
    (left + shift, used)
}

fn column_beside(
    block: &TextBlock,
    (left, width): (f32, f32),
    (start, end): (f32, f32),
    font_size: f32,
) -> Option<(f32, f32)> {
    let least = (font_size * 4.0).min(width);
    let indent = (block.margin_left * font_size).max(0.0);
    let beside = left + (start - left - indent).max(0.0);
    let room = (left + width).min(end) - beside;
    if room + FIT_SLACK < least {
        return None;
    }
    let (shown, _) = indent_and_least_line(block, room, font_size);
    (beside + shown.max(0.0) + FIT_SLACK >= start).then_some((beside, room))
}

fn shrink_groups(chapter: &RenderChapter) -> HashMap<u32, (Vec<TextBlock>, Option<f32>)> {
    let mut groups: HashMap<u32, (Vec<TextBlock>, Option<f32>)> = HashMap::new();
    for block in &chapter.blocks {
        if let RenderBlock::Text(text) = block
            && let Some(group) = text.shrink
        {
            groups.entry(group).or_default().0.push(TextBlock {
                margin_right: 0.0,
                ..text.clone()
            });
        }
    }
    groups
}

pub fn image_rect(image: &ImageBlock, width: f32, max_height: f32, em: f32) -> (f32, f32, f32) {
    let (w, h) = match (image.width, image.height) {
        (Some(w), Some(h)) if w > 0 && h > 0 => (w as f32, h as f32),
        _ => (width, width * 0.75),
    };
    // A height in percent is a part of a parent of no height: no height.
    let css_height = match image.css_height {
        Some(Length::Em(value)) => Some(value * em),
        _ => None,
    };
    let (mut shown_w, mut shown_h) = match (image.css_width, css_height) {
        (Some(css_w), Some(css_h)) => (css_w.resolve(em, width), css_h),
        (Some(css_w), None) => {
            let css_w = css_w.resolve(em, width);
            (css_w, h * css_w / w)
        }
        (None, Some(css_h)) => (w * css_h / h, css_h),
        (None, None) => (w, h),
    };
    let most = image
        .max_width
        .map_or(width, |m| m.resolve(em, width).min(width));
    if shown_w > most {
        shown_h *= most / shown_w;
        shown_w = most;
    }
    if shown_h > max_height {
        shown_w *= max_height / shown_h;
        shown_h = max_height;
    }
    let shown_w = shown_w.max(1.0);
    let shown_h = shown_h.max(1.0);
    let x = match image.place {
        Some(BlockPlace::Start) => 0.0,
        Some(BlockPlace::End) => width - shown_w,
        _ => (width - shown_w) / 2.0,
    };
    (x, shown_w, shown_h)
}

fn place_block_with(
    pager: &mut Pager,
    block: &RenderBlock,
    measure: &dyn Measure,
    config: &LayoutConfig,
    notes: &[u32],
    formulas: &Formulas,
) {
    let em = config.font_size;
    if !matches!(block, RenderBlock::Text(_)) {
        pager.clear_float();
    }
    let after_picture = std::mem::replace(
        &mut pager.after_picture,
        matches!(block, RenderBlock::Image(_)),
    );
    match block {
        RenderBlock::Text(text) => {
            // A floating text block after a picture is its caption: it goes under the picture, and
            // the next block goes under both.
            let floats = text.float.filter(|_| !after_picture);
            let widest = text
                .shrink
                .and_then(|group| pager.shrink_width(group, measure));
            let keeps_indent = |width: f32| widest.is_some_and(|widest| widest <= width);
            let (mut left, mut width) = match widest {
                Some(widest) => fit_column(text, 0.0, config.width, em, widest),
                None => block_column(text, 0.0, config.width, em),
            };
            let open = pager
                .floats
                .take()
                .filter(|f| f.page == pager.page_number());
            let mut beside = open;
            let column = (left, width);
            if let Some(side) = text.float {
                if text.width.is_none() {
                    let own =
                        cell_text_widths(std::slice::from_ref(text), config, measure, formulas);
                    width = width.min(own.widest.max(em)).min(config.width / 2.0);
                }
                left = match side {
                    BlockPlace::End => config.width - width,
                    _ => 0.0,
                };
                if let Some(top) = open.and_then(|f| f.top_below(side, width, config.width)) {
                    pager.y = top;
                    beside = None;
                }
            } else if let Some(floats) = open {
                match column_beside(text, column, floats.edges(config.width, em * 0.5), em) {
                    Some(column) => (left, width) = column,
                    None => {
                        pager.y = floats.bottom();
                        beside = None;
                    }
                }
            }
            let prints_note = pager.prints_note(text);
            pager.note = if prints_note {
                Some(text.scale)
            } else {
                pager
                    .note
                    .filter(|scale| *scale == text.scale && text.marker.is_none())
            };
            let mut line_config = *config;
            if pager.note.is_some() {
                line_config.line_spacing *= NOTE_LEADING;
            }
            let mut lines = layout_lines(
                text,
                (left, width),
                keeps_indent(width),
                &line_config,
                measure,
                notes,
                formulas,
            );
            // A block keeps its width below the floats, so a long text would stay a narrow strip
            // between a left and a right float.
            if let Some(floats) = beside
                && text.float.is_none()
                && floats.left.is_some()
                && floats.right.is_some()
                && width < config.width / 2.0
                && lines
                    .last()
                    .is_some_and(|l| floats.top + l.top + l.height > floats.bottom() + FIT_SLACK)
            {
                pager.y = floats.bottom();
                beside = None;
                (left, width) = column;
                lines = layout_lines(
                    text,
                    column,
                    keeps_indent(width),
                    &line_config,
                    measure,
                    notes,
                    formulas,
                );
            }
            let blank = |pager: &mut Pager| {
                if text.lines_before > 0 && !pager.page().is_empty() {
                    pager.y +=
                        (text.lines_before as f32 * config.line_spacing * em).min(config.height);
                }
            };
            if lines.is_empty() {
                // `ryn-reader` puts the `br` elements before a picture, a rule, or a table into a
                // block of no text.
                pager.floats = open;
                pager.clear_float();
                blank(pager);
                return;
            }
            if prints_note {
                label_note(&mut lines[0], text, config);
            }
            let half_line = if formulas.is_display(text) {
                config.line_spacing * em / 2.0
            } else {
                0.0
            };
            let joined = (pager.pages.len(), pager.y);
            pager.space(if half_line > 0.0 {
                (text.space_before * em).max(half_line)
            } else {
                text.space_before * em
            });
            blank(pager);
            if text.border.top {
                let line = lines.first().map_or(0.0, |line| line.height);
                let inset = space_inside(text.border, line, config);
                pager.room(inset + line);
                if pager.page().is_empty() {
                    pager.y += inset;
                }
            }
            if let Some(floats) = beside {
                pager.y = floats.top;
            }
            let first = (pager.pages.len(), pager.page().lines.len());
            let top = pager.y;
            pager.beside = open.map(|floats| (floats.page, floats.bottom()));
            pager.lines(lines, 0.0);
            pager.beside = None;
            pager.after = (text.space_after * em).max(half_line);
            let open = open.filter(|f| f.page == pager.page_number());
            if let Some(side) = floats {
                let top = if pager.pages.len() == first.0 {
                    top
                } else {
                    0.0
                };
                let line_below = if text.border.bottom {
                    (text.border.pad_bottom * em).max(em * 0.25) + 1.0
                } else {
                    0.0
                };
                let mut open = open.unwrap_or(Floats {
                    page: pager.page_number(),
                    top,
                    left: None,
                    right: None,
                });
                let above = open.side(side).map_or(0.0, |f| f.width);
                *open.side(side) = Some(Float {
                    bottom: pager.y + line_below,
                    width: width.max(above),
                });
                pager.floats = Some(open);
                pager.y = open.top;
                pager.after = 0.0;
            } else if let Some(open) = open {
                pager.y = pager.y.max(open.bottom());
            }
            if !text.border.is_none() {
                let indent = (text.margin_left * config.font_size).max(0.0);
                let edge = text.border.left_at.map_or(f32::MAX, |at| at.max(0.0) * em);
                let room = if text.border.left || text.border.right {
                    em * 0.5
                } else {
                    0.0
                };
                let right = text
                    .border
                    .right_at
                    .map_or(left + width + room, |at| config.width - at.max(0.0) * em);
                let sides = (
                    (left + edge.min(indent - room)).max(0.0),
                    right.min(config.width),
                );
                draw_border(pager, text.border, sides, first, joined);
            }
        }
        RenderBlock::Image(image) => {
            let least = (em * 4.0).min(config.width);
            let [left, right] = image.margins.unwrap_or_default().map(|m| m.max(0.0) * em);
            let left = left.min(config.width - least);
            let right = right.min(config.width - least - left);
            let (x, width, height) =
                image_rect(image, config.width - left - right, config.height * 0.85, em);
            let x = x + left;
            pager.space(em * image.space_before.map_or(0.6, |s| s.clamp(0.0, 16.0)));
            pager.room(height);
            let y = pager.y;
            let offset = image.offset;
            pager.page().images.push(PlacedImage {
                path: image.path.clone(),
                rect: Rect {
                    x,
                    y,
                    width,
                    height,
                },
                offset,
                alt: image.alt.clone(),
                link: image.link.clone(),
                in_line: false,
                natural: image.width.zip(image.height),
            });
            pager.y += height;
            pager.after = em * image.space_after.map_or(0.6, |s| s.clamp(0.0, 16.0));
        }
        RenderBlock::Rule {
            offset,
            before_notes: true,
            ..
        } if pager.note_places.binary_search(offset).is_ok() => {
            place_notes_head(pager, measure, config);
        }
        RenderBlock::Rule { width, space, .. } => {
            let [above, below] = space.map_or([0.8, 0.8], |s| s.map(|e| e.clamp(0.0, 10.0)));
            pager.space(em * above);
            pager.room(1.0);
            let y = pager.y;
            let width = width.map_or(config.width * 0.4, |w| {
                w.resolve(em, config.width).clamp(1.0, config.width)
            });
            pager.page().rules.push(Rect {
                x: (config.width - width) / 2.0,
                y,
                width,
                height: 1.0,
            });
            pager.y += 1.0;
            pager.after = em * below;
        }
        RenderBlock::Table { rows, style, .. } => {
            // The padding of a book is in the margins of the blocks of the cells already.
            let pad = if style.is_default() {
                em * 0.4
            } else if style.padded {
                0.0
            } else {
                em * 0.1
            };
            let grid = table_grid(rows, style, config, measure, pad, formulas);
            let row_rules = match style.rules {
                None => true,
                Some(rules) => rules && style.edges.is_empty() && style.frame == 0,
            };
            let [above, below] = style
                .space
                .map_or([0.6, 0.6], |space| space.map(|s| s.clamp(0.0, 16.0)));
            let joined = (pager.pages.len(), pager.y);
            pager.space(em * above);
            let first = (pager.pages.len(), pager.page().lines.len());
            let edges = !style.is_default();
            let mut cells: Vec<Vec<(Vec<Line>, f32)>> = rows
                .iter()
                .enumerate()
                .map(|(r, row)| {
                    row.iter()
                        .enumerate()
                        .map(|(c, blocks)| {
                            let (x, width) = grid.cell(r, c);
                            let mut y = 0.0;
                            let mut lines: Vec<Line> = Vec::new();
                            let mut after: Option<f32> = None;
                            let edge = |space: Option<f32>| {
                                let space = space.filter(|_| edges).unwrap_or(0.0);
                                (space * em).clamp(0.0, em * 10.0)
                            };
                            let around = edge(blocks.first().map(|b| b.space_before))
                                + edge(blocks.last().map(|b| b.space_after));
                            let cell_config = LayoutConfig {
                                height: config.height - 2.0 * pad - around,
                                ..*config
                            };
                            for block in blocks {
                                let space = match after {
                                    Some(after) => after.max(block.space_before),
                                    None if edges => block.space_before,
                                    None => 0.0,
                                };
                                y += (space * em).clamp(0.0, em * 10.0);
                                after = Some(block.space_after);
                                let room = (width - 2.0 * pad).max(0.0);
                                let keeps_indent = block.width.is_none()
                                    && cell_text_widths(
                                        std::slice::from_ref(block),
                                        config,
                                        measure,
                                        formulas,
                                    )
                                    .narrowest
                                        <= room + FIT_SLACK;
                                let column = if keeps_indent {
                                    (x + pad, room - (block.margin_right * em).max(0.0))
                                } else {
                                    block_column(block, x + pad, room, em)
                                };
                                for mut line in layout_lines(
                                    block,
                                    column,
                                    keeps_indent,
                                    &cell_config,
                                    measure,
                                    notes,
                                    formulas,
                                ) {
                                    line.top += y;
                                    lines.push(line);
                                }
                                y = lines.last().map_or(y, |l| l.top + l.height);
                            }
                            (lines, y + edge(after))
                        })
                        .collect()
                })
                .collect();
            if style.border.top && pager.page().is_empty() {
                let line = cells
                    .iter()
                    .take(1)
                    .flatten()
                    .filter_map(|(lines, _)| lines.first())
                    .map(|line| line.top + line.height)
                    .fold(0.0, f32::max);
                pager.y += space_inside(style.border, line + 2.0 * pad, config);
            }
            let down = |r: usize, c: usize| {
                style
                    .row_spans
                    .get(r)
                    .and_then(|row| row.get(c))
                    .map_or(1, |d| (*d as usize).max(1))
                    .min(rows.len() - r)
            };
            let mut r = 0;
            while r < rows.len() {
                let mut end = r + 1;
                let mut k = r;
                while k < end {
                    for c in 0..rows[k].len() {
                        end = end.max(k + down(k, c));
                    }
                    k += 1;
                }
                let mut heights: Vec<f32> = (r..end)
                    .map(|k| {
                        cells[k]
                            .iter()
                            .enumerate()
                            .filter(|(c, _)| down(k, *c) == 1)
                            .map(|(_, (_, end))| *end)
                            .fold(0.0, f32::max)
                            + 2.0 * pad
                    })
                    .collect();
                for (k, row) in cells.iter().enumerate().take(end).skip(r) {
                    for (c, (_, cell_end)) in row.iter().enumerate() {
                        let rows_of = (k - r)..(k - r + down(k, c));
                        let have: f32 = heights[rows_of.clone()].iter().sum();
                        let need = cell_end + 2.0 * pad;
                        if need > have
                            && let Some(last) = heights.get_mut(rows_of.end - 1)
                        {
                            *last += need - have;
                        }
                    }
                }
                let tops: Vec<f32> = heights
                    .iter()
                    .scan(0.0, |y, h| {
                        let top = *y;
                        *y += h;
                        Some(top)
                    })
                    .collect();
                let height: f32 = heights.iter().sum();
                let mut lines = Vec::new();
                let mut cells_of_lines = Vec::new();
                let mut boxes = Vec::new();
                for k in r..end {
                    for (c, (cell_lines, cell_end)) in
                        std::mem::take(&mut cells[k]).into_iter().enumerate()
                    {
                        let rows_of = (k - r)..(k - r + down(k, c));
                        let span: f32 = heights[rows_of].iter().sum();
                        let places = style.cell_places.get(k);
                        let place = places.and_then(|places| places.get(c)).copied();
                        let free = (span - 2.0 * pad - cell_end).max(0.0);
                        let shift = tops[k - r]
                            + match place.unwrap_or_default() {
                                CellPlace::Top => 0.0,
                                CellPlace::Middle => free / 2.0,
                                CellPlace::Bottom => free,
                            };
                        let before = lines.len();
                        lines.extend(cell_lines.into_iter().map(|mut line| {
                            line.top += shift;
                            line
                        }));
                        cells_of_lines.push(before..lines.len());
                        let sides = style.edges.get(k).and_then(|e| e.get(c)).copied();
                        if let Some(sides) = sides.filter(|s| *s != 0) {
                            let (x, width) = grid.cell(k, c);
                            boxes.push(CellBox {
                                x,
                                width,
                                top: tops[k - r],
                                bottom: tops[k - r] + span,
                                sides,
                            });
                        }
                    }
                }
                let mut frame = style.frame & (TableStyle::LEFT | TableStyle::RIGHT);
                if r == 0 {
                    frame |= style.frame & TableStyle::TOP;
                }
                if end == rows.len() {
                    frame |= style.frame & TableStyle::BOTTOM;
                }
                if frame != 0 {
                    boxes.push(CellBox {
                        x: grid.left,
                        width: grid.width(),
                        top: 0.0,
                        bottom: height,
                        sides: frame,
                    });
                }
                if height <= config.height {
                    pager.room(height);
                }
                let marks = pager.blocks.add_row(&lines, &cells_of_lines);
                place_row(
                    pager,
                    lines,
                    marks,
                    height,
                    pad,
                    row_rules.then_some((grid.left, grid.width())),
                    &boxes,
                );
                r = end;
            }
            if !style.border.is_none() {
                let room = if style.border.left || style.border.right {
                    em * 0.5
                } else {
                    0.0
                };
                let edge = style.border.left_at.map_or(f32::MAX, |at| at.max(0.0) * em);
                let right = style
                    .border
                    .right_at
                    .map_or(grid.left + grid.width() + room, |at| {
                        config.width - at.max(0.0) * em
                    });
                let sides = (edge.min(grid.left - room).max(0.0), right.min(config.width));
                draw_border(pager, style.border, sides, first, joined);
            }
            pager.after = em * below;
        }
    }
}

fn space_inside(border: BlockBorder, first_line: f32, config: &LayoutConfig) -> f32 {
    (border.pad_top * config.font_size)
        .max(config.font_size * 0.25)
        .min((config.height - first_line).max(0.0))
}

/// A line at a side starts at `joined`, the end of the block before, so that the sides of the
/// blocks of one border join.
fn draw_border(
    pager: &mut Pager,
    border: BlockBorder,
    sides: (f32, f32),
    first: (usize, usize),
    joined: (usize, f32),
) {
    let gap = pager.config.font_size * 0.25;
    let last_page = pager.pages.len();
    let (left, right) = sides;
    let width = (right - left).max(1.0);
    let mut started = false;
    for count in first.0..=last_page {
        let Some(page) = pager.pages.get_mut(count - 1) else {
            continue;
        };
        let from = if count == first.0 { first.1 } else { 0 };
        // The lines of a table are by cell, not from the top down.
        let Some((top, bottom)) = page
            .lines
            .get(from..)
            .filter(|l| !l.is_empty())
            .map(|lines| {
                lines.iter().fold((f32::MAX, f32::MIN), |(top, bottom), l| {
                    (top.min(l.top), bottom.max(l.top + l.height))
                })
            })
        else {
            continue;
        };
        // The first line of the block can go to the next page.
        let starts = !std::mem::replace(&mut started, true);
        let ends = count == last_page;
        let line_top = if starts && border.top {
            top - (border.pad_top * pager.config.font_size).max(gap)
        } else if starts && joined.0 == count {
            joined.1.min(top)
        } else {
            top
        };
        let line_bottom = if ends && border.bottom {
            bottom + (border.pad_bottom * pager.config.font_size).max(gap)
        } else {
            bottom
        };
        let mut rect = |x: f32, y: f32, w: f32, h: f32| {
            page.rules.push(Rect {
                x,
                y: y.max(0.0),
                width: w,
                height: (h + y.min(0.0)).max(1.0),
            })
        };
        if starts && border.top {
            rect(left, line_top, width, 1.0);
        }
        if ends && border.bottom {
            rect(left, line_bottom, width, 1.0);
        }
        let height = (line_bottom - line_top).max(1.0);
        if border.left {
            rect(left, line_top, 1.0, height);
        }
        if border.right {
            rect(right - 1.0, line_top, 1.0, height);
        }
    }
}

/// A cell after them is in the last column. The cells of a hostile book can ask for many more.
const MAX_COLUMNS: usize = 1000;

#[derive(Debug, Clone, PartialEq)]
pub struct TableGrid {
    pub left: f32,
    pub widths: Vec<f32>,
    /// For each cell: its first column and its count of columns.
    pub cells: Vec<Vec<(usize, usize)>>,
}

impl TableGrid {
    pub fn width(&self) -> f32 {
        self.widths.iter().sum()
    }

    pub fn cell(&self, r: usize, c: usize) -> (f32, f32) {
        let (first, count) = self
            .cells
            .get(r)
            .and_then(|row| row.get(c))
            .copied()
            .unwrap_or((0, 1));
        let x = self.left
            + self.widths[..first.min(self.widths.len())]
                .iter()
                .sum::<f32>();
        let width = self.widths.iter().skip(first).take(count).sum();
        (x, width)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
struct TextWidths {
    narrowest_with_scaled_formulas: f32,
    narrowest: f32,
    widest: f32,
}

fn cell_text_widths(
    blocks: &[TextBlock],
    config: &LayoutConfig,
    measure: &dyn Measure,
    formulas: &Formulas,
) -> TextWidths {
    let mut scaled = 0.0f32;
    let mut narrowest = 0.0f32;
    let mut widest = 0.0f32;
    for block in blocks {
        let base = config.font_size * font_scale(block.scale);
        let right = block.margin_right.max(0.0) * config.font_size;
        let left = block.margin_left.max(0.0) * config.font_size;
        let first = (left + block.text_indent * base).max(0.0);
        let mut indent = first + right;
        // Only the first word needs the first indent: each later word can go to the next line.
        let mut least_indent = first + right;
        let mut line = 0.0f32;
        // A word goes on in the next run if no space is between them
        // (`<abbr>Mrs.</abbr>&#160;Elvsted`).
        let mut part = 0.0f32;
        let mut scaled_part = 0.0f32;
        let mut at = 0;
        while at < block.inlines.len() {
            let inline = &block.inlines[at];
            let runs = formulas.drawn_runs(&block.inlines, at);
            at += runs.len().max(1);
            let Inline::Text(run) = inline else {
                widest = widest.max(indent + line);
                indent = left + right;
                least_indent = indent;
                line = 0.0;
                part = 0.0;
                scaled_part = 0.0;
                continue;
            };
            if let Some(&last) = runs.last() {
                let size = base * font_scale(run.style.scale);
                let drawing = formulas
                    .drawing(run.formula, size, f32::INFINITY, measure)
                    .map_or(0.0, |drawing| drawing.width);
                let around: f32 = [(run, &run.before), (last, &last.after)]
                    .into_iter()
                    .filter_map(|(run, text)| Some((run, text.as_deref()?)))
                    .map(|(run, text)| text_fragment(run, text, 0, base, true, measure).width)
                    .sum();
                let least_drawing = drawing.min(config.font_size * 4.0);
                part += around + drawing;
                scaled_part += around + least_drawing;
                line += around + drawing;
                // A formula has no room in the outdent of the first line: `layout_lines` scales it to
                // the width between the margins.
                let margins = left + right;
                narrowest = narrowest.max(least_indent + part).max(margins + drawing);
                scaled = scaled
                    .max(least_indent + scaled_part)
                    .max(margins + least_drawing);
                continue;
            }
            let font = FragmentFont::of(&run.style);
            let size = base * font_scale(run.style.scale);
            let space = measure.width(" ", font, size);
            if let Some(picture) = &run.picture {
                let width = picture_fragment(run, picture, base).width;
                let least = width.min(config.font_size * 4.0);
                line += width;
                part += least;
                scaled_part += least;
                narrowest = narrowest.max(least_indent + part);
                scaled = scaled.max(least_indent + scaled_part);
                if picture.space_after {
                    line += space;
                    part = 0.0;
                    scaled_part = 0.0;
                }
            }
            let text = match (&run.before, &run.after) {
                (None, None) => laid_text(run),
                (before, after) => Cow::Owned(format!(
                    "{}{}{}",
                    before.as_deref().unwrap_or(""),
                    laid_text(run),
                    after.as_deref().unwrap_or("")
                )),
            };
            for (i, word) in text.split(' ').enumerate() {
                if i > 0 {
                    if line > 0.0 {
                        least_indent = left + right;
                    }
                    line += space;
                    part = 0.0;
                    scaled_part = 0.0;
                }
                for hyphened in word.split_inclusive(['-', '\u{2010}']) {
                    let mut start = 0;
                    let points = ryn_text::line_break::book_break_points(hyphened);
                    for end in points.into_iter().chain([hyphened.len()]) {
                        let piece = &hyphened[start..end];
                        let width = shown_width(piece, &run.style, font, size, measure);
                        part += width;
                        scaled_part += width;
                        narrowest = narrowest.max(least_indent + part);
                        scaled = scaled.max(least_indent + scaled_part);
                        line += width;
                        if end < hyphened.len() || piece.ends_with(['-', '\u{2010}']) {
                            least_indent = left + right;
                            part = 0.0;
                            scaled_part = 0.0;
                        }
                        start = end;
                    }
                }
            }
        }
        widest = widest.max(indent + line);
    }
    TextWidths {
        narrowest_with_scaled_formulas: scaled,
        narrowest,
        widest: widest.max(narrowest),
    }
}

/// A formula can scale down and a word cannot, so the formulas give the missing room.
fn scale_formulas(narrowest: &mut [f32], scaled: &[f32], columns: &[usize], room: f32) {
    let least: f32 = columns.iter().map(|c| narrowest[*c]).sum();
    let most_scaled: f32 = columns.iter().map(|c| scaled[*c]).sum();
    if least > room && least > most_scaled {
        let share = ((room - most_scaled) / (least - most_scaled)).max(0.0);
        for &c in columns {
            narrowest[c] = scaled[c] + (narrowest[c] - scaled[c]) * share;
        }
    }
}

fn shown_width(
    word: &str,
    style: &RunStyle,
    font: FragmentFont,
    size: f32,
    measure: &dyn Measure,
) -> f32 {
    if !style.small_caps && style.transform == TextTransform::None {
        return measure.width(word, font, size);
    }
    let mut before: Option<char> = None;
    let shown: String = word
        .chars()
        .map(|c| {
            let start = before.is_none_or(|b| !(b.is_alphanumeric() || matches!(b, '\'' | '’')));
            before = Some(c);
            transformed(c, style.transform, start)
        })
        .collect();
    run_fragments(&shown, 0, size, style.small_caps)
        .iter()
        .map(|(text, _, piece)| measure.width(text, font, *piece))
        .sum()
}

/// For each cell, its first column and the number of its columns.
pub fn cell_columns(rows: &[Vec<Vec<TextBlock>>], style: &TableStyle) -> Vec<Vec<(usize, usize)>> {
    let span_of = |r: usize, c: usize| {
        style
            .spans
            .get(r)
            .and_then(|row| row.get(c))
            .map_or(1, |s| (*s as usize).max(1))
    };
    let down_of = |r: usize, c: usize| {
        style
            .row_spans
            .get(r)
            .and_then(|row| row.get(c))
            .map_or(1, |s| (*s as usize).max(1))
    };
    let mut held = vec![0usize; MAX_COLUMNS];
    rows.iter()
        .enumerate()
        .map(|(r, row)| {
            let mut at = 0;
            let row_cells: Vec<(usize, usize)> = (0..row.len())
                .map(|c| {
                    while at < MAX_COLUMNS - 1 && held[at] > 0 {
                        at += 1;
                    }
                    let first = at.min(MAX_COLUMNS - 1);
                    let count = span_of(r, c).min(MAX_COLUMNS - first);
                    at = first + count;
                    (first, count)
                })
                .collect();
            if style.row_spans.is_empty() {
                return row_cells;
            }
            for rows_left in &mut held {
                *rows_left = rows_left.saturating_sub(1);
            }
            for (c, (first, count)) in row_cells.iter().enumerate() {
                let down = down_of(r, c);
                if down > 1 {
                    for rows_left in &mut held[*first..first + count] {
                        *rows_left = (*rows_left).max(down - 1);
                    }
                }
            }
            row_cells
        })
        .collect()
}

pub fn table_grid(
    rows: &[Vec<Vec<TextBlock>>],
    style: &TableStyle,
    config: &LayoutConfig,
    measure: &dyn Measure,
    pad: f32,
    formulas: &Formulas,
) -> TableGrid {
    let em = config.font_size;
    let least = (em * 4.0).min(config.width);
    let [margin_left, margin_right] = style.margins.unwrap_or_default().map(|m| m.max(0.0) * em);
    let margin_left = margin_left.min(config.width - least);
    let margin_right = margin_right.min(config.width - least - margin_left);
    let page = config.width - margin_left - margin_right;
    let cells = cell_columns(rows, style);
    let columns = cells
        .iter()
        .filter_map(|row| row.last().map(|(first, count)| first + count))
        .max()
        .unwrap_or(1)
        .max(1);
    if *style == TableStyle::default() {
        return TableGrid {
            left: 0.0,
            widths: vec![page / columns as f32; columns],
            cells,
        };
    }
    let table = style.width.map(|w| w.resolve(em, page).clamp(1.0, page));
    let room = table.unwrap_or(page);
    let mut scaled = vec![0.0f32; columns];
    let mut narrowest = vec![0.0f32; columns];
    let mut widest = vec![0.0f32; columns];
    let mut spanning: BTreeMap<(usize, usize), TextWidths> = BTreeMap::new();
    for (r, row) in rows.iter().enumerate() {
        for (c, blocks) in row.iter().enumerate() {
            let (first, count) = cells[r][c];
            let own = cell_text_widths(blocks, config, measure, formulas);
            if count != 1 {
                let need = spanning.entry((count, first)).or_default();
                need.narrowest_with_scaled_formulas = need
                    .narrowest_with_scaled_formulas
                    .max(own.narrowest_with_scaled_formulas + 2.0 * pad);
                need.narrowest = need.narrowest.max(own.narrowest + 2.0 * pad);
                need.widest = need.widest.max(own.widest + 2.0 * pad);
                continue;
            }
            scaled[first] = scaled[first].max(own.narrowest_with_scaled_formulas + 2.0 * pad);
            narrowest[first] = narrowest[first].max(own.narrowest + 2.0 * pad);
            widest[first] = widest[first].max(own.widest + 2.0 * pad);
        }
    }
    let given: Vec<Option<f32>> = (0..columns)
        .map(|c| Some(style.widths.get(c).copied()??.resolve(em, room)))
        .collect();
    for ((count, first), need) in spanning {
        let span = first..first + count;
        let mut open: Vec<usize> = span.clone().filter(|c| given[*c].is_none()).collect();
        if open.is_empty() {
            open = span.clone().collect();
        }
        let sum: f32 = open.iter().map(|c| widest[*c]).sum();
        let shares: Vec<f32> = open
            .iter()
            .map(|c| {
                if sum > 0.0 {
                    widest[*c] / sum
                } else {
                    1.0 / open.len() as f32
                }
            })
            .collect();
        for (widths, need) in [
            (&mut widest, need.widest),
            (&mut narrowest, need.narrowest),
            (&mut scaled, need.narrowest_with_scaled_formulas),
        ] {
            let held = |c: usize, width: f32| width.max(given[c].unwrap_or(0.0));
            let more = need - span.clone().map(|c| held(c, widths[c])).sum::<f32>();
            if more > 0.0 {
                for (&c, share) in open.iter().zip(&shares) {
                    widths[c] = held(c, widths[c]) + more * share;
                }
            }
        }
    }
    for (most, least) in widest.iter_mut().zip(&narrowest) {
        *most = most.max(*least);
    }
    let all: Vec<usize> = (0..columns).collect();
    scale_formulas(&mut narrowest, &scaled, &all, room);
    let fixed: Vec<Option<f32>> = given
        .iter()
        .zip(&narrowest)
        .map(|(given, least)| given.map(|w| w.max(*least).clamp(0.0, room)))
        .collect();
    let fixed_sum: f32 = fixed.iter().flatten().sum();
    let fixed_scale = if fixed_sum > room {
        room / fixed_sum
    } else {
        1.0
    };
    let left_over = (room - fixed_sum * fixed_scale).max(0.0);
    let auto: Vec<usize> = (0..columns).filter(|c| fixed[*c].is_none()).collect();
    scale_formulas(&mut narrowest, &scaled, &auto, left_over);
    let least: f32 = auto.iter().map(|c| narrowest[*c]).sum();
    let most: f32 = auto.iter().map(|c| widest[*c]).sum();
    let mut widths: Vec<f32> = fixed
        .iter()
        .map(|w| w.map_or(0.0, |w| w * fixed_scale))
        .collect();
    for &c in &auto {
        widths[c] = if most <= left_over {
            let extra = if table.is_some() && most > 0.0 {
                (left_over - most) * widest[c] / most
            } else {
                0.0
            };
            widest[c] + extra
        } else if least <= left_over {
            let share = if most > least {
                (left_over - least) / (most - least)
            } else {
                0.0
            };
            narrowest[c] + (widest[c] - narrowest[c]) * share
        } else if least > 0.0 {
            narrowest[c] * left_over / least
        } else {
            left_over / auto.len() as f32
        };
    }
    let sum: f32 = widths.iter().sum();
    if auto.is_empty() && table.is_some() && sum > 0.0 && sum < room {
        for w in &mut widths {
            *w *= room / sum;
        }
    }
    let width: f32 = widths.iter().sum::<f32>().min(page);
    let free = (page - width).max(0.0);
    let left = margin_left
        + match style.place {
            BlockPlace::Start => 0.0,
            BlockPlace::Center => free / 2.0,
            BlockPlace::End => free,
        };
    TableGrid {
        left,
        widths,
        cells,
    }
}

#[derive(Debug, Clone, Copy)]
struct CellBox {
    x: f32,
    width: f32,
    top: f32,
    bottom: f32,
    sides: u8,
}

fn draw_boxes(
    pager: &mut Pager,
    boxes: &[CellBox],
    part: (f32, f32),
    from: f32,
    drawn: f32,
    last: bool,
) -> f32 {
    let (top, end) = part;
    let to = from + (end - top);
    let y = |b: f32| (top + b - from).clamp(top, end);
    let page = pager.page();
    for b in boxes {
        let mut rect = |x: f32, y: f32, width: f32, height: f32| {
            page.rules.push(Rect {
                x,
                y,
                width,
                height,
            })
        };
        if b.sides & TableStyle::TOP != 0 && b.top >= drawn && (b.top < to || last) {
            rect(b.x, y(b.top), b.width, 1.0);
        }
        if b.sides & TableStyle::BOTTOM != 0 && b.bottom > drawn && (b.bottom <= to || last) {
            rect(b.x, y(b.bottom), b.width, 1.0);
        }
        let (low, high) = (
            b.top.max(drawn),
            if last { b.bottom } else { b.bottom.min(to) },
        );
        if high > low {
            let (y0, y1) = (y(low), y(high));
            let height = (y1 - y0).max(1.0);
            if b.sides & TableStyle::LEFT != 0 {
                rect(b.x, y0, 1.0, height);
            }
            if b.sides & TableStyle::RIGHT != 0 {
                rect(b.x + b.width - 1.0, y0, 1.0, height);
            }
        }
    }
    to
}

fn place_row(
    pager: &mut Pager,
    mut lines: Vec<Line>,
    mut marks: Vec<Mark>,
    height: f32,
    pad: f32,
    rules: Option<(f32, f32)>,
    boxes: &[CellBox],
) {
    let limit = pager.config.height + 0.5;
    let rule = |pager: &mut Pager, y: f32| {
        if let Some((x, width)) = rules {
            pager.page().rules.push(Rect {
                x,
                y,
                width,
                height: 1.0,
            })
        }
    };
    let mut from = 0.0;
    let mut drawn = f32::NEG_INFINITY;
    loop {
        let top = pager.y;
        let fits = |l: &Line| top + pad + (l.top - from) + l.height <= limit;
        let mut cut = lines
            .iter()
            .filter(|l| !fits(l))
            .map(|l| l.top)
            .fold(f32::INFINITY, f32::min);
        if cut.is_finite() && cut <= from {
            if !pager.page().is_empty() {
                pager.new_page();
                continue;
            }
            cut = lines
                .iter()
                .map(|l| l.top)
                .filter(|t| *t > from)
                .fold(f32::INFINITY, f32::min);
        }
        let (mut here, mut rest): (Vec<Line>, Vec<Line>) =
            lines.into_iter().partition(|l| l.top < cut);
        if here.is_empty() {
            // No line is before the cut if a top is not a finite number. The rest goes on this
            // page, so that the loop ends.
            here = std::mem::take(&mut rest);
        }
        // After a cut, the line of another cell can follow.
        let mut before: Option<&mut Line> = None;
        for line in here.iter_mut().chain(&mut rest) {
            if let Some(before) = before {
                before.goes_on &= before.goes_on_into(line);
            }
            before = Some(line);
        }
        rule(pager, top);
        let later = marks.split_off(match rest.is_empty() {
            true => marks.len(),
            false => marks.partition_point(|mark| mark.top < cut),
        });
        let mut shown = std::mem::replace(&mut marks, later);
        // The line of another cell can stand above the first line of the cell that counts.
        if let Some(first) = shown.first_mut() {
            let others = here.iter().filter(|line| !line.has_text());
            let tops = others.map(|line| line.top);
            first.top = tops.fold(first.top, f32::min);
        }
        // One way to round: a mark is never below its line.
        let on_page = |y: f32| top + pad + y - from;
        let shown = shown.into_iter().map(|mark| mark.moved(on_page));
        pager.page().marks.extend(shown);
        let mut bottom = 0.0f32;
        for mut line in here {
            bottom = bottom.max(line.top - from + line.height);
            line.top = on_page(line.top);
            pager.page().add_line(line);
        }
        if rest.is_empty() {
            let end = top + (height - from).max(bottom + 2.0 * pad);
            let end = if end.is_finite() {
                end
            } else {
                pager.config.height
            };
            rule(pager, end);
            draw_boxes(pager, boxes, (top, end), from, drawn, true);
            pager.y = end;
            return;
        }
        let end = (top + bottom + 2.0 * pad).min(pager.config.height);
        rule(pager, end);
        drawn = draw_boxes(pager, boxes, (top, end), from, drawn, false);
        pager.y = end;
        pager.new_page();
        from = cut;
        lines = rest;
    }
}

/// A picture has the offset of the text after it (`ImageBlock::offset`). So a page of pictures
/// starts where the last page of text ended: else its place would show the page after it. Each
/// picture after the last text has its own offset, at `length` or later.
fn with_offsets(mut page: Page, length: u32, last_end: &mut u32) -> Page {
    let text = page.lines.iter().any(|l| !l.fragments.is_empty());
    let starts = page
        .lines
        .iter()
        .flat_map(|l| &l.fragments)
        .map(|f| f.start)
        .chain(page.images.iter().map(|i| i.offset));
    let ends = page
        .lines
        .iter()
        .flat_map(|l| &l.fragments)
        .map(|f| {
            let is_empty_line = f.start >= length && f.text.trim().is_empty();
            if is_empty_line { f.start } else { f.end() }
        })
        .chain(
            page.images
                .iter()
                .map(|i| i.offset + u32::from(i.offset >= length && !i.in_line)),
        );
    page.start = match starts.min() {
        Some(first) if !text && *last_end > 0 => first.min(*last_end),
        Some(first) => first,
        None => *last_end,
    };
    if !text && let Some(mark) = opening(&page) {
        page.start = mark.offset_near(page.start);
    }
    page.end = ends.max().unwrap_or(page.start).max(page.start);
    if text || *last_end == 0 || page.end > length {
        *last_end = page.end;
    }
    page
}

fn finish(mut pages: Vec<Page>, length: u32) -> ChapterLayout {
    if pages.len() > 1 && pages.last().is_some_and(Page::is_empty) {
        pages.pop();
    }
    let mut last_end = 0;
    let pages = pages
        .into_iter()
        .map(|page| Arc::new(with_offsets(page, length, &mut last_end)))
        .collect();
    ChapterLayout {
        pages,
        complete: true,
    }
}

pub fn range_rects(page: &Page, range: Range<u32>, measure: &dyn Measure) -> Vec<Rect> {
    let mut rects = Vec::new();
    for line in &page.lines {
        let inside: Vec<&Fragment> = line
            .fragments
            .iter()
            .filter(|f| f.start < range.end && f.end() > range.start)
            .collect();
        let (Some(first), Some(last)) = (inside.first(), inside.last()) else {
            continue;
        };
        let x_at = |f: &Fragment, offset: u32| {
            let index = offset.clamp(f.start, f.end()) - f.start;
            f.x + f.x_of(index as usize, measure)
        };
        let x0 = if first.math.is_some() {
            first.x
        } else {
            x_at(first, range.start)
        };
        let x1 = if last.math.is_some() {
            last.x + last.width
        } else {
            x_at(last, range.end)
        };
        if x1 > x0 {
            rects.push(Rect {
                x: x0,
                y: line.top,
                width: x1 - x0,
                height: line.height,
            });
        }
    }
    rects
}

pub const NOTE_MARK_SIZE: f32 = 12.0;

pub fn note_mark(page: &Page, range: Range<u32>, measure: &dyn Measure) -> Option<Rect> {
    if range.end <= page.start || range.end > page.end {
        return None;
    }
    let last = text_rects(page, range, measure).pop()?;
    Some(Rect {
        x: last.x + last.width + NOTE_MARK_ROOM - NOTE_MARK_SIZE,
        y: last.y + 1.0,
        width: NOTE_MARK_SIZE,
        height: NOTE_MARK_SIZE,
    })
}

pub fn text_rects(page: &Page, range: Range<u32>, measure: &dyn Measure) -> Vec<Rect> {
    let mut rects = range_rects(page, range.clone(), measure);
    let lines = page.lines.iter().filter(|line| {
        line.fragments
            .iter()
            .any(|f| f.start < range.end && f.end() > range.start)
    });
    for (rect, line) in rects.iter_mut().zip(lines) {
        let (ascent, descent) = line
            .fragments
            .iter()
            .filter(|f| f.start < range.end && f.end() > range.start)
            .map(|f| f.extent(measure))
            .fold((0.0f32, 0.0f32), |(a, d), (fa, fd)| (a.max(fa), d.max(fd)));
        rect.y = line.top + line.baseline - ascent;
        rect.height = ascent + descent;
    }
    rects
}

fn fragment_at(page: &Page, x: f32, y: f32) -> Option<(&Line, &Fragment)> {
    // The cells of a table row share the y range of their lines: the x decides the cell.
    page.lines
        .iter()
        .filter(|l| y >= l.top && y < l.top + l.height)
        .flat_map(|l| l.fragments.iter().map(move |f| (l, f)))
        .find(|(_, f)| x >= f.x && x < f.x + f.width)
}

pub fn empty_line_at(page: &Page, x: f32, y: f32) -> Option<u32> {
    let (line, fragment) = fragment_at(page, x, y)?;
    (!line.has_text()).then_some(fragment.start)
}

/// `None` on an empty line: its offset can be the one of the next text.
pub fn char_at(page: &Page, x: f32, y: f32, measure: &dyn Measure) -> Option<u32> {
    let (_, f) = fragment_at(page, x, y).filter(|(line, _)| line.has_text())?;
    if f.math.is_some() {
        return Some(f.start);
    }
    let x = x - f.x;
    let mut index = f.index_at(x, measure);
    if index > 0 && f.x_of(index, measure) > x {
        index -= 1;
    }
    (index < f.chars() as usize).then(|| f.start + index as u32)
}

pub fn offset_at(page: &Page, x: f32, y: f32, measure: &dyn Measure) -> Option<u32> {
    let distance = |l: &Line| {
        let first = l.fragments.first().map_or(0.0, |f| f.x);
        let last = l.fragments.last().map_or(0.0, |f| f.x + f.width);
        (first - x).max(x - last).max(0.0)
    };
    let line = page
        .lines
        .iter()
        .filter(|l| y >= l.top && y < l.top + l.height && !l.fragments.is_empty())
        .min_by(|a, b| distance(a).total_cmp(&distance(b)))?;
    let fragment = line
        .fragments
        .iter()
        .rev()
        .find(|f| x >= f.x)
        .unwrap_or(&line.fragments[0]);
    if !line.has_text() {
        return Some(fragment.start);
    }
    let index = fragment.index_at(x - fragment.x, measure);
    Some(fragment.start + (index as u32).min(fragment.chars()))
}

pub fn in_line(page: &Page, x: f32, y: f32) -> bool {
    page.lines.iter().any(|l| {
        let (Some(first), Some(last)) = (l.fragments.first(), l.fragments.last()) else {
            return false;
        };
        y >= l.top && y < l.top + l.height && x >= first.x && x < last.x + last.width
    })
}

pub fn offset_near(page: &Page, x: f32, y: f32, measure: &dyn Measure) -> Option<u32> {
    let gap = |l: &Line| (l.top - y).max(y - l.top - l.height).max(0.0);
    let line = page
        .lines
        .iter()
        .filter(|l| !l.fragments.is_empty())
        .min_by(|a, b| gap(a).total_cmp(&gap(b)))?;
    offset_at(page, x, line.top + line.height / 2.0, measure)
}

/// Without the empty lines: the offset of an empty line touches the words around it.
fn text_fragments<'a>(pages: &[&'a Page]) -> impl Iterator<Item = &'a Fragment> {
    pages
        .iter()
        .flat_map(|p| &p.lines)
        .filter(|l| l.has_text())
        .flat_map(|l| &l.fragments)
}

pub fn word_range(pages: &[&Page], range: Range<u32>) -> Range<u32> {
    let mut fragments: Vec<&Fragment> = text_fragments(pages).collect();
    fragments.sort_by_key(|f| f.start);
    let joins = |before: &Fragment, after: &Fragment| {
        before.end() == after.start
            && !matches!(
                (before.text.chars().next_back(), after.text.chars().next()),
                (Some(before), Some(after)) if ryn_text::line_break::breaks_beside_cjk(before, after)
            )
    };
    let holding = |offset: u32| {
        fragments
            .iter()
            .position(|f| f.start <= offset && offset < f.end())
    };
    let mut start = range.start;
    if let Some(mut i) = holding(range.start) {
        while i > 0 && joins(fragments[i - 1], fragments[i]) {
            i -= 1;
        }
        start = fragments[i].start;
    }
    let mut end = range.end;
    if range.end > range.start
        && let Some(mut i) = holding(range.end - 1)
    {
        while i + 1 < fragments.len() && joins(fragments[i], fragments[i + 1]) {
            i += 1;
        }
        end = fragments[i].end();
    }
    start..end.max(start)
}

fn chars_in(pages: &[&Page], range: &Range<u32>) -> Vec<(u32, char)> {
    let mut chars: Vec<(u32, char)> = text_fragments(pages)
        .flat_map(|f| (f.start..=u32::MAX).zip(f.text.chars()))
        .filter(|(at, _)| range.contains(at))
        .collect();
    chars.sort_by_key(|(at, _)| *at);
    chars
}

/// The letter with its marks at `offset`, if its script has no spaces between the words.
pub fn unspaced_letter(pages: &[&Page], offset: u32) -> Option<Range<u32>> {
    use unicode_segmentation::UnicodeSegmentation;
    let chars = chars_in(pages, &word_range(pages, offset..offset.saturating_add(1)));
    let text: String = chars.iter().map(|(_, c)| c).collect();
    let mut chars = chars.into_iter();
    text.graphemes(true).find_map(|letter| {
        let own: Vec<(u32, char)> = chars.by_ref().take(letter.chars().count()).collect();
        let (&(start, first), &(end, _)) = (own.first()?, own.last()?);
        ((start..=end).contains(&offset) && ryn_text::line_break::breaks_between_characters(first))
            .then(|| start..end.saturating_add(1))
    })
}

pub fn without_end_marks(pages: &[&Page], range: Range<u32>) -> Range<u32> {
    use unicode_segmentation::UnicodeSegmentation;
    let chars = chars_in(pages, &range);
    let first = chars.iter().position(|(_, c)| c.is_alphanumeric());
    let last = chars.iter().rposition(|(_, c)| c.is_alphanumeric());
    let (Some(first), Some(last)) = (first, last) else {
        return range;
    };
    let tail: String = chars[last..].iter().map(|(_, c)| c).collect();
    let letter = tail
        .graphemes(true)
        .next()
        .map_or(1, |letter| letter.chars().count());
    chars[first].0..chars[last + letter - 1].0 + 1
}

/// The mark of a note is often one small raised digit, about 6 px wide.
const NOTE_LINK_WIDTH: f32 = 24.0;

fn linked_fragment_at(page: &Page, x: f32, y: f32) -> Option<(&Line, &Fragment)> {
    let linked = || {
        page.lines
            .iter()
            .filter(|l| y >= l.top && y < l.top + l.height)
            .flat_map(|l| l.fragments.iter().map(move |f| (l, f)))
            .filter(|(_, f)| f.link.is_some())
    };
    let gap = |f: &Fragment| (f.x - x).max(x - f.x - f.width);
    linked()
        .find(|(_, f)| x >= f.x && x < f.x + f.width)
        .or_else(|| {
            linked()
                .filter(|(_, f)| f.link.as_ref().is_some_and(|l| l.footnote.is_some()))
                .filter(|(_, f)| gap(f) <= (NOTE_LINK_WIDTH - f.width) / 2.0)
                .min_by(|(_, a), (_, b)| gap(a).total_cmp(&gap(b)))
        })
}

pub fn link_at(page: &Page, x: f32, y: f32) -> Option<&LinkTarget> {
    linked_fragment_at(page, x, y)
        .and_then(|(_, f)| f.link.as_deref())
        .or_else(|| linked_image_at(page, x, y)?.link.as_deref())
}

pub fn large_picture_at(page: &Page, x: f32, y: f32) -> Option<LargePicture> {
    let mut images = page.images.iter().filter(|i| i.rect.contains(x, y));
    images.find_map(PlacedImage::large)
}

fn linked_image_at(page: &Page, x: f32, y: f32) -> Option<&PlacedImage> {
    page.images
        .iter()
        .find(|image| image.link.is_some() && image.rect.contains(x, y))
}

pub fn link_reference_at(page: &Page, x: f32, y: f32) -> Option<(String, Rect)> {
    linked_fragment_at(page, x, y)
        .map(|(l, f)| {
            (
                f.text.trim().to_owned(),
                Rect {
                    x: f.x,
                    y: l.top,
                    width: f.width,
                    height: l.height,
                },
            )
        })
        .or_else(|| linked_image_at(page, x, y).map(|image| (image.link_text(), image.rect)))
}

#[cfg(test)]
#[path = "layout_tests.rs"]
pub mod tests;

#[cfg(test)]
#[path = "layout_math_tests.rs"]
mod math_tests;

#[cfg(test)]
#[path = "layout_cjk_tests.rs"]
mod cjk_tests;

#[cfg(test)]
#[path = "layout_table_row_ends_tests.rs"]
mod table_row_ends_tests;

#[cfg(test)]
#[path = "layout_note_label_tests.rs"]
mod note_label_tests;

#[cfg(test)]
#[path = "layout_book_styles_tests.rs"]
mod book_styles_tests;

#[cfg(test)]
#[path = "layout_float_tests.rs"]
mod float_tests;

#[cfg(test)]
#[path = "layout_long_word_tests.rs"]
mod long_word_tests;
