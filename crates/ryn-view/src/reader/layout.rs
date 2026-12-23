//! Lays out a chapter's render tree and divides it into pages.
//!
//! The layout breaks lines between words, as a book does. Each placed fragment keeps the
//! canonical-text offsets of its characters, so the reader can show highlights, find the
//! page of a reading position, and turn a click into an offset. The text measurements
//! come from a [`Measure`], so the layout can run without a window in tests.

use std::borrow::Cow;
use std::collections::HashMap;
use std::ops::Range;
use std::path::PathBuf;
use std::sync::Arc;

use ryn_api::math::layout::{GlyphStyle, MathBox, MathMeasure};
use ryn_api::{
    BlockBorder, BlockPlace, BlockRole, ImageBlock, Inline, Length, LinkTarget, RenderBlock,
    RenderChapter, RunStyle, StyledRun, TableStyle, TextAlignment, TextBlock, TextTransform,
    font_scale,
};

/// The font of a fragment, apart from the family and the size.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct FragmentFont {
    pub bold: bool,
    /// The weight 500. Never with `bold`: a run that is both is bold.
    pub medium: bool,
    pub italic: bool,
    pub monospace: bool,
    /// The letter space of the book (`RunStyle::letter_space`), in hundredths of an em.
    /// The measure and the painters add it to the letter space of [`Spacing`].
    pub letter_space: u8,
}

impl FragmentFont {
    /// The font of a run of `style`.
    pub fn of(style: &RunStyle) -> FragmentFont {
        FragmentFont {
            bold: style.bold,
            medium: style.medium && !style.bold,
            italic: style.italic,
            monospace: style.monospace,
            letter_space: style.letter_space,
        }
    }

    /// The font of a glyph run of a formula: without letter space.
    pub fn of_math(style: GlyphStyle) -> FragmentFont {
        FragmentFont {
            bold: style.bold,
            italic: style.italic,
            ..FragmentFont::default()
        }
    }
}

/// Text measurements. Sizes and positions are in pixels.
pub trait Measure {
    fn width(&self, text: &str, font: FragmentFont, size: f32) -> f32;
    fn metrics(&self, font: FragmentFont, size: f32) -> (f32, f32);
    fn x_for_char(&self, text: &str, font: FragmentFont, size: f32, index: usize) -> f32;
    fn char_at_x(&self, text: &str, font: FragmentFont, size: f32, x: f32) -> usize;

    /// The width of `text` without the extra space of [`Spacing`]: a formula draws its
    /// glyphs without it.
    fn natural_width(&self, text: &str, font: FragmentFont, size: f32) -> f32 {
        self.width(text, font, size)
    }

    /// The ink of `text`: how far it goes above the baseline and below it. `None` if the
    /// measure does not know it. The drawing of a formula centres a large operator with it.
    fn ink(&self, _text: &str, _font: FragmentFont, _size: f32) -> Option<(f32, f32)> {
        None
    }
}

/// The measures of a formula ([`MathMeasure`]) from the measures of the reader.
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

/// The formulas of a chapter, parsed once for its layout. A formula that does not parse
/// is `None`: the reader shows its text.
#[derive(Debug, Clone, Default)]
pub struct Formulas {
    parsed: Vec<Option<ryn_api::math::Formula>>,
    /// For each formula, true if it is a display formula (a block of its own).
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

    /// The drawing of formula `index` with its text at `size`, no wider than `room`. A
    /// formula wider than its column scales down to the width of the column. It does not
    /// break at a relation: a formula keeps its form at each width, and a screen reader says
    /// it once.
    fn drawing(
        &self,
        index: Option<u32>,
        size: f32,
        room: f32,
        measure: &dyn Measure,
    ) -> Option<MathBox> {
        let formula = self.get(index)?;
        let drawing = ryn_api::math::layout::layout(formula, size, &MathMeasures(measure));
        Some(if drawing.width > room && room > 0.0 {
            drawing.scaled(room / drawing.width)
        } else {
            drawing
        })
    }

    /// True if `block` is a display formula alone: all its text is one formula with
    /// `display="block"` that the reader draws. A display formula is a block of its own,
    /// centred in the text column, with half a line above and below it, without the indent
    /// of a paragraph. The text after it in its paragraph goes on without the indent of a
    /// first line (`after_display` of `crates/ryn-reader/src/tree.rs`).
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

/// The extra space of the text of a page, in ems of the size of each piece of text (so a
/// heading has a wider space than the body text). It works as `letter-spacing` and
/// `word-spacing` of CSS: the space follows each letter, and a space between words gets
/// `word` too. Each character keeps its canonical-text offset: only the positions change.
/// GPUI has no letter spacing, and a hair space would add characters to the text, while
/// each character of a fragment is a character of the canonical text. So the extra space
/// is no part of the text: it is a position.
///
/// A letter is a grapheme cluster, so a base letter and its accents stay together.
/// Cursive and right-to-left scripts get no letter space (`has_letter_space`), but they
/// still get the word space.
///
/// The spacing is part of `LayoutKey` (`crates/ryn-view/src/reader/model.rs`) and of the
/// key of the remembered page counts, so a count of another spacing never shows.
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

    /// The spacing of a fragment of `font`: the letter space of the book
    /// (`FragmentFont::letter_space`) on top of the step of the Text panel. The measure, the
    /// canvas, and the page pictures use it.
    pub fn of(self, font: FragmentFont) -> Spacing {
        Spacing {
            letter: self.letter + f32::from(font.letter_space) / 100.0,
            word: self.word,
        }
    }

