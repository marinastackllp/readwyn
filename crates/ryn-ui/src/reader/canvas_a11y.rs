//! What the canvas of a page gives a screen reader (`docs/ui/accessibility.md`, "Screen
//! readers", "The structure of a page", and "Continuous reading"): the lines as text runs
//! in the structure of the page, and the links. The canvas of the first page of the
//! spread gives the document of the whole chapter: the pages that show at their place,
//! and the other pages outside the window, so that the screen reader reads on past the
//! page and the reader turns to the page that it reads.
//!
//! The page of the reader is a document. Each line is a text run with the place of each
//! character, so the screen reader reads the page by line, word, and character. While the
//! reader has the focus, the screen reader is on the first page of the spread
//! (`Window::a11y_begin_focused`).
//!
//! The lines stay text runs of the document "Page", so reading by line, word, and
//! character, Say All, the caret, and the selection work in the structure too. The nodes of
//! the structure (`ryn_view::reader::structure`) hold the lines: `part_a11y` gives the node
//! of each part, and `PageGift::give` gives the node of an image. The canvas builds the
//! structure only while a screen reader reads the window (`Window::a11y_collecting`).
//! Without one, the paint builds nothing more.

use std::hash::{Hash, Hasher};
use std::rc::Rc;
use std::sync::Arc;

use gpui::{App, Bounds, Pixels, Point, ShapedLine, SharedString, Window, point, px, size};

use ryn_api::math::Part as MathPart;
use ryn_view::reader::continuous::{document_key, page_key, run_key, run_place};
use ryn_view::reader::layout::{ChapterLayout, Fragment, Line, Page, Rect};
use ryn_view::reader::links::{PageLink, page_links};
use ryn_view::reader::structure::{
    PagePart, PartRole, SpokenFormula, page_language, page_parts, spoken_formulas,
};

use ryn_text::text;

use super::canvas::{CanvasLink, PageCanvas, PageStructure};

/// What the canvas of a page gives a screen reader.
#[derive(Clone, Default)]
pub enum PageA11y {
    /// Its own page, as a document "Page".
    #[default]
    Own,
    /// Nothing: the document of the chapter that another canvas gives holds the page.
    Elsewhere,
    /// The document of the whole chapter.
    Chapter(ChapterText),
}

/// What the reader does when the screen reader reaches an offset of a chapter: the chapter,
/// the offset, and true if the screen reader put its caret there (`A11yReach::caret`).
pub type OnReach = Rc<dyn Fn(u32, u32, bool, &mut Window, &mut App)>;

/// What the canvas of the first page of the spread needs for the document of its chapter.
#[derive(Clone)]
pub struct ChapterText {
    pub chapter: u32,
    pub layout: Arc<ChapterLayout>,
    /// The index of the page of this canvas in `layout`.
    pub own: usize,
    /// The place of the text column of each page of `layout` from the origin of this
    /// canvas: a page that shows at its place, the others outside the window.
    pub places: Vec<(f32, f32)>,
    /// The other pages of the chapter that show, by index, with their links.
    pub shown: Vec<(usize, Vec<CanvasLink>)>,
    /// The place of the caret: a canonical-text offset of the chapter. `None`: the start of
    /// the first line of this page.
    pub caret: Option<u32>,
    /// What the reader does when the screen reader reaches an offset of the chapter.
    pub on_reach: OnReach,
}

/// One character of a line for a screen reader: its x from the left of the line, its
/// width, and its canonical-text offset (`None` for a space of a gap or the hyphen).
#[derive(Clone, Copy)]
struct LineChar {
    c: char,
    x: f32,
    width: f32,
    offset: Option<u32>,
}

/// The x of byte `index` of `fragment` from the left of the fragment: from its shape, else
/// spread evenly over its width (a line that is not painted: the screen reader needs no
/// exact boxes outside the window).
fn x_in(fragment: &Fragment, shape: Option<&ShapedLine>, index: usize) -> f32 {
    match shape {
        Some(line) => f32::from(line.x_for_index(index)),
        None => {
            let chars = fragment.text.chars().count().max(1) as f32;
            let before = fragment.text[..index.min(fragment.text.len())]
                .chars()
                .count() as f32;
            fragment.width * before / chars
        }
    }
}

/// The text run of one line, or of a piece of a line, for a screen reader: the text of its
/// fragments, with a space where the line has a gap between two fragments, and the x of
/// each character from the left of the run. Also gives the left and the width of the run,
/// and the canonical offset of each character. The first `canonical` fragments are text
/// of the book; the rest (the hyphen) are not. The characters in `selection` (canonical
/// offsets) are the selected characters of the run. The characters of a formula of
/// `formulas` give the words of the formula in their place. A run that ends its line
/// (`line_end`) ends with a space or a hyphen.
fn text_run(
    shaped: &[(&Fragment, Option<ShapedLine>)],
    canonical: usize,
    selection: Option<&std::ops::Range<u32>>,
    formulas: &[SpokenFormula],
    line_end: bool,
) -> Option<(gpui::A11yTextRun, f32, f32, Vec<Option<u32>>)> {
    let left = shaped.first()?.0.x;
    let mut chars: Vec<LineChar> = Vec::new();
    let mut end = left;
    for (n, (fragment, line)) in shaped.iter().enumerate() {
        let last = chars.last().map(|c| c.c);
        if last.is_some_and(|c| !c.is_whitespace())
            && fragment.x > end + 0.5
            && !fragment.text.starts_with(char::is_whitespace)
        {
            chars.push(LineChar {
                c: ' ',
                x: end - left,
                width: fragment.x - end,
                offset: None,
            });
        }
        for (c, (i, ch)) in fragment.text.char_indices().enumerate() {
            let x0 = x_in(fragment, line.as_ref(), i);
            let x1 = x_in(fragment, line.as_ref(), i + ch.len_utf8());
            chars.push(LineChar {
                c: ch,
                x: fragment.x - left + x0,
                width: (x1 - x0).max(0.0),
                offset: (n < canonical).then_some(fragment.start + c as u32),
            });
        }
        end = end.max(fragment.x + fragment.width);
    }
    let chars = with_formula_words(chars, formulas);
    let mut text = String::new();
    let mut positions = Vec::new();
    let mut widths = Vec::new();
    let mut offsets = Vec::new();
    let mut selected: Option<std::ops::Range<usize>> = None;
    for (at, c) in chars.iter().enumerate() {
        if c.offset
            .is_some_and(|offset| selection.is_some_and(|s| s.contains(&offset)))
        {
            selected = Some(selected.map_or(at..at + 1, |s| s.start..at + 1));
        }
        text.push(c.c);
        positions.push(c.x);
        widths.push(c.width);
        offsets.push(c.offset);
    }
    if text.trim().is_empty() {
        return None;
    }
    // The text of the page joins the runs of its lines: a line that does not end in a
    // space or a hyphen gets a space of no width, so that its last word and the first
    // word of the next line stay two words.
    if line_end && !text.ends_with(char::is_whitespace) && !text.ends_with('-') {
        text.push(' ');
        positions.push(end - left);
        widths.push(0.0);
        offsets.push(None);
    }
    Some((
        gpui::A11yTextRun {
            text,
            positions,
            widths,
            selected,
            next_on_line: false,
            key: None,
        },
        left,
        end - left,
        offsets,
    ))
}

