use ryn_formats::pdf::{FontFace, Frame, PageContent, TextSpan, VERTICAL_BASELINE};
use ryn_text::line_break::breaks_between_characters;
use std::borrow::Cow;
use std::ops::Range;
use std::sync::Arc;
use unicode_normalization::UnicodeNormalization;

use super::bidi;

const FRAGMENT_GAP: f64 = 0.8;
const SCRIPT_SIZE: f64 = 0.88;
/// Two lines of the text fit beside a letter of this many times their size.
const DROP_CAP_SIZE: f64 = 2.2;
/// One count for all steps, bands, and columns of a page. Real text needs some millions; a hostile
/// page can hold hundreds of thousands of spans.
const MAX_PAIR_CHECKS: usize = 20_000_000;
/// ISO 32000 limits a page to 14,400 units, so each real page has bins of one point. A wider page
/// gets wider bins, not more memory.
const MAX_GUTTER_BINS: usize = 16_384;

/// The [`Line::column`] of the horizontal text of a page of vertical text, and of the vertical text
/// of a page of horizontal text.
pub const OTHER_DIRECTION: usize = 2;
/// The most characters of horizontal text that stand in one place of a vertical column, such as the
/// two digits of a year.
const MAX_UPRIGHT_CHARS: usize = 4;