    /// The space after each letter of `text` at `size` that has one: the byte where the
    /// letter ends, and the space in pixels. A space or a no-break space also gets the word
    /// space. The page pictures of the curl turns and the print get the same gaps: Core
    /// Text gets them as `kCTKernAttributeName` on the last unit of each letter, and
    /// cosmic-text as a shift of each glyph.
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

/// False for a character of a cursive script, where a space would tear the letters of a
/// word apart, and of the right-to-left scripts, whose glyphs do not run in the order of
/// their characters.
fn has_letter_space(c: char) -> bool {
    !matches!(c,
        '\u{0590}'..='\u{08ff}' // Hebrew, Arabic, Syriac, Thaana, N'Ko, Samaritan, Mandaic
        | '\u{1800}'..='\u{18af}' // Mongolian
        | '\u{fb1d}'..='\u{fdff}' // Hebrew and Arabic presentation forms
        | '\u{fe70}'..='\u{feff}')
}

/// A [`Measure`] with the extra space of [`Spacing`] in every width and position. The
/// lines, the hit tests, the selection, and the marks of a page measure with it, so they
/// agree with the page that the canvas paints. A fragment keeps its text and its
/// canonical-text offset, so a highlight, a find match, and a saved place do not depend on
/// the spacing.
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
        let boundaries = text
            .char_indices()
            .map(|(byte, _)| byte)
            .chain([text.len()])
            .enumerate();
        boundaries
            .map(|(index, byte)| {
                let at = self.natural.x_for_char(text, font, size, index);
                (index, (at + Spacing::before(&gaps, byte) - x).abs())
            })
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map_or(0, |(index, _)| index)
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LayoutConfig {
    /// The width of the text column of one page.
    pub width: f32,
    /// The height of the text column of one page.
    pub height: f32,
    pub font_size: f32,
    /// The line height as a multiple of the text size.
    pub line_spacing: f32,
    /// Break English words at the end of a line with a hyphen, as `hyphens: auto` of
    /// the `.prose` of the design does.
    pub hyphenate: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Fragment {
    /// The text as it shows. Small capitals show lowercase letters as capitals.
    pub text: String,
    /// The canonical-text offset of the first character. Each character of `text` is
    /// one character of the canonical text.
    pub start: u32,
    pub x: f32,
    pub width: f32,
    pub size: f32,
    pub font: FragmentFont,
    /// The vertical shift of the baseline: negative for superscript.
    pub shift: f32,
    pub underline: bool,
    pub strikethrough: bool,
    /// A line over the text (`RunStyle::overline`).
    pub overline: bool,
    /// The target of the link of the fragment: the fragments of a run share the target of
    /// the run (`StyledRun::link`).
    pub link: Option<Arc<LinkTarget>>,
    /// The drawing of a formula. The fragment then holds the characters of the whole
    /// formula, and its width is the width of the drawing. A formula is one unit of the
    /// canonical text: a hit test on it gives its first character, and the nearest boundary
    /// is its start or its end ([`Fragment::index_at`]). A selection, a highlight, a found
    /// word, or a mark of Listen that touches a formula covers all of it. The page of a
    /// reading position counts the formula as its characters.
    pub math: Option<Arc<MathBox>>,
    /// A text of the style of the book (`StyledRun::before`, `StyledRun::after`, the
    /// reading of ruby): no character of the canonical text. Only [`Line::generated`]
    /// holds such fragments.
    pub generated: bool,
    /// The reading of ruby over the fragment (`StyledRun::ruby`). The fragment is the
    /// whole base. The line holds the reading as a generated fragment over it
    /// ([`ruby_readings`]).
    pub ruby: Option<Arc<str>>,
}

impl Fragment {
    pub fn chars(&self) -> u32 {
        self.text.chars().count() as u32
    }

    pub fn end(&self) -> u32 {
        self.start + self.chars()
    }

    /// The x of the boundary before character `index`, from the start of the fragment. A
    /// formula has two boundaries: its start (index 0) and its end (any other index).
    pub fn x_of(&self, index: usize, measure: &dyn Measure) -> f32 {
        if self.math.is_some() {
            return if index == 0 { 0.0 } else { self.width };
        }
        measure.x_for_char(&self.text, self.font, self.size, index)
    }

    /// The index of the character boundary nearest to `x` from the start of the fragment.
    /// For a formula, its start or its end.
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

    /// The ascent and the descent of the fragment: of its drawing for a formula, else of
    /// its font.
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
    /// The label of a printed note ("1"): the page draws it in the UI face, weight 600,
    /// in accent-ink (`ReaderFootnoteEnd.dc.html`, `.fnote .lb`). Else a marker of the
    /// text (a list marker, the heading "Notes"), in the face and the ink of the text.
    pub note: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Line {
    pub top: f32,
    pub height: f32,
    /// The baseline, from the top of the line.
    pub baseline: f32,
    pub fragments: Vec<Fragment>,
    pub marker: Option<Marker>,
    /// The hyphen after the last fragment of a line that ends inside a word. It is no
    /// character of the canonical text.
    pub hyphen: Option<Fragment>,
    /// The texts of the style of the book on the line (`::before`, `::after`). They are
    /// no characters of the canonical text: a hit test, a selection, and a screen reader
    /// do not reach them. The page draws them as the other fragments.
    pub generated: Vec<Fragment>,
}

impl Line {
    /// The width of the space after the fragment `index` that its lines cross: the line under,
    /// through, or over the words of one run goes on over the space to the next word, if that
    /// word has the same lines, the same shift, and the same link (a link of the contents has
    /// one line, as in a browser). Else 0. The painters draw the lines of a fragment, then
    /// this space.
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

    /// True if this line ends with a hyphen of the layout inside a word that goes on at the
    /// start of `next`, also when `next` is the first line of the next page. A screen reader
    /// and the keys take the word whole on this line. A word that goes on in a formula or in
    /// another link stays broken.
    pub fn breaks_word_into(&self, next: &Line) -> bool {
        let (Some(last), Some(first)) = (self.fragments.last(), next.fragments.first()) else {
            return false;
        };
        self.hyphen.is_some()
            && last.math.is_none()
            && first.math.is_none()
            && last.link == first.link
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
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Page {
    pub lines: Vec<Line>,
    pub images: Vec<PlacedImage>,
    /// Horizontal rules and table borders.
    pub rules: Vec<Rect>,
    /// The canonical-text offset where the page starts.
    pub start: u32,
    /// The canonical-text offset where the page ends.
    pub end: u32,
    /// The height of the page in the column of the view Scroll: its text, and the space
    /// before the text of the next page. Pages put edge to edge are one column.
    pub height: f32,
}

impl Page {
    fn is_empty(&self) -> bool {
        self.lines.is_empty() && self.images.is_empty() && self.rules.is_empty()
    }
}

/// The pages of one chapter, or of its first part.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ChapterLayout {
    pub pages: Vec<Arc<Page>>,
    /// False while only the first pages are laid out (see [`Paginator`]).
    pub complete: bool,
}

fn pages_have(pages: &[Arc<Page>], need: Need) -> bool {
    match need {
        Need::Pages(n) => pages.len() >= n,
        Need::Offset(offset) => pages.last().is_some_and(|page| {
            page.lines
                .iter()
                .flat_map(|l| &l.fragments)
                .map(Fragment::end)
                .chain(page.images.iter().map(|i| i.offset))
                .any(|end| end > offset)
        }),
        Need::All => false,
    }
}

impl ChapterLayout {
    /// True if the layout has `need`: the whole chapter, or enough of its first pages.
    pub fn has(&self, need: Need) -> bool {
        self.complete || pages_have(&self.pages, need)
    }

    pub fn page_for_offset(&self, offset: u32) -> usize {
        page_holding(self.pages.iter().map(|p| p.start), offset)
    }
}

/// The index of the page that holds `offset`, from the starts of the pages: the first page
/// that starts at it, else the last page that starts before it. An offset before the first
/// page is on the first page. Two pages start at one offset when the first of them has no
/// text (a page of pictures at the start of a chapter): the place of that offset is the
/// first of them.
pub fn page_holding(starts: impl Iterator<Item = u32>, offset: u32) -> usize {
    let mut before = None;
    for (index, start) in starts.enumerate() {
        if start == offset {
            return index;
        }
        if start < offset {
            before = Some(index);
        }
    }
    before.unwrap_or(0)
}

/// An item of a block before line breaking.
enum Token {
    Word(Vec<Fragment>),
    Space(f32),
    Break,
    /// The end of a raised run (`RunStyle::drop`): the line ends, and the next line
    /// starts at the x where this one ends.
    Drop,
}

/// The fragments of a run, split for small capitals. `size` is the run's size.
fn run_fragments(text: &str, start: u32, size: f32, small_caps: bool) -> Vec<(String, u32, f32)> {
    if !small_caps {
        return vec![(text.to_owned(), start, size)];
    }
    // A lowercase letter shows as a smaller capital, if it has a single capital form.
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

/// The text of `run` as the lines take it: white space of `RunStyle::keep_spaces` is a
/// no-break space, and another tab is a space, where a line can break.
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

/// The letter that `transform` shows for `c` (`text-transform`), if it has one letter of
/// that case: the canonical text keeps one character for each shown one. `word_start` is
/// true for the first letter of a word, which `Capitalize` shows in upper case.
fn transformed(c: char, transform: TextTransform, word_start: bool) -> char {
    fn single(c: char, mut letters: impl Iterator<Item = char>) -> char {
        match (letters.next(), letters.next()) {
            (Some(letter), None) => letter,
            _ => c,
        }
    }
    // The text of the book, not a message of the UI: the style of the book changes its case.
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

/// The room after a highlight with a note: the 12 px note mark and 2 px before it
/// (`.nm`).
pub const NOTE_MARK_ROOM: f32 = 14.0;

/// The size of the reading of ruby, in parts of the size of its base.
pub const RUBY_SCALE: f32 = 0.5;

/// The space between a base of ruby and its reading, in parts of the size of the base.
const RUBY_GAP: f32 = 0.05;

/// The font and the size of the reading of ruby over `base`: the font of the base without
/// the letter space of the book, at `RUBY_SCALE` of its size.
fn ruby_font(base: &Fragment) -> (FragmentFont, f32) {
    let font = FragmentFont {
        letter_space: 0,
        ..base.font
    };
    (font, base.size * RUBY_SCALE)
}

/// The fragments of the readings of ruby over the bases in `fragments` ([`Fragment::ruby`]):
/// each centred over its base (its first fragment and the fragments of an empty reading
/// after it) and inside the column from `left` to `right`, without the letter space of the
/// book, with its descent `RUBY_GAP` above the highest ascent of the base. The fragments are
/// generated: a hit test, a selection, a highlight, Find, Listen, and a screen reader do not
/// reach them.
///
/// A decision of the owner: the reading stands over its base at half the size of the base
/// ([`RUBY_SCALE`]), also where the book asks for it under the base (`ruby-position: under`).
/// A line breaks before and after a base, never inside it, and grows to hold its readings.
/// A reading wider than the column gets smaller to fit it. A base keeps the case and the
/// small capitals of its runs. `rp` does not show.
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
        // A reading wider than the column gets smaller to fit it.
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
        });
    }
    out
}

/// The places in `chapter` that its footnote references point to, sorted: the start of the
/// `aside` of each note that the chapter prints (`ReaderFootnoteEnd.dc.html`). The rule
/// that `ryn-reader` puts before a group of printed notes is at such a place.
pub fn note_places(chapter: &RenderChapter) -> Vec<u32> {
    fn targets(block: &TextBlock, index: u32, out: &mut Vec<u32>) {
        for inline in &block.inlines {
            if let Inline::Text(run) = inline
                && let Some(link) = &run.link
                && link.footnote.is_some()
                && link.web.is_none()
                && link.chapter == index
            {
                out.push(link.offset);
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
            RenderBlock::Image(_) | RenderBlock::Rule { .. } => {}
        }
    }
    places.sort_unstable();
    places.dedup();
    places
}

/// The size of the text of the boards (`.prose`), in px: a length of a board in px is that
/// share of the size of the text of the page.
const BOARD_TEXT: f32 = 19.0;
/// The line of the text of the boards (`.prose`), as a multiple of its size.
const BOARD_LEADING: f32 = 31.0 / 19.0;
/// The line of a heading that is larger than the text (`.prose h2`: 24/32) and the line of
/// a printed note (`.fnote`: 14.5/23), as shares of the line spacing of the text.
const HEADING_LEADING: f32 = (32.0 / 24.0) / BOARD_LEADING;
const NOTE_LEADING: f32 = (23.0 / 14.5) / BOARD_LEADING;
/// The least line of a heading, as a multiple of its size: with the line spacing Tight, the
/// lines of a long heading stay apart.
const HEADING_LEADING_LEAST: f32 = 1.2;

/// The head of the printed notes on the board `ReaderFootnoteEnd.dc.html`, in px of the
/// board: the space before the rule, the width of the rule, the space under it, the size
/// and the line of the heading "Notes", and the space under the heading.
const NOTES_SPACE_BEFORE: f32 = 28.0;
const NOTES_RULE_WIDTH: f32 = 120.0;
const NOTES_RULE_SPACE_AFTER: f32 = 12.0;
const NOTES_HEADING_SIZE: f32 = 14.5;
const NOTES_HEADING_LINE: f32 = 23.0;
const NOTES_HEADING_SPACE_AFTER: f32 = 6.0;

/// The label of a printed note on the board `ReaderFootnoteEnd.dc.html`, in px of the
/// board (`.fnote .lb`): 12 px.
const NOTE_LABEL_SIZE: f32 = 12.0;

/// The room of the label of a printed note, in ems of the text of the chapter: the margin
/// that `ryn-reader` adds to a printed note for its label. The label is at the left of it.
const NOTE_LABEL_ROOM: f32 = 1.4;

/// The box of the accent wash on the lines of `page` that hold text of the canonical
/// `range`, in a text column `width` wide: the note that "Go to the note" reached
/// (`.fnote.go` of `ReaderFootnoteEnd.dc.html`), 6 px wider than the column on each side.
/// `None` if no line of the page holds text of the range.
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

/// The canonical offsets where a highlight with a note ends in `chapter`, sorted: the
/// layout keeps room for a note mark there.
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

/// The fragment of `text` of `run` at `start`, in a block of text of `base` px: of the font,
/// the size, the shift, the lines, and the link of the run. A generated fragment
/// (`::before`, `::after`) has no lines and no link.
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
    }
}

/// The shift of the baseline of a run of `style` in a block of text of `base` px:
/// negative for a superscript.
fn run_shift(style: &RunStyle, base: f32) -> f32 {
    if style.superscript {
        -0.4 * base
    } else if style.subscript {
        0.2 * base
    } else {
        0.0
    }
}

/// The tokens of a text block: words of fragments, spaces, and line breaks. After the
/// character before each offset of `notes`, the word gets an empty fragment
/// [`NOTE_MARK_ROOM`] wide: the room of a note mark, which stays with its word.
///
/// The runs of a formula that `formulas` draws give one fragment with its drawing, no
/// wider than `room`. The formula stays in its word: the punctuation around it does not
/// break from it, and a word with a formula never breaks inside the formula. A formula
/// that does not fit on the line starts the next line.
///
/// At each place where Japanese or Chinese breaks between its characters, the word ends
/// and a space of no width follows: each character of Japanese or Chinese is then a word
/// of its own, with its own fragment and its canonical-text offset. A justified line
/// spreads its room over all its gaps, the spaces and these places, each the same share,
/// as a browser does with `text-justify: auto`; the last line of a paragraph is not
/// justified. The English hyphenation ([`hyphenates`]) and the spacing do not change: a
/// run of Latin letters in a Japanese line is still one word, and it hyphenates in an
/// English book.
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
    // The character before, for the breaks of Japanese and Chinese inside a word
    // (`ryn_text::line_break`). `None` after a space, a line break, or a formula.
    let mut before: Option<char> = None;
    // True in a raised run (`RunStyle::drop`).
    let mut dropping = false;
    let mut at = 0;
    while at < block.inlines.len() {
        let inline = &block.inlines[at];
        at += 1;
        let raised = matches!(inline, Inline::Text(run) if run.style.drop);
        if dropping && !raised {
            if !word.is_empty() {
                tokens.push(Token::Word(std::mem::take(&mut word)));
            }
            tokens.push(Token::Drop);
            before = None;
        }
        dropping = raised;
        if let Inline::Text(first) = inline
            && first.formula.is_some()
            && formulas.get(first.formula).is_some()
        {
            // The runs of the formula that follow each other in the text.
            let mut text = first.text.clone();
            let mut end = first.start + first.text.chars().count() as u32;
            while let Some(Inline::Text(next)) = block.inlines.get(at)
                && next.formula == first.formula
                && next.start == end
            {
                text.push_str(&next.text);
                end += next.text.chars().count() as u32;
                at += 1;
            }
            let scale = font_scale(first.style.scale);
            let size = base * scale;
            if let Some(drawing) = formulas.drawing(first.formula, size, room, measure) {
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
                    });
                }
                before = None;
                continue;
            }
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
        // The text of the style of the book around the run (`::before`, `::after`) joins
        // the word of the first and the last character of the run.
        let generated = |text: &str, start: u32| Fragment {
            text: text.to_owned(),
            start,
            x: 0.0,
            width: measure.width(text, font, size),
            size,
            font,
            shift,
            underline: false,
            strikethrough: false,
            overline: false,
            link: None,
            math: None,
            generated: true,
            ruby: None,
        };
        if let Some(text) = run.before.as_deref().filter(|t| !t.is_empty()) {
            word.push(generated(text, run.start));
        }
        if let Some(reading) = run.ruby.as_deref().filter(|r| !r.is_empty())
            && let Some(first) = run.text.chars().next()
        {
            // A base of ruby is one word that the line does not break: the run and the
            // runs of an empty reading after it, with room at its sides for a reading wider
            // than it.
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
            // The base shows in the case and the small capitals of its runs.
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
            // The room at the sides of the base; a reading wider than the column keeps the
            // base in it.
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
                // Japanese and Chinese break between characters, without a space: a word
                // ends there, and a space of no width follows it. Justification then
                // spreads the room of a line between these characters too. The break
                // after a hyphen stays inside the word (`word_breaks`): justification
                // puts no room after a hyphen.
                if before.is_some_and(|b| ryn_text::line_break::breaks_beside_cjk(b, c)) {
                    flush(&mut piece, piece_start, &mut word);
                    if !word.is_empty() {
                        tokens.push(Token::Word(std::mem::take(&mut word)));
                    }
                    tokens.push(Token::Space(0.0));
                }
                // A word starts after a space, a break, or a mark that is no letter (an
                // apostrophe stays inside its word).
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

fn split_fragment(fragment: &Fragment, at: usize, measure: &dyn Measure) -> (Fragment, Fragment) {
    let head: String = fragment.text.chars().take(at).collect();
    let tail: String = fragment.text.chars().skip(at).collect();
    let mut first = fragment.clone();
    first.width = measure.width(&head, first.font, first.size);
    first.text = head;
    let mut second = fragment.clone();
    second.ruby = None;
    second.start = fragment.start + at as u32;
    second.width = measure.width(&tail, second.font, second.size);
    second.text = tail;
    (first, second)
}

/// True if the reader hyphenates a book in `language`: English, the language of the
/// patterns that the app has ("eng", "en", "en-GB").
pub fn hyphenates(language: Option<&str>) -> bool {
    language.is_some_and(|l| {
        let l = l.to_ascii_lowercase();
        l == "en" || l == "eng" || l.starts_with("en-") || l.starts_with("en_")
    })
}

/// The English hyphenation patterns (Knuth and Liang, TeX `hyph-en-us`).
fn english() -> &'static hyphenation::Standard {
    use hyphenation::Load;
    static PATTERNS: std::sync::OnceLock<hyphenation::Standard> = std::sync::OnceLock::new();
    PATTERNS.get_or_init(|| {
        hyphenation::Standard::from_embedded(hyphenation::Language::EnglishUS)
            .expect("the hyphenation crate embeds valid English patterns")
    })
}

