use std::collections::VecDeque;
use std::hash::{Hash, Hasher};
use std::rc::Rc;
use std::sync::{Arc, Weak};

use gpui::{App, Bounds, Pixels, Point, ShapedLine, SharedString, Window, point, px, size};

use ryn_api::RenderChapter;
use ryn_api::math::Part as MathPart;
use ryn_view::reader::continuous::{
    CursorAt, PicturePlace, blank_key, blank_place, document_key, page_key, picture_key,
    picture_place, run_key, run_place,
};
use ryn_view::reader::flow::has_text;
use ryn_view::reader::layout::{ChapterLayout, Fragment, Line, Page, Rect};
use ryn_view::reader::links::{PageLink, page_links};
use ryn_view::reader::spoken::{BlankLine, blank_line, blank_page};
use ryn_view::reader::structure::{
    CellHeader, PagePart, PartRole, SpokenFormula, page_language, page_parts, spoken_formulas,
};

use ryn_text::text;

use super::canvas::{CanvasLink, PageCanvas, PageStructure};

#[derive(Clone)]
pub enum PageA11y {
    /// `None`: no chapter has a document, so nothing answers a reach.
    Own(Option<OwnPage>),
    Elsewhere,
    Chapter(ChapterText),
}

#[derive(Clone, Copy)]
pub enum Reached {
    Node { at: CursorAt, puts_caret: bool },
    Asked(CursorAt),
}

/// A page of another chapter than the document has, in the view Scroll.
#[derive(Clone)]
pub struct OwnPage {
    pub chapter: u32,
    pub index: usize,
    pub layout: Arc<ChapterLayout>,
    pub on_reach: OnReach,
}

pub type OnReach = Rc<dyn Fn(u32, Reached, &mut Window, &mut App)>;

#[derive(Clone)]
pub struct ChapterText {
    pub chapter: u32,
    pub layout: Arc<ChapterLayout>,
    pub own: usize,
    /// The text column of each page of `layout`, from the origin of this canvas.
    pub places: Vec<(f32, f32)>,
    pub shown: Vec<(usize, Vec<CanvasLink>)>,
    /// `None`: the start of the first line of this page.
    pub caret: Option<u32>,
    /// The page of `caret`, if it is in the line of a page without text.
    pub blank_caret: Option<usize>,
    /// See `ReaderModel::reads_on_from`.
    pub reads_on_from: Option<u32>,
    /// See `ReaderModel::cursor_goes_to`.
    pub cursor: Option<CursorAt>,
    pub on_reach: OnReach,
}

/// `offset` is `None` for a space of a gap or the hyphen.
#[derive(Clone, Copy)]
struct LineChar {
    c: char,
    x: f32,
    width: f32,
    offset: Option<u32>,
}

pub(super) type ShapedFragment<'a> = (&'a Fragment, Option<Rc<ShapedLine>>);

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