fn spend(checks: &mut usize, cost: usize) -> bool {
    *checks = checks.saturating_add(cost);
    *checks <= MAX_PAIR_CHECKS
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Script {
    Normal,
    Super,
    Sub,
}

#[derive(Debug, Clone)]
pub struct Piece {
    pub text: String,
    pub x0: f64,
    pub x1: f64,
    pub size: f64,
    pub baseline: f64,
    pub face: Arc<FontFace>,
    pub script: Script,
    pub space_before: bool,
    /// The start of each character of `text`, until `link_pieces` takes them. One more is the end
    /// of the last character, if that is not at `x1`.
    pub starts: Vec<f32>,
    /// In order: a range of bytes of `text`, and an index in the link list of the document.
    pub links: Vec<(Range<usize>, usize)>,
}

#[derive(Debug, Clone)]
pub struct Line {
    pub page: usize,
    pub x0: f64,
    pub x1: f64,
    pub baseline: f64,
    pub size: f64,
    pub pieces: Vec<Piece>,
    /// 0 for a line across a gutter or on a page without columns, [`OTHER_DIRECTION`], else 1:
    /// `column_x0` tells the columns apart.
    pub column: usize,
    pub column_x0: f64,
    pub column_x1: f64,
}

impl Line {
    pub fn top(&self) -> f64 {
        self.baseline - self.size * 0.8
    }

    pub fn text(&self) -> String {
        let mut out = String::new();
        for piece in &self.pieces {
            if piece.space_before && !out.is_empty() {
                out.push(' ');
            }
            out.push_str(&piece.text);
        }
        out
    }

    pub fn all_bold(&self) -> bool {
        let mut any = false;
        for piece in &self.pieces {
            if piece.text.chars().any(char::is_alphabetic) {
                if !piece.face.bold {
                    return false;
                }
                any = true;
            }
        }
        any
    }
}

#[derive(Debug, Clone)]
struct Fragment {
    x0: f64,
    x1: f64,
    baseline: f64,
    size: f64,
    pieces: Vec<Piece>,
}

impl Fragment {
    fn top(&self) -> f64 {
        self.baseline - self.size * 0.8
    }

    fn bottom(&self) -> f64 {
        self.baseline + self.size * 0.25
    }
}

fn main_rotation(spans: &[TextSpan]) -> u16 {
    let mut counts = [0usize; 4];
    for span in spans {
        let i = match span.rotation {
            0 => 0,
            90 => 1,
            180 => 2,
            270 => 3,
            _ => continue,
        };
        // An ideograph is about as wide as two Latin letters.
        let widths = span
            .text
            .chars()
            .map(|c| 1 + usize::from(breaks_between_characters(c)));
        counts[i] += widths.sum::<usize>();
    }
    let best = (0..4)
        .max_by_key(|&i| (counts[i], usize::from(i == 0)))
        .unwrap_or(0);
    [0, 90, 180, 270][best]
}

pub fn frame(content: &PageContent) -> Frame {
    let rotation = main_rotation(&content.spans);
    let spans = content.spans.iter().filter(|s| s.rotation == rotation);
    Frame {
        rotation,
        width: content.width,
        height: content.height,
        mirrored: bidi::reads_from_the_right(spans.map(|s| s.text.as_str())),
    }
}

fn horizontal_form(c: char) -> Option<char> {
    match c {
        '\u{FE19}' => Some('…'),
        '\u{FE30}' => Some('‥'),
        '\u{FE10}'..='\u{FE18}' | '\u{FE31}'..='\u{FE44}' | '\u{FE47}'..='\u{FE48}' => {
            let plain = std::iter::once(c).nfkc().next()?;
            // Chinese and Japanese text has the wide form of an ASCII sign.
            let wide = u32::from(plain) + 0xFEE0;
            if plain.is_ascii_graphic() {
                char::from_u32(wide)
            } else {
                Some(plain)
            }
        }
        _ => None,
    }
}

pub fn expand_ligatures(text: &str) -> String {
    if !text
        .chars()
        .any(|c| matches!(c, '\u{FB00}'..='\u{FB06}' | '\u{FB1D}'..='\u{FDF2}' | '\u{FE10}'..='\u{FE48}' | '\u{FE70}'..='\u{FEFC}'))
    {
        return text.to_owned();
    }
    let mut out = String::with_capacity(text.len() + 4);
    for c in text.chars() {
        match c {
            '\u{FB00}' => out.push_str("ff"),
            '\u{FB01}' => out.push_str("fi"),
            '\u{FB02}' => out.push_str("fl"),
            '\u{FB03}' => out.push_str("ffi"),
            '\u{FB04}' => out.push_str("ffl"),
            '\u{FB05}' | '\u{FB06}' => out.push_str("st"),
            // Unicode puts a space before a vowel sign that has a form of its own.
            '\u{FB1D}'..='\u{FDF2}' | '\u{FE70}'..='\u{FEFC}' => {
                out.extend(std::iter::once(c).nfkc().filter(|c| *c != ' '))
            }
            c => out.push(horizontal_form(c).unwrap_or(c)),
        }
    }
    out
}

fn piece(span: &TextSpan) -> Piece {
    let text = expand_ligatures(&span.text);
    let starts = if text == span.text {
        span.starts.clone()
    } else {
        span.text
            .chars()
            .zip(&span.starts)
            .flat_map(|(c, &x)| {
                let letters = expand_ligatures(c.encode_utf8(&mut [0; 4]));
                std::iter::repeat_n(x, letters.chars().count())
            })
            .collect()
    };
    Piece {
        text,
        x0: span.x0,
        x1: span.x1,
        size: span.size,
        baseline: span.baseline,
        face: span.face.clone(),
        script: Script::Normal,
        space_before: false,
        starts,
        links: Vec::new(),
    }
}

fn is_initial(text: &str, size: f64, other: f64) -> bool {
    size >= 1.6 * other
        && text.chars().filter(|c| c.is_alphabetic()).count() == 1
        && text.chars().count() <= 3
}

/// A formula with a large letter has no second line beside the letter.
fn is_beside_drop_cap<'a>(
    line: &Fragment,
    cap: &Fragment,
    mut near: impl Iterator<Item = &'a Fragment>,
) -> bool {
    let text: String = cap.pieces.iter().map(|p| p.text.as_str()).collect();
    let beside = |f: &Fragment| {
        cap.size >= DROP_CAP_SIZE * f.size
            && f.x0 >= cap.x1 - 0.5
            && f.x0 <= cap.x1 + 2.0 * f.size
            && f.baseline >= cap.top()
            && f.baseline <= cap.baseline + 0.1 * cap.size
    };
    is_initial(&text, cap.size, line.size)
        && text.chars().any(char::is_uppercase)
        && beside(line)
        && near.any(|f| beside(f) && (f.baseline - line.baseline).abs() >= 0.9 * line.size)
}