/// The places where `word` can break, as character indexes: after a hyphen inside the
/// word, before a letter (`ryn_text::line_break::breaks_after_hyphen`), in every book;
/// and between the syllables of the patterns if `hyphenate`. True if the break needs a
/// hyphen.
fn word_breaks(word: &[char], hyphenate: bool) -> Vec<(usize, bool)> {
    use hyphenation::Hyphenator;
    let mut breaks: Vec<(usize, bool)> = word
        .windows(3)
        .enumerate()
        .filter(|&(_, three)| {
            ryn_text::line_break::breaks_after_hyphen(three[0], three[1], three[2])
        })
        .map(|(i, _)| (i + 2, false))
        .collect();
    // The patterns break the letters of the word: without the punctuation around it,
    // and only a word of letters.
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
            for byte in english().hyphenate(&lower).breaks {
                breaks.push((first + lower[..byte].chars().count(), true));
            }
        }
    }
    breaks.sort_unstable();
    breaks
}

/// The number of characters of `fragment` that fit in `room`: at least `least`, and
/// fewer than all of them.
fn head_chars(fragment: &Fragment, room: f32, least: usize, measure: &dyn Measure) -> usize {
    let mut at = measure
        .char_at_x(&fragment.text, fragment.font, fragment.size, room)
        .clamp(least, fragment.chars() as usize - 1);
    // The nearest boundary can be past the room: the head must fit.
    while at > least && measure.x_for_char(&fragment.text, fragment.font, fragment.size, at) > room
    {
        at -= 1;
    }
    at
}

