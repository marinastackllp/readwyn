//! Page layout: groups the text spans of a page into lines, finds the columns, and puts
//! the lines in reading order.
//!
//! A line is a run of spans on one baseline inside one column. A smaller span that sits
//! above or below the baseline of a line (a superscript or a subscript) joins that line.
//! A column gutter is a vertical strip that almost no line crosses, with lines of running
//! text on both sides. The reading order goes down each column of a band; a line that
//! crosses the gutter (for example a title over two columns) ends a band.

use ryn_formats::pdf::{FontFace, PageContent, TextSpan};
use std::ops::Range;
use std::sync::Arc;

/// A horizontal gap of at least this share of the font size splits a row of spans into
/// fragments, which can belong to different columns.
const FRAGMENT_GAP: f64 = 0.8;
/// A span at most this share of the size of a line can be a superscript or a subscript
/// of it.
const SCRIPT_SIZE: f64 = 0.88;
/// The most comparisons that the layout of one page makes, over all its steps: a
/// fragment with a line that it can be a script of, a drop cap with a fragment beside
/// it, a bin of the gutter histogram or a fragment in a gutter search, and a candidate
/// gutter with a fragment. One count runs through the whole page, also through every
/// band and column of the recursive column search. A page of real text has some
/// thousands of fragments, and each compares with the few lines near it, so it needs
/// some millions at most. A hostile page can hold hundreds of thousands of spans (the
/// content stream has no limit on them) and many bands; after this many comparisons
/// the layout stops each step that compares: the rest of the page keeps its fragments
/// as they are and gets no more gutters.
const MAX_PAIR_CHECKS: usize = 20_000_000;
/// The most bins of the coverage histogram of the gutter search. A bin is one point
/// wide on a page up to this wide: ISO 32000 limits a page to 14,400 units (200 in),
/// so every real page keeps bins of one point. A wider page (the MediaBox is any finite
/// number) gets wider bins, so the histogram never asks for more memory than this.
const MAX_GUTTER_BINS: usize = 16_384;

/// Adds `cost` comparisons to the count of the page. False if the page is now over
/// [`MAX_PAIR_CHECKS`].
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

/// A piece of a line: the text of one span.
#[derive(Debug, Clone)]
pub struct Piece {
    pub text: String,
    pub x0: f64,
    pub x1: f64,
    pub size: f64,
    pub baseline: f64,
    pub face: Arc<FontFace>,
    pub script: Script,
    /// A word gap separates this piece from the previous one.
    pub space_before: bool,
    /// The start of each character of `text`, until the search for the links
    /// (`link_pieces`) takes them.
    pub starts: Vec<f32>,
    /// The parts of `text` that a link annotation covers, in order: the bytes, and an
    /// index in the link list of the document.
    pub links: Vec<(Range<usize>, usize)>,
}

#[derive(Debug, Clone)]
pub struct Line {
    pub page: usize,
    pub x0: f64,
    pub x1: f64,
    pub baseline: f64,
    /// The size of the main text of the line.
    pub size: f64,
    pub pieces: Vec<Piece>,
    /// The index of the column in its band (0 for a full-width line).
    pub column: usize,
    /// The left and right edges of the column of the line.
    pub column_x0: f64,
    pub column_x1: f64,
}

impl Line {
    pub fn top(&self) -> f64 {
        self.baseline - self.size * 0.8
    }

    /// The plain text, with a space at each word gap.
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

    /// True if all the letters of the line are in bold.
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

/// A fragment: spans on one baseline without a large gap.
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

/// The rotation of most of the text of a page.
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
        counts[i] += span.text.chars().count();
    }
    let best = (0..4)
        .max_by_key(|&i| (counts[i], usize::from(i == 0)))
        .unwrap_or(0);
    [0, 90, 180, 270][best]
}

