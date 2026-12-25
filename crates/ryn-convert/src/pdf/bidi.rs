use std::ops::Range;

use unicode_bidi::{BidiClass, bidi_class};
use unicode_normalization::char::is_combining_mark;

use super::flow::is_cell_gap;
use super::layout::{Line, Piece};

/// A line can have the other direction than its page if it has more than this many times as many
/// letters of the other direction: a Hebrew line can hold a long Latin name.
const OTHER_LETTERS: usize = 3;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Class {
    Left,
    Right,
    Arabic,
    Number,
    Separator,
    Sign,
    Unit,
    Cell,
    Other,
}

fn class(c: char) -> Class {
    match bidi_class(c) {
        BidiClass::L => Class::Left,
        BidiClass::R => Class::Right,
        BidiClass::AL => Class::Arabic,
        BidiClass::EN | BidiClass::AN => Class::Number,
        BidiClass::CS => Class::Separator,
        BidiClass::ES => Class::Sign,
        BidiClass::ET => Class::Unit,
        _ => Class::Other,
    }
}

fn is_right(class: Class) -> bool {
    matches!(class, Class::Right | Class::Arabic)
}

fn is_right_to_left(c: char) -> bool {
    c >= '\u{590}' && is_right(class(c))
}

pub fn reads_from_the_right<'a>(texts: impl Iterator<Item = &'a str> + Clone) -> bool {
    let letters = |test: fn(char) -> bool| {
        let chars = texts.clone().flat_map(str::chars);
        chars.filter(|c| test(*c)).count()
    };
    let right = letters(is_right_to_left);
    right > 0 && right > letters(|c| c.is_alphabetic() && !is_right_to_left(c))
}

struct Glyph {
    text: String,
    class: Class,
    /// The index of its piece. `None`: a gap between two pieces.
    source: Option<usize>,
    /// These two move with the order of the glyphs; `start` and `end` stay the place on the page.
    x0: f64,
    x1: f64,
    start: f64,
    end: f64,
    left_to_right: bool,
}

impl Glyph {
    fn new(text: String, class: Class, source: Option<usize>, (a, b): (f64, f64)) -> Glyph {
        let (x0, x1) = (a.min(b), a.max(b));
        Glyph {
            text,
            class,
            source,
            x0,
            x1,
            start: x0,
            end: x1,
            left_to_right: false,
        }
    }

    fn bracket(&self) -> Option<char> {
        self.text
            .chars()
            .next()
            .filter(|c| other_bracket(*c).is_some())
    }

    fn is_space(&self) -> bool {
        self.text.trim().is_empty()
    }
}

/// In a mirrored piece, the text still goes from the left to the right of the page, so its starts
/// go down.
fn glyphs_of(piece: &Piece, source: usize, mirrored: bool) -> Vec<Glyph> {
    let (near, far) = if mirrored {
        (piece.x1, piece.x0)
    } else {
        (piece.x0, piece.x1)
    };
    let mut parts: Vec<(String, Class, f64)> = Vec::new();
    let mut marks: Vec<char> = Vec::new();
    let mut previous = None;
    for (i, c) in piece.text.chars().enumerate() {
        let start = piece.starts.get(i).copied();
        // The letters of one glyph share its start, and they are in the order of reading already.
        let same_glyph = start.is_some() && start == previous && marks.is_empty();
        previous = start;
        if let Some((text, class, _)) = parts.last_mut()
            && (same_glyph || (is_combining_mark(c) && *class == Class::Left))
        {
            text.push(c);
        } else if is_combining_mark(c) {
            // From the left, the marks of a right-to-left letter come before it.
            marks.push(c);
        } else {
            let mut text = String::from(c);
            text.extend(marks.drain(..).rev());
            parts.push((text, class(c), start.map_or(near, f64::from)));
        }
    }
    if !marks.is_empty() {
        let text: String = marks.drain(..).rev().collect();
        match parts.last_mut() {
            Some((letter, ..)) => letter.push_str(&text),
            None => {
                let foreign = text.starts_with(|c| ('\u{590}'..'\u{900}').contains(&c));
                let class = if foreign { Class::Right } else { Class::Left };
                parts.push((text, class, near));
            }
        }
    }
    let ends: Vec<f64> = parts.iter().skip(1).map(|part| part.2).collect();
    let mut glyphs: Vec<Glyph> = parts
        .into_iter()
        .zip(ends.into_iter().chain([far]))
        .map(|((text, class, start), end)| Glyph::new(text, class, Some(source), (start, end)))
        .collect();
    if mirrored {
        glyphs.reverse();
    }
    glyphs
}