fn fragments(spans: &[&TextSpan]) -> Vec<Fragment> {
    let mut sorted: Vec<&TextSpan> = spans.to_vec();
    sorted.sort_by(|a, b| {
        a.baseline
            .total_cmp(&b.baseline)
            .then(a.x0.total_cmp(&b.x0))
    });
    let mut rows: Vec<(Vec<&TextSpan>, f64)> = Vec::new();
    for span in sorted {
        let joins = rows.last().is_some_and(|(row, reference)| {
            let baseline = row[0].baseline;
            (span.baseline - baseline).abs() <= 0.3 * reference.min(span.size)
        });
        if joins {
            let (row, reference) = rows
                .last_mut()
                .expect("`joins` is true only if a row exists");
            row.push(span);
            *reference = reference.max(span.size);
        } else {
            rows.push((vec![span], 0.0f64.max(span.size)));
        }
    }
    let mut out = Vec::new();
    for (mut row, _) in rows {
        row.sort_by(|a, b| a.x0.total_cmp(&b.x0));
        let mut current: Option<Fragment> = None;
        for span in row {
            if let Some(f) = &mut current {
                let gap = span.x0 - f.x1;
                let size = f.size.max(span.size);
                let initial = (f.pieces.len() == 1
                    && is_initial(&f.pieces[0].text, f.size, span.size))
                    || is_initial(&span.text, span.size, f.size);
                if gap < FRAGMENT_GAP * size && !initial {
                    let mut p = piece(span);
                    p.space_before =
                        gap > ryn_formats::pdf::WORD_GAP * size.min(f.size.max(span.size));
                    f.x1 = f.x1.max(span.x1);
                    f.size = f.size.max(span.size);
                    f.pieces.push(p);
                    continue;
                }
                out.push(current.take().expect("this branch has `Some` in `current`"));
            }
            current = Some(Fragment {
                x0: span.x0,
                x1: span.x1,
                baseline: span.baseline,
                size: span.size,
                pieces: vec![piece(span)],
            });
        }
        out.extend(current);
    }
    for fragment in &mut out {
        if let Some(p) = fragment.pieces.iter().max_by(|a, b| {
            (a.size * a.text.len() as f64).total_cmp(&(b.size * b.text.len() as f64))
        }) {
            fragment.baseline = p.baseline;
            fragment.size = p.size;
        }
    }
    out
}

fn attach_scripts(mut fragments: Vec<Fragment>, checks: &mut usize) -> Vec<Fragment> {
    let n = fragments.len();
    let mut by_baseline: Vec<usize> = (0..n).collect();
    by_baseline.sort_by(|&a, &b| fragments[a].baseline.total_cmp(&fragments[b].baseline));
    let baselines: Vec<f64> = by_baseline.iter().map(|&k| fragments[k].baseline).collect();
    // The window is a little wider than the offsets of a script below (-0.75 to 0.45 of the size),
    // so that rounding cannot leave a line out of it.
    let largest = fragments.iter().map(|f| f.size).fold(0.0, f64::max);
    let mut removed = vec![false; n];
    for i in 0..n {
        let f = &fragments[i];
        let small = f.size;
        let letters = f
            .pieces
            .iter()
            .map(|p| p.text.chars().count())
            .sum::<usize>();
        if letters > 12 {
            continue;
        }
        let low = f.baseline - 0.5 * largest;
        let high = f.baseline + 0.8 * largest;
        let start = baselines.partition_point(|&b| b < low);
        let end = baselines.partition_point(|&b| b <= high).max(start);
        if !spend(checks, end - start) {
            break;
        }
        let mut best: Option<(usize, f64)> = None;
        for &j in &by_baseline[start..end] {
            let g = &fragments[j];
            if j == i || removed[j] || small > SCRIPT_SIZE * g.size {
                continue;
            }
            let offset = f.baseline - g.baseline;
            let horizontal = f.x0 >= g.x0 - g.size && f.x1 <= g.x1 + 1.5 * g.size;
            if horizontal
                && offset > -0.75 * g.size
                && offset < 0.45 * g.size
                && offset.abs() > 0.05 * g.size
            {
                let distance = offset.abs();
                if best.is_none_or(|(k, d)| distance < d || distance == d && j < k) {
                    best = Some((j, distance));
                }
            }
        }
        let Some((j, _)) = best else {
            continue;
        };
        if !spend(checks, end - start) {
            break;
        }
        let near = by_baseline[start..end].iter().map(|&k| &fragments[k]);
        if is_beside_drop_cap(f, &fragments[j], near) {
            continue;
        }
        let pieces = std::mem::take(&mut fragments[i].pieces);
        removed[i] = true;
        let g = &mut fragments[j];
        for mut p in pieces {
            let offset = p.baseline - g.baseline;
            p.script = if offset < -0.1 * g.size {
                Script::Super
            } else if offset > 0.08 * g.size {
                Script::Sub
            } else {
                Script::Normal
            };
            g.pieces.push(p);
        }
        g.pieces.sort_by(|a, b| a.x0.total_cmp(&b.x0));
        g.x0 = g.x0.min(g.pieces[0].x0);
        g.x1 = g.pieces.iter().map(|p| p.x1).fold(g.x1, f64::max);
        let size = g.size;
        let mut previous_end: Option<f64> = None;
        for p in &mut g.pieces {
            if let Some(end) = previous_end {
                p.space_before = p.space_before && p.x0 - end > 0.0
                    || p.x0 - end > ryn_formats::pdf::WORD_GAP * size;
            }
            previous_end = Some(previous_end.map_or(p.x1, |e: f64| e.max(p.x1)));
        }
    }
    fragments
        .into_iter()
        .zip(removed)
        .filter_map(|(f, gone)| (!gone).then_some(f))
        .collect()
}

