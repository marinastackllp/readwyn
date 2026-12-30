use std::cmp::Reverse;
use std::collections::{HashMap, HashSet};

use ryn_parse::roman::roman;
use ryn_text::line_break::breaks_between_characters;

use super::layout::{Line, OTHER_DIRECTION, Piece, Script};

#[derive(Debug, Clone)]
pub struct Block {
    pub kind: Kind,
    pub lines: Vec<Line>,
    pub page: usize,
    pub top: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Kind {
    Paragraph,
    Heading(u8),
    Image(usize),
    Note,
}

#[derive(Debug, Clone)]
pub struct FlowImage {
    pub index: usize,
    pub page: usize,
    pub x0: f64,
    pub y0: f64,
    pub x1: f64,
    pub y1: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Run {
    pub text: String,
    pub bold: bool,
    pub italic: bool,
    pub mono: bool,
    pub script: Script,
    pub link: Option<usize>,
}

pub fn body_size(pages: &[Vec<Line>]) -> f64 {
    let page_counts = crate::parallel::parallel_map(pages, |lines| {
        let mut counts: HashMap<i64, usize> = HashMap::new();
        for line in lines {
            for piece in &line.pieces {
                if piece.script == Script::Normal {
                    *counts.entry((piece.size * 2.0).round() as i64).or_default() +=
                        piece.text.chars().count();
                }
            }
        }
        counts
    });
    let mut counts: HashMap<i64, usize> = HashMap::new();
    for page in page_counts {
        for (size, n) in page {
            *counts.entry(size).or_default() += n;
        }
    }
    counts
        .into_iter()
        .max_by_key(|&(size, n)| (n, Reverse(size)))
        .map_or(10.0, |(size, _)| size as f64 / 2.0)
}

fn furniture_key(text: &str) -> String {
    let words: Vec<String> = text
        .split_whitespace()
        .map(|w| {
            w.chars()
                .filter(|c| c.is_alphabetic())
                .flat_map(char::to_lowercase)
                .collect::<String>()
        })
        .filter(|w| !w.is_empty() && !is_roman(w))
        .collect();
    words.join(" ")
}

fn is_roman(word: &str) -> bool {
    roman(word).is_some() || lower_roman(word).is_some()
}

fn lower_roman(word: &str) -> Option<u64> {
    let lower = word.chars().all(|c| c.is_ascii_lowercase());
    lower.then(|| roman(&word.to_uppercase())).flatten()
}

pub fn is_page_number(text: &str) -> bool {
    page_number(text).is_some()
}

fn page_number(text: &str) -> Option<i64> {
    const MARKS: [char; 12] = ['-', '–', '—', '[', ']', '(', ')', '.', ' ', '|', '·', '•'];
    let core = text.trim_matches(MARKS);
    // Not UI text: the words of a page header, data that the converter reads.
    let rest = ["Page", "page", "PAGE", "Seite", "p", "S"]
        .iter()
        .find_map(|p| {
            core.strip_prefix(p)
                .map(|r| r.trim_start_matches(MARKS))
                .filter(|r| r.starts_with(|c: char| c.is_ascii_digit()))
        })
        .unwrap_or(core);
    if rest.len() > 8 {
        return None;
    }
    if rest.chars().all(|c| c.is_ascii_digit()) {
        return rest.parse().ok();
    }
    // A Roman numeral in capitals alone is more often a chapter number; front matter has small
    // Roman numerals.
    lower_roman(rest).and_then(|n| i64::try_from(n).ok())
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum End {
    Top,
    Bottom,
}

struct Number {
    value: i64,
    end: End,
    baseline: f64,
    size: f64,
}

struct Numbers {
    pages: Vec<Vec<Number>>,
    body: f64,
}

impl Numbers {
    fn near(&self, page: usize, test: impl Fn(i64, &Number) -> bool) -> bool {
        [-2isize, -1, 1, 2].into_iter().any(|distance| {
            page.checked_add_signed(distance)
                .and_then(|q| self.pages.get(q))
                .is_some_and(|numbers| numbers.iter().any(|m| test(distance as i64, m)))
        })
    }

    fn same_place(&self, a: &Number, b: &Number) -> bool {
        a.end == b.end && (a.baseline - b.baseline).abs() <= self.body
    }

    fn counts_here(&self, page: usize, n: &Number) -> bool {
        self.near(page, |distance, m| {
            m.value - n.value == distance && self.same_place(m, n)
        })
    }

    /// The first page of a chapter often has its page number at another place.
    fn counts(&self, page: usize, n: &Number) -> bool {
        self.near(page, |distance, m| {
            m.value - n.value == distance
                && (self.same_place(m, n) || (m.size - n.size).abs() <= 0.05 * n.size)
        })
    }

    fn is_furniture(&self, page: usize, n: &Number, apart: bool) -> bool {
        let large = |n: &Number| n.size > 1.12 * self.body;
        let repeats = || self.near(page, |_, m| m.value == n.value && self.same_place(m, n));
        let numbered = || {
            let mut others = self.pages[page].iter().filter(|m| !self.same_place(m, n));
            others.any(|m| !large(m) && self.counts(page, m))
        };
        if large(n) {
            repeats() || (self.counts(page, n) && !numbered())
        } else if apart {
            n.end == End::Bottom || repeats() || self.counts_here(page, n) || !numbered()
        } else {
            self.counts_here(page, n)
        }
    }
}

/// `pages` can hold each page of the book, so a check of one page must not visit all of them.
fn repeats_near(pages: &HashSet<usize>, p: usize) -> bool {
    pages.len() - usize::from(pages.contains(&p)) >= 2
        && (p.saturating_sub(2)..=p.saturating_add(2)).any(|q| q != p && pages.contains(&q))
}

/// Returns the page numbers in brackets of each page, which go back into the text at the page
/// break.
pub fn remove_furniture(pages: &mut [Vec<Line>]) -> Vec<Vec<String>> {
    // A running header is not larger than the body text; a chapter title at the top of a page often
    // is.
    let body = body_size(pages);
    let candidates = |lines: &[Line]| -> Vec<(usize, End)> {
        let n = lines.len();
        let mut out = Vec::new();
        let mut by_height: Vec<usize> = (0..n).collect();
        by_height.sort_by(|&a, &b| lines[a].baseline.total_cmp(&lines[b].baseline));
        for &i in by_height.iter().take(2) {
            out.push((i, End::Top));
        }
        for &i in by_height.iter().rev().take(2) {
            if !out.iter().any(|(j, _)| *j == i) {
                out.push((i, End::Bottom));
            }
        }
        out
    };
    let is_end = |lines: &[Line], i: usize, end: End| match end {
        End::Top => lines.iter().all(|l| l.baseline >= lines[i].baseline - 0.5),
        End::Bottom => lines.iter().all(|l| l.baseline <= lines[i].baseline + 0.5),
    };
    let number = |lines: &[Line], i: usize, end: End| -> Option<Number> {
        let line = &lines[i];
        // On a page of two lines, both are candidates for the top.
        let last = is_end(lines, i, End::Bottom) && !is_end(lines, i, End::Top);
        Some(Number {
            value: page_number(&line.text())?,
            end: if last { End::Bottom } else { end },
            baseline: line.baseline,
            size: line.size,
        })
    };
    let numbers = Numbers {
        pages: crate::parallel::parallel_map(pages, |lines| {
            let ends = candidates(lines).into_iter();
            ends.filter_map(|(i, end)| number(lines, i, end)).collect()
        }),
        body,
    };
    let mut seen: HashMap<(String, i64, End), HashSet<usize>> = HashMap::new();
    let page_keys = crate::parallel::parallel_map(pages, |lines| {
        candidates(lines)
            .into_iter()
            .map(|(i, end)| {
                let key = furniture_key(&lines[i].text());
                (key, (lines[i].baseline / 4.0).round() as i64, end)
            })
            .filter(|(key, _, _)| !key.is_empty())
            .collect::<Vec<_>>()
    });
    for (p, keys) in page_keys.into_iter().enumerate() {
        for (key, height, end) in keys {
            for h in height.saturating_sub(1)..=height.saturating_add(1) {
                seen.entry((key.clone(), h, end)).or_default().insert(p);
            }
        }
    }
    let mut apart: HashMap<(i64, End), usize> = HashMap::new();
    let isolated = |lines: &[Line], i: usize, end: End| -> bool {
        let line = &lines[i];
        let others: Vec<&Line> = lines
            .iter()
            .enumerate()
            .filter(|(j, _)| *j != i)
            .map(|(_, l)| l)
            .collect();
        let next = match end {
            End::Top => others
                .iter()
                .filter(|l| l.baseline > line.baseline + 0.5)
                .map(|l| l.baseline)
                .fold(f64::MAX, f64::min),
            End::Bottom => others
                .iter()
                .filter(|l| l.baseline < line.baseline - 0.5)
                .map(|l| l.baseline)
                .fold(f64::MIN, f64::max),
        };
        if !next.is_finite() || next.abs() > 1e6 {
            return false;
        }
        let mut baselines: Vec<f64> = lines.iter().map(|l| l.baseline).collect();
        baselines.sort_by(f64::total_cmp);
        let mut gaps: Vec<f64> = baselines
            .windows(2)
            .map(|w| w[1] - w[0])
            .filter(|g| *g > 0.5)
            .collect();
        gaps.sort_by(f64::total_cmp);
        // On a page with few lines, the median gap says little.
        let typical = if gaps.len() >= 9 {
            gaps[gaps.len() / 2]
        } else {
            0.0
        };
        let gap = (next - line.baseline).abs();
        gap > 1.9 * line.size.max(6.0) && gap > 1.3 * typical
    };
    let is_full = |lines: &[Line]| lines.len() >= 10;
    let page_apart = crate::parallel::parallel_map(pages, |lines| {
        // On a page of few lines (a picture book), such a line is the text.
        if !is_full(lines) {
            return Vec::new();
        }
        let mut ends: Vec<(usize, End)> = candidates(lines);
        ends.truncate(lines.len().min(4));
        ends.into_iter()
            .filter(|&(i, end)| is_end(lines, i, end) && isolated(lines, i, end))
            .map(|(i, end)| ((lines[i].baseline / 3.0).round() as i64, end))
            .collect::<Vec<_>>()
    });
    for key in page_apart.into_iter().flatten() {
        *apart.entry(key).or_default() += 1;
    }
    let total = pages.iter().filter(|lines| is_full(lines)).count();
    crate::parallel::parallel_map_mut(pages, |p, lines| {
        let mut markers = Vec::new();
        // A header can have two lines, for example a title over a page number line.
        for _ in 0..2 {
            let mut remove = HashSet::new();
            let mut by_height = Vec::new();
            for (i, end) in candidates(lines) {
                let line = &lines[i];
                let text = line.text();
                let number = number(lines, i, end);
                let end = number.as_ref().map_or(end, |n| n.end);
                if !is_end(lines, i, end) {
                    continue;
                }
                if let Some(number) = number {
                    let alone = is_end(lines, i, End::Top) && is_end(lines, i, End::Bottom);
                    if is_bracketed(&text) {
                        markers.push(text.trim().to_owned());
                        remove.insert(i);
                    } else if numbers.is_furniture(p, &number, alone || isolated(lines, i, end)) {
                        remove.insert(i);
                    }
                    continue;
                }
                if line.size > 1.12 * body {
                    continue;
                }
                let key = furniture_key(&text);
                let height = (line.baseline / 4.0).round() as i64;
                // A speaker's name at the top of a page of a play repeats too, but the speech
                // follows it closely.
                let set_apart = isolated(lines, i, end) || text.chars().any(|c| c.is_ascii_digit());
                // A running header repeats on nearby pages; a section heading that starts a few
                // pages does not.
                let repeated = seen
                    .get(&(key.clone(), height, end))
                    .is_some_and(|pages| repeats_near(pages, p));
                if !key.is_empty() && set_apart && repeated && text.chars().count() <= 80 {
                    remove.insert(i);
                    continue;
                }
                if total >= 5 && isolated(lines, i, end) {
                    let h = (line.baseline / 3.0).round() as i64;
                    let n: usize = (h.saturating_sub(1)..=h.saturating_add(1))
                        .filter_map(|h| apart.get(&(h, end)))
                        .sum();
                    if n * 5 >= total * 2 && text.chars().count() <= 80 {
                        by_height.push(i);
                    }
                }
            }
            for i in by_height {
                let text_stays = lines.iter().enumerate().any(|(j, line)| {
                    j != i && !remove.contains(&j) && !is_page_number(&line.text())
                });
                if text_stays {
                    remove.insert(i);
                }
            }
            if remove.is_empty() {
                break;
            }
            let removed: Vec<f64> = remove.iter().map(|&i| lines[i].baseline).collect();
            for (i, line) in lines.iter().enumerate() {
                if removed.iter().any(|b| (b - line.baseline).abs() < 1.0)
                    && is_page_number(&line.text())
                {
                    remove.insert(i);
                }
            }
            let mut index = 0;
            lines.retain(|_| {
                let keep = !remove.contains(&index);
                index += 1;
                keep
            });
        }
        markers
    })
}

/// For example "[15]": a transcriber's mark of a page of the printed book, which the text of the
/// book keeps.
fn is_bracketed(text: &str) -> bool {
    let t = text.trim();
    t.starts_with('[') && t.ends_with(']') && t.len() > 2
}

fn column_edges(lines: &[Line], body: f64) -> HashMap<(usize, i64), (f64, f64)> {
    let mut by_column: HashMap<(usize, i64), Vec<&Line>> = HashMap::new();
    for line in lines {
        by_column
            .entry((line.column, line.column_x0.round() as i64))
            .or_default()
            .push(line);
    }
    let mut out = HashMap::new();
    for (key, column) in by_column {
        let body_lines: Vec<&&Line> = column
            .iter()
            .filter(|l| (l.size - body).abs() <= 0.15 * body)
            .collect();
        let use_lines: Vec<&Line> = if body_lines.len() >= 3 {
            body_lines.into_iter().copied().collect()
        } else {
            column.clone()
        };
        let mut counts: HashMap<i64, usize> = HashMap::new();
        for l in &use_lines {
            *counts.entry(l.x0.round() as i64).or_default() += 1;
        }
        let mode = counts
            .iter()
            .max_by_key(|&(x, n)| (*n, Reverse(*x)))
            .map_or(0.0, |(x, _)| *x as f64);
        let left = use_lines
            .iter()
            .map(|l| l.x0)
            .filter(|x| (x - mode).abs() <= 2.0)
            .fold(f64::MAX, f64::min)
            .min(mode);
        // Only the right quarter of the column counts: centered short lines can share an end too.
        let max = use_lines.iter().map(|l| l.x1).fold(f64::MIN, f64::max);
        let mut ends: HashMap<i64, usize> = HashMap::new();
        for l in use_lines
            .iter()
            .filter(|l| l.x1 >= left + 0.75 * (max - left))
        {
            *ends.entry(l.x1.round() as i64).or_default() += 1;
        }
        let count = |x: Option<i64>| x.and_then(|x| ends.get(&x)).copied().unwrap_or(0);
        let common = ends
            .iter()
            .map(|(&x, &n)| (x, n + count(x.checked_sub(1)) + count(x.checked_add(1))))
            .max_by_key(|&(x, n)| (n, x));
        let wide = use_lines
            .iter()
            .filter(|l| l.x1 >= left + 0.75 * (max - left))
            .count();
        let right = match common {
            Some((x, n)) if n >= 3 && n * 4 >= wide => (x as f64 + 1.0).min(max),
            _ => max,
        };
        out.insert(key, (left, right));
    }
    out
}

fn line_spacing(pages: &[Vec<Line>], body: f64) -> f64 {
    let mut counts: HashMap<i64, usize> = HashMap::new();
    for lines in pages {
        for pair in lines.windows(2) {
            let (a, b) = (&pair[0], &pair[1]);
            if a.column == b.column
                && (a.size - body).abs() <= 0.1 * body
                && (b.size - body).abs() <= 0.1 * body
            {
                let d = b.baseline - a.baseline;
                if d > 0.5 * body && d < 3.0 * body {
                    *counts.entry((d * 4.0).round() as i64).or_default() += 1;
                }
            }
        }
    }
    counts
        .into_iter()
        .max_by_key(|&(d, n)| (n, Reverse(d)))
        .map_or(body * 1.2, |(d, _)| d as f64 / 4.0)
}

fn first_word_width(line: &Line, text: &str) -> f64 {
    let first = text.split_whitespace().next().unwrap_or("");
    let total = text.chars().count().max(1);
    (line.x1 - line.x0) * first.chars().count() as f64 / total as f64
}

fn ends_sentence(text: &str) -> bool {
    let t = text.trim_end_matches(['"', '\'', '”', '’', '»', '«', ')', ']', '*']);
    t.ends_with(['.', '!', '?', ':', '…', '。'])
}

fn margin_number(line: &Line, piece: &Piece, (left, right): (f64, f64)) -> Option<(i64, bool)> {
    let is_right = piece.x0 > right + 0.3 * line.size;
    let outside = is_right || piece.x1 < left - 0.3 * line.size;
    let text = piece.text.trim();
    let of_list = text.ends_with('.') || text.contains(['(', ')']);
    let beside = line.pieces.len() > 1 || is_bracketed(text);
    if !outside || of_list || !beside {
        return None;
    }
    Some((page_number(text)?, is_right))
}

/// The numbers of a list or a bibliography can stand in the margin too. Those of a list stand only
/// on the left, so one of the page numbers must be on the right.
fn margin_page_numbers(numbers: &[Vec<(i64, bool)>]) -> Vec<Vec<i64>> {
    let mut any_right = false;
    let mut out = vec![Vec::new(); numbers.len()];
    let sparse: Vec<usize> = (0..numbers.len())
        .filter(|&p| (1..=3).contains(&numbers[p].len()))
        .collect();
    for pair in sparse.windows(2) {
        let (p, q) = (pair[0], pair[1]);
        let most = (q - p) as i64 + 2;
        for &(a, a_right) in &numbers[p] {
            for &(b, b_right) in &numbers[q] {
                if (1..=most).contains(&(b - a)) {
                    any_right |= a_right || b_right;
                    out[p].push(a);
                    out[q].push(b);
                }
            }
        }
    }
    if !any_right {
        out.iter_mut().for_each(Vec::clear);
    }
    out
}

fn strip_margin_numbers(
    lines: &mut Vec<Line>,
    edges: &HashMap<(usize, i64), (f64, f64)>,
    page_numbers: &[i64],
) {
    if page_numbers.is_empty() {
        return;
    }
    for line in lines.iter_mut() {
        let Some(&edge) = edges.get(&(line.column, line.column_x0.round() as i64)) else {
            continue;
        };
        let keep: Vec<bool> = line
            .pieces
            .iter()
            .map(|p| margin_number(line, p, edge).is_none_or(|(n, _)| !page_numbers.contains(&n)))
            .collect();
        if keep.contains(&false) {
            let mut keep = keep.into_iter();
            line.pieces.retain(|_| keep.next() == Some(true));
            if let Some(first) = line.pieces.first_mut() {
                first.space_before = false;
                line.x0 = line.pieces.iter().map(|p| p.x0).fold(f64::MAX, f64::min);
                line.x1 = line.pieces.iter().map(|p| p.x1).fold(f64::MIN, f64::max);
            }
        }
    }
    lines.retain(|l| !l.pieces.is_empty());
}

pub fn blocks(
    mut pages: Vec<Vec<Line>>,
    images: &[FlowImage],
    markers: &[Vec<String>],
    body: f64,
) -> Vec<Block> {
    let (edges, numbers): (Vec<_>, Vec<_>) = crate::parallel::parallel_map(&pages, |lines| {
        let edges = column_edges(lines, body);
        let numbers: Vec<(i64, bool)> = lines
            .iter()
            .filter_map(|line| {
                let edge = *edges.get(&(line.column, line.column_x0.round() as i64))?;
                Some((line, edge))
            })
            .flat_map(|(line, edge)| {
                let pieces = line.pieces.iter();
                pieces.filter_map(move |piece| margin_number(line, piece, edge))
            })
            .collect();
        (edges, numbers)
    })
    .into_iter()
    .unzip();
    let page_numbers = margin_page_numbers(&numbers);
    let edges: Vec<HashMap<(usize, i64), (f64, f64)>> =
        crate::parallel::parallel_map_mut(&mut pages, |p, lines| {
            strip_margin_numbers(lines, &edges[p], &page_numbers[p]);
            column_edges(lines, body)
        });
    let spacing = line_spacing(&pages, body);
    let mut indented = 0usize;
    let mut total = 0usize;
    for (p, lines) in pages.iter().enumerate() {
        for line in lines {
            if let Some(&(left, _)) = edges[p].get(&(line.column, line.column_x0.round() as i64))
                && (line.size - body).abs() <= 0.15 * body
            {
                total += 1;
                let indent = line.x0 - left;
                if indent > 0.5 * body && indent < 4.0 * body {
                    indented += 1;
                }
            }
        }
    }
    let uses_indent = total > 0 && indented * 30 >= total;

    struct PageFlow {
        notes: HashSet<usize>,
        verse: HashSet<(usize, i64)>,
        hanging: HashSet<(usize, i64)>,
        edges: Vec<(f64, f64)>,
        texts: Vec<String>,
    }
    let indices: Vec<usize> = (0..pages.len()).collect();
    let flows = crate::parallel::parallel_map(&indices, |&p| {
        let lines = &pages[p];
        let notes = footnote_lines(lines, body, spacing);
        let verse = verse_columns(lines, &edges[p], body);
        let hanging = hanging_columns(lines, &edges[p], body);
        // Beside a figure, the lines are all shorter than the column, so each line has a local
        // right edge.
        let local = |i: usize| -> Option<f64> {
            let near: Vec<f64> = (i.saturating_sub(2)..(i + 3).min(lines.len()))
                .filter(|&k| !notes.contains(&k))
                .filter(|&k| {
                    lines[k].column == lines[i].column
                        && (lines[k].column_x0 - lines[i].column_x0).abs() < 1.0
                })
                .filter(|&k| (lines[k].size - lines[i].size).abs() <= 0.12 * lines[i].size)
                .map(|k| lines[k].x1)
                .collect();
            // Only justified lines show a narrower measure: three of them end at the same place.
            let max = near.iter().copied().fold(f64::MIN, f64::max);
            let aligned = near.iter().filter(|&&x| x >= max - 2.0).count();
            (near.len() >= 4 && aligned >= 3).then_some(max)
        };
        let line_edges: Vec<(f64, f64)> = (0..lines.len())
            .map(|i| {
                let line = &lines[i];
                let mut edge = edges[p]
                    .get(&(line.column, line.column_x0.round() as i64))
                    .copied()
                    .unwrap_or((line.column_x0, line.column_x1));
                if let Some(right) = local(i) {
                    edge.1 = edge.1.min(right);
                }
                edge
            })
            .collect();
        PageFlow {
            texts: lines.iter().map(Line::text).collect(),
            notes,
            verse,
            hanging,
            edges: line_edges,
        }
    });

    let mut before: Vec<Option<(usize, usize)>> = Vec::with_capacity(pages.len());
    let mut last: Option<(usize, usize)> = None;
    for (p, flow) in flows.iter().enumerate() {
        before.push(last);
        if let Some(i) = (0..pages[p].len()).rev().find(|i| !flow.notes.contains(i)) {
            last = Some((p, i));
        }
    }
    let no_verse = HashSet::new();
    let starts: Vec<Vec<bool>> = crate::parallel::parallel_map(&indices, |&p| {
        let (lines, flow) = (&pages[p], &flows[p]);
        let previous_verse = if p > 0 {
            &flows[p - 1].verse
        } else {
            &no_verse
        };
        let mut previous = before[p];
        let mut starts = vec![false; lines.len()];
        for (i, line) in lines.iter().enumerate() {
            if flow.notes.contains(&i) {
                continue;
            }
            let edge = flow.edges[i];
            starts[i] = match previous {
                None => true,
                Some((prev_page, prev_index)) => {
                    let prev = &pages[prev_page][prev_index];
                    let prev_edge = flows[prev_page].edges[prev_index];
                    let prev_text = flows[prev_page].texts[prev_index].as_str();
                    let text = flow.texts[i].as_str();
                    let key = (line.column, line.column_x0.round() as i64);
                    let prev_key = (prev.column, prev.column_x0.round() as i64);
                    let verse_before = if prev.page == line.page {
                        prev_key == key
                    } else {
                        prev.page + 1 == line.page && previous_verse.contains(&prev_key)
                    };
                    let starts_upper = text
                        .chars()
                        .find(|c| c.is_alphanumeric())
                        .is_some_and(|c| !c.is_lowercase());
                    let in_verse = flow.verse.contains(&key)
                        && verse_before
                        && starts_upper
                        && !prev_text.trim_end().ends_with(['-', '\u{2212}', '\u{AD}']);
                    let same_column = prev.page == line.page
                        && (prev.column, prev.column_x0.round() as i64) == key;
                    if flow.hanging.contains(&key) && same_column {
                        let outdent = line.x0 - edge.0 < 0.3 * line.size
                            && prev.x0 - prev_edge.0 > 0.5 * line.size;
                        outdent
                            || breaks_between(
                                (prev, prev_text),
                                prev_edge,
                                (line, text),
                                edge,
                                body,
                                spacing,
                                false,
                            )
                    } else {
                        in_verse
                            || breaks_between(
                                (prev, prev_text),
                                prev_edge,
                                (line, text),
                                edge,
                                body,
                                spacing,
                                uses_indent,
                            )
                    }
                }
            };
            previous = Some((p, i));
        }
        starts
    });
    let notes: Vec<HashSet<usize>> = flows.into_iter().map(|f| f.notes).collect();

    let mut out: Vec<Block> = Vec::new();
    // Images and footnotes wait until the paragraph that runs on from the end of a page ends, so
    // that they do not split it.
    let mut deferred: Vec<Block> = Vec::new();
    let mut page_ends: Vec<(usize, usize, Vec<String>)> = Vec::new();
    // One pass over the list: a PDF can place an image millions of times and have hundreds of
    // thousands of pages.
    let mut images_by_page: Vec<Vec<&FlowImage>> = vec![Vec::new(); pages.len()];
    for image in images {
        if let Some(list) = images_by_page.get_mut(image.page) {
            list.push(image);
        }
    }
    for (p, ((lines, notes), starts)) in pages.into_iter().zip(notes).zip(starts).enumerate() {
        let mut page_images: Vec<&FlowImage> = std::mem::take(&mut images_by_page[p]);
        page_images.sort_by(|a, b| a.y0.total_cmp(&b.y0));
        let mut pending_images = page_images.into_iter().peekable();
        let mut lines: Vec<Option<Line>> = lines.into_iter().map(Some).collect();
        for (i, slot) in lines.iter_mut().enumerate() {
            if notes.contains(&i) {
                continue;
            }
            let Some(line) = slot.take() else {
                continue;
            };
            while let Some(image) = pending_images.peek() {
                let overlaps = image.x0 < line.column_x1 && image.x1 > line.column_x0;
                if image.y1 <= line.top() + 2.0 && (overlaps || image.y1 <= line.top() - spacing) {
                    deferred.push(Block {
                        kind: Kind::Image(image.index),
                        lines: Vec::new(),
                        page: p,
                        top: image.y0,
                    });
                    pending_images.next();
                } else {
                    break;
                }
            }
            if starts[i] || out.is_empty() {
                out.append(&mut deferred);
                out.push(Block {
                    kind: Kind::Paragraph,
                    page: p,
                    top: line.top(),
                    lines: vec![line],
                });
            } else {
                out.last_mut()
                    .expect("the branch above takes an empty list")
                    .lines
                    .push(line);
            }
        }
        if let Some(markers) = markers.get(p).filter(|m| !m.is_empty())
            && let Some(block) = out
                .iter()
                .rposition(|b| matches!(b.kind, Kind::Paragraph | Kind::Heading(_)))
        {
            let line = out[block].lines.len() - 1;
            match page_ends.last_mut() {
                Some((b, l, before)) if (*b, *l) == (block, line) => {
                    before.extend_from_slice(markers)
                }
                _ => page_ends.push((block, line, markers.clone())),
            }
        }
        for image in pending_images {
            deferred.push(Block {
                kind: Kind::Image(image.index),
                lines: Vec::new(),
                page: p,
                top: image.y0,
            });
        }
        let mut note_indices: Vec<usize> = notes.into_iter().collect();
        note_indices.sort_unstable();
        for i in note_indices {
            let Some(line) = lines.get_mut(i).and_then(Option::take) else {
                continue;
            };
            let starts = starts_with_marker(&line);
            match deferred.last_mut() {
                Some(block) if block.kind == Kind::Note && !starts && block.page == p => {
                    block.lines.push(line)
                }
                _ => deferred.push(Block {
                    kind: Kind::Note,
                    page: p,
                    top: line.top(),
                    lines: vec![line],
                }),
            }
        }
    }
    out.append(&mut deferred);
    for (block, line, markers) in page_ends {
        insert_markers(&mut out[block].lines[line..], &markers);
    }
    mark_headings(&mut out, body, spacing);
    out
}

fn insert_markers(lines: &mut [Line], markers: &[String]) {
    let split = lines.len() > 1 && may_split_word(&lines[0].text());
    let pieces = &mut lines[usize::from(split)].pieces;
    let at = if split {
        first_word_end(pieces)
    } else {
        pieces.len()
    };
    let Some(last) = at.checked_sub(1).and_then(|i| pieces.get(i)) else {
        return;
    };
    let mut marker = last.clone();
    marker.space_before = true;
    marker.script = Script::Normal;
    marker.links = Vec::new();
    marker.x0 = last.x1;
    let new = markers.iter().map(|text| Piece {
        text: text.clone(),
        ..marker.clone()
    });
    pieces.splice(at..at, new);
}

fn first_word_end(pieces: &mut Vec<Piece>) -> usize {
    for i in 0..pieces.len() {
        if i > 0 && pieces[i].space_before {
            return i;
        }
        let piece = &mut pieces[i];
        let start = piece.text.len() - piece.text.trim_start().len();
        let Some(length) = piece.text[start..].find(char::is_whitespace) else {
            continue;
        };
        let end = start + length;
        let mut rest = piece.clone();
        rest.text = piece.text[end..].trim_start().to_owned();
        let cut = piece.text.len() - rest.text.len();
        for (part, _) in &mut rest.links {
            *part = part.start.saturating_sub(cut)..part.end.saturating_sub(cut);
        }
        rest.links.retain(|(part, _)| !part.is_empty());
        rest.space_before = true;
        rest.x0 += (piece.x1 - piece.x0) * end as f64 / piece.text.len() as f64;
        piece.x1 = rest.x0;
        piece.text.truncate(end);
        for (part, _) in &mut piece.links {
            *part = part.start..part.end.min(end);
        }
        piece.links.retain(|(part, _)| !part.is_empty());
        if !rest.text.is_empty() {
            pieces.insert(i + 1, rest);
        }
        return i + 1;
    }
    pieces.len()
}

fn starts_with_marker(line: &Line) -> bool {
    let Some(first) = line.pieces.first() else {
        return false;
    };
    if first.script == Script::Super {
        return true;
    }
    let text = line.text();
    let mut chars = text.chars();
    match chars.next() {
        Some('*' | '†' | '‡' | '§' | '¶' | '‖') => true,
        Some('[' | '(') => {
            let inner: String = chars
                .by_ref()
                .take_while(|c| *c != ']' && *c != ')')
                .collect();
            !inner.is_empty()
                && inner.chars().count() <= 3
                && inner.chars().all(char::is_alphanumeric)
        }
        Some(c) if c.is_ascii_digit() => {
            let rest: String = text
                .chars()
                .skip_while(|c| c.is_ascii_digit())
                .take(1)
                .collect();
            matches!(rest.as_str(), " " | "." | ")" | "")
        }
        _ => false,
    }
}

fn footnote_lines(lines: &[Line], body: f64, spacing: f64) -> HashSet<usize> {
    let mut out = HashSet::new();
    let mut columns: HashMap<(usize, i64), Vec<usize>> = HashMap::new();
    for (i, line) in lines.iter().enumerate() {
        columns
            .entry((line.column, line.column_x0.round() as i64))
            .or_default()
            .push(i);
    }
    for (_, mut column) in columns {
        column.sort_by(|&a, &b| lines[a].baseline.total_cmp(&lines[b].baseline));
        let small = |l: &Line| l.size <= 0.92 * body;
        let mut start = column.len();
        while start > 0 && small(&lines[column[start - 1]]) {
            start -= 1;
        }
        if start == 0 || start == column.len() {
            continue;
        }
        let above = &lines[column[start - 1]];
        let first = &lines[column[start]];
        let gap = first.baseline - above.baseline;
        if above.size < 0.95 * body || gap < 1.15 * spacing.min(above.size * 1.2) {
            continue;
        }
        if !column[start..]
            .iter()
            .any(|&i| starts_with_marker(&lines[i]))
            || !starts_with_marker(first)
        {
            continue;
        }
        out.extend(column[start..].iter().copied());
    }
    out
}

fn verse_columns(
    lines: &[Line],
    edges: &HashMap<(usize, i64), (f64, f64)>,
    body: f64,
) -> HashSet<(usize, i64)> {
    let mut columns: HashMap<(usize, i64), Vec<&Line>> = HashMap::new();
    for line in lines
        .iter()
        .filter(|l| (l.size - body).abs() <= 0.15 * body)
    {
        columns
            .entry((line.column, line.column_x0.round() as i64))
            .or_default()
            .push(line);
    }
    let mut out = HashSet::new();
    for (key, column) in columns {
        let Some(&(_, right)) = edges.get(&key) else {
            continue;
        };
        if column.len() < 4 {
            continue;
        }
        let capital = column
            .iter()
            .filter(|l| {
                l.text()
                    .chars()
                    .find(|c| c.is_alphanumeric())
                    .is_some_and(|c| c.is_uppercase())
            })
            .count();
        let full = column.iter().filter(|l| l.x1 >= right - 2.0).count();
        if capital * 4 >= column.len() * 3 && full * 2 < column.len() {
            out.insert(key);
        }
    }
    out
}

fn hanging_columns(
    lines: &[Line],
    edges: &HashMap<(usize, i64), (f64, f64)>,
    body: f64,
) -> HashSet<(usize, i64)> {
    let mut columns: HashMap<(usize, i64), Vec<&Line>> = HashMap::new();
    for line in lines
        .iter()
        .filter(|l| (l.size - body).abs() <= 0.15 * body)
    {
        columns
            .entry((line.column, line.column_x0.round() as i64))
            .or_default()
            .push(line);
    }
    let mut out = HashSet::new();
    for (key, column) in columns {
        let Some(&(left, right)) = edges.get(&key) else {
            continue;
        };
        let indent = |l: &Line| l.x0 - left;
        let indented = |l: &Line| indent(l) > 0.5 * l.size && indent(l) < 8.0 * l.size;
        let flush = |l: &Line| indent(l).abs() < 0.3 * l.size;
        let full = |l: &Line| l.x1 >= right - 1.5 * l.size;
        let mut hanging = 0;
        let mut normal = 0;
        for pair in column.windows(2) {
            let (a, b) = (pair[0], pair[1]);
            if flush(a) && full(a) && indented(b) {
                hanging += 1;
            }
            if indented(a) && full(a) && flush(b) {
                normal += 1;
            }
        }
        if hanging >= 3 && hanging > 2 * normal {
            out.insert(key);
        }
    }
    out
}

fn leader_start(text: &str) -> Option<(usize, usize)> {
    let bytes = text.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'.' {
            let mut j = i;
            let mut dots = 0;
            while j < bytes.len() && (bytes[j] == b'.' || bytes[j] == b' ') {
                dots += usize::from(bytes[j] == b'.');
                j += 1;
            }
            if dots >= 4 {
                return Some((i, j));
            }
            i = j.max(i + 1);
        } else {
            i += 1;
        }
    }
    None
}

pub fn is_leader_line(text: &str) -> bool {
    // An ellipsis in the title can come before the leader dots.
    let mut after = text;
    let mut rest = "";
    let mut dots = 0;
    while let Some((start, end)) = leader_start(after) {
        dots = after[start..end].matches('.').count();
        after = &after[end..];
        rest = after.trim();
    }
    if rest.ends_with(']')
        && let Some(bracket) = rest.rfind('[')
    {
        rest = rest[..bracket].trim_end();
    }
    let number = rest.ends_with(|c: char| c.is_ascii_digit())
        && !(rest.contains(' ') && rest.contains(char::is_alphabetic));
    // "I" and the Italian "mi" and "di" are Roman numerals too, and can follow an ellipsis of four
    // or five dots at a line end.
    rest.len() <= 8 && (number || (dots > 5 && is_roman(rest)))
}

pub fn drop_end_leaders(cell: &mut [Piece]) {
    let end = |c: &char| matches!(c, '.' | ' ');
    let chars = cell.iter().rev().flat_map(|p| p.text.chars().rev());
    if chars.take_while(end).filter(|c| *c == '.').count() < 4 {
        return;
    }
    for piece in cell.iter_mut().rev() {
        let kept = piece.text.trim_end_matches(['.', ' ']).len();
        piece.text.truncate(kept);
        if kept > 0 {
            break;
        }
    }
}

pub fn collapse_leaders(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some((start, end)) = leader_start(rest) {
        out.push_str(rest[..start].trim_end());
        out.push(' ');
        rest = &rest[end..];
    }
    out.push_str(rest);
    out
}

fn has_cell_gap(line: &Line) -> bool {
    line.pieces
        .windows(2)
        .any(|w| is_cell_gap(w[1].x0 - w[0].x1, line.size) && w[1].script == Script::Normal)
}

pub fn is_cell_gap(gap: f64, size: f64) -> bool {
    gap > 2.0 * size
}

fn breaks_between(
    (prev, prev_text): (&Line, &str),
    prev_edge: (f64, f64),
    (line, text): (&Line, &str),
    edge: (f64, f64),
    body: f64,
    spacing: f64,
    uses_indent: bool,
) -> bool {
    let size = line.size.max(prev.size);
    if (line.size - prev.size).abs() > 0.12 * size {
        return true;
    }
    if has_cell_gap(prev) || has_cell_gap(line) || is_leader_line(prev_text) {
        return true;
    }
    if (prev.column == OTHER_DIRECTION) != (line.column == OTHER_DIRECTION) {
        return true;
    }
    let same_flow = prev.page == line.page
        && prev.column == line.column
        && (prev.column_x0 - line.column_x0).abs() < 1.0;
    if same_flow {
        let gap = line.baseline - prev.baseline;
        let expected = if (line.size - body).abs() <= 0.15 * body {
            spacing
        } else {
            1.2 * line.size
        };
        if gap > 1.45 * expected || gap < -0.5 * line.size {
            return true;
        }
    }
    let indent = line.x0 - edge.0;
    if uses_indent && indent > 0.5 * body.min(line.size) && indent < 8.0 * line.size {
        let prev_indent = prev.x0 - prev_edge.0;
        // Two lines of the same indent are verse or a block, not a new paragraph each, unless the
        // previous line ends short.
        if (prev_indent - indent).abs() > 0.3 * line.size || prev.x1 < prev_edge.1 - 2.0 * line.size
        {
            return true;
        }
    }
    let room = prev_edge.1 - prev.x1;
    let needed = first_word_width(line, text) + 0.4 * size;
    if room > needed + 0.5 * size {
        return true;
    }
    if !uses_indent && room > 3.0 * size && ends_sentence(prev_text) {
        return true;
    }
    let first = text.chars().next().unwrap_or(' ');
    if matches!(first, '•' | '◦' | '▪' | '–' | '—') && room > 1.0 * size {
        return true;
    }
    false
}

fn mark_headings(blocks: &mut [Block], body: f64, spacing: f64) {
    let mut heading_sizes: Vec<i64> = Vec::new();
    let mut is_heading = vec![false; blocks.len()];
    // A line in capitals that repeats (a speaker's name in a play) is not a heading.
    let mut repeats: HashMap<String, usize> = HashMap::new();
    let one_line =
        crate::parallel::parallel_map(blocks, |b| (b.lines.len() == 1).then(|| b.lines[0].text()));
    for text in one_line.into_iter().flatten() {
        *repeats.entry(text).or_default() += 1;
    }
    let blocks_ref: &[Block] = blocks;
    let indices: Vec<usize> = (0..blocks.len()).collect();
    let decisions = crate::parallel::parallel_map(&indices, |&i| {
        let block = &blocks_ref[i];
        let blocks = blocks_ref;
        if block.kind != Kind::Paragraph || block.lines.is_empty() || block.lines.len() > 4 {
            return None;
        }
        let text: String = block
            .lines
            .iter()
            .map(Line::text)
            .collect::<Vec<_>>()
            .join(" ");
        let letters = text.chars().filter(|c| c.is_alphabetic()).count();
        let words = text.split_whitespace().count();
        let number = letters == 0 && is_page_number(&text);
        if (letters == 0 && !number) || words > 24 {
            return None;
        }
        let size = block.lines.iter().map(|l| l.size).fold(0.0, f64::max);
        let larger = size >= 1.15 * body;
        let bold = block.lines.iter().all(Line::all_bold);
        let first = &block.lines[0];
        let center = (first.x0 + first.x1) / 2.0;
        let column_center = (first.column_x0 + first.column_x1) / 2.0;
        let centered =
            (center - column_center).abs() < 2.0 * body && first.x0 > first.column_x0 + 2.0 * body;
        let caps = text
            .chars()
            .filter(|c| c.is_alphabetic())
            .all(|c| !c.is_lowercase());
        let space_above = i == 0
            || blocks[i - 1].kind != Kind::Paragraph
            || blocks[i - 1].page != block.page
            || block.lines[0].baseline - blocks[i - 1].lines.last().map_or(0.0, |l| l.baseline)
                > 1.6 * spacing;
        let ends_like_text = text.trim_end().ends_with([',', ';']);
        let space_below = blocks.get(i + 1).is_none_or(|next| {
            next.kind != Kind::Paragraph
                || next.page != block.page
                || next.lines[0].baseline - block.lines.last().map_or(0.0, |l| l.baseline)
                    > 1.6 * spacing
        });
        let once = block.lines.len() > 1 || repeats.get(&first.text()).is_none_or(|&n| n < 3);
        let heading = (larger && !ends_like_text && (!number || (space_above && space_below)))
            || (bold && words <= 12 && space_above && !ends_like_text && block.lines.len() <= 2)
            || (caps
                && centered
                && words <= 10
                && space_above
                && letters >= 3
                && block.lines.len() <= 2)
            || (caps
                && words <= 8
                && space_above
                && space_below
                && letters >= 4
                && block.lines.len() == 1
                && once);
        heading.then(|| (size * 2.0).round() as i64)
    });
    for (i, decision) in decisions.into_iter().enumerate() {
        if let Some(size) = decision {
            is_heading[i] = true;
            heading_sizes.push(size);
        }
    }
    let mut sizes: Vec<i64> = heading_sizes.clone();
    sizes.sort_unstable_by(|a, b| b.cmp(a));
    sizes.dedup();
    let body_key = (body * 2.0).round() as i64;
    let body_top = body_key.saturating_add(1);
    let body_level = (sizes.iter().filter(|&&s| s > body_top).count() + 1).min(6);
    for (i, block) in blocks.iter_mut().enumerate() {
        if !is_heading[i] {
            continue;
        }
        let size = (block.lines.iter().map(|l| l.size).fold(0.0, f64::max) * 2.0).round() as i64;
        let level = if size <= body_top {
            body_level
        } else {
            sizes.binary_search_by(|s| size.cmp(s)).unwrap_or(0) + 1
        };
        block.kind = Kind::Heading(level.clamp(1, 6) as u8);
    }
}

pub fn dictionary(blocks: &[Block]) -> Dictionary {
    let size = blocks.len().div_ceil(crate::parallel::threads() * 4).max(1);
    let parts: Vec<&[Block]> = blocks.chunks(size).collect();
    Dictionary(crate::parallel::parallel_map(&parts, |part| {
        part_words(part)
    }))
}

pub struct Dictionary(Vec<HashSet<String>>);

impl Dictionary {
    fn contains(&self, word: &str) -> bool {
        self.0.iter().any(|part| part.contains(word))
    }
}

fn part_words(blocks: &[Block]) -> HashSet<String> {
    let mut words = HashSet::new();
    for block in blocks {
        let mut split = false;
        for line in &block.lines {
            let text = line.text();
            let second_half = std::mem::replace(&mut split, ends_with_hyphen(&text));
            let parts: Vec<&str> = text.split_whitespace().collect();
            for (i, word) in parts.iter().enumerate() {
                if i + 1 == parts.len() || (i == 0 && second_half) {
                    continue;
                }
                let clean = word.trim_matches(|c: char| !c.is_alphanumeric() && c != '-');
                if clean.is_empty() {
                    continue;
                }
                let lowercase = clean.chars().all(|c| {
                    let mut lower = c.to_lowercase();
                    lower.next() == Some(c) && lower.next().is_none()
                });
                if lowercase {
                    if !words.contains(clean) {
                        words.insert(clean.to_owned());
                    }
                } else {
                    words.insert(clean.to_lowercase());
                }
            }
        }
    }
    words
}

pub fn runs(block: &Block, dictionary: &Dictionary) -> Vec<Run> {
    let mut out: Vec<Run> = Vec::new();
    let push = |out: &mut Vec<Run>, text: &str, piece: &Piece, link: Option<usize>| {
        if text.is_empty() {
            return;
        }
        match out.last_mut() {
            Some(last)
                if last.bold == piece.face.bold
                    && last.italic == piece.face.italic
                    && last.mono == piece.face.monospace
                    && last.script == piece.script
                    && last.link == link =>
            {
                last.text.push_str(text)
            }
            _ => out.push(Run {
                text: text.to_owned(),
                bold: piece.face.bold,
                italic: piece.face.italic,
                mono: piece.face.monospace,
                script: piece.script,
                link,
            }),
        }
    };
    let push_piece = |out: &mut Vec<Run>, text: &str, piece: &Piece| {
        let mut at = 0;
        for (part, link) in &piece.links {
            let (start, end) = (part.start.min(text.len()), part.end.min(text.len()));
            push(out, &text[at..start], piece, None);
            push(out, &text[start..end], piece, Some(*link));
            at = end;
        }
        push(out, &text[at..], piece, None);
    };
    let push_space = |out: &mut Vec<Run>, piece: &Piece, next: Option<&Piece>| {
        let goes_on = next
            .and_then(|next| next.links.first())
            .filter(|(part, _)| part.start == 0)
            .map(|(_, link)| *link);
        let link = out.last().and_then(|run| run.link);
        push(out, " ", piece, link.filter(|_| link == goes_on));
    };
    for (i, line) in block.lines.iter().enumerate() {
        let next = block.lines.get(i + 1);
        let last_run = out.len().saturating_sub(1);
        let line_start = out.last().map_or(0, |run| run.text.len());
        for (k, piece) in line.pieces.iter().enumerate() {
            if piece.space_before && k > 0 {
                push_space(&mut out, piece, Some(piece));
            }
            let text = piece.text.as_str();
            let last_piece = k + 1 == line.pieces.len();
            if last_piece && let Some(next) = next {
                let joined = if may_split_word(text) {
                    join_hyphen(text, &next.text(), dictionary)
                } else {
                    None
                };
                match joined {
                    Some(joined) => push_piece(&mut out, &joined, piece),
                    None => {
                        push_piece(&mut out, text, piece);
                        if !text.ends_with(['—', '\u{AD}']) && !joins_without_space(line, next) {
                            push_space(&mut out, piece, next.pieces.first());
                        }
                    }
                }
                continue;
            }
            push_piece(&mut out, text, piece);
        }
        if is_leader_line(&line.text()) {
            for (k, run) in out.iter_mut().enumerate().skip(last_run) {
                let start = if k == last_run { line_start } else { 0 };
                let text = collapse_leaders(&run.text[start..]);
                run.text.truncate(start);
                run.text.push_str(&text);
            }
        }
    }
    for run in &mut out {
        if run.text.contains('\u{AD}') {
            run.text = run.text.replace('\u{AD}', "");
        }
    }
    if let Some(first) = out.first_mut() {
        let start = first.text.len() - first.text.trim_start().len();
        first.text.drain(..start);
    }
    if let Some(last) = out.last_mut() {
        let end = last.text.trim_end().len();
        last.text.truncate(end);
    }
    out.retain(|r| !r.text.is_empty());
    out
}

pub fn block_text(block: &Block, dictionary: &Dictionary) -> String {
    let runs = runs(block, dictionary).into_iter();
    runs.map(|run| run.text).collect()
}

/// Chinese uses the quotation marks, the ellipsis, the dash, and the middle dot of Latin text, so
/// the character beside them decides.
fn joins_without_space(line: &Line, next: &Line) -> bool {
    fn text(line: &Line) -> impl DoubleEndedIterator<Item = char> {
        let pieces = line.pieces.iter();
        let normal = pieces.filter(|p| p.script == Script::Normal);
        let chars = normal.flat_map(|p| p.text.chars());
        chars
            .filter(|c| !c.is_whitespace() && !matches!(c, '“' | '”' | '‘' | '’' | '…' | '—' | '·'))
    }
    text(line)
        .next_back()
        .is_some_and(breaks_between_characters)
        && text(next).next().is_some_and(breaks_between_characters)
}

/// Some fonts draw the hyphen as a minus sign or a non-breaking hyphen.
const HYPHENS: [char; 6] = ['-', '‐', '\u{2011}', '\u{2212}', '\u{AD}', '¬'];

fn ends_with_hyphen(text: &str) -> bool {
    text.trim_end().ends_with(HYPHENS)
}

fn may_split_word(text: &str) -> bool {
    let text = text.trim_end();
    text.strip_suffix(HYPHENS)
        .or_else(|| text.strip_suffix('–'))
        .is_some_and(|stem| stem.ends_with(char::is_alphanumeric))
}

fn join_hyphen(text: &str, next: &str, dictionary: &Dictionary) -> Option<String> {
    let trimmed = text.trim_end();
    let next = next.trim_start();
    if let Some(stem) = trimmed.strip_suffix('–') {
        let range = stem.ends_with(char::is_numeric) && next.starts_with(char::is_numeric);
        return range.then(|| trimmed.to_owned());
    }
    let stem = trimmed.strip_suffix(HYPHENS)?;
    let word = stem
        .rsplit(|c: char| !c.is_alphanumeric())
        .next()
        .unwrap_or("");
    if !word.is_empty() && next.starts_with(char::is_numeric) {
        return Some(trimmed.to_owned());
    }
    if word.contains(char::is_numeric) && next.starts_with(char::is_alphabetic) {
        // "a 20-|or 30-year loan": the hyphen leaves its word open, so a space follows it.
        let open = next
            .split_whitespace()
            .nth(1)
            .is_some_and(|w| w.starts_with(char::is_numeric));
        return (!open).then(|| trimmed.to_owned());
    }
    let last_token = stem
        .rsplit(char::is_whitespace)
        .next()
        .unwrap_or("")
        .trim_start_matches(|c: char| !c.is_alphanumeric());
    let inner = ['-', '‐', '\u{2011}', '\u{2212}'];
    let (start, last_part) = last_token.rsplit_once(inner).unwrap_or(("", last_token));
    // The two hyphens of "came--with" are a dash.
    let earlier_hyphen = start.ends_with(char::is_alphanumeric);
    let last_word: String = last_part.chars().filter(|c| c.is_alphabetic()).collect();
    let before = stem.chars().last()?;
    if !before.is_alphabetic() || last_word.is_empty() {
        return None;
    }
    let next_token = next.split_whitespace().next().unwrap_or("");
    let next_word: String = next_token
        .chars()
        .take_while(|c| c.is_alphabetic())
        .collect();
    let first = next_word.chars().next()?;
    if trimmed.ends_with('\u{AD}') {
        return Some(stem.to_owned());
    }
    let next_token = next_token.trim_end_matches(|c: char| !c.is_alphanumeric());
    let written =
        |a: &str, link: &str, b: &str| dictionary.contains(&format!("{a}{link}{b}").to_lowercase());
    let is_word = |word: &str| word.chars().count() >= 2 && written(word, "", "");
    let one_letter = |word: &str| word.chars().count() == 1;
    let letter_between = (earlier_hyphen && one_letter(&last_word))
        || (one_letter(&next_word)
            && next_token[next_word.len()..]
                .strip_prefix(inner)
                .is_some_and(|rest| rest.starts_with(char::is_alphabetic)));
    let compound = if written(last_token, "", next_token) {
        false
    } else if letter_between || written(last_token, "-", next_token) {
        true
    } else if written(&last_word, "", &next_word) {
        let next_word = next_word.to_lowercase();
        start
            .split(inner)
            .any(|part| part.to_lowercase() == next_word)
    } else {
        written(&last_word, "-", &next_word)
            || first.is_uppercase()
            || (is_word(&last_word) && (earlier_hyphen || is_word(&next_word)))
    };
    Some(if compound { trimmed } else { stem }.to_owned())
}

#[cfg(test)]
#[path = "flow_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "flow_image_placement_time_tests.rs"]
mod flow_image_placement_time_tests;

#[cfg(test)]
#[path = "flow_running_header_time_tests.rs"]
mod flow_running_header_time_tests;