/// True if `word` is a plain word: letters, with apostrophes and hyphens inside, and
/// punctuation around it. An address, a path, or a token with digits is not one.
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

fn split_word(
    fragments: &[Fragment],
    at: usize,
    measure: &dyn Measure,
) -> (Vec<Fragment>, Vec<Fragment>) {
    let (mut head, mut tail) = (Vec::new(), Vec::new());
    let mut seen = 0;
    for fragment in fragments {
        let chars = fragment.chars() as usize;
        if seen + chars <= at {
            head.push(fragment.clone());
        } else if seen >= at {
            tail.push(fragment.clone());
        } else {
            let (first, second) = split_fragment(fragment, at - seen, measure);
            head.push(first);
            tail.push(second);
        }
        seen += chars;
    }
    (head, tail)
}

/// The head of a word that fits in `room` with its hyphen, the rest of the word, and
/// the hyphen, if the word can break there. `breaks` are the places of
/// [`word_breaks`], as character indexes of `fragments`.
fn hyphenate_word(
    fragments: &[Fragment],
    breaks: &[(usize, bool)],
    room: f32,
    measure: &dyn Measure,
) -> Option<(Vec<Fragment>, Vec<Fragment>, Option<Fragment>)> {
    breaks.iter().rev().copied().find_map(|(at, needs_hyphen)| {
        let (head, tail) = split_word(fragments, at, measure);
        let last = head.last()?;
        let hyphen = needs_hyphen.then(|| {
            let width = measure.width("-", last.font, last.size);
            Fragment {
                text: "-".into(),
                start: last.end(),
                width,
                link: None,
                math: None,
                ..last.clone()
            }
        });
        let width: f32 =
            head.iter().map(|f| f.width).sum::<f32>() + hyphen.as_ref().map_or(0.0, |h| h.width);
        (width <= room).then_some((head, tail, hyphen))
    })
}

struct LineBuild {
    fragments: Vec<(Fragment, usize)>,
    x: f32,
    words: usize,
    hyphen: Option<Fragment>,
}

/// Lays out the lines of a text block in a column of `width`, from y = 0. The x
/// positions start at `left`.
pub fn layout_block(
    block: &TextBlock,
    left: f32,
    width: f32,
    config: &LayoutConfig,
    measure: &dyn Measure,
) -> Vec<Line> {
    layout_lines(
        block,
        left,
        width,
        config,
        measure,
        &[],
        &Formulas::default(),
    )
}

/// The width in px by which a word can pass the end of its line: a rounding of the widths
/// of the layout, not room.
const FIT_SLACK: f32 = 0.01;

/// The line spacing of `block`: a heading that is larger than the text has closer lines
/// than the text (`HEADING_LEADING`).
fn leading(block: &TextBlock, config: &LayoutConfig) -> f32 {
    let spacing = config.line_spacing;
    if matches!(block.role, BlockRole::Heading(_)) && block.scale > 1.0 {
        (spacing * HEADING_LEADING).max(HEADING_LEADING_LEAST.min(spacing))
    } else {
        spacing
    }
}

fn layout_lines(
    block: &TextBlock,
    left: f32,
    width: f32,
    config: &LayoutConfig,
    measure: &dyn Measure,
    notes: &[u32],
    formulas: &Formulas,
) -> Vec<Line> {
    let base = config.font_size * font_scale(block.scale);
    let em = base;
    let width = width.max(0.0);
    // A display formula is centred, without the indent of its paragraph.
    let display = formulas.is_display(block);
    let align = if display {
        TextAlignment::Center
    } else {
        block.align
    };
    let text_indent = if display { 0.0 } else { block.text_indent };
    // The runs where the book turns off the hyphenation of the reader (`hyphens: none`),
    // as ranges of their characters.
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
    // At least 4 em of the column stay for the text, or the whole column if it is
    // narrower: an indent never pushes the text out of its column. A box as wide as its
    // text fits each line with its indent, so 1 em stays: the deep steps of a shaped poem
    // keep their indents.
    let room = if block.shrink.is_some() { 1.0 } else { 4.0 };
    let least = (em * room).min(width).max(0.0);
    let indent = (block.margin_left * config.font_size).min(width - least);
    let indent_left = left + indent;
    let available = width - indent;
    // A word fits its line up to a rounding of the widths: a column exactly as wide as its
    // widest word keeps the word whole.
    let fits = available + FIT_SLACK;
    let first_indent = (text_indent * em).max(-indent).min(available - least);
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
    // True if the last line that ended was ended by a break, and no word came after it.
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
            Token::Word(mut fragments) => {
                let word_width: f32 = fragments.iter().map(|f| f.width).sum();
                let hyphenate = config.hyphenate
                    && !fragments
                        .iter()
                        .any(|f| unhyphenated.iter().any(|run| run.contains(&f.start)));
                // The places where the word can break, from the whole word, found only
                // for a word that does not fit; `consumed` characters of it are placed.
                let mut breaks: Option<Vec<(usize, bool)>> = None;
                let mut consumed = 0;
                let mut breaks_of_rest =
                    |fragments: &[Fragment], consumed: usize| -> Vec<(usize, bool)> {
                        let all = breaks.get_or_insert_with(|| {
                            // A word with a formula does not break: the formula is one
                            // unit, and its punctuation stays with it.
                            if fragments.iter().any(|f| f.math.is_some()) {
                                return Vec::new();
                            }
                            let word: Vec<char> =
                                fragments.iter().flat_map(|f| f.text.chars()).collect();
                            word_breaks(&word, hyphenate)
                        });
                        all.iter()
                            .filter(|(at, _)| *at > consumed)
                            .map(|&(at, hyphen)| (at - consumed, hyphen))
                            .collect()
                    };
                if !line.fragments.is_empty() && line.x + pending_space + word_width > fits {
                    // The head of the word ends the line, if it fits: after a hyphen of
                    // the word in every book, or with a hyphen at a syllable of an
                    // English book.
                    let room = available - line.x - pending_space;
                    if let Some((head, tail, hyphen)) =
                        hyphenate_word(&fragments, &breaks_of_rest(&fragments, 0), room, measure)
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
                        fragments = tail;
                    }
                    finish(&mut line, &mut lines, true);
                } else {
                    line.x += pending_space;
                }
                pending_space = 0.0;
                // A word wider than the whole line (in a narrow table cell) breaks at
                // its syllables with a hyphen, as at the end of a line of text.
                while hyphenate && line.x + fragments.iter().map(|f| f.width).sum::<f32>() > fits {
                    let room = available - line.x;
                    let rest = breaks_of_rest(&fragments, consumed);
                    let Some((head, tail, hyphen)) =
                        hyphenate_word(&fragments, &rest, room, measure)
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
                    fragments = tail;
                    finish(&mut line, &mut lines, false);
                }
                // A word wider than the whole line is split between characters. In a
                // hyphenated book, a split between two letters of a plain word ends with
                // a hyphen. Another token (an address, a path, a number) breaks without
                // one, after "/", ".", "-", "?", or "&" where one fits.
                let word = line.words;
                let plain = hyphenate && {
                    let chars: Vec<char> = fragments.iter().flat_map(|f| f.text.chars()).collect();
                    is_plain_word(&chars)
                };
                while let Some(mut fragment) = (!fragments.is_empty()).then(|| fragments.remove(0))
                {
                    let mut split_hyphen = None;
                    let mut split = false;
                    // A formula never splits: it starts the next line if it does not fit.
                    if fragment.math.is_some()
                        && line.x + fragment.width > fits
                        && !line.fragments.is_empty()
                    {
                        finish(&mut line, &mut lines, false);
                        fragments.insert(0, fragment);
                        continue;
                    }
                    // A fragment of one character that does not fit (a "-" of an address
                    // in small capitals) goes to the next line, or the line breaks at an
                    // earlier fragment of the word: it never runs out of the column.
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
                            // The room of the hyphen is kept only for a hyphen that is
                            // drawn: between two letters.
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
                            // The break is after an earlier fragment of the word: small
                            // capitals make a fragment of each run of lower-case letters,
                            // and a "/" is a fragment of its own.
                            let moved: Vec<Fragment> =
                                line.fragments.drain(back + 1..).map(|(f, _)| f).collect();
                            if let Some((last, _)) = line.fragments.last() {
                                line.x = last.x + last.width;
                            }
                            fragments.insert(0, fragment);
                            for moved in moved.into_iter().rev() {
                                fragments.insert(0, moved);
                            }
                            finish(&mut line, &mut lines, false);
                            continue;
                        }
                        if at > 0 {
                            let (head, tail) = split_fragment(&fragment, at, measure);
                            if let Some(width) = hyphen_width {
                                split_hyphen = Some(Fragment {
                                    text: "-".into(),
                                    start: head.end(),
                                    width,
                                    link: None,
                                    math: None,
                                    ..head.clone()
                                });
                            }
                            fragment = head;
                            fragments.insert(0, tail);
                            split = true;
                        } else if !line.fragments.is_empty() {
                            finish(&mut line, &mut lines, false);
                            fragments.insert(0, fragment);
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
                    // The rest of a split fragment starts the next line.
                    if split || (!fragments.is_empty() && line.x >= available) {
                        finish(&mut line, &mut lines, false);
                    }
                }
                line.words = word + 1;
            }
        }
    }
    finish(&mut line, &mut lines, false);
    // An empty line between two breaks stays: a stanza break of `<br/><br/>`. A break at
    // the end of a block is an empty line too: `ryn-reader` drops the last `br` of a block,
    // so a break that stays is a `br` before it (`D<br/><br/>`). An empty last line that
    // no break made goes: a block without text, or words that fill their last line. A
    // block of no text with a marker (the markers of empty items of a list) keeps its line.
    let marker_alone = lines.len() == 1 && block.marker.is_some();
    let broken = after_break && lines.len() > 1;
    if !marker_alone && !broken && lines.last().is_some_and(|(l, _)| l.fragments.is_empty()) {
        lines.pop();
    }

    let (ascent, descent) = measure.metrics(regular, base);
    let leading = leading(block, config);
    let mut out = Vec::new();
    let mut y = 0.0;
    let count = lines.len();
    for (index, (build, justify)) in lines.into_iter().enumerate() {
        let biggest = build
            .fragments
            .iter()
            .filter(|(f, _)| f.shift == 0.0)
            .map(|(f, _)| f.size)
            .fold(base, f32::max);
        let mut height = biggest * leading;
        let scale = biggest / base;
        let mut baseline = (height - (ascent + descent) * scale) / 2.0 + ascent * scale;
        // A line with a tall formula grows to hold it, with a gap of 0.05 em above and
        // below the drawing. The other lines keep their height.
        let (math_ascent, math_descent) = build
            .fragments
            .iter()
            .filter_map(|(f, _)| f.math.as_ref())
            .fold((0.0f32, 0.0f32), |(a, d), m| {
                (a.max(m.ascent), d.max(m.descent))
            });
        let gap = 0.05 * em;
        if math_ascent > 0.0 && math_ascent + gap > baseline {
            let grow = math_ascent + gap - baseline;
            baseline += grow;
            height += grow;
        }
        if math_descent > 0.0 && math_descent + gap > height - baseline {
            height = baseline + math_descent + gap;
        }
        let used = build.x;
        let extra = (available - used).max(0.0);
        let gaps = build.fragments.last().map_or(0, |(_, w)| *w);
        // The last line, and a line before a forced break, take `align_last`
        // (`text-align-last`); a justified block leaves them at the start.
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
        fragments.retain(|f| !f.text.is_empty());
        let hyphen = build.hyphen.map(|mut hyphen| {
            hyphen.x = fragments.last().map_or(hyphen.x, |f| f.x + f.width);
            hyphen
        });
        // The readings of ruby stand over their bases. A line grows to hold them, as for a
        // tall formula.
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
                // The marker goes before its list item, which can be outside the block.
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
        out.push(Line {
            top: y,
            height,
            baseline,
            fragments,
            marker,
            hyphen,
            generated,
        });
        y += height;
    }
    out
}