fn merge_drop_caps(mut fragments: Vec<Fragment>, checks: &mut usize) -> Vec<Fragment> {
    if fragments.len() < 3 {
        return fragments;
    }
    let mut sizes: Vec<f64> = fragments.iter().map(|f| f.size).collect();
    sizes.sort_by(f64::total_cmp);
    let body = sizes[sizes.len() / 2];
    let mut i = 0;
    while i < fragments.len() {
        let cap = &fragments[i];
        let text: String = cap.pieces.iter().map(|p| p.text.as_str()).collect();
        let letters = text.chars().filter(|c| c.is_alphabetic()).count();
        let is_cap = cap.size >= 1.6 * body
            && letters == 1
            && text.chars().count() <= 3
            && text.chars().any(|c| c.is_uppercase());
        if !is_cap {
            i += 1;
            continue;
        }
        if !spend(checks, fragments.len()) {
            break;
        }
        let (top, bottom, right, left) = (cap.top(), cap.baseline + 0.3 * body, cap.x1, cap.x0);
        let beside: Vec<usize> = (0..fragments.len())
            .filter(|&j| {
                let f = &fragments[j];
                j != i
                    && f.x0 >= right - 0.5
                    && f.x0 <= right + 2.0 * body
                    && f.baseline >= top
                    && f.baseline <= bottom + f.size
            })
            .collect();
        let highest = beside
            .iter()
            .map(|&j| fragments[j].baseline)
            .fold(f64::MAX, f64::min);
        let Some(&first) = beside
            .iter()
            .filter(|&&j| fragments[j].baseline <= highest + 0.3 * body)
            .min_by(|&&a, &&b| fragments[a].x0.total_cmp(&fragments[b].x0))
        else {
            i += 1;
            continue;
        };
        // A quotation mark can hang to the left of the edge of the lines.
        let edge = beside
            .iter()
            .map(|&j| &fragments[j])
            .filter(|f| f.baseline <= bottom)
            .filter(|f| f.pieces[0].text.starts_with(char::is_alphanumeric))
            .map(|f| f.x0)
            .fold(fragments[first].x0, f64::min);
        let is_word = fragments[first].x0 - edge > ryn_formats::pdf::WORD_GAP * body;
        let mut cap = fragments.remove(i);
        let adjust = |j: usize| if j > i { j - 1 } else { j };
        for piece in &mut cap.pieces {
            piece.baseline = fragments[adjust(first)].baseline;
            piece.size = fragments[adjust(first)].size;
        }
        let target = &mut fragments[adjust(first)];
        let mut pieces = cap.pieces;
        if let Some(p) = target.pieces.first_mut() {
            p.space_before = is_word;
        }
        pieces.append(&mut target.pieces);
        target.pieces = pieces;
        target.x0 = left;
        for &j in &beside {
            let f = &mut fragments[adjust(j)];
            if f.baseline <= bottom {
                f.x0 = left;
            }
        }
    }
    fragments
}