/// `chars` with the characters of each formula of `formulas` replaced by its words. The
/// words share the box of the characters of the formula on the line, and each takes the
/// offset of the start of the formula, so that a selection of the formula selects them. So
/// reading by line, word, and character, Say All, and the read-all of VoiceOver speak the
/// words. A formula is a run of its own in its line, as a link is.
fn with_formula_words(chars: Vec<LineChar>, formulas: &[SpokenFormula]) -> Vec<LineChar> {
    if formulas.is_empty() {
        return chars;
    }
    let formula_of = |c: &LineChar| {
        c.offset
            .and_then(|offset| formulas.iter().position(|f| f.range.contains(&offset)))
    };
    let mut out = Vec::with_capacity(chars.len());
    let mut i = 0;
    while i < chars.len() {
        let Some(formula) = formula_of(&chars[i]) else {
            out.push(chars[i]);
            i += 1;
            continue;
        };
        let mut j = i;
        // The formula goes on through a space of a gap between two of its characters.
        let inside = |k: usize| {
            formula_of(&chars[k]) == Some(formula)
                || (chars[k].offset.is_none()
                    && chars.get(k + 1).and_then(formula_of) == Some(formula))
        };
        while j < chars.len() && inside(j) {
            j += 1;
        }
        let SpokenFormula { range, words, .. } = &formulas[formula];
        let x0 = chars[i].x;
        let x1 = chars[j - 1].x + chars[j - 1].width;
        let count = words.chars().count().max(1) as f32;
        let width = (x1 - x0).max(0.0) / count;
        for (k, c) in words.chars().enumerate() {
            out.push(LineChar {
                c,
                x: x0 + width * k as f32,
                width,
                offset: Some(range.start),
            });
        }
        i = j;
    }
    out
}

/// A piece of a line for a screen reader: the run of a link of the page (an index of the
/// links of its page), or of the text between the links.
pub(super) struct Piece {
    link: Option<usize>,
    /// The formula of the run: an index of the spoken formulas of the page.
    formula: Option<usize>,
    run: gpui::A11yTextRun,
    bounds: Bounds<Pixels>,
    /// The canonical offset of each character of the run.
    offsets: Vec<Option<u32>>,
    /// The canonical offset where the line of the run starts, if its first word went to the
    /// line before ([`join_hyphenated`]): a caret at the start of the line is on this run.
    line_start: Option<u32>,
}

impl Piece {
    /// The first canonical offset of the run.
    fn start(&self) -> Option<u32> {
        self.offsets.iter().flatten().next().copied()
    }
}

/// The pieces of the lines of a page: one entry for each line, `None` for a line that the
/// paint skipped or that has no text.
pub(super) type PageRuns = Vec<Option<Vec<Piece>>>;

/// The link of `links` that `fragment` is a part of.
fn link_of(links: &[CanvasLink], fragment: &Fragment) -> Option<usize> {
    fragment.link.as_ref()?;
    links
        .iter()
        .position(|l| l.link.range.contains(&fragment.start))
}

/// The box of `rect` of a page whose text column is at `origin`.
fn placed(origin: Point<Pixels>, rect: &Rect) -> Bounds<Pixels> {
    Bounds::new(
        point(origin.x + px(rect.x), origin.y + px(rect.y)),
        size(px(rect.width), px(rect.height)),
    )
}

/// The pieces of a line for a screen reader: the runs of its links and of the text
/// between them. The hyphen goes with the piece before it. The runs of one line name
/// each other (`A11yTextRun::next_on_line`). In the document of a chapter, each run has
/// the key of its chapter and its first offset (`keyed`).
pub(super) fn line_pieces(
    line: &Line,
    shaped: &[(&Fragment, Option<ShapedLine>)],
    links: &[CanvasLink],
    selection: Option<&std::ops::Range<u32>>,
    formulas: &[SpokenFormula],
    origin: Point<Pixels>,
    keyed: Option<u32>,
) -> Vec<Piece> {
    let canonical = line.fragments.len();
    // The pieces: a link, a formula, or the text between them. The hyphen goes with the
    // piece before it.
    type Key = (Option<usize>, Option<usize>);
    let mut groups: Vec<(Key, std::ops::Range<usize>)> = Vec::new();
    for (i, (fragment, _)) in shaped.iter().enumerate() {
        let key = if i < canonical {
            let formula = formulas
                .iter()
                .position(|f| f.range.contains(&fragment.start));
            (link_of(links, fragment), formula)
        } else {
            groups.last().map_or((None, None), |g| g.0)
        };
        match groups.last_mut() {
            Some((last, range)) if *last == key || i >= canonical => range.end = i + 1,
            _ => groups.push((key, i..i + 1)),
        }
    }
    let count = groups.len();
    let top = origin.y + px(line.top);
    let mut pieces: Vec<Piece> = Vec::new();
    for (n, ((link, formula), range)) in groups.into_iter().enumerate() {
        let book_text = range.end.min(canonical).saturating_sub(range.start);
        let Some((run, left, width, offsets)) = text_run(
            &shaped[range],
            book_text,
            selection,
            formulas,
            n + 1 == count,
        ) else {
            continue;
        };
        pieces.push(Piece {
            link,
            formula,
            run,
            bounds: Bounds::new(
                point(origin.x + px(left), top),
                size(px(width), px(line.height)),
            ),
            offsets,
            line_start: None,
        });
    }
    // A footnote reference says its own words ("Note 1"), apart from the word before it.
    // Otherwise Say All and the lines read "morning1", and nothing says that it is a note.
    let mut notes: Vec<usize> = Vec::new();
    for (n, piece) in pieces.iter_mut().enumerate() {
        let Some(link) = piece.link.and_then(|k| links.get(k)) else {
            continue;
        };
        if link.link.target.footnote.is_none() || piece.start() != Some(link.link.range.start) {
            continue;
        }
        let title = ryn_view::reader::place::footnote_title(Some(link.link.text.trim()));
        note_words(piece, &title);
        notes.push(n);
    }
    // A space between two words is the gap between their fragments. At the edge of a
    // link the gap is between two runs: the run before it takes the space, so that the
    // line reads "kept the times", not "keptthe times". The space has no canonical offset.
    for n in 1..pieces.len() {
        let next_left = f32::from(pieces[n].bounds.origin.x);
        let next_starts_with_space = pieces[n].run.text.starts_with(char::is_whitespace);
        let piece = &mut pieces[n - 1];
        let left = f32::from(piece.bounds.origin.x);
        let end = left + f32::from(piece.bounds.size.width);
        if next_left > end + 0.5
            && !next_starts_with_space
            && !piece.run.text.ends_with(char::is_whitespace)
        {
            piece.run.text.push(' ');
            piece.run.positions.push(end - left);
            piece.run.widths.push(next_left - end);
            piece.offsets.push(None);
            piece.bounds.size.width = px(next_left - left);
        }
    }
    // The words of a footnote reference start a word of their own, also without a gap.
    for n in notes.into_iter().filter(|n| *n > 0) {
        let piece = &mut pieces[n - 1];
        if piece.run.text.ends_with(char::is_whitespace) {
            continue;
        }
        let end = f32::from(piece.bounds.size.width);
        piece.run.text.push(' ');
        piece.run.positions.push(end);
        piece.run.widths.push(0.0);
        piece.offsets.push(None);
    }
    let last = pieces.len().saturating_sub(1);
    for (n, piece) in pieces.iter_mut().enumerate() {
        piece.run.next_on_line = n < last;
        if let Some(chapter) = keyed {
            piece.run.key = piece.start().map(|offset| run_key(chapter, offset));
        }
    }
    pieces
}