struct Pager {
    config: LayoutConfig,
    notes: Vec<u32>,
    /// The places of the printed notes of the chapter ([`note_places`]).
    note_places: Vec<u32>,
    /// The end of the canonical range of the last block placed, if a block had one.
    placed_end: Option<u32>,
    /// The scale of the text of the printed note that is placed: the blocks of that size
    /// after its first block belong to it.
    note: Option<f32>,
    /// The formulas of the chapter, parsed once.
    formulas: Arc<Formulas>,
    pages: Vec<Page>,
    y: f32,
    /// The space after the last block, in pixels.
    after: f32,
    /// The block that floats beside the next block (`TextBlock::float`).
    float: Option<Float>,
    /// The page and the bottom of the float beside the block that is placed: if the text
    /// of the block goes on to the next page, its page ends below the float.
    beside: Option<(usize, f32)>,
    /// The pages that the [`Paginator`] took from `pages` (`Paginator::settle`).
    settled: usize,
    /// True if the last block was a picture: a floating text block after it is its
    /// caption, under it.
    after_picture: bool,
    /// The blocks of each group of an element as wide as its text (`TextBlock::shrink`),
    /// and the width of the widest line of the group, once measured.
    shrinks: HashMap<u32, (Vec<TextBlock>, Option<f32>)>,
}

/// A block that floats at a side of the page: the next block starts at its top, beside it.
#[derive(Debug, Clone, Copy)]
struct Float {
    /// The count of pages when the float ended: the next block is beside it only on that
    /// page.
    page: usize,
    top: f32,
    bottom: f32,
    side: BlockPlace,
    /// The width that the float takes from its side, with its gap.
    room: f32,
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
            float: None,
            beside: None,
            settled: 0,
            after_picture: false,
            shrinks: shrink_groups(chapter),
        }
    }

    /// The width of the widest line of the shrink group `group`, in pixels, with its left
    /// margin and its indent ([`fit_column`]).
    fn shrink_width(&mut self, group: u32, measure: &dyn Measure) -> Option<f32> {
        let config = self.config;
        let (blocks, widest) = self.shrinks.get_mut(&group)?;
        Some(*widest.get_or_insert_with(|| cell_text_widths(blocks, &config, measure).1))
    }

    /// True if `block` is a printed note with its label: a block with a marker whose text
    /// is the first text after the place of a note, as `ryn-reader` prints an `aside` that
    /// a footnote reference points to. The `aside` can start before its text.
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

    /// Starts a new page unless the current one is empty.
    fn new_page(&mut self) {
        if !self.page().is_empty() {
            self.close_page();
            self.pages.push(Page::default());
        }
        self.y = 0.0;
        self.after = 0.0;
    }

    /// The number of the page in progress in the chapter, from 1: it stays when the
    /// [`Paginator`] takes the finished pages.
    fn page_number(&self) -> usize {
        self.settled + self.pages.len()
    }

    /// Ends a float: the next content starts below it.
    fn clear_float(&mut self) {
        if let Some(float) = self.float.take()
            && float.page == self.page_number()
        {
            self.y = self.y.max(float.bottom);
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

    /// Moves down by the larger of the space after the last block and `before`.
    fn space(&mut self, before: f32) {
        if !self.page().is_empty() {
            self.y += self.after.max(before);
        }
        self.after = 0.0;
    }

    /// Makes room for `height`: a new page if it does not fit on this one.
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
            self.page().lines.push(line);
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
    finish(pager.pages)
}

/// What a [`Paginator`] lays out before it stops.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Need {
    /// At least this many finished pages.
    Pages(usize),
    /// The page that holds this canonical-text offset, finished.
    Offset(u32),
    All,
}

/// Lays out a chapter a part at a time: the reader shows the first pages of a long
/// chapter at once and lays out the rest later, a slice at a time.
pub struct Paginator {
    chapter: std::sync::Arc<RenderChapter>,
    next: usize,
    pager: Pager,
    /// The pages that no later block can change, with their offsets. A layout shares
    /// them: a long chapter that grows a page at a time copies no page.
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

    /// Finishes the pages that no later block can change: all but the page in progress.
    /// A last empty page goes.
    fn settle(&mut self) {
        let complete = self.is_complete();
        if complete {
            self.pager.close_page();
        }
        let count = self.pager.pages.len() - usize::from(!complete);
        self.pager.settled += count;
        for page in self.pager.pages.drain(..count) {
            if !(complete && page.is_empty() && !self.done.is_empty()) {
                self.done
                    .push(Arc::new(with_offsets(page, &mut self.last_end)));
            }
        }
    }

    pub fn has(&self, need: Need) -> bool {
        self.is_complete() || pages_have(&self.done, need)
    }

    /// Lays out blocks until the layout has `need`, the chapter ends, or `deadline`
    /// passes. It lays out one block at least.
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

    /// The finished pages so far: the whole chapter once it is complete.
    pub fn layout(&self) -> ChapterLayout {
        ChapterLayout {
            pages: self.done.clone(),
            complete: self.is_complete(),
        }
    }
}

/// The head of a group of printed notes, at the rule that `ryn-reader` puts before it
/// (`ReaderFootnoteEnd.dc.html`): a short rule at the left of the column, and the heading
/// "Notes", which is no text of the book: a line with no fragment, whose marker draws the
/// heading. The rule, the heading, and the first line of the note keep together on a page.
/// The heading (`reader-notes-heading`) has no canonical offset and no run for a screen
/// reader, and it keeps the regular weight of the text face. The rule has the colour `line`
/// of each rule of the page ([`Page::rules`]). A rule of the book (`hr`) elsewhere stays in
/// the middle of the column.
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
        generated: Vec::new(),
    });
    pager.y += height;
    pager.after = NOTES_HEADING_SPACE_AFTER * unit;
}