fn glyphs_of_line(line: &Line, mirrored: bool) -> Vec<Glyph> {
    let mut out: Vec<Glyph> = Vec::new();
    let mut end = f64::MIN;
    for (k, piece) in line.pieces.iter().enumerate() {
        let class = if is_cell_gap(piece.x0 - end, line.size) {
            Class::Cell
        } else {
            Class::Other
        };
        if k > 0 && (piece.space_before || class == Class::Cell) {
            out.push(Glyph::new(" ".into(), class, None, (end, piece.x0)));
        }
        out.extend(glyphs_of(piece, k, mirrored));
        end = end.max(piece.x1);
    }
    out
}

fn flip(glyphs: &mut [Glyph]) {
    let low = glyphs.iter().map(|g| g.x0).fold(f64::MAX, f64::min);
    let high = glyphs.iter().map(|g| g.x1).fold(f64::MIN, f64::max);
    glyphs.reverse();
    for glyph in glyphs {
        (glyph.x0, glyph.x1) = (low + high - glyph.x1, low + high - glyph.x0);
        std::mem::swap(&mut glyph.start, &mut glyph.end);
        glyph.left_to_right = !glyph.left_to_right;
    }
}

fn stretches<T>(items: &[T], ends: impl Fn(&T) -> bool) -> Vec<Range<usize>> {
    let mut out = Vec::new();
    let mut start = 0;
    for (i, item) in items.iter().enumerate() {
        if ends(item) {
            out.push(start..i);
            start = i + 1;
        }
    }
    out.push(start..items.len());
    out
}

fn from_first_to_last(
    glyphs: &[Glyph],
    stretch: &Range<usize>,
    test: impl Fn(Class) -> bool,
) -> Option<Range<usize>> {
    let part = &glyphs[stretch.clone()];
    let first = part.iter().position(|g| test(g.class))?;
    let last = part.iter().rposition(|g| test(g.class))?;
    Some(stretch.start + first..stretch.start + last + 1)
}

/// The number of a list item is not a part of the Latin word after it.
fn list_mark(glyphs: &[Glyph]) -> Option<usize> {
    let class = |i: usize| glyphs.get(i).map(|g| g.class);
    let mut end = 0;
    while class(end) == Some(Class::Number)
        || (end > 0
            && class(end) == Some(Class::Separator)
            && class(end + 1) == Some(Class::Number))
    {
        end += 1;
    }
    let is_mark = end > 0
        && glyphs
            .get(end)
            .is_some_and(|g| matches!(g.text.as_str(), "." | "(" | ")"))
        && glyphs.get(end + 1).is_some_and(Glyph::is_space);
    is_mark.then_some(end)
}

/// For `glyphs` in right-to-left order. A pair of brackets around a right-to-left letter belongs to
/// the right-to-left text: `apart` gets its two places. Each other bracket gets its partner.
fn pair_brackets(glyphs: &[Glyph], apart: &mut [bool]) -> Vec<Option<usize>> {
    let mut partners = vec![None; glyphs.len()];
    let mut open: Vec<(usize, char, usize)> = Vec::new();
    let mut foreign = 0;
    for (i, glyph) in glyphs.iter().enumerate().rev() {
        foreign += usize::from(is_right(glyph.class));
        let Some(bracket) = glyph.bracket() else {
            continue;
        };
        if opens(bracket) {
            open.push((i, bracket, foreign));
        } else if let Some((k, _, before)) =
            open.pop_if(|(_, open, _)| other_bracket(*open) == Some(bracket))
        {
            if before == foreign {
                (partners[i], partners[k]) = (Some(k), Some(i));
            } else {
                (apart[i], apart[k]) = (true, true);
            }
        }
    }
    partners
}