/// Expands the ligature characters of the Alphabetic Presentation Forms block into
/// their letters.
pub fn expand_ligatures(text: &str) -> String {
    if !text.chars().any(|c| ('\u{FB00}'..='\u{FB06}').contains(&c)) {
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
            c => out.push(c),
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

/// A single large letter beside text of the size `other`: a drop cap.
fn is_initial(text: &str, size: f64, other: f64) -> bool {
    size >= 1.6 * other
        && text.chars().filter(|c| c.is_alphabetic()).count() == 1
        && text.chars().count() <= 3
}

/// Groups the spans into fragments: rows by baseline, split at large gaps.
fn fragments(spans: &[&TextSpan]) -> Vec<Fragment> {
    let mut sorted: Vec<&TextSpan> = spans.to_vec();
    sorted.sort_by(|a, b| {
        a.baseline
            .total_cmp(&b.baseline)
            .then(a.x0.total_cmp(&b.x0))
    });
    // Each row with the size of its largest span, kept as the row grows: a row of many
    // spans must not cost a pass over the row for each span.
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
                // A large initial (a drop cap) stays apart from the text beside it.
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
        // The baseline of the fragment is the baseline of its largest text.
        if let Some(p) = fragment.pieces.iter().max_by(|a, b| {
            (a.size * a.text.len() as f64).total_cmp(&(b.size * b.text.len() as f64))
        }) {
            fragment.baseline = p.baseline;
            fragment.size = p.size;
        }
    }
    out
}

/// Attaches the fragments of superscripts and subscripts to the line they belong to.
///
/// The fragments go in their order; a fragment that joins a line leaves the list, and
/// the line keeps its place. The search for the line of a fragment looks only at the
/// fragments whose baseline is near enough for any line of the page, found by a binary
/// search, so that a page of many fragments does not compare each with each. `checks`
/// counts the comparisons of the page.
fn attach_scripts(mut fragments: Vec<Fragment>, checks: &mut usize) -> Vec<Fragment> {
    let n = fragments.len();
    let mut by_baseline: Vec<usize> = (0..n).collect();
    by_baseline.sort_by(|&a, &b| fragments[a].baseline.total_cmp(&fragments[b].baseline));
    let baselines: Vec<f64> = by_baseline.iter().map(|&k| fragments[k].baseline).collect();
    // The line `g` of a script `f` has `-0.75 * g.size < f.baseline - g.baseline <
    // 0.45 * g.size`, and no line is larger than the largest fragment. The window is a
    // little wider than that, so that rounding cannot leave a line out of it.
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
        // Find the line that the fragment sits on: the nearest, and of two at the same
        // distance the first in the list.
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

/// Joins a drop cap (a large initial letter that spans several lines) to the first word
/// of the first line beside it. The lines beside the drop cap then count as starting at
/// its left edge. `checks` counts the comparisons of the page.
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
        // Each cap looks at every fragment: a page of many caps stops after the limit.
        if !spend(checks, fragments.len()) {
            break;
        }
        let (top, bottom, right, left) = (cap.top(), cap.baseline + 0.3 * body, cap.x1, cap.x0);
        // The lines beside the cap, top first.
        let mut beside: Vec<usize> = (0..fragments.len())
            .filter(|&j| {
                let f = &fragments[j];
                j != i
                    && f.x0 >= right - 0.5
                    && f.x0 <= right + 2.0 * body
                    && f.baseline >= top
                    && f.baseline <= bottom + f.size
            })
            .collect();
        beside.sort_by(|&a, &b| fragments[a].baseline.total_cmp(&fragments[b].baseline));
        let Some(&first) = beside.first() else {
            i += 1;
            continue;
        };
        let mut cap = fragments.remove(i);
        let adjust = |j: usize| if j > i { j - 1 } else { j };
        for piece in &mut cap.pieces {
            piece.baseline = fragments[adjust(first)].baseline;
            piece.size = fragments[adjust(first)].size;
        }
        let target = &mut fragments[adjust(first)];
        let mut pieces = cap.pieces;
        if let Some(p) = target.pieces.first_mut() {
            p.space_before = false;
        }
        pieces.append(&mut target.pieces);
        target.pieces = pieces;
        target.x0 = left;
        for &j in &beside[1..] {
            let f = &mut fragments[adjust(j)];
            if f.baseline <= bottom {
                f.x0 = left;
            }
        }
    }
    fragments
}