/// One character of a run, with its box, its canonical offset, and whether it is selected.
#[derive(Clone, Copy)]
struct RunChar {
    c: char,
    x: f32,
    width: f32,
    offset: Option<u32>,
    selected: bool,
}

/// The characters of the run of `piece`.
fn run_chars(piece: &Piece) -> Vec<RunChar> {
    piece
        .run
        .text
        .chars()
        .enumerate()
        .map(|(i, c)| RunChar {
            c,
            x: piece.run.positions.get(i).copied().unwrap_or(0.0),
            width: piece.run.widths.get(i).copied().unwrap_or(0.0),
            offset: piece.offsets.get(i).copied().flatten(),
            selected: piece.run.selected.as_ref().is_some_and(|s| s.contains(&i)),
        })
        .collect()
}

/// Gives the run of `piece` the characters `chars`.
fn set_run_chars(piece: &mut Piece, chars: &[RunChar]) {
    piece.run.text = chars.iter().map(|c| c.c).collect();
    piece.run.positions = chars.iter().map(|c| c.x).collect();
    piece.run.widths = chars.iter().map(|c| c.width).collect();
    piece.offsets = chars.iter().map(|c| c.offset).collect();
    let first = chars.iter().position(|c| c.selected);
    let last = chars.iter().rposition(|c| c.selected);
    piece.run.selected = first.zip(last).map(|(first, last)| first..last + 1);
}

/// Gives the run of a footnote reference the words `title` ("Note 1") in place of the
/// characters of the reference. The words share the box of these characters, and each takes
/// the offset of the start of the reference, so that a selection of the reference selects
/// them. The characters without an offset after them (a space) stay.
fn note_words(piece: &mut Piece, title: &str) {
    let chars = run_chars(piece);
    let Some(first) = chars.iter().position(|c| c.offset.is_some()) else {
        return;
    };
    let last = chars
        .iter()
        .rposition(|c| c.offset.is_some())
        .unwrap_or(first);
    let x0 = chars[first].x;
    let x1 = chars[last].x + chars[last].width;
    let offset = chars[first].offset;
    let selected = chars[first..=last].iter().any(|c| c.selected);
    let width = (x1 - x0).max(0.0) / title.chars().count().max(1) as f32;
    let mut out: Vec<RunChar> = chars[..first].to_vec();
    out.extend(title.chars().enumerate().map(|(k, c)| RunChar {
        c,
        x: x0 + width * k as f32,
        width,
        offset,
        selected,
    }));
    out.extend_from_slice(&chars[last + 1..]);
    set_run_chars(piece, &out);
}

/// The number of characters at the start of `text` that end a word that the line before
/// broke with a hyphen: the rest of the word, and the spaces after it.
fn carried_len(text: impl Iterator<Item = char> + Clone) -> usize {
    let word = text.clone().take_while(|c| !c.is_whitespace()).count();
    if word == 0 {
        return 0;
    }
    word + text.skip(word).take_while(|c| c.is_whitespace()).count()
}

/// A word that the layout breaks at the end of a line with a hyphen is one word for a
/// screen reader (not "about Pro-", then "ject Gutenberg-tm,"): the line gets the rest of
/// the word from the start of the next line of the page in place of the hyphen, and the
/// next line starts after it. The hyphen is no text of the book. A word that goes on in a
/// link or a formula of its own stays as it is; a word that goes on on the next page joins
/// in [`join_pages`]. `lines` are the lines of the page and `runs` their pieces; `chapter`
/// keys the runs in the document of a chapter.
pub(super) fn join_hyphenated(lines: &[Line], runs: &mut PageRuns, chapter: Option<u32>) {
    for (i, line) in lines.iter().enumerate() {
        if line.hyphen.is_none() || i + 1 >= runs.len() {
            continue;
        }
        let (head, tail) = runs.split_at_mut(i + 1);
        if let (Some(this), Some(next)) = (head.last_mut(), tail.first_mut()) {
            join_word(this, next, false, chapter);
        }
    }
}

/// A word that the last line of a page (`before`, with its pieces `this`) breaks with a
/// hyphen is one word for a screen reader with its rest at the start of the first line of
/// the next page (`after`, with its pieces `next`), in the document of a chapter: not "the
/// assiduous atten-" at the end of a page, then "tions which…" on the next page. The rule
/// is the rule of [`join_hyphenated`].
pub(super) fn join_pages(
    before: &Line,
    this: &mut Option<Vec<Piece>>,
    after: &Line,
    next: &mut Option<Vec<Piece>>,
    chapter: Option<u32>,
) {
    if before.breaks_word_into(after) {
        join_word(this, next, true, chapter);
    }
}