fn text_run(
    line: &Line,
    shaped: &[ShapedFragment],
    canonical: usize,
    selection: Option<&std::ops::Range<u32>>,
    formulas: &[SpokenFormula],
    space_after: bool,
) -> Option<(gpui::A11yTextRun, f32, f32, Vec<Option<u32>>)> {
    let left = shaped.first()?.0.x;
    let mut chars: Vec<LineChar> = Vec::new();
    let mut end = left;
    for (n, (fragment, shape)) in shaped.iter().enumerate() {
        let last = chars.last().map(|c| c.c);
        if last.is_some_and(|c| !c.is_whitespace())
            && line.space_between(end..fragment.x, shaped[n - 1].0.end(), fragment.start)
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
            let x0 = x_in(fragment, shape.as_deref(), i);
            let x1 = x_in(fragment, shape.as_deref(), i + ch.len_utf8());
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
    // The text of the page joins the runs of its lines: the space keeps the last word and the first
    // word of the next line apart.
    if space_after && !text.ends_with(char::is_whitespace) {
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

pub(super) struct Piece {
    link: Option<usize>,
    formula: Option<usize>,
    run: gpui::A11yTextRun,
    bounds: Bounds<Pixels>,
    offsets: Vec<Option<u32>>,
    /// Set if the first word of the line went to the line before (`join_hyphenated`): a caret at
    /// the start of the line is on this run.
    line_start: Option<u32>,
}

impl Piece {
    fn start(&self) -> Option<u32> {
        self.offsets.iter().flatten().next().copied()
    }
}

pub(super) type PageRuns = Vec<Option<Vec<Piece>>>;

fn link_of(links: &[CanvasLink], fragment: &Fragment) -> Option<usize> {
    fragment.link.as_ref()?;
    links
        .iter()
        .position(|l| l.link.range.contains(&fragment.start))
}

fn placed(origin: Point<Pixels>, rect: &Rect) -> Bounds<Pixels> {
    Bounds::new(
        point(origin.x + px(rect.x), origin.y + px(rect.y)),
        size(px(rect.width), px(rect.height)),
    )
}

pub(super) fn line_pieces(
    line: &Line,
    shaped: &[ShapedFragment],
    links: &[CanvasLink],
    selection: Option<&std::ops::Range<u32>>,
    formulas: &[SpokenFormula],
    origin: Point<Pixels>,
    keyed: Option<u32>,
) -> Vec<Piece> {
    let canonical = line.fragments.len();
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
            line,
            &shaped[range],
            book_text,
            selection,
            formulas,
            n + 1 == count && !line.goes_on,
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
    let mut notes: Vec<usize> = Vec::new();
    for (n, piece) in pieces.iter_mut().enumerate() {
        let Some(link) = piece.link.and_then(|k| links.get(k)) else {
            continue;
        };
        if link.link.target.footnote.is_none() || piece.start() != Some(link.link.range.start) {
            continue;
        }
        note_words(piece, &note_title(&link.link));
        notes.push(n);
    }
    // At the edge of a link, the gap between two words is between two runs: without the space, a
    // screen reader reads "keptthe times".
    for n in 1..pieces.len() {
        let next_left = f32::from(pieces[n].bounds.origin.x);
        let next_starts_with_space = pieces[n].run.text.starts_with(char::is_whitespace);
        let next_start = pieces[n].start();
        let piece = &mut pieces[n - 1];
        let left = f32::from(piece.bounds.origin.x);
        let end = left + f32::from(piece.bounds.size.width);
        let read = piece.offsets.iter().flatten().next_back();
        let read = read.map_or(0, |offset| offset + 1);
        let gap = end - f32::from(origin.x)..next_left - f32::from(origin.x);
        if line.space_between(gap, read, next_start.unwrap_or(u32::MAX))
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

#[derive(Clone, Copy)]
struct RunChar {
    c: char,
    x: f32,
    width: f32,
    offset: Option<u32>,
    selected: bool,
}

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

fn set_run_chars(piece: &mut Piece, chars: &[RunChar]) {
    piece.run.text = chars.iter().map(|c| c.c).collect();
    piece.run.positions = chars.iter().map(|c| c.x).collect();
    piece.run.widths = chars.iter().map(|c| c.width).collect();
    piece.offsets = chars.iter().map(|c| c.offset).collect();
    let first = chars.iter().position(|c| c.selected);
    let last = chars.iter().rposition(|c| c.selected);
    piece.run.selected = first.zip(last).map(|(first, last)| first..last + 1);
}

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

fn is_middle_of_word(line: &Line) -> bool {
    let whole = line
        .fragments
        .iter()
        .all(|f| f.math.is_none() && !f.text.contains(char::is_whitespace));
    let without_gap = line
        .fragments
        .windows(2)
        .all(|pair| pair[0].end() == pair[1].start);
    line.hyphen.is_some() && whole && without_gap
}

fn carried_len(text: impl Iterator<Item = char> + Clone) -> usize {
    let word = text.clone().take_while(|c| !c.is_whitespace()).count();
    if word == 0 {
        return 0;
    }
    word + text.skip(word).take_while(|c| c.is_whitespace()).count()
}

pub(super) fn join_hyphenated(lines: &[Line], runs: &mut PageRuns, chapter: Option<u32>) {
    // From the end: a line that holds only a middle part of a word then has the rest of the word.
    for (i, line) in lines.iter().enumerate().rev() {
        let goes_on = lines
            .get(i + 1)
            .is_some_and(|next| line.breaks_word_into(next));
        if !goes_on || i + 1 >= runs.len() {
            continue;
        }
        let (head, tail) = runs.split_at_mut(i + 1);
        if let (Some(this), Some(next)) = (head.last_mut(), tail.first_mut()) {
            join_word(this, next, false, chapter);
        }
    }
}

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

/// Two pages number their links each for itself: `across_pages` leaves the test of the link to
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
    let mut word: Vec<RunChar> = rest.drain(..carried).collect();
    if rest.iter().all(|c| c.offset.is_none()) {
        word.extend(rest.drain(..).filter(|c| !c.c.is_whitespace()));
    }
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
    if joined
        .last()
        .is_some_and(|c| c.offset.is_some() && !c.c.is_whitespace())
    {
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

/// Without this line, Say All reads nothing on such a page, and Orca says only "Page document
/// frame".
fn no_text_piece(
    page: &Page,
    chapter: Option<u32>,
    number: usize,
    bounds: Bounds<Pixels>,
) -> Option<Piece> {
    if has_text(page) {
        return None;
    }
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
        key: chapter.map(|chapter| no_text_key(page, chapter, number)),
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

fn no_text_key(page: &Page, chapter: u32, number: usize) -> u64 {
    let start = page.start;
    blank_key(chapter, BlankLine { start, number })
}

fn no_text_caret(
    page: &Page,
    chapter: u32,
    number: usize,
    caret: Option<u32>,
) -> Option<(u64, usize)> {
    let on_page = caret.is_none_or(|c| c == page.start || (page.start <= c && c < page.end));
    (!has_text(page) && on_page).then(|| (no_text_key(page, chapter, number), 0))
}

/// The spoken words of a formula and of a note reference are no text of the book: each character of
/// them is at the start.
fn reached_offset(
    pages: &[Arc<Page>],
    chapter: Option<&RenderChapter>,
    start: u32,
    character: usize,
) -> u32 {
    let spoken = pages
        .iter()
        .filter(|page| page.start <= start && start < page.end)
        .find_map(|page| {
            let formulas = chapter.map_or_else(Vec::new, |c| spoken_formulas(c, page));
            let formula = formulas.into_iter().find(|f| f.range.start == start);
            formula.map(|f| (f.words, f.range.end)).or_else(|| {
                let link = page_links(page).into_iter().find(|l| {
                    l.picture.is_none() && l.range.start == start && l.target.footnote.is_some()
                })?;
                Some((note_title(&link), link.range.end))
            })
        });
    match spoken {
        Some((words, _)) if character < words.chars().count() => start,
        Some((_, end)) => end,
        None => start + character as u32,
    }
}

fn note_title(link: &PageLink) -> String {
    ryn_view::reader::place::footnote_title(Some(link.text.trim()))
}

fn picture_name(alt: Option<&str>) -> SharedString {
    match alt.filter(|alt| !alt.trim().is_empty()) {
        Some(alt) => SharedString::from(alt.to_owned()),
        None => SharedString::from(text!("reader-image-no-description")),
    }
}

fn link_a11y(link: &PageLink) -> gpui::A11y {
    let name = match link.target.footnote {
        Some(_) => note_title(link),
        None if link.picture.is_some() => picture_name(Some(&link.text)).to_string(),
        None => link.text.trim().to_owned(),
    };
    if link.large.is_some() {
        return gpui::A11y::labeled(gpui::Role::Button, name)
            .description(text!("reader-picture-opens"));
    }
    let a11y = gpui::A11y::labeled(gpui::Role::Link, name);
    match &link.target.web {
        Some(address) => a11y.description(address.clone()),
        None => a11y,
    }
}

/// On macOS the page is web content: VoiceOver says "2 editable denominator" for a group with a
/// name, and does not stop at a part that has a value and no name. So the group there has no name
/// and holds one text.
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

/// VoiceOver reads a heading, a link, or a formula as one element. With the key, the element stays
/// in a new layout and when the focus handle of a link comes or goes, and VoiceOver stays on it.
fn with_key(a11y: gpui::A11y, key: Option<u64>) -> gpui::A11y {
    match key {
        Some(key) => a11y.key(key),
        None => a11y,
    }
}

/// No node of the structure has a click action (`A11y::plain`). A generic container gets none.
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
            let role = match header {
                Some(CellHeader::Column) => Role::ColumnHeader,
                Some(CellHeader::Row) => Role::RowHeader,
                None => Role::Cell,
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

struct PageGift<'a> {
    page: &'a Page,
    runs: &'a PageRuns,
    links: &'a [CanvasLink],
    formulas: &'a [SpokenFormula],
    origin: Point<Pixels>,
    bounds: Bounds<Pixels>,
    chapter: Option<u32>,
    index: usize,
    /// `BlankLine::number`.
    blank: Option<usize>,
}

impl PageGift<'_> {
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
                    let a11y = with_key(link_a11y(&link.link), piece.run.key);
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
            // The node has no name: in a read-all, VoiceOver says the name of a group and then its
            // text.
            if let Some(formula) = piece.formula.and_then(|k| self.formulas.get(k)) {
                let math = with_key(gpui::A11y::new(gpui::Role::Math).plain(), piece.run.key);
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

    fn give(&self, structure: Option<&PageStructure>, window: &mut Window) {
        if let Some(number) = self.blank
            && let Some(piece) = no_text_piece(self.page, self.chapter, number, self.bounds)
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
                    let mut a11y = part_a11y(role);
                    if matches!(role, PartRole::Heading { .. }) {
                        let mut inner = parts[at..].iter();
                        let first = match inner.find(|part| !matches!(part, PagePart::Open(_))) {
                            Some(PagePart::Line(i)) => {
                                runs.get(*i).and_then(|r| r.as_ref()?.first())
                            }
                            _ => None,
                        };
                        a11y = with_key(a11y, first.and_then(|piece| piece.run.key));
                    }
                    window.a11y_begin(&a11y, boxes[at].unwrap_or(self.bounds));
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
                    // A screen reader that asks to scroll the image into view ("find next image" of
                    // VoiceOver) turns to its page.
                    let name = picture_name(label.as_deref());
                    let mut image = gpui::A11y::labeled(gpui::Role::Image, name).plain();
                    let link = self
                        .links
                        .iter()
                        .find(|link| link.link.picture == Some(*index));
                    let mut link_node = link.map(|link| link_a11y(&link.link));
                    if let Some(chapter) = self.chapter {
                        let picture = PicturePlace {
                            page: self.index,
                            number: *index,
                        };
                        let key = picture_key(chapter, picture);
                        image = image.reach(key);
                        link_node = link_node.map(|node| node.key(key).reach(key));
                    }
                    let bounds = image_bounds(*index).unwrap_or(self.bounds);
                    if let Some(node) = &link_node {
                        match link.and_then(|link| link.focus.as_ref()) {
                            Some(focus) => window.a11y_begin_focused(node, bounds, focus),
                            None => window.a11y_begin(node, bounds),
                        }
                    }
                    window.a11y_begin(&image, bounds);
                    window.a11y_end();
                    if link_node.is_some() {
                        window.a11y_end();
                    }
                }
            }
        }
        close_link(&mut open_link, window);
    }
}

/// Each chapter is a node of its own (`document_key`), because VoiceOver keeps the menus of its
/// rotor for the node.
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

/// The pages before and after count too: a word that breaks at the edge joins with its rest there
/// ([`join_pages`]).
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

type RunsOfPage = Rc<(PageRuns, Vec<SpokenFormula>)>;

/// It holds no font, size, or spacing: a change of one gives a new layout.
struct RunsKey {
    chapter: u32,
    index: usize,
    layout: Weak<ChapterLayout>,
    render: Option<Weak<RenderChapter>>,
    selection: Option<std::ops::Range<u32>>,
    links: Vec<PageLink>,
}

impl RunsKey {
    fn is_of(
        &self,
        canvas: &PageCanvas,
        text: &ChapterText,
        index: usize,
        links: &[CanvasLink],
    ) -> bool {
        let render = canvas.structure.as_ref().map(|s| Arc::as_ptr(&s.chapter));
        self.chapter == text.chapter
            && self.index == index
            && self.layout.as_ptr() == Arc::as_ptr(&text.layout)
            && self.render.as_ref().map(Weak::as_ptr) == render
            && self.selection == canvas.selection
            && self.links.iter().eq(links.iter().map(|l| &l.link))
    }
}

/// The runs of the pages of the last frames: a frame that changes no page does not make them again.
#[derive(Default)]
pub(super) struct KeptRuns(VecDeque<(RunsKey, RunsOfPage)>);

impl KeptRuns {
    /// A spread and the spread that a turn goes to, or the pages of a small view scroll.
    const MOST: usize = 6;

    fn keep(&mut self, key: RunsKey, runs: RunsOfPage) {
        self.0.truncate(Self::MOST - 1);
        self.0.push_front((key, runs));
    }
}

impl PageCanvas {
    fn runs_of_shown_page(
        &self,
        text: &ChapterText,
        index: usize,
        page: &Page,
        links: &[CanvasLink],
        window: &mut Window,
    ) -> RunsOfPage {
        let kept = self
            .shapes
            .borrow()
            .runs
            .0
            .iter()
            .find(|(key, _)| key.is_of(self, text, index, links))
            .map(|(_, runs)| runs.clone());
        if let Some(runs) = kept {
            return runs;
        }
        let runs = Rc::new(self.page_runs(text, index, page, links, true, window));
        let key = RunsKey {
            chapter: text.chapter,
            index,
            layout: Arc::downgrade(&text.layout),
            render: self.structure.as_ref().map(|s| Arc::downgrade(&s.chapter)),
            selection: self.selection.clone(),
            links: links.iter().map(|l| l.link.clone()).collect(),
        };
        self.shapes.borrow_mut().runs.keep(key, runs.clone());
        runs
    }

    pub(super) fn give_structure(
        &self,
        page: &Page,
        own: Option<&OwnPage>,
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
            chapter: own.map(|own| own.chapter),
            index: own.map_or(0, |own| own.index),
            blank: match own {
                Some(own) => blank_number(&own.layout.pages, own.index),
                None => Some(0),
            },
        }
        .give(self.structure.as_ref(), window);
        if let Some(own) = own {
            let render = structure.map(|s| s.chapter.clone());
            let on_reach = own.on_reach.clone();
            give_reach(
                own.chapter,
                own.layout.clone(),
                render,
                None,
                on_reach,
                window,
            );
        }
        window.a11y_end();
    }

    fn page_formulas(&self, page: &Page) -> Vec<SpokenFormula> {
        match &self.structure {
            Some(structure) => spoken_formulas(&structure.chapter, page),
            None => Vec::new(),
        }
    }

    fn page_runs(
        &self,
        text: &ChapterText,
        index: usize,
        page: &Page,
        links: &[CanvasLink],
        shows: bool,
        window: &mut Window,
    ) -> (PageRuns, Vec<SpokenFormula>) {
        let formulas = self.page_formulas(page);
        let mut runs = self.lines_runs(text, &page.lines, links, &formulas, shows, window);
        self.join_page_after(text, index, &mut runs, window);
        join_hyphenated(&page.lines, &mut runs, Some(text.chapter));
        self.leave_word_of_page_before(text, index, &mut runs, window);
        (runs, formulas)
    }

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
                let shaped: Vec<ShapedFragment> = line
                    .fragments
                    .iter()
                    .chain(&line.hyphen)
                    .map(|fragment| {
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
        self.lines_runs(text, lines, &links, &formulas, false, window)
    }

    fn first_line_with_whole_word(
        &self,
        text: &ChapterText,
        index: usize,
        window: &mut Window,
    ) -> Option<Vec<Piece>> {
        let page = text.layout.pages.get(index)?;
        let end = page.lines.iter().position(|line| !is_middle_of_word(line));
        let count = end.map_or(page.lines.len(), |end| end + 1);
        let mut runs = self.edge_runs(text, page, 0..count, window);
        if end.is_none() {
            self.join_page_after(text, index, &mut runs, window);
        }
        join_hyphenated(&page.lines, &mut runs, Some(text.chapter));
        runs.into_iter().next().flatten()
    }

    fn join_page_after(
        &self,
        text: &ChapterText,
        index: usize,
        runs: &mut PageRuns,
        window: &mut Window,
    ) {
        let pages = &text.layout.pages;
        if let (Some(page), Some(after)) = (pages.get(index), pages.get(index + 1))
            && let (Some(last), Some(first)) = (page.lines.last(), after.lines.first())
            && last.breaks_word_into(first)
            && let Some(last_pieces) = runs.last_mut()
        {
            let mut pieces = self.first_line_with_whole_word(text, index + 1, window);
            join_pages(last, last_pieces, first, &mut pieces, Some(text.chapter));
        }
    }

    fn leave_word_of_page_before(
        &self,
        text: &ChapterText,
        index: usize,
        runs: &mut PageRuns,
        window: &mut Window,
    ) {
        let pages = &text.layout.pages;
        if let Some(page) = pages.get(index)
            && let Some(before) = index.checked_sub(1).and_then(|at| pages.get(at))
            && let (Some(last), Some(first)) = (before.lines.last(), page.lines.first())
            && last.breaks_word_into(first)
            && let Some(first_pieces) = runs.first_mut()
        {
            let count = before.lines.len();
            let mut pieces = self
                .edge_runs(text, before, count - 1..count, window)
                .pop()
                .flatten();
            join_pages(last, &mut pieces, first, first_pieces, Some(text.chapter));
        }
    }

    /// A page that does not show is not shaped, and it keeps its nodes from frame to frame: only
    /// its place is new. So a frame of a chapter of 100 pages costs as much as a frame of a short
    /// one.
    pub(super) fn give_chapter(
        &self,
        text: &ChapterText,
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
        let layout = text.layout.clone();
        let render = structure.map(|s| s.chapter.clone());
        let local = Bounds::new(point(px(0.), px(0.)), bounds.size);
        let mut caret: Option<(u64, usize)> = None;
        // The caret at the start of a line whose first word went to the line before: it wins over
        // the run that holds the word.
        let mut line_caret: Option<(u64, usize)> = None;
        let mut reads_on: Option<(u64, usize)> = None;
        let cursor_line = match text.cursor {
            Some(CursorAt::Line(offset)) => Some(offset),
            _ => None,
        };
        let mut cursor: Option<(u64, usize)> = None;
        let last = text.layout.pages.len().saturating_sub(1);
        let mut end_run: Option<(u64, usize)> = None;
        for (index, page) in text.layout.pages.iter().enumerate() {
            let (x, y) = text.places.get(index).copied().unwrap_or((0.0, 0.0));
            let by = bounds.origin + point(px(x), px(y));
            let shown = if index == text.own {
                Some(self.links.as_slice())
            } else {
                let other = text.shown.iter().find(|(i, _)| *i == index);
                other.map(|(_, links)| links.as_slice())
            };
            let part =
                gpui::A11y::new(gpui::Role::GenericContainer).key(page_key(text.chapter, index));
            let Some(links) = shown else {
                window.a11y_begin_moved(&part, local, by);
                window.a11y_cached(
                    page_key(text.chapter, index),
                    page_stamp(&text.layout.pages, index, structure),
                    |window| {
                        let links: Vec<CanvasLink> = page_links(page)
                            .into_iter()
                            .map(|link| CanvasLink { link, focus: None })
                            .collect();
                        let (runs, formulas) =
                            self.page_runs(text, index, page, &links, false, window);
                        PageGift {
                            page,
                            runs: &runs,
                            links: &links,
                            formulas: &formulas,
                            origin: point(px(0.), px(0.)),
                            bounds: local,
                            chapter: Some(text.chapter),
                            index,
                            blank: blank_number(&text.layout.pages, index),
                        }
                        .give(structure, window);
                    },
                );
                window.a11y_end();
                continue;
            };
            let kept = self.runs_of_shown_page(text, index, page, links, window);
            let (page_runs, page_formulas) = &*kept;
            if line_caret.is_none() {
                line_caret = caret_at_line_start(page_runs, text.caret);
            }
            let number = blank_number(&text.layout.pages, index);
            let caret_on_page = |caret: Option<u32>| {
                let blank = || no_text_caret(page, text.chapter, number?, caret);
                caret_in(page_runs, caret).or_else(blank)
            };
            if caret.is_none() && text.blank_caret.is_none_or(|page| page == index) {
                caret = caret_on_page(text.caret);
            }
            if reads_on.is_none() && text.reads_on_from.is_some() {
                reads_on = caret_on_page(text.reads_on_from);
            }
            if cursor.is_none() && cursor_line.is_some() {
                cursor = line_after_broken_word(page_runs, cursor_line)
                    .or_else(|| caret_on_page(cursor_line));
            }
            if index == last {
                end_run = run_end(page_runs);
            }
            window.a11y_begin_moved(&part, local, by);
            PageGift {
                page,
                runs: page_runs,
                links,
                formulas: page_formulas,
                origin: point(px(0.), px(0.)),
                bounds: local,
                chapter: Some(text.chapter),
                index,
                blank: number,
            }
            .give(structure, window);
            window.a11y_end();
        }
        let caret = line_caret
            .or(caret)
            .or_else(|| end_run.filter(|_| caret_at_end(&text.layout, text.caret)));
        let cursor = cursor.or_else(|| end_run.filter(|_| caret_at_end(&text.layout, cursor_line)));
        let caret_beyond = |offset: Option<u32>| {
            let offset = offset?;
            let index = text.layout.page_for_offset(offset);
            let page = text.layout.pages.get(index)?;
            let blank = || {
                let number = blank_number(&text.layout.pages, index)?;
                no_text_caret(page, text.chapter, number, Some(offset))
            };
            let before = index
                .checked_sub(1)
                .and_then(|at| text.layout.pages.get(at));
            let formulas = self.page_formulas(page);
            let before = before.map(|b| (&**b, self.page_formulas(b)));
            let before = before.as_ref().map(|(b, formulas)| (*b, &formulas[..]));
            caret_in_layout(before, (page, &formulas), offset, text.chapter).or_else(blank)
        };
        if let Some((key, character)) = caret.or_else(|| caret_beyond(text.caret)) {
            window.a11y_caret_at(key, character);
        }
        if let Some((key, _)) = reads_on.or_else(|| caret_beyond(text.reads_on_from)) {
            window.a11y_reads_on_from(key);
        }
        let asked = match text.cursor {
            Some(CursorAt::Picture(picture)) => Some(picture_key(text.chapter, picture)),
            Some(CursorAt::Blank(line)) => Some(blank_key(text.chapter, line)),
            _ => cursor
                .or_else(|| caret_beyond(cursor_line))
                .map(|(key, _)| key),
        };
        if let Some(key) = asked {
            window.a11y_cursor_goes_to(key);
        }
        give_reach(text.chapter, layout, render, asked, on_reach, window);
        window.a11y_end();
    }
}

fn give_reach(
    chapter: u32,
    layout: Arc<ChapterLayout>,
    render: Option<Arc<RenderChapter>>,
    asked: Option<u64>,
    on_reach: OnReach,
    window: &mut Window,
) {
    window.a11y_on_reach(move |reach, window, cx| {
        let blank = blank_place(reach.key);
        let at = match picture_place(reach.key) {
            Some((_, picture)) => CursorAt::Picture(picture),
            None if blank_page(&layout.pages, blank).is_some() => CursorAt::Blank(blank),
            None => CursorAt::Line(run_place(reach.key).1),
        };
        if !reach.caret && Some(reach.key) == asked {
            on_reach(chapter, Reached::Asked(at), window, cx);
            return;
        }
        let at = match at {
            CursorAt::Line(start) => {
                let render = render.as_deref();
                let offset = reached_offset(&layout.pages, render, start, reach.character);
                CursorAt::Line(offset)
            }
            at => at,
        };
        let puts_caret = reach.caret;
        on_reach(chapter, Reached::Node { at, puts_caret }, window, cx);
    });
}

fn blank_number(pages: &[Arc<Page>], index: usize) -> Option<usize> {
    blank_line(pages, index).map(|line| line.number)
}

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

fn caret_at_line_start(runs: &PageRuns, caret: Option<u32>) -> Option<(u64, usize)> {
    let caret = caret?;
    runs.iter()
        .flatten()
        .flatten()
        .find(|piece| piece.line_start == Some(caret))
        .and_then(|piece| piece.run.key)
        .map(|key| (key, 0))
}

/// The line that shows the rest of a broken word, if `offset` is in that rest: the run of the word is
/// on the line before, which can be on the page before.
fn line_after_broken_word(runs: &PageRuns, offset: Option<u32>) -> Option<(u64, usize)> {
    let offset = offset?;
    let rest = |piece: &&Piece| Some(piece.line_start?..piece.start()?);
    runs.iter()
        .flatten()
        .flatten()
        .find(|piece| rest(piece).is_some_and(|rest| rest.contains(&offset)))
        .and_then(|piece| piece.run.key)
        .map(|key| (key, 0))
}

fn run_end(runs: &PageRuns) -> Option<(u64, usize)> {
    runs.iter()
        .flatten()
        .flatten()
        .rev()
        .find_map(|piece| Some((piece.run.key?, piece.run.text.chars().count())))
}

/// Say All of Orca ends with its caret after the last character, and no run holds that offset.
fn caret_at_end(layout: &ChapterLayout, caret: Option<u32>) -> bool {
    let end = layout
        .pages
        .last()
        .filter(|_| layout.complete)
        .map(|page| page.end);
    caret.zip(end).is_some_and(|(caret, end)| caret >= end)
}

type SpokenPage<'a> = (&'a Page, &'a [SpokenFormula]);

/// The runs must start where [`line_pieces`], [`join_hyphenated`], and [`join_pages`] start them.
fn caret_in_layout(
    before: Option<SpokenPage>,
    (page, formulas): SpokenPage,
    caret: u32,
    chapter: u32,
) -> Option<(u64, usize)> {
    type LinkAndFormula = (Option<usize>, Option<u32>);
    let (before, before_formulas) = before.unzip();
    // From the line before the first line of the last word: its hyphen decides where the run of that
    // first line starts.
    let before_lines = before.map_or(&[][..], |b| {
        let word = b.lines.iter().rposition(|line| !is_middle_of_word(line));
        b.lines
            .get(word.unwrap_or(0).saturating_sub(1)..)
            .unwrap_or_default()
    });
    let before_links = before.map(page_links).unwrap_or_default();
    let links = page_links(page);
    let lines = before_lines
        .iter()
        .map(|line| (line, &before_links, before_formulas.unwrap_or_default()))
        .chain(page.lines.iter().map(|line| (line, &links, formulas)));
    let mut run_before: Option<u32> = None;
    let mut previous: Option<&Line> = None;
    for (line, links, formulas) in lines {
        let link_at = |offset: u32| links.iter().position(|l| l.range.contains(&offset));
        let formula_at = |offset: u32| {
            let formula = formulas.iter().find(|f| f.range.contains(&offset))?;
            Some(formula.range.start)
        };
        let mut start: Option<(u32, LinkAndFormula)> = None;
        let hyphen = previous.is_some_and(|p| p.breaks_word_into(line));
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
            let word = run_before.map(|first| (run_key(chapter, first), (caret - first) as usize));
            let rest = line
                .fragments
                .iter()
                .map(|f| f.start.max(to))
                .find(|s| line.fragments.iter().any(|f| f.start <= *s && *s < f.end()))
                .map(|s| (run_key(chapter, s), 0));
            return if caret > from {
                word.or(rest)
            } else {
                rest.or(word)
            };
        }
        for (k, fragment) in line.fragments.iter().enumerate() {
            let link = fragment.link.as_ref().and_then(|_| link_at(fragment.start));
            let from = match carried {
                Some((_, to)) if k == 0 => to,
                _ => fragment.start,
            };
            let end = fragment.end();
            if from >= end {
                continue;
            }
            let formula = formula_at(fragment.start);
            if start.is_none_or(|(_, of)| of != (link, formula)) {
                start = Some((formula.unwrap_or(from), (link, formula)));
            }
            if let Some((first, _)) = start
                && from <= caret
                && caret < end
            {
                let character = formula.map_or((caret - first) as usize, |_| 0);
                return Some((run_key(chapter, first), character));
            }
        }
        run_before = match start {
            Some((first, _)) => Some(first),
            None => run_before.filter(|_| carried.is_some()),
        };
        previous = Some(line);
    }
    None
}

#[cfg(test)]
#[path = "canvas_a11y_tests.rs"]
mod tests;