fn find_gutter(fragments: &[Fragment], width: f64, checks: &mut usize) -> Option<(f64, f64)> {
    if fragments.len() < 8 {
        return None;
    }
    let left = fragments
        .iter()
        .map(|f| f.x0)
        .fold(f64::MAX, f64::min)
        .max(0.0);
    let right = fragments
        .iter()
        .map(|f| f.x1)
        .fold(f64::MIN, f64::max)
        .min(width);
    if (right - left).is_nan() || right - left < 100.0 {
        return None;
    }
    let step = ((right - left) / MAX_GUTTER_BINS as f64).max(1.0);
    let bins = ((right - left) / step).ceil() as usize + 1;
    if !spend(checks, bins + fragments.len()) {
        return None;
    }
    let mut delta = vec![0isize; bins + 1];
    for f in fragments {
        let a = (((f.x0 - left).max(0.0) / step) as usize).min(bins - 1);
        let b = ((((f.x1 - left) / step).ceil()) as usize).min(bins - 1);
        if a <= b {
            delta[a] += 1;
            delta[b + 1] -= 1;
        }
    }
    let mut coverage = Vec::with_capacity(bins);
    let mut running = 0isize;
    for d in &delta[..bins] {
        running += d;
        coverage.push(running.max(0) as usize);
    }
    let mut sizes: Vec<f64> = fragments.iter().map(|f| f.size).collect();
    sizes.sort_by(f64::total_cmp);
    let size = sizes[sizes.len() / 2];
    let allowed = (fragments.len() / 12).max(1);
    let mut best: Option<(f64, f64, f64)> = None;
    let mut start: Option<usize> = None;
    for (i, &c) in coverage
        .iter()
        .enumerate()
        .chain(std::iter::once((bins, &usize::MAX)))
    {
        if c <= allowed {
            start.get_or_insert(i);
            continue;
        }
        let Some(s) = start.take() else {
            continue;
        };
        let (g0, g1) = (left + s as f64 * step, left + i as f64 * step);
        if g1 - g0 < (0.6 * size).max(6.0) || s == 0 || i >= bins {
            continue;
        }
        if !spend(checks, 2 * fragments.len()) {
            break;
        }
        let side = |test: &dyn Fn(&Fragment) -> bool,
                    edge0: f64,
                    edge1: f64|
         -> Option<(usize, f64, f64)> {
            let lines: Vec<&Fragment> = fragments.iter().filter(|f| test(f)).collect();
            if lines.len() < 4 {
                return None;
            }
            if edge1 - edge0 < 0.25 * (right - left) {
                return None;
            }
            let wide = lines
                .iter()
                .filter(|f| f.x1 - f.x0 >= 0.6 * (edge1 - edge0))
                // Running text has long lines; the cells of a table are short.
                .filter(|f| {
                    f.pieces
                        .iter()
                        .map(|p| p.text.chars().count())
                        .sum::<usize>()
                        >= 22
                })
                .count();
            let top = lines.iter().map(|f| f.top()).fold(f64::MAX, f64::min);
            let bottom = lines.iter().map(|f| f.bottom()).fold(f64::MIN, f64::max);
            (wide * 2 >= lines.len()).then_some((lines.len(), top, bottom))
        };
        let Some((_, lt, lb)) = side(&|f: &Fragment| f.x1 <= g0 + 0.5, left, g0) else {
            continue;
        };
        let Some((_, rt, rb)) = side(&|f: &Fragment| f.x0 >= g1 - 0.5, g1, right) else {
            continue;
        };
        let overlap = lb.min(rb) - lt.max(rt);
        if overlap < 0.4 * (lb - lt).min(rb - rt) {
            continue;
        }
        let score = g1 - g0;
        if best.is_none_or(|(_, _, s)| score > s) {
            best = Some((g0, g1, score));
        }
    }
    best.map(|(g0, g1, _)| (g0, g1))
}