/// Moves the rest of a word that the line of `this` breaks with a hyphen from the start of
/// the line of `next` to the end of the line of `this`, in place of the hyphen. Two pages
/// number their links each for itself: `across_pages` leaves the test of the link to
/// [`Line::breaks_word_into`].
fn join_word(
    this: &mut Option<Vec<Piece>>,
    next: &mut Option<Vec<Piece>>,
    across_pages: bool,
    chapter: Option<u32>,
) {
    let (Some(this), Some(pieces)) = (this.as_mut(), next.as_mut()) else {
        return;
    };
    let (Some(last), Some(first)) = (this.last_mut(), pieces.first_mut()) else {
        return;
    };
    if (!across_pages && last.link != first.link)
        || last.formula.is_some()
        || first.formula.is_some()
    {
        return;
    }
    let mut rest = run_chars(first);
    let book_text = rest.iter().take_while(|c| c.offset.is_some()).count();
    let carried = carried_len(rest[..book_text].iter().map(|c| c.c));
    if carried == 0 {
        return;
    }
    let word: Vec<RunChar> = rest.drain(..carried).collect();
    // The hyphen and the space after it have no offset: the word takes their place.
    let mut joined = run_chars(last);
    let mut at = joined.last().map_or(0.0, |c| c.x + c.width);
    while joined.last().is_some_and(|c| c.offset.is_none()) {
        if let Some(c) = joined.pop() {
            at = c.x;
        }
    }
    let base = word.first().map_or(0.0, |c| c.x);
    joined.extend(word.iter().map(|c| RunChar {
        x: at + (c.x - base),
        ..*c
    }));
    // The line ends with a space, so that its last word and the next line stay two
    // words.
    if !joined.last().is_some_and(|c| c.c.is_whitespace()) {
        let end = joined.last().map_or(at, |c| c.x + c.width);
        joined.push(RunChar {
            c: ' ',
            x: end,
            width: 0.0,
            offset: None,
            selected: false,
        });
    }
    let width = joined.iter().map(|c| c.x + c.width).fold(0.0_f32, f32::max);
    set_run_chars(last, &joined);
    last.bounds.size.width = px(f32::from(last.bounds.size.width).max(width));
    // The next line starts after the word.
    while rest
        .first()
        .is_some_and(|c| c.offset.is_none() && c.c.is_whitespace())
    {
        rest.remove(0);
    }
    let line_start = word.first().and_then(|c| c.offset);
    if rest.iter().all(|c| c.c.is_whitespace()) {
        pieces.remove(0);
        match pieces.first_mut() {
            Some(piece) => piece.line_start = line_start,
            None => *next = None,
        }
        return;
    }
    let shift = rest.first().map_or(0.0, |c| c.x);
    for c in &mut rest {
        c.x -= shift;
    }
    set_run_chars(first, &rest);
    first.bounds.origin.x += px(shift);
    first.bounds.size.width = px((f32::from(first.bounds.size.width) - shift).max(0.0));
    first.line_start = line_start;
    if let Some(chapter) = chapter {
        first.run.key = first.start().map(|offset| run_key(chapter, offset));
    }
}

/// True if a line of `page` has text: a page of pictures alone has none.
fn has_text(page: &Page) -> bool {
    page.lines
        .iter()
        .any(|line| line.fragments.iter().any(|f| !f.text.trim().is_empty()))
}

/// True if page `index` of `pages` gives the line of a page without text
/// ([`no_text_piece`]): it has no text, and no page with text holds its start, whose run
/// key the line takes.
fn is_blank(pages: &[Arc<Page>], index: usize) -> bool {
    let Some(page) = pages.get(index) else {
        return false;
    };
    !has_text(page)
        && !pages.iter().any(|other| {
            has_text(other)
                && other.start <= page.start
                && page.start < other.end.max(other.start + 1)
        })
}

/// The one line of a page without text for a screen reader: "No text on this page", over
/// the top of the page (`bounds`), with the run key of the start of the page in the
/// document of a chapter (`chapter`). Without it, the document of such a page (for example
/// a cover that is a picture without a description) has no text at all: Say All reads
/// nothing, and Orca says only "Page document frame". `None` for a page with text.
fn no_text_piece(page: &Page, chapter: Option<u32>, bounds: Bounds<Pixels>) -> Option<Piece> {
    if has_text(page) {
        return None;
    }
    // A page of pictures says them: a line that says only that the page has no text does
    // not say that it holds an image.
    let words = match page.images.len() {
        0 => text!("reader-page-no-text").to_owned(),
        count => text!("reader-page-images-no-text", count = count),
    };
    let count = words.chars().count().max(1);
    let width = f32::from(bounds.size.width);
    let step = width / count as f32;
    let run = gpui::A11yTextRun {
        text: words,
        positions: (0..count).map(|i| i as f32 * step).collect(),
        widths: vec![step; count],
        selected: None,
        next_on_line: false,
        key: chapter.map(|chapter| run_key(chapter, page.start)),
    };
    Some(Piece {
        link: None,
        formula: None,
        run,
        bounds: Bounds::new(bounds.origin, size(bounds.size.width, px(20.))),
        offsets: vec![None; count],
        line_start: None,
    })
}

/// The caret on the line of a page without text ([`no_text_piece`]) of `chapter`: its key
/// and the first character, if the caret `caret` is on the page or has no place (the start
/// of the spread). `None` for a page with text.
fn no_text_caret(page: &Page, chapter: u32, caret: Option<u32>) -> Option<(u64, usize)> {
    let on_page = caret.is_none_or(|c| c == page.start || (page.start <= c && c < page.end));
    (!has_text(page) && on_page).then(|| (run_key(chapter, page.start), 0))
}

/// What a link tells a screen reader: a link with its text as its name. A footnote
/// reference is "Note 1", as the title of its note. A link that leaves the book has
/// its address as its description.
fn link_a11y(link: &PageLink) -> gpui::A11y {
    let name = match link.target.footnote {
        Some(_) => ryn_view::reader::place::footnote_title(Some(link.text.trim())),
        None => link.text.trim().to_owned(),
    };
    let a11y = gpui::A11y::labeled(gpui::Role::Link, name);
    match &link.target.web {
        Some(address) => a11y.description(address.clone()),
        None => a11y,
    }
}

/// Gives a part of a formula to the screen reader: a group with the words of the part as
/// its name and the name of its role ("numerator") as the name of the role, with the
/// parts in it. The parts share the box of the formula.
///
/// A part has a name, or, on macOS, a text: VoiceOver does not stop at a part that has a
/// value and no name. On macOS the page is web content, and VoiceOver said "2 editable
/// denominator" for such a group. There the group has no name and holds one text with the words and the name of
/// the role ("2 denominator"): VoiceOver reads the text as one element.
fn give_part(part: &MathPart, bounds: Bounds<Pixels>, window: &mut Window) {
    let role = part.role.word().text();
    if cfg!(target_os = "macos") {
        window.a11y_begin(&gpui::A11y::new(gpui::Role::Group).plain(), bounds);
        let words = text!("reader-math-part", words = part.words.as_str(), role = role);
        window.a11y_text(&words, bounds);
    } else {
        let a11y = gpui::A11y::labeled(gpui::Role::Group, part.words.clone())
            .role_description(role)
            .plain();
        window.a11y_begin(&a11y, bounds);
    }
    for child in &part.children {
        give_part(child, bounds, window);
    }
    window.a11y_end();
}