fn left_to_right_parts(glyphs: &[Glyph]) -> Vec<Range<usize>> {
    let mut apart: Vec<bool> = glyphs.iter().map(|g| is_right(g.class)).collect();
    let partners = pair_brackets(glyphs, &mut apart);
    if let Some(mark) = list_mark(glyphs) {
        apart[mark] = true;
    }
    let mut out = Vec::new();
    let mut after_arabic = false;
    for stretch in stretches(&apart, |apart| *apart) {
        match stretch.start.checked_sub(1).map(|i| glyphs[i].class) {
            Some(Class::Arabic) => after_arabic = true,
            Some(Class::Right) => after_arabic = false,
            _ => {}
        }
        if glyphs[stretch.clone()]
            .iter()
            .any(|g| g.class == Class::Left)
        {
            let test = |c| matches!(c, Class::Left | Class::Number);
            let Some(part) = from_first_to_last(glyphs, &stretch, test) else {
                continue;
            };
            let brackets = partners[part.clone()].iter().flatten();
            let (first, last) = brackets.fold((part.start, part.end - 1), |(first, last), &k| {
                (first.min(k), last.max(k))
            });
            out.push(first..last + 1);
        } else {
            numbers(glyphs, stretch, after_arabic, &mut out);
        }
    }
    out
}

/// After an Arabic letter, the Unicode algorithm does not join a hyphen or a percent sign to a
/// number.
fn numbers(
    glyphs: &[Glyph],
    stretch: Range<usize>,
    after_arabic: bool,
    out: &mut Vec<Range<usize>>,
) {
    let class = |i: usize| (i < stretch.end).then(|| glyphs[i].class);
    let joins = |c| match c {
        Some(Class::Separator) => true,
        Some(Class::Sign) => !after_arabic,
        _ => false,
    };
    let unit = |c| c == Some(Class::Unit) && !after_arabic;
    let mut free = stretch.start;
    let mut i = stretch.start;
    while i < stretch.end {
        if class(i) != Some(Class::Number) {
            i += 1;
            continue;
        }
        let mut first = i;
        while first > free && unit(class(first - 1)) {
            first -= 1;
        }
        let mut end = i + 1;
        loop {
            if class(end) == Some(Class::Number) {
                end += 1;
            } else if joins(class(end)) && class(end + 1) == Some(Class::Number) {
                end += 2;
            } else {
                break;
            }
        }
        while unit(class(end)) {
            end += 1;
        }
        out.push(first..end);
        (free, i) = (end, end);
    }
}

fn other_bracket(c: char) -> Option<char> {
    Some(match c {
        '(' => ')',
        ')' => '(',
        '[' => ']',
        ']' => '[',
        '{' => '}',
        '}' => '{',
        '<' => '>',
        '>' => '<',
        '«' => '»',
        '»' => '«',
        '‹' => '›',
        '›' => '‹',
        _ => return None,
    })
}

fn opens(bracket: char) -> bool {
    matches!(bracket, '(' | '[' | '{' | '<' | '«' | '‹')
}

/// In right-to-left text, the glyph ")" opens a bracket. Most PDFs give the text of the glyph, and
/// some give the bracket that it means. The space beside each bracket shows which: above 0, the
/// text has more brackets that are correct.
fn correct_brackets(glyphs: &[Glyph]) -> i64 {
    let is_space = |i: Option<usize>| i.and_then(|i| glyphs.get(i)).is_none_or(Glyph::is_space);
    let brackets = glyphs.iter().enumerate().filter(|(_, g)| !g.left_to_right);
    brackets
        .filter_map(|(i, glyph)| Some((i, glyph.bracket()?)))
        .map(|(i, bracket)| {
            let (before, after) = (is_space(i.checked_sub(1)), is_space(Some(i + 1)));
            if before == after {
                0
            } else if before == opens(bracket) {
                1
            } else {
                -1
            }
        })
        .sum()
}