fn into_lines(
    mut fragments: Vec<Fragment>,
    page: usize,
    column: usize,
    x0: f64,
    x1: f64,
) -> Vec<Line> {
    fragments.sort_by(|a, b| {
        a.baseline
            .total_cmp(&b.baseline)
            .then(a.x0.total_cmp(&b.x0))
    });
    let mut rows: Vec<(Vec<Fragment>, f64)> = Vec::new();
    for f in fragments {
        if let Some((row, size)) = rows.last_mut()
            && (f.baseline - row[0].baseline).abs() <= 0.3 * f.size.min(*size)
        {
            *size = size.max(f.size);
            row.push(f);
        } else {
            let size = f.size;
            rows.push((vec![f], size));
        }
    }
    rows.into_iter()
        .map(|(mut row, _)| {
            let baseline = row[0].baseline;
            // `Fragment::x0` is the edge of the drop cap for each fragment beside it.
            row.sort_by(|a, b| a.pieces[0].x0.total_cmp(&b.pieces[0].x0));
            let mut row = row.into_iter();
            let mut line = row.next().expect("a row starts with a fragment");
            for mut f in row {
                let size = f.size.min(line.size);
                f.pieces[0].space_before =
                    f.pieces[0].x0 - line.x1 > ryn_formats::pdf::WORD_GAP * size;
                line.pieces.append(&mut f.pieces);
                line.x0 = line.x0.min(f.x0);
                line.x1 = line.x1.max(f.x1);
                line.size = line.size.max(f.size);
            }
            Line {
                page,
                x0: line.x0,
                x1: line.x1,
                baseline,
                size: line.size,
                pieces: line.pieces,
                column,
                column_x0: x0,
                column_x1: x1,
            }
        })
        .collect()
}

#[allow(clippy::too_many_arguments)]
fn order(
    fragments: Vec<Fragment>,
    page: usize,
    width: f64,
    x0: f64,
    x1: f64,
    depth: usize,
    checks: &mut usize,
    out: &mut Vec<Line>,
) {
    let gutter = if depth < 3 {
        find_gutter(&fragments, width, checks)
    } else {
        None
    };
    let Some((g0, g1)) = gutter else {
        out.extend(into_lines(fragments, page, depth.min(1), x0, x1));
        return;
    };
    let middle = (g0 + g1) / 2.0;
    let (mut crossing, rest): (Vec<Fragment>, Vec<Fragment>) = fragments
        .into_iter()
        .partition(|f| f.x0 < g0 - 0.5 && f.x1 > g1 + 0.5);
    crossing.sort_by(|a, b| a.top().total_cmp(&b.top()));
    let mut rest = rest;
    rest.sort_by(|a, b| a.baseline.total_cmp(&b.baseline));
    let mut bands: Vec<Vec<Fragment>> = vec![Vec::new(); crossing.len() + 1];
    for f in rest {
        let band = crossing.partition_point(|c| c.top() <= f.baseline);
        bands[band].push(f);
    }
    let mut crossing = crossing.into_iter();
    for band in bands {
        let (left, right): (Vec<Fragment>, Vec<Fragment>) =
            band.into_iter().partition(|f| (f.x0 + f.x1) / 2.0 < middle);
        order(left, page, width, x0, g0, depth + 1, checks, out);
        order(right, page, width, g1, x1, depth + 1, checks, out);
        if let Some(c) = crossing.next() {
            out.extend(into_lines(vec![c], page, 0, x0, x1));
        }
    }
}

fn mirrored(span: &TextSpan, width: f64) -> TextSpan {
    TextSpan {
        x0: width - span.x1,
        x1: width - span.x0,
        starts: span
            .starts
            .iter()
            .map(|&x| (width - f64::from(x)) as f32)
            .collect(),
        ..span.clone()
    }
}

fn is_on_page(span: &TextSpan, width: f64, height: f64) -> bool {
    // Text that overflows the bottom of the page (for example a long table that the page cuts off)
    // is still text of the document.
    span.x1 > 0.0
        && span.x0 < width
        && span.baseline > 0.0
        && span.baseline - span.size < 4.0 * height
}

/// `width`: of the page as the horizontal text sees it.
fn take_upright_parts<'a>(
    columns: &mut Vec<Cow<'a, TextSpan>>,
    others: &mut Vec<Cow<'a, TextSpan>>,
    width: f64,
    checks: &mut usize,
) {
    let mut places: Vec<(f64, f64, f64, f64)> = columns
        .iter()
        .map(|s| (s.baseline, s.x0, s.x1, s.size))
        .collect();
    places.sort_by(|a, b| a.0.total_cmp(&b.0));
    let largest = places.iter().map(|p| p.3).fold(0.0, f64::max);
    others.retain(|span| {
        if span.text.chars().count() > MAX_UPRIGHT_CHARS {
            return true;
        }
        let (top, bottom) = (
            span.baseline - 0.88 * span.size,
            span.baseline + 0.12 * span.size,
        );
        let middle = width - (span.x0 + span.x1) / 2.0;
        let start = places.partition_point(|p| p.0 < middle);
        let end = places
            .partition_point(|p| p.0 <= middle + 0.7 * largest)
            .max(start);
        if !spend(checks, end - start) {
            return true;
        }
        let column = places[start..end].iter().find(|(baseline, x0, x1, size)| {
            (baseline - middle - VERTICAL_BASELINE * size).abs() <= 0.3 * size
                && span.x1 - span.x0 <= 1.5 * size
                && top <= x1 + size
                && bottom >= x0 - size
        });
        if let Some(&(baseline, ..)) = column {
            columns.push(Cow::Owned(TextSpan {
                x0: top,
                x1: bottom,
                baseline,
                starts: vec![top as f32; span.starts.len()],
                ..span.as_ref().clone()
            }));
        }
        column.is_none()
    });
}