/// Makes the marker of the first line of a printed note its label
/// (`ReaderFootnoteEnd.dc.html`, `.fnote .lb`): 12 px of the board in a text of 19 px, at
/// the left of the room that `ryn-reader` keeps for it.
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
    pager.notes = notes;
    if let Some(range) = super::structure::render_range(block) {
        pager.placed_end = Some(range.end);
    }
}

/// The column of a text block inside a column from `left`, `width` wide: without its right
/// margin, and as wide as the width of the style of the book (`TextBlock::width`), in its
/// place (`TextBlock::place`). The left margin stays in the block (`layout_lines`). At
/// least 4 em stay for the text, or the whole column if it is narrower. A floating block
/// (the number of a note, a label in a margin) keeps at least 1 em: it is narrow on purpose.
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

/// The x and the width of the column of a block of a shrink group (`TextBlock::shrink`) in
/// a column at `left`, `width` wide: as [`block_column`], but as wide as `widest`, the
/// widest line of the group with its left margin, and 1 px for the rounding of the
/// measures. The `width` of the block is the most width. The blocks of one group get one
/// column, whatever their left margins: a line of a poem with a larger indent stays in the
/// box of the poem.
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
    // The indents of the blocks are in the box: its most width is of the element.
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

/// The blocks of each shrink group of `chapter` (`TextBlock::shrink`), without their right
/// margins: the right margin is outside the column.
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