/// A column gutter: an x range that almost no fragment covers, with running text on
/// both sides. `checks` counts the comparisons of the page: a page over the limit gets
/// no more gutters.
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
    // One bin a point, or wider bins on a page wider than `MAX_GUTTER_BINS` points.
    let step = ((right - left) / MAX_GUTTER_BINS as f64).max(1.0);
    let bins = ((right - left) / step).ceil() as usize + 1;
    // The histogram costs a pass over the bins and over the fragments, in each band of
    // each depth: a page of many bands pays for each.
    if !spend(checks, bins + fragments.len()) {
        return None;
    }
    // The coverage of each bin: the fragments add 1 at their first bin and take it
    // away after their last bin, so the count costs one pass over the fragments and one
    // over the bins.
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
        // Each side looks at every fragment: a page of many gaps and many fragments
        // stops after the limit, with the best gutter found so far.
        if !spend(checks, 2 * fragments.len()) {
            break;
        }
        // Running text on both sides.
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

/// Merges the fragments of each column that share a baseline into lines.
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
    let mut lines: Vec<Line> = Vec::new();
    for f in fragments {
        if let Some(line) = lines.last_mut()
            && (f.baseline - line.baseline).abs() <= 0.3 * f.size.min(line.size)
        {
            // The fragments of a line go left to right, whatever their order by
            // baseline; a word gap separates two fragments.
            let size = f.size.min(line.size);
            let (left, right) = if f.x0 < line.x0 {
                (f.pieces, std::mem::take(&mut line.pieces))
            } else {
                (std::mem::take(&mut line.pieces), f.pieces)
            };
            let left_end = left.iter().map(|p| p.x1).fold(f64::MIN, f64::max);
            let mut right = right;
            if let Some(first) = right.first_mut() {
                first.space_before = first.x0 - left_end > ryn_formats::pdf::WORD_GAP * size;
            }
            line.pieces = left;
            line.pieces.extend(right);
            line.x0 = line.x0.min(f.x0);
            line.x1 = line.x1.max(f.x1);
            line.size = line.size.max(f.size);
            continue;
        }
        lines.push(Line {
            page,
            x0: f.x0,
            x1: f.x1,
            baseline: f.baseline,
            size: f.size,
            pieces: f.pieces,
            column,
            column_x0: x0,
            column_x1: x1,
        });
    }
    lines
}

/// Orders fragments: by bands and columns, recursively for more than two columns.
/// `checks` counts the comparisons of the page, over every band and depth.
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
        // The crossing lines are in order of their tops: a binary search finds the
        // band, so that many crossing lines do not cost a pass for each fragment.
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

/// The lines of a page in reading order.
pub fn page_lines(content: &PageContent, page: usize) -> Vec<Line> {
    let rotation = main_rotation(&content.spans);
    let (width, height) = if rotation == 90 || rotation == 270 {
        (content.height, content.width)
    } else {
        (content.width, content.height)
    };
    let spans: Vec<&TextSpan> = content
        .spans
        .iter()
        .filter(|s| s.rotation == rotation)
        // Text that overflows the bottom of the page (for example a long table that the
        // page cuts off) is still text of the document.
        .filter(|s| {
            s.x1 > 0.0 && s.x0 < width && s.baseline > 0.0 && s.baseline - s.size < 4.0 * height
        })
        .collect();
    // One count of comparisons for the whole page (`MAX_PAIR_CHECKS`).
    let mut checks = 0usize;
    let fragments = attach_scripts(fragments(&spans), &mut checks);
    let fragments = merge_drop_caps(fragments, &mut checks);
    let mut out = Vec::new();
    order(fragments, page, width, 0.0, width, 0, &mut checks, &mut out);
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