/// What a node of the structure of a page tells a screen reader:
///
/// - `h1` to `h6`: a heading with its level, and the text of the heading on this page as its
///   name. A heading that a page break splits is a heading on each page.
/// - `ul`, `ol`, `li`: a list and its list items, with the place of each item in its list
///   ("1 of 3"). A list in a list item is a list in that item.
/// - `table`, `tr`, `td`, `th`: a table, its rows, and its cells, with the rows and the
///   columns of the table and the row and the column of each cell. A `th` of the first row
///   is a column header, a `th` of another row a row header.
/// - A passage in another language: a node with the language of the passage (`xml:lang`,
///   else `lang`), when it is not the language of the page.
///
/// No node of the structure has a click action. The nodes of this function, of an image
/// (`PageGift::give`), and of a formula (`give_part`) are plain (`A11y::plain`). The node of
/// a passage in another language is a generic container, and a generic container gets no
/// click action.
fn part_a11y(role: &PartRole) -> gpui::A11y {
    use gpui::{A11y, Role};
    match role {
        PartRole::Heading { level, label } => A11y::labeled(Role::Heading, label.clone())
            .level(usize::from(*level))
            .plain(),
        PartRole::List { .. } => A11y::new(Role::List).plain(),
        PartRole::ListItem { item, items } => A11y::new(Role::ListItem)
            .position(*item as usize, *items as usize)
            .plain(),
        PartRole::Table { rows, columns } => A11y::new(Role::Table)
            .table_size(*rows as usize, *columns as usize)
            .plain(),
        PartRole::Row { row } => A11y::new(Role::Row).table_cell(*row as usize, None).plain(),
        PartRole::Cell {
            row,
            column,
            header,
        } => {
            let role = match (header, row) {
                (true, 0) => Role::ColumnHeader,
                (true, _) => Role::RowHeader,
                (false, _) => Role::Cell,
            };
            A11y::new(role)
                .table_cell(*row as usize, Some(*column as usize))
                .plain()
        }
        PartRole::Language(language) => {
            A11y::new(Role::GenericContainer).language(language.clone())
        }
    }
}

/// The parts of one page for a screen reader: its lines in the structure of the page, its
/// links, and its images, with its text column at `origin`.
struct PageGift<'a> {
    page: &'a Page,
    runs: &'a PageRuns,
    links: &'a [CanvasLink],
    /// The formulas of the page that the screen reader speaks with their words.
    formulas: &'a [SpokenFormula],
    origin: Point<Pixels>,
    /// The box of the page, for a node without lines of its own.
    bounds: Bounds<Pixels>,
    /// The chapter of the document of the whole chapter, whose runs have keys
    /// (`run_key`); `None` for the document of a page.
    chapter: Option<u32>,
    /// The page gives the line of a page without text ([`no_text_piece`]).
    blank: bool,
}

impl PageGift<'_> {
    /// Gives the pieces of a line to the screen reader. A link is a node that holds the
    /// runs of its text; it stays open into the next line if it goes on there. `open` is
    /// the link node that is open, and `begun` tells which links have a node.
    fn give_line(
        &self,
        pieces: &[Piece],
        open: &mut Option<usize>,
        begun: &mut [bool],
        window: &mut Window,
    ) {
        let origin = self.origin;
        for piece in pieces {
            if *open != piece.link {
                if open.take().is_some() {
                    window.a11y_end();
                }
                if let Some(k) = piece.link
                    && let Some(link) = self.links.get(k)
                {
                    // The node keeps its id when its page starts or stops to show, and
                    // its focus handle comes or goes: the cursor of VoiceOver stays on a
                    // link that the rotor chose on another page.
                    let a11y = match piece.run.key {
                        Some(key) => link_a11y(&link.link).key(key),
                        None => link_a11y(&link.link),
                    };
                    let first = link
                        .link
                        .rects
                        .first()
                        .map_or(piece.bounds, |r| placed(origin, r));
                    match (&link.focus, begun.get(k).copied().unwrap_or(true)) {
                        (Some(focus), false) => window.a11y_begin_focused(&a11y, first, focus),
                        _ => window.a11y_begin(&a11y, first),
                    }
                    if let Some(begun) = begun.get_mut(k) {
                        *begun = true;
                    }
                    *open = Some(k);
                }
            }
            // A formula is a node of the role `Math` that holds the run of its words and
            // its parts (`docs/engine/maths.md`, "The speech to a screen reader"). The node has no
            // name: VoiceOver says the name of a group and then its text in a read-all,
            // and the run says the words.
            if let Some(formula) = piece.formula.and_then(|k| self.formulas.get(k)) {
                let math = gpui::A11y::new(gpui::Role::Math).plain();
                window.a11y_begin(&math, piece.bounds);
                window.a11y_text_run(&piece.run, piece.bounds);
                for part in formula.parts.iter().flat_map(|p| &p.children) {
                    give_part(part, piece.bounds, window);
                }
                window.a11y_end();
                continue;
            }
            window.a11y_text_run(&piece.run, piece.bounds);
        }
        // A link that ends on this line closes here.
        if let Some(k) = *open {
            let goes_on = match (pieces.last(), self.links.get(k)) {
                (Some(last), Some(link)) => {
                    last.link == Some(k)
                        && link.link.rects.len() > 1
                        && link.link.rects.last().is_some_and(|r| {
                            f32::from(last.bounds.origin.y) < f32::from(origin.y) + r.y
                        })
                }
                _ => false,
            };
            if !goes_on {
                window.a11y_end();
                *open = None;
            }
        }
    }

    /// Gives the lines, the links, and the images of the page in the structure of the
    /// page (`structure`), or in reading order without one.
    fn give(&self, structure: Option<&PageStructure>, window: &mut Window) {
        if self.blank
            && let Some(piece) = no_text_piece(self.page, self.chapter, self.bounds)
        {
            window.a11y_text_run(&piece.run, piece.bounds);
        }
        let mut open_link: Option<usize> = None;
        let mut begun = vec![false; self.links.len()];
        let close_link = |open: &mut Option<usize>, window: &mut Window| {
            if open.take().is_some() {
                window.a11y_end();
            }
        };
        let line_box =
            |pieces: &[Piece]| pieces.iter().map(|p| p.bounds).reduce(|a, b| a.union(&b));
        let Some(structure) = structure else {
            for pieces in self.runs.iter().flatten() {
                self.give_line(pieces, &mut open_link, &mut begun, window);
            }
            close_link(&mut open_link, window);
            return;
        };
        let runs = self.runs;
        let page = self.page;
        let parts = page_parts(
            &structure.chapter,
            page,
            structure.book_language.as_ref().map(|l| l.as_ref()),
            &|i| runs.get(i).is_some_and(Option::is_some),
        );
        let image_bounds = |index: usize| {
            page.images
                .get(index)
                .map(|image| placed(self.origin, &image.rect))
        };
        // The box of each node: the boxes of its lines and its images.
        let mut boxes: Vec<Option<Bounds<Pixels>>> = vec![None; parts.len()];
        let mut open: Vec<usize> = Vec::new();
        for (at, part) in parts.iter().enumerate() {
            let child = match part {
                PagePart::Open(_) => {
                    open.push(at);
                    None
                }
                PagePart::Close => {
                    let closed = open.pop();
                    closed.and_then(|c| boxes[c])
                }
                PagePart::Line(i) => runs.get(*i).and_then(|r| r.as_deref()).and_then(line_box),
                PagePart::Image { index, .. } => image_bounds(*index),
            };
            if let (Some(child), Some(&parent)) = (child, open.last()) {
                boxes[parent] = Some(match boxes[parent] {
                    Some(b) => b.union(&child),
                    None => child,
                });
            }
        }
        for (at, part) in parts.iter().enumerate() {
            match part {
                PagePart::Open(role) => {
                    close_link(&mut open_link, window);
                    window.a11y_begin(&part_a11y(role), boxes[at].unwrap_or(self.bounds));
                }
                PagePart::Close => {
                    close_link(&mut open_link, window);
                    window.a11y_end();
                }
                PagePart::Line(i) => {
                    if let Some(Some(pieces)) = runs.get(*i) {
                        self.give_line(pieces, &mut open_link, &mut begun, window);
                    }
                }
                PagePart::Image { index, label } => {
                    close_link(&mut open_link, window);
                    let label = match label {
                        Some(label) => SharedString::from(label.clone()),
                        None => SharedString::from(text!("reader-image-no-description")),
                    };
                    // An image with `alt` has the description as its name. An image
                    // with an empty `alt` is a decoration: it has no node. An image
                    // without `alt` is "Image without a description".
                    // The image stands for its place in the chapter: a screen reader
                    // that asks to scroll it into view ("find next image" of VoiceOver)
                    // turns to its page.
                    let mut image = gpui::A11y::labeled(gpui::Role::Image, label).plain();
                    if let (Some(chapter), Some(placed)) = (self.chapter, page.images.get(*index)) {
                        image = image.reach(run_key(chapter, placed.offset));
                    }
                    window.a11y_begin(&image, image_bounds(*index).unwrap_or(self.bounds));
                    window.a11y_end();
                }
            }
        }
        close_link(&mut open_link, window);
    }
}