/// `depth`: of the page along the main lines, `height`: across them.
fn add_other_direction(
    out: &mut Vec<Line>,
    others: Vec<Line>,
    text_top: Option<f64>,
    depth: f64,
    height: f64,
) {
    let (mut before, mut after): (Vec<Line>, Vec<Line>) = others
        .into_iter()
        .partition(|line| text_top.is_some_and(|top| line.baseline <= top));
    let shifted = |lines: &mut Vec<Line>, by: f64| {
        for line in lines {
            line.column = OTHER_DIRECTION;
            line.baseline += by;
            for piece in &mut line.pieces {
                piece.baseline += by;
            }
        }
    };
    shifted(&mut before, -depth);
    shifted(&mut after, height);
    before.append(out);
    before.append(&mut after);
    *out = before;
}

pub fn page_lines(content: &PageContent, page: usize) -> Vec<Line> {
    let frame = frame(content);
    let size = |rotation: u16| {
        if rotation == 90 || rotation == 270 {
            (content.height, content.width)
        } else {
            (content.width, content.height)
        }
    };
    let spans_of = |rotation: u16| {
        let (width, height) = size(rotation);
        content
            .spans
            .iter()
            .filter(move |s| s.rotation == rotation && is_on_page(s, width, height))
    };
    let (width, height) = size(frame.rotation);
    let is_vertical = content.vertical == Some(frame.rotation);
    let other_rotation = content.vertical.map(|vertical| {
        if is_vertical {
            (vertical + 270) % 360
        } else {
            vertical
        }
    });
    let mut spans: Vec<Cow<'_, TextSpan>> = spans_of(frame.rotation).map(Cow::Borrowed).collect();
    let mut others: Vec<Cow<'_, TextSpan>> = other_rotation
        .into_iter()
        .flat_map(spans_of)
        .map(Cow::Borrowed)
        .collect();
    let mut checks = 0usize;
    // The lines of the two directions cross, so the height of one is the width of the other.
    if is_vertical {
        take_upright_parts(&mut spans, &mut others, height, &mut checks);
    } else if !others.is_empty() {
        take_upright_parts(&mut others, &mut spans, width, &mut checks);
    }
    if frame.mirrored {
        for span in &mut spans {
            *span = Cow::Owned(mirrored(span, width));
        }
    }
    let text_top = is_vertical.then(|| spans.iter().map(|s| s.x0).fold(f64::MAX, f64::min));
    let mut out = lines_of(&spans, page, width, frame.mirrored, &mut checks);
    if !others.is_empty() {
        let others = lines_of(&others, page, height, false, &mut checks);
        add_other_direction(&mut out, others, text_top, width, height);
    }
    out
}

fn lines_of(
    spans: &[Cow<'_, TextSpan>],
    page: usize,
    width: f64,
    mirrored: bool,
    checks: &mut usize,
) -> Vec<Line> {
    let spans: Vec<&TextSpan> = spans.iter().map(Cow::as_ref).collect();
    let fragments = attach_scripts(fragments(&spans), checks);
    let fragments = merge_drop_caps(fragments, checks);
    let mut out = Vec::new();
    order(fragments, page, width, 0.0, width, 0, checks, &mut out);
    bidi::reorder(&mut out, mirrored);
    out
}

#[cfg(test)]
#[path = "layout_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "layout_script_attachment_time_tests.rs"]
mod layout_script_attachment_time_tests;

#[cfg(test)]
#[path = "layout_wide_and_long_pages_tests.rs"]
mod layout_wide_and_long_pages_tests;

#[cfg(test)]
#[path = "layout_column_gutter_of_a_huge_page_tests.rs"]
mod layout_column_gutter_of_a_huge_page_tests;