/// The size of a picture in a column `width` wide, and its x: the size of its file, or the
/// size that the style of the book gives (`ImageBlock::css_width`, `css_height`,
/// `max_width`), in the column and in `max_height`. A picture keeps its proportions if the
/// book gives one size or none. It goes to the centre, or to the side of its `float`.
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
            // A floating text block after a picture is its caption: it goes under the
            // picture, at its side, and the next block goes under both.
            let floats = text.float.filter(|_| !after_picture);
            let (mut left, mut width) = match text
                .shrink
                .and_then(|group| pager.shrink_width(group, measure))
            {
                Some(widest) => fit_column(text, 0.0, config.width, em, widest),
                None => block_column(text, 0.0, config.width, em),
            };
            // The block after a float starts beside it: the float takes its room where it
            // reaches into the block.
            let beside = pager.float.take().filter(|f| f.page == pager.page_number());
            if let Some(float) = beside {
                let least = (em * 4.0).min(width);
                match float.side {
                    BlockPlace::End => {
                        let reach = (left + width) - (config.width - float.room);
                        width = (width - reach.max(0.0)).max(least);
                    }
                    _ => {
                        let indent = left + (text.margin_left * config.font_size).max(0.0);
                        let reach = (float.room - indent).max(0.0).min(width - least);
                        left += reach;
                        width -= reach;
                    }
                }
            }
            if text.float.is_some() {
                if text.width.is_none() {
                    // A float without a width is as wide as its text, at most half the page.
                    let (_, widest) = cell_text_widths(std::slice::from_ref(text), config, measure);
                    width = width.min(widest.max(em)).min(config.width / 2.0);
                }
                // A float goes to its side.
                left = match text.float {
                    Some(BlockPlace::End) => config.width - width,
                    _ => 0.0,
                };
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
            let mut lines = layout_lines(text, left, width, &line_config, measure, notes, formulas);
            let blank = |pager: &mut Pager| {
                // The empty lines of the `br` elements before the block, at most a page.
                if text.lines_before > 0 && !pager.page().is_empty() {
                    pager.y +=
                        (text.lines_before as f32 * config.line_spacing * em).min(config.height);
                }
            };
            if lines.is_empty() {
                // A block of no text holds the empty lines of the `br` elements before a
                // picture, a rule, or a table (`<p><br/><br/></p>`): they are space above it.
                blank(pager);
                return;
            }
            if prints_note {
                label_note(&mut lines[0], text, config);
            }
            // A display formula has half a line above and below it.
            let half_line = if formulas.is_display(text) {
                config.line_spacing * em / 2.0
            } else {
                0.0
            };
            // The line at the side of a border joins the line of the block before it.
            let joined = (pager.pages.len(), pager.y);
            pager.space((text.space_before * em).max(half_line));
            blank(pager);
            // A box at the top of a page keeps the space inside its top line, and the line
            // stays on the page (`draw_border`), also if its first line goes to a new page.
            if text.border.top {
                let inset = (text.border.pad_top * em).max(em * 0.25);
                if let Some(line) = lines.first() {
                    pager.room(inset + line.height);
                }
                if pager.page().is_empty() {
                    pager.y += inset;
                }
            }
            if let Some(float) = beside {
                pager.y = float.top;
            }
            let first = (pager.pages.len(), pager.page().lines.len());
            let top = pager.y;
            pager.beside = beside.map(|float| (float.page, float.bottom));
            pager.lines(lines, 0.0);
            pager.beside = None;
            pager.after = (text.space_after * em).max(half_line);
            if let Some(float) = beside
                && float.page == pager.page_number()
            {
                pager.y = pager.y.max(float.bottom);
            }
            if let Some(side) = floats {
                // The next block starts at the top of the float, on its page.
                let top = if pager.pages.len() == first.0 {
                    top
                } else {
                    0.0
                };
                // The line at the bottom of a box is below its last line (`draw_border`).
                let line_below = if text.border.bottom {
                    (text.border.pad_bottom * em).max(em * 0.25) + 1.0
                } else {
                    0.0
                };
                pager.float = Some(Float {
                    page: pager.page_number(),
                    top,
                    bottom: pager.y + line_below,
                    side,
                    room: match side {
                        BlockPlace::End => config.width - left + em * 0.5,
                        _ => left + width + em * 0.5,
                    },
                });
                pager.y = top;
                pager.after = 0.0;
            }
            if !text.border.is_none() {
                let indent = (text.margin_left * config.font_size).max(0.0);
                // The left line is at the edge of the box of the border, if the block has a
                // margin or a padding inside it; else 0.5 em left of the text. A box without
                // lines at its sides has its top and bottom lines as wide as the box.
                let edge = text.border.left_at.map_or(f32::MAX, |at| at.max(0.0) * em);
                let room = if text.border.left || text.border.right {
                    em * 0.5
                } else {
                    0.0
                };
                // The right line is at the right edge of the box, else 0.5 em right of
                // the text.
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
            // The picture is between its margins: at least 4 em stay for it.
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
            });
            pager.y += height;
            pager.after = em * 0.6;
        }
        RenderBlock::Rule { offset, .. } if pager.note_places.binary_search(offset).is_ok() => {
            place_notes_head(pager, measure, config);
        }
        RenderBlock::Rule { width, space, .. } => {
            // The space of the book (`margin` of an `hr`), else 0.8 em on each side.
            let [above, below] = space.map_or([0.8, 0.8], |s| s.map(|e| e.clamp(0.0, 10.0)));
            pager.space(em * above);
            pager.room(1.0);
            let y = pager.y;
            // The rule of the reader is 40 % of the column, in its centre; a book can give
            // another width.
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
            // A table of the style of a book takes the padding of the book (in the margins
            // of its blocks) and the small padding of a browser; a table without a style of
            // the book keeps the padding of the reader.
            // A padding of the book replaces the small padding of a browser.
            let pad = if style.is_default() {
                em * 0.4
            } else if style.padded {
                0.0
            } else {
                em * 0.1
            };
            let grid = table_grid(rows, style, config, measure, pad);
            // A table without a style of the book, or of a style that gives no sides, draws a
            // line above and below each row.
            let row_rules = match style.rules {
                None => true,
                Some(rules) => rules && style.edges.is_empty() && style.frame == 0,
            };
            // The space of the book around the table, else the space of the reader.
            let [above, below] = style
                .space
                .map_or([0.6, 0.6], |space| space.map(|s| s.clamp(0.0, 16.0)));
            // The sides of a box of a border around the table join the lines of the
            // block before it (`draw_border`).
            let joined = (pager.pages.len(), pager.y);
            pager.space(em * above);
            if style.border.top {
                let inset = (style.border.pad_top * em).max(em * 0.25);
                if pager.page().is_empty() {
                    pager.y += inset;
                }
            }
            let first = (pager.pages.len(), pager.page().lines.len());
            // A cell of a table of the style of a book keeps the space before its first
            // block and after its last (the padding of the cell), as in a browser.
            let edges = !style.is_default();
            // The lines of each cell and the end of its text.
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
                            // The space between two blocks of a cell is the larger of the
                            // space after the first and the space before the second.
                            let mut after: Option<f32> = None;
                            for block in blocks {
                                let space = match after {
                                    Some(after) => after.max(block.space_before),
                                    None if edges => block.space_before,
                                    None => 0.0,
                                };
                                y += (space * em).clamp(0.0, em * 10.0);
                                after = Some(block.space_after);
                                let (left, width) =
                                    block_column(block, x + pad, (width - 2.0 * pad).max(0.0), em);
                                for mut line in layout_lines(
                                    block, left, width, config, measure, notes, formulas,
                                ) {
                                    line.top += y;
                                    lines.push(line);
                                }
                                y = lines.last().map_or(y, |l| l.top + l.height);
                            }
                            let below = after.filter(|_| edges).unwrap_or(0.0);
                            (lines, y + (below * em).clamp(0.0, em * 10.0))
                        })
                        .collect()
                })
                .collect();
            // The count of rows of a cell (`rowspan`), inside the table.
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
                // A band: a row, and the rows that its cells of more rows join to it.
                let mut end = r + 1;
                let mut k = r;
                while k < end {
                    for c in 0..rows[k].len() {
                        end = end.max(k + down(k, c));
                    }
                    k += 1;
                }
                // The height of each row is the height of its cells of one row; a cell of
                // more rows that is taller than its rows makes the last of them taller.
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
                let mut boxes = Vec::new();
                for k in r..end {
                    for (c, (cell_lines, cell_end)) in
                        std::mem::take(&mut cells[k]).into_iter().enumerate()
                    {
                        let rows_of = (k - r)..(k - r + down(k, c));
                        let span: f32 = heights[rows_of].iter().sum();
                        // A cell of `vertical-align: middle` is centred in its rows.
                        let middle = style.middles.get(k).and_then(|m| m.get(c)) == Some(&true);
                        let shift = tops[k - r]
                            + if middle {
                                ((span - 2.0 * pad - cell_end) / 2.0).max(0.0)
                            } else {
                                0.0
                            };
                        lines.extend(cell_lines.into_iter().map(|mut line| {
                            line.top += shift;
                            line
                        }));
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
                // The sides of the table: its top above the first row, its bottom below
                // the last.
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
                // A band that fits on a page starts on a new page if it does not fit on
                // this one. A taller band starts here and continues on the next pages.
                if height <= config.height {
                    pager.room(height);
                }
                place_row(
                    pager,
                    lines,
                    height,
                    pad,
                    row_rules.then_some((grid.left, grid.width())),
                    &boxes,
                );
                r = end;
            }
            if !style.border.is_none() {
                // The left line is at the edge of the box, else 0.5 em left of the table;
                // the right line 0.5 em right of it.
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

/// Draws the lines of the border of a text block (`TextBlock::border`) on each page of its
/// lines: from x `sides.0` to `sides.1`, a little above its first line and below its last.
/// `first` is the page (a count of the pages) and the index of the first line of the block;
/// the line at a side starts at `joined` (the end of the block before) if the block has
/// no top line and starts on that page, so that the sides of the blocks of one border join.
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
        // The lines of a table are by cell, not from the top down: the highest top and
        // the lowest bottom.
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
        // The first page that holds a line of the block: the first line can go to the
        // next page.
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
        // A line above the top of the page starts at its top.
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

/// The most columns of a table that the layout takes: a cell after them is in the last
/// column. The cells of a hostile book can ask for many more.
const MAX_COLUMNS: usize = 1000;

/// The columns of a table: the left edge of the table, the width of each column, and the
/// first column and the count of columns of each cell.
#[derive(Debug, Clone, PartialEq)]
pub struct TableGrid {
    pub left: f32,
    pub widths: Vec<f32>,
    /// For each cell of the rows: its first column and its count of columns.
    pub cells: Vec<Vec<(usize, usize)>>,
}

impl TableGrid {
    pub fn width(&self) -> f32 {
        self.widths.iter().sum()
    }

    /// The x and the width of cell `c` of row `r`.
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

/// The narrowest and the widest width of the text of the blocks of a cell, without its
/// padding: its widest word, and its widest line without a break.
fn cell_text_widths(
    blocks: &[TextBlock],
    config: &LayoutConfig,
    measure: &dyn Measure,
) -> (f32, f32) {
    let mut narrowest = 0.0f32;
    let mut widest = 0.0f32;
    for block in blocks {
        let base = config.font_size * font_scale(block.scale);
        let right = block.margin_right.max(0.0) * config.font_size;
        let left = block.margin_left.max(0.0) * config.font_size;
        // The first line starts at its indent, which can hang left of the margin.
        let first = (left + block.text_indent * base).max(0.0);
        let mut indent = first + right;
        let least_indent = left.min(first) + right;
        let mut line = 0.0f32;
        // The width of the open part of a word: a word goes on in the next run if no
        // space is between them (`<abbr>Mrs.</abbr>&#160;Elvsted`).
        let mut part = 0.0f32;
        for inline in &block.inlines {
            let Inline::Text(run) = inline else {
                widest = widest.max(indent + line);
                indent = left + right;
                line = 0.0;
                part = 0.0;
                continue;
            };
            let font = FragmentFont::of(&run.style);
            let size = base * font_scale(run.style.scale);
            let space = measure.width(" ", font, size);
            // The text that the style of the book shows before and after the run (the em
            // spaces of a left margin of a `span`) is on the line of the run: a part of the
            // width of its first and its last word.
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
                    line += space;
                    part = 0.0;
                }
                // A word can break after its hyphens, as in a browser, and between two
                // characters of Japanese or Chinese (`ryn_text::line_break`).
                for hyphened in word.split_inclusive(['-', '\u{2010}']) {
                    let mut start = 0;
                    let points = ryn_text::line_break::break_points(hyphened);
                    for end in points.into_iter().chain([hyphened.len()]) {
                        let piece = &hyphened[start..end];
                        let width = shown_width(piece, &run.style, font, size, measure);
                        part += width;
                        narrowest = narrowest.max(least_indent + part);
                        line += width;
                        if end < hyphened.len() || piece.ends_with(['-', '\u{2010}']) {
                            part = 0.0;
                        }
                        start = end;
                    }
                }
            }
        }
        widest = widest.max(indent + line);
    }
    (narrowest, widest.max(narrowest))
}

/// The width of `word` of a run as the reader shows it: in the case of its
/// `text-transform` and in its small capitals.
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

/// The first column and the count of columns of each cell of `rows`, inside `MAX_COLUMNS`.
/// A cell skips the columns that a cell of more rows above holds (`rowspan`).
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

/// The columns of a table in the column of the page, as a browser lays out a table of an
/// automatic layout: a column of a width of the book takes it; the other columns share
/// the rest by the widths of their text, each at least as wide as its widest word if the
/// room allows. A table without a width is as wide as its text, at most the column of
/// the page; it goes to its place (`TableStyle::place`).
pub fn table_grid(
    rows: &[Vec<Vec<TextBlock>>],
    style: &TableStyle,
    config: &LayoutConfig,
    measure: &dyn Measure,
    pad: f32,
) -> TableGrid {
    let em = config.font_size;
    // The margins of the table: at least 4 em stay for it.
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
    // A table without a style of the book: equal columns over the whole page.
    if *style == TableStyle::default() {
        return TableGrid {
            left: 0.0,
            widths: vec![page / columns as f32; columns],
            cells,
        };
    }
    let table = style.width.map(|w| w.resolve(em, page).clamp(1.0, page));
    let room = table.unwrap_or(page);
    let mut narrowest = vec![0.0f32; columns];
    let mut widest = vec![0.0f32; columns];
    for (r, row) in rows.iter().enumerate() {
        for (c, blocks) in row.iter().enumerate() {
            let (first, count) = cells[r][c];
            if count != 1 {
                continue;
            }
            let (least, most) = cell_text_widths(blocks, config, measure);
            narrowest[first] = narrowest[first].max(least + 2.0 * pad);
            widest[first] = widest[first].max(most + 2.0 * pad);
        }
    }
    // A column of a width of the book is at least as wide as its widest word.
    let fixed: Vec<Option<f32>> = (0..columns)
        .map(|c| {
            style
                .widths
                .get(c)
                .copied()
                .flatten()
                .map(|w| w.resolve(em, room).max(narrowest[c]).clamp(0.0, room))
        })
        .collect();
    let fixed_sum: f32 = fixed.iter().flatten().sum();
    // The columns of a width of the book take at most the room of the table.
    let fixed_scale = if fixed_sum > room {
        room / fixed_sum
    } else {
        1.0
    };
    let left_over = (room - fixed_sum * fixed_scale).max(0.0);
    let auto: Vec<usize> = (0..columns).filter(|c| fixed[*c].is_none()).collect();
    let least: f32 = auto.iter().map(|c| narrowest[*c]).sum();
    let most: f32 = auto.iter().map(|c| widest[*c]).sum();
    let mut widths: Vec<f32> = fixed
        .iter()
        .map(|w| w.map_or(0.0, |w| w * fixed_scale))
        .collect();
    for &c in &auto {
        widths[c] = if most <= left_over {
            // The text fits on one line: the column is as wide as it, and a table of a
            // width shares the rest by the widths of the text.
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
    // A table of a width of the book, all of whose columns have a width, fills it.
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

/// A cell of a band of table rows whose sides have a line (`TableStyle::edges`), or the
/// sides of the table: its x, its width, its top and its bottom from the top of the band,
/// and its sides.
#[derive(Debug, Clone, Copy)]
struct CellBox {
    x: f32,
    width: f32,
    top: f32,
    bottom: f32,
    sides: u8,
}

/// Draws the sides of `boxes` on the part of a band of rows that is on this page, from y
/// `part.0` to `part.1`. The part starts at `from` of the band, and the parts before it
/// drew the band up to `drawn`. Returns the end of the band that this part draws.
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

/// Places one band of table rows: its `lines` with tops from the top of the band's
/// content, between a rule above and a rule below if the table draws the lines of the
/// reader, and the sides of its `boxes`. A band taller than the room on the page continues
/// on the next pages, cut between lines: each part has its own rules.
fn place_row(
    pager: &mut Pager,
    mut lines: Vec<Line>,
    height: f32,
    pad: f32,
    rules: Option<(f32, f32)>,
    boxes: &[CellBox],
) {
    let limit = pager.config.height + 0.5;
    // The rules of the row, from `x`, `width` wide: none if the book draws no lines.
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
    // The top of the row content that the part on this page starts at, and the end of
    // the row content that the parts before drew.
    let mut from = 0.0;
    let mut drawn = f32::NEG_INFINITY;
    loop {
        let top = pager.y;
        let fits = |l: &Line| top + pad + (l.top - from) + l.height <= limit;
        // The part ends at the first line, in any cell, that does not fit.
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
            // A line taller than a whole page: it goes on its own page.
            cut = lines
                .iter()
                .map(|l| l.top)
                .filter(|t| *t > from)
                .fold(f32::INFINITY, f32::min);
        }
        let (mut here, mut rest): (Vec<Line>, Vec<Line>) =
            lines.into_iter().partition(|l| l.top < cut);
        if here.is_empty() {
            // No line is before the cut: a top that is not a finite number. The rest of
            // the row goes on this page, so that each turn places a line and the row
            // ends.
            here = std::mem::take(&mut rest);
        }
        rule(pager, top);
        let mut bottom = 0.0f32;
        for mut line in here {
            bottom = bottom.max(line.top - from + line.height);
            line.top = top + pad + line.top - from;
            pager.page().lines.push(line);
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

/// `page` with the offsets of the text it holds. It starts where its first text or image is, or
/// where the last page of text ended (`last_end`). A page of pictures without text after a page of
/// text starts where that page ended: a picture has the offset of the text after it
/// (`ImageBlock::offset`), so the next page would start at the same offset, and the place of the
/// picture page would show the page after it. Only a page of text moves `last_end` (and a page
/// before the first page of text): after a run of picture pages, the text page keeps its own start.
/// So the stored place of a picture page, and "Go to Page…" of its number, show the picture.
fn with_offsets(mut page: Page, last_end: &mut u32) -> Page {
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
        .map(Fragment::end)
        .chain(page.images.iter().map(|i| i.offset));
    page.start = match starts.min() {
        // `last_end` is 0 before the first page of text.
        Some(first) if !text && *last_end > 0 => first.min(*last_end),
        Some(first) => first,
        None => *last_end,
    };
    page.end = ends.max().unwrap_or(page.start).max(page.start);
    if text || *last_end == 0 {
        *last_end = page.end;
    }
    page
}

/// The layout of a whole chapter: a last empty page goes, and each page knows the text it
/// holds.
fn finish(mut pages: Vec<Page>) -> ChapterLayout {
    if pages.len() > 1 && pages.last().is_some_and(Page::is_empty) {
        pages.pop();
    }
    let mut last_end = 0;
    let pages = pages
        .into_iter()
        .map(|page| Arc::new(with_offsets(page, &mut last_end)))
        .collect();
    ChapterLayout {
        pages,
        complete: true,
    }
}

/// The rectangles that cover the canonical-text `range` on a page, one for each line.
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
        // A range that starts or ends inside a formula covers the whole formula.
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

/// Where the note mark of a highlight with a note goes on a page: in the room that the
/// layout keeps after the highlight's last character ([`NOTE_MARK_ROOM`]), 2 px after
/// it, raised into the upper part of the letters as a superscript. `None` if the
/// highlight does not end on the page.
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

/// The rectangles that cover the letters of the canonical-text `range` on a page, one
/// for each line: from the ascent to the descent of the text, as a `mark` element's
/// background covers it.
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

/// The canonical-text offset of the character under a point on a page, if the point is
/// on a word. Between words and beside the text there is none.
pub fn char_at(page: &Page, x: f32, y: f32, measure: &dyn Measure) -> Option<u32> {
    // The cells of a table row share their lines' y range: the x decides the cell.
    let f = page
        .lines
        .iter()
        .filter(|l| y >= l.top && y < l.top + l.height)
        .flat_map(|l| &l.fragments)
        .find(|f| x >= f.x && x < f.x + f.width)?;
    // A formula is one unit: a point on it is on its first character.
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

/// The canonical-text offset of the character boundary nearest to a point on a page, if
/// the point is on a line of text.
pub fn offset_at(page: &Page, x: f32, y: f32, measure: &dyn Measure) -> Option<u32> {
    // Of the lines at y (the cells of a table row share it), the one nearest to x.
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
    let index = fragment.index_at(x - fragment.x, measure);
    Some(fragment.start + (index as u32).min(fragment.chars()))
}

/// The canonical-text offset at `x` on the line of a page nearest to `y`, or `None` if
/// the page has no text.
pub fn offset_near(page: &Page, x: f32, y: f32, measure: &dyn Measure) -> Option<u32> {
    let gap = |l: &Line| (l.top - y).max(y - l.top - l.height).max(0.0);
    let line = page
        .lines
        .iter()
        .filter(|l| !l.fragments.is_empty())
        .min_by(|a, b| gap(a).total_cmp(&gap(b)))?;
    offset_at(page, x, line.top + line.height / 2.0, measure)
}

/// Widens a canonical range to whole words: from the start of the word that holds its
/// first character to the end of the word that holds its last character. A word is a
/// run of fragments that touch, with no space between them.
pub fn word_range(pages: &[&Page], range: Range<u32>) -> Range<u32> {
    let mut fragments: Vec<&Fragment> = pages
        .iter()
        .flat_map(|p| &p.lines)
        .flat_map(|l| &l.fragments)
        .collect();
    fragments.sort_by_key(|f| f.start);
    let holding = |offset: u32| {
        fragments
            .iter()
            .position(|f| f.start <= offset && offset < f.end())
    };
    let mut start = range.start;
    if let Some(mut i) = holding(range.start) {
        while i > 0 && fragments[i - 1].end() == fragments[i].start {
            i -= 1;
        }
        start = fragments[i].start;
    }
    let mut end = range.end;
    if range.end > range.start
        && let Some(mut i) = holding(range.end - 1)
    {
        while i + 1 < fragments.len() && fragments[i + 1].start == fragments[i].end() {
            i += 1;
        }
        end = fragments[i].end();
    }
    start..end.max(start)
}

/// `range` without the characters at its ends that are neither letters nor digits: the
/// comma after a word, the quotes around it. A range without a letter or a digit on the
/// pages stays as it is.
pub fn without_end_marks(pages: &[&Page], range: Range<u32>) -> Range<u32> {
    let mut chars: Vec<(u32, char)> = pages
        .iter()
        .flat_map(|p| &p.lines)
        .flat_map(|l| &l.fragments)
        .flat_map(|f| (f.start..=u32::MAX).zip(f.text.chars()))
        .filter(|(at, _)| range.contains(at))
        .collect();
    chars.sort_by_key(|(at, _)| *at);
    let first = chars.iter().find(|(_, c)| c.is_alphanumeric());
    let last = chars.iter().rev().find(|(_, c)| c.is_alphanumeric());
    match (first, last) {
        (Some((start, _)), Some((end, _))) => *start..end + 1,
        _ => range,
    }
}

pub fn link_at(page: &Page, x: f32, y: f32) -> Option<&LinkTarget> {
    page.lines
        .iter()
        .filter(|l| y >= l.top && y < l.top + l.height)
        .flat_map(|l| &l.fragments)
        .find(|f| x >= f.x && x < f.x + f.width)
        .and_then(|f| f.link.as_deref())
}

/// The link fragment under a point on a page: its text ("1", "*"), and its box in the
/// line. The footnote popover names the note after it and points at it.
pub fn link_reference_at(page: &Page, x: f32, y: f32) -> Option<(String, Rect)> {
    page.lines
        .iter()
        .filter(|l| y >= l.top && y < l.top + l.height)
        .find_map(|l| {
            let f = l
                .fragments
                .iter()
                .find(|f| x >= f.x && x < f.x + f.width && f.link.is_some())?;
            Some((
                f.text.trim().to_owned(),
                Rect {
                    x: f.x,
                    y: l.top,
                    width: f.width,
                    height: l.height,
                },
            ))
        })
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