/// The node of the document of a page or of a chapter. Each chapter is a node of its own
/// (`document_key`): VoiceOver keeps the menus of its rotor for the node. The document is
/// "Page" in the view Pages and "Scroll view" in the view Scroll (`scrolls`), so that a
/// reader who chose Scroll does not hear "Page". Its description is the place that the
/// footer says (`place`), which Where Am I says.
fn document(
    structure: Option<&PageStructure>,
    chapter: Option<u32>,
    scrolls: bool,
    place: Option<&SharedString>,
) -> gpui::A11y {
    let name = if scrolls {
        text!("reader-scroll-document")
    } else {
        text!("reader-page-document")
    };
    let mut document = gpui::A11y::labeled(gpui::Role::Document, name);
    if let Some(place) = place.filter(|p| !p.is_empty()) {
        document = document.description(place.clone());
    }
    if let Some(chapter) = chapter {
        document = document.key(document_key(chapter));
    }
    let language = structure
        .and_then(|s| page_language(&s.chapter, s.book_language.as_ref().map(|l| l.as_ref())));
    if let Some(language) = language {
        document = document.language(language);
    }
    document
}

/// What makes the nodes of page `index` of `pages` that does not show: they stay the same
/// while these do. The pages before and after it count: a word that the layout breaks at the
/// edge of the page joins with its rest on the page next to it ([`join_pages`]).
fn page_stamp(pages: &[Arc<Page>], index: usize, structure: Option<&PageStructure>) -> u64 {
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    for at in [index.checked_sub(1), Some(index), index.checked_add(1)] {
        at.and_then(|at| pages.get(at))
            .map(|page| Arc::as_ptr(page) as usize)
            .hash(&mut hasher);
    }
    if let Some(structure) = structure {
        (Arc::as_ptr(&structure.chapter) as usize).hash(&mut hasher);
        structure.book_language.hash(&mut hasher);
    }
    hasher.finish()
}

impl PageCanvas {
    /// Gives the page to the screen reader: a document of the lines in `runs` (one for each
    /// line of the page, `None` for a line that the paint skipped), in the structure of
    /// the page.
    pub(super) fn give_structure(
        &self,
        page: &Page,
        runs: PageRuns,
        formulas: &[SpokenFormula],
        bounds: Bounds<Pixels>,
        window: &mut Window,
    ) {
        let structure = self.structure.as_ref();
        let document = document(
            structure,
            structure.map(|s| s.chapter.index),
            self.scrolls,
            self.place.as_ref(),
        );
        match &self.focus {
            Some(focus) => window.a11y_begin_focused(&document, bounds, focus),
            None => window.a11y_begin(&document, bounds),
        }
        PageGift {
            page,
            runs: &runs,
            links: &self.links,
            formulas,
            origin: bounds.origin,
            bounds,
            chapter: None,
            blank: !has_text(page),
        }
        .give(self.structure.as_ref(), window);
        window.a11y_end();
    }

    /// The formulas of `page` that the screen reader speaks with their words.
    fn page_formulas(&self, page: &Page) -> Vec<SpokenFormula> {
        match &self.structure {
            Some(structure) => spoken_formulas(&structure.chapter, page),
            None => Vec::new(),
        }
    }

    /// The pieces of the lines of a page that this canvas does not paint, with its text
    /// column at the origin: `shapes` gives the exact boxes of a page that shows, and the
    /// boxes of the other pages are spread evenly over their fragments.
    fn page_runs(
        &self,
        text: &ChapterText,
        page: &Page,
        links: &[CanvasLink],
        shows: bool,
        window: &mut Window,
    ) -> (PageRuns, Vec<SpokenFormula>) {
        let formulas = self.page_formulas(page);
        let mut runs = self.lines_runs(text, &page.lines, links, &formulas, shows, window);
        join_hyphenated(&page.lines, &mut runs, Some(text.chapter));
        (runs, formulas)
    }

    /// The pieces of `lines` of a page of the chapter of `text`, whose links are `links` and
    /// whose spoken formulas are `formulas`. A line has the boxes of its shapes if its page
    /// `shows`.
    fn lines_runs(
        &self,
        text: &ChapterText,
        lines: &[Line],
        links: &[CanvasLink],
        formulas: &[SpokenFormula],
        shows: bool,
        window: &mut Window,
    ) -> PageRuns {
        lines
            .iter()
            .map(|line| {
                let shaped: Vec<(&Fragment, Option<ShapedLine>)> = line
                    .fragments
                    .iter()
                    .chain(&line.hyphen)
                    .map(|fragment| {
                        // A formula has no shape: its words spread over its drawing.
                        let shape = (shows && fragment.math.is_none())
                            .then(|| self.shape(fragment, window));
                        (fragment, shape)
                    })
                    .collect();
                let pieces = line_pieces(
                    line,
                    &shaped,
                    links,
                    self.selection.as_ref().filter(|_| shows),
                    formulas,
                    point(px(0.), px(0.)),
                    Some(text.chapter),
                );
                (!pieces.is_empty()).then_some(pieces)
            })
            .collect()
    }