/// `right_to_left` gets the index of each piece that reads from the right to the left.
fn pieces_of(glyphs: Vec<Glyph>, old: &[Piece], right_to_left: &mut Vec<usize>) -> Vec<Piece> {
    let mut out: Vec<Piece> = Vec::new();
    let mut previous: Option<(Option<usize>, bool, f64)> = None;
    let mut space: Option<Glyph> = None;
    for glyph in glyphs {
        if glyph.is_space() {
            space = Some(glyph);
            continue;
        }
        let Some(source) = glyph.source.and_then(|k| old.get(k)) else {
            continue;
        };
        let joins = previous.is_some_and(|(source, left_to_right, _)| {
            source == glyph.source && left_to_right == glyph.left_to_right
        }) && space.as_ref().is_none_or(|s| s.source == glyph.source);
        if !joins {
            if let (Some(piece), Some((_, _, end))) = (out.last_mut(), previous) {
                piece.starts.push(end as f32);
            }
            if !glyph.left_to_right {
                right_to_left.push(out.len());
            }
            out.push(Piece {
                text: String::new(),
                x0: glyph.x0,
                x1: glyph.x1,
                size: source.size,
                baseline: source.baseline,
                face: source.face.clone(),
                script: source.script,
                space_before: previous.is_some() && space.is_some(),
                starts: Vec::new(),
                links: Vec::new(),
            });
        }
        let piece = out.last_mut().expect("the branch above adds a piece");
        if joins && let Some(space) = &space {
            piece.text.push(' ');
            piece.starts.push(space.start as f32);
        }
        let letters = glyph.text.chars().count();
        piece
            .starts
            .extend(std::iter::repeat_n(glyph.start as f32, letters));
        piece.text.push_str(&glyph.text);
        piece.x1 = piece.x1.max(glyph.x1);
        previous = Some((glyph.source, glyph.left_to_right, glyph.end));
        space = None;
    }
    if let (Some(piece), Some((_, _, end))) = (out.last_mut(), previous) {
        piece.starts.push(end as f32);
    }
    out
}

/// `mirrored`: `glyphs` start at the right of the page.
fn reorder_cell(glyphs: &mut [Glyph], mirrored: bool) {
    let count = |test: fn(Class) -> bool| glyphs.iter().filter(|g| test(g.class)).count();
    let left = count(|c| c == Class::Left);
    let right = count(is_right);
    let from_the_right = if mirrored {
        // A sentence in Latin letters can hold a Hebrew word, but seldom at one of its ends.
        let mut letters = glyphs
            .iter()
            .map(|g| g.class)
            .filter(|c| *c == Class::Left || is_right(*c));
        let ends = [letters.next(), letters.next_back()];
        left <= OTHER_LETTERS * right
            || ends.into_iter().flatten().any(is_right)
            || list_mark(glyphs).is_some()
    } else {
        right > OTHER_LETTERS * left
    };
    if from_the_right != mirrored {
        flip(glyphs);
    }
    for glyph in &mut *glyphs {
        glyph.left_to_right = !from_the_right;
    }
    if from_the_right {
        for part in left_to_right_parts(glyphs) {
            flip(&mut glyphs[part]);
        }
    } else {
        for stretch in stretches(glyphs, |g| g.class == Class::Left) {
            let Some(part) = from_first_to_last(glyphs, &stretch, is_right) else {
                continue;
            };
            let part = &mut glyphs[part];
            flip(part);
            for inner in left_to_right_parts(part) {
                flip(&mut part[inner]);
            }
        }
    }
}

/// `lines`: all lines of a page. Each piece gets the place that a piece of a left-to-right line
/// has, for the steps that measure indents and gaps. `mirrored`: see
/// [`ryn_formats::pdf::Frame::mirrored`].
pub fn reorder(lines: &mut [Line], mirrored: bool) {
    let mut correct = 0;
    let mut right_to_left: Vec<Vec<usize>> = vec![Vec::new(); lines.len()];
    for (line, right_to_left) in lines.iter_mut().zip(&mut right_to_left) {
        let mut chars = line.pieces.iter().flat_map(|p| p.text.chars());
        if !mirrored && !chars.any(is_right_to_left) {
            continue;
        }
        let mut glyphs = glyphs_of_line(line, mirrored);
        // The cells of a table keep the order of the page, so that each stays in its column.
        for cell in stretches(&glyphs, |g| g.class == Class::Cell) {
            reorder_cell(&mut glyphs[cell], mirrored);
        }
        correct += correct_brackets(&glyphs);
        line.pieces = pieces_of(glyphs, &line.pieces, right_to_left);
    }
    if correct > 0 {
        return;
    }
    for (line, right_to_left) in lines.iter_mut().zip(right_to_left) {
        for k in right_to_left {
            let text = &mut line.pieces[k].text;
            if text.contains(|c| other_bracket(c).is_some()) {
                let turned = text.chars().map(|c| other_bracket(c).unwrap_or(c));
                *text = turned.collect();
            }
        }
    }
}