    /// The pieces of the lines `range` of `page` of the chapter of `text`, without their
    /// shapes, for a word at the edge of the page next to it ([`Self::join_edges`]).
    fn edge_runs(
        &self,
        text: &ChapterText,
        page: &Page,
        range: std::ops::Range<usize>,
        window: &mut Window,
    ) -> PageRuns {
        let links: Vec<CanvasLink> = page_links(page)
            .into_iter()
            .map(|link| CanvasLink { link, focus: None })
            .collect();
        let formulas = self.page_formulas(page);
        let lines = page.lines.get(range).unwrap_or_default();
        let mut runs = self.lines_runs(text, lines, &links, &formulas, false, window);
        join_hyphenated(lines, &mut runs, Some(text.chapter));
        runs
    }

    /// Joins a word that the layout breaks with a hyphen at an edge of page `index` of the
    /// chapter of `text` with its rest on the page next to it ([`join_pages`]): the first
    /// line of the page starts after the rest of a word of the page before, and its last
    /// line takes the rest of its word from the page after. `runs` are the pieces of the
    /// page. The pages of the chapter are one text for a screen reader.
    fn join_edges(
        &self,
        text: &ChapterText,
        index: usize,
        runs: &mut PageRuns,
        window: &mut Window,
    ) {
        let pages = &text.layout.pages;
        let Some(page) = pages.get(index) else {
            return;
        };
        let chapter = Some(text.chapter);
        if let Some(before) = index.checked_sub(1).and_then(|at| pages.get(at))
            && let (Some(last), Some(first)) = (before.lines.last(), page.lines.first())
            && last.breaks_word_into(first)
            && let Some(first_pieces) = runs.first_mut()
        {
            let lines = before.lines.len();
            let mut pieces = self
                .edge_runs(text, before, lines.saturating_sub(2)..lines, window)
                .pop()
                .flatten();
            join_pages(last, &mut pieces, first, first_pieces, chapter);
        }
        if let Some(after) = pages.get(index + 1)
            && let (Some(last), Some(first)) = (page.lines.last(), after.lines.first())
            && last.breaks_word_into(first)
            && let Some(last_pieces) = runs.get_mut(page.lines.len().saturating_sub(1))
        {
            let mut pieces = self
                .edge_runs(text, after, 0..1, window)
                .into_iter()
                .next()
                .flatten();
            join_pages(last, last_pieces, first, &mut pieces, chapter);
        }
    }

    /// Gives the document of the whole chapter of `text` to the screen reader. `runs` are
    /// the pieces of the lines of the page of this canvas, with its text column at the
    /// origin. Each page is a part of the document with its own coordinate space at its
    /// place (`Window::a11y_begin_moved`): a page that does not show keeps its nodes from
    /// frame to frame (`Window::a11y_cached`), and a page turn moves it without a change
    /// of its nodes. The boxes of the characters of such a page are spread evenly over its
    /// fragments, and the page is not shaped. Only the translation of each page is new in
    /// a frame: a frame of a chapter of 100 pages costs as much as a frame of a short
    /// chapter.
    pub(super) fn give_chapter(
        &self,
        text: &ChapterText,
        mut runs: PageRuns,
        formulas: &[SpokenFormula],
        bounds: Bounds<Pixels>,
        window: &mut Window,
    ) {
        let structure = self.structure.as_ref();
        let document = document(
            structure,
            Some(text.chapter),
            self.scrolls,
            self.place.as_ref(),
        );
        match &self.focus {
            Some(focus) => window.a11y_begin_focused(&document, bounds, focus),
            None => window.a11y_begin(&document, bounds),
        }
        let on_reach = text.on_reach.clone();
        // The line of a page without text is no text of the book: a reach of it is the
        // start of its page, not a later offset of the chapter.
        let blank_keys: Vec<u64> = (0..text.layout.pages.len())
            .filter(|index| is_blank(&text.layout.pages, *index))
            .filter_map(|index| text.layout.pages.get(index))
            .map(|page| run_key(text.chapter, page.start))
            .collect();
        window.a11y_on_reach(move |reach, window, cx| {
            let (chapter, offset) = run_place(reach.key);
            let character = if blank_keys.contains(&reach.key) {
                0
            } else {
                reach.character as u32
            };
            on_reach(chapter, offset + character, reach.caret, window, cx);
        });
        let local = Bounds::new(point(px(0.), px(0.)), bounds.size);
        let mut caret: Option<(u64, usize)> = None;
        // The caret at the start of a line whose first word went to the line before, also on
        // the page before: it wins over the run that holds the word.
        let mut line_caret: Option<(u64, usize)> = None;
        // The end of the last run of the chapter, if its page shows: the caret at the end of
        // the chapter, where Say All of Orca puts it when it ends ([`caret_at_end`]).
        let last = text.layout.pages.len().saturating_sub(1);
        let mut end_run: Option<(u64, usize)> = None;
        for (index, page) in text.layout.pages.iter().enumerate() {
            let (x, y) = text.places.get(index).copied().unwrap_or((0.0, 0.0));
            let by = bounds.origin + point(px(x), px(y));
            let shown = text.shown.iter().find(|(i, _)| *i == index);
            let part =
                gpui::A11y::new(gpui::Role::GenericContainer).key(page_key(text.chapter, index));
            if index != text.own && shown.is_none() {
                // Only the place of the part changes from turn to turn: the nodes in it
                // stay.
                window.a11y_begin_moved(&part, local, by);
                window.a11y_cached(
                    page_key(text.chapter, index),
                    page_stamp(&text.layout.pages, index, structure),
                    |window| {
                        let links: Vec<CanvasLink> = page_links(page)
                            .into_iter()
                            .map(|link| CanvasLink { link, focus: None })
                            .collect();
                        let (mut runs, formulas) =
                            self.page_runs(text, page, &links, false, window);
                        self.join_edges(text, index, &mut runs, window);
                        PageGift {
                            page,
                            runs: &runs,
                            links: &links,
                            formulas: &formulas,
                            origin: point(px(0.), px(0.)),
                            bounds: local,
                            chapter: Some(text.chapter),
                            blank: is_blank(&text.layout.pages, index),
                        }
                        .give(structure, window);
                    },
                );
                window.a11y_end();
                continue;
            }
            let (mut page_runs, links, page_formulas) = match shown {
                Some((_, links)) => {
                    let (runs, formulas) = self.page_runs(text, page, links, true, window);
                    (runs, links.as_slice(), formulas)
                }
                None => (
                    std::mem::take(&mut runs),
                    self.links.as_slice(),
                    formulas.to_vec(),
                ),
            };
            self.join_edges(text, index, &mut page_runs, window);
            if line_caret.is_none() {
                line_caret = caret_at_line_start(&page_runs, text.caret);
            }
            if caret.is_none() {
                caret = caret_in(&page_runs, text.caret).or_else(|| {
                    is_blank(&text.layout.pages, index)
                        .then(|| no_text_caret(page, text.chapter, text.caret))
                        .flatten()
                });
            }
            if index == last {
                end_run = run_end(&page_runs);
            }
            window.a11y_begin_moved(&part, local, by);
            PageGift {
                page,
                runs: &page_runs,
                links,
                formulas: &page_formulas,
                origin: point(px(0.), px(0.)),
                bounds: local,
                chapter: Some(text.chapter),
                blank: is_blank(&text.layout.pages, index),
            }
            .give(structure, window);
            window.a11y_end();
        }
        // The caret at the end of the chapter: at the end of its last run.
        let caret = line_caret
            .or(caret)
            .or_else(|| end_run.filter(|_| caret_at_end(&text.layout, text.caret)));
        // The caret in a page that does not show: from the layout of its lines.
        let caret = caret.or_else(|| {
            let offset = text.caret?;
            let index = text.layout.page_for_offset(offset);
            let page = text.layout.pages.get(index)?;
            let before = index
                .checked_sub(1)
                .and_then(|at| text.layout.pages.get(at));
            caret_in_layout(before.map(|b| &**b), page, offset, text.chapter).or_else(|| {
                is_blank(&text.layout.pages, index)
                    .then(|| no_text_caret(page, text.chapter, Some(offset)))
                    .flatten()
            })
        });
        if let Some((key, character)) = caret {
            window.a11y_caret_at(key, character);
        }
        window.a11y_end();
    }
}

/// The run of `runs` that holds the offset `caret`, or the first run without one: its key
/// and the character of the caret in it. A caret at the start of a line whose first word
/// went to the line before ([`join_hyphenated`]) is at the start of the run of that line:
/// ↓ reads the next line, not the word again.
fn caret_in(runs: &PageRuns, caret: Option<u32>) -> Option<(u64, usize)> {
    let line_start = caret_at_line_start(runs, caret);
    if line_start.is_some() {
        return line_start;
    }
    runs.iter().flatten().flatten().find_map(|piece| {
        let key = piece.run.key?;
        let Some(caret) = caret else {
            return Some((key, 0));
        };
        let last = piece.offsets.iter().flatten().last().copied();
        match (piece.start(), last) {
            (Some(first), Some(last)) if first <= caret && caret <= last => piece
                .offsets
                .iter()
                .position(|o| o.is_some_and(|o| o >= caret))
                .map(|at| (key, at)),
            _ => None,
        }
    })
}

/// The run of `runs` whose line starts at the offset `caret` after a word that went to the
/// line before ([`join_hyphenated`], [`join_pages`]): its key and the first character.
fn caret_at_line_start(runs: &PageRuns, caret: Option<u32>) -> Option<(u64, usize)> {
    let caret = caret?;
    runs.iter()
        .flatten()
        .flatten()
        .find(|piece| piece.line_start == Some(caret))
        .and_then(|piece| piece.run.key)
        .map(|key| (key, 0))
}

/// The end of the last run of `runs` that has a key: its key and its number of characters.
fn run_end(runs: &PageRuns) -> Option<(u64, usize)> {
    runs.iter()
        .flatten()
        .flatten()
        .rev()
        .find_map(|piece| Some((piece.run.key?, piece.run.text.chars().count())))
}

/// True if the caret `caret` is at the end of the text of the chapter of `layout`, or past
/// it: Say All of Orca ends with its caret after the last character. No run holds that
/// offset, and without this check the caret goes back to the start of the spread.
fn caret_at_end(layout: &ChapterLayout, caret: Option<u32>) -> bool {
    let end = layout
        .pages
        .last()
        .filter(|_| layout.complete)
        .map(|page| page.end);
    caret.zip(end).is_some_and(|(caret, end)| caret >= end)
}

/// The run of a page that does not show that holds the offset `caret`, from the fragments
/// of its lines: its key and about the character of the caret in it. A run starts at the
/// first fragment of a line and where a link starts or ends ([`line_pieces`]). The rest of
/// a word that the line before broke with a hyphen is in the last run of that line, and the
/// run of the line starts after it ([`join_hyphenated`]). The line before the first line of
/// `page` is the last line of the page `before` ([`join_pages`]).
fn caret_in_layout(
    before: Option<&Page>,
    page: &Page,
    caret: u32,
    chapter: u32,
) -> Option<(u64, usize)> {
    // The last two lines of the page before: its last run, and where it starts.
    let before_lines = before.map_or(&[][..], |b| {
        b.lines
            .get(b.lines.len().saturating_sub(2)..)
            .unwrap_or_default()
    });
    let before_links = before.map(page_links).unwrap_or_default();
    let links = page_links(page);
    let lines = before_lines
        .iter()
        .map(|line| (line, &before_links))
        .chain(page.lines.iter().map(|line| (line, &links)));
    // The start of the last run of the line before.
    let mut run_before: Option<u32> = None;
    let mut previous: Option<&Line> = None;
    for (n, (line, links)) in lines.enumerate() {
        let link_at = |offset: u32| links.iter().position(|l| l.range.contains(&offset));
        let mut start: Option<(u32, Option<usize>)> = None;
        // The rest of the word of the line before, at the start of this line. At the edge
        // of two pages, the word goes on only by the rule of `join_pages`.
        let hyphen = previous.is_some_and(|p| {
            if n == before_lines.len() {
                p.breaks_word_into(line)
            } else {
                p.hyphen.is_some()
            }
        });
        let carried = line
            .fragments
            .first()
            .filter(|f| hyphen && f.math.is_none())
            .map(|f| {
                let count = carried_len(f.text.chars()) as u32;
                (f.start, f.start + count)
            })
            .filter(|(from, to)| to > from);
        if let Some((from, to)) = carried
            && from <= caret
            && caret < to
        {
            return match run_before {
                Some(first) if caret > from => {
                    Some((run_key(chapter, first), (caret - first) as usize))
                }
                // The caret at the start of the line: the run of the line.
                _ => line
                    .fragments
                    .iter()
                    .map(|f| f.start.max(to))
                    .find(|s| line.fragments.iter().any(|f| f.start <= *s && *s < f.end()))
                    .map(|s| (run_key(chapter, s), 0)),
            };
        }
        for (k, fragment) in line.fragments.iter().enumerate() {
            let link = fragment.link.as_ref().and_then(|_| link_at(fragment.start));
            // A fragment that the line before took whole starts no run.
            let from = match carried {
                Some((_, to)) if k == 0 => to,
                _ => fragment.start,
            };
            let end = fragment.end();
            if from >= end {
                continue;
            }
            if start.is_none_or(|(_, l)| l != link) {
                start = Some((from, link));
            }
            if let Some((first, _)) = start
                && from <= caret
                && caret < end
            {
                return Some((run_key(chapter, first), (caret - first) as usize));
            }
        }
        run_before = start.map(|(first, _)| first);
        previous = Some(line);
    }
    None
}

#[cfg(test)]
#[path = "canvas_a11y_tests.rs"]
mod tests;
