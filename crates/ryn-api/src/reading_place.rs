//! Offsets count characters of the canonical text.

use std::ops::Range;

pub use ryn_parse::cut::{cut_at_word, word_reach};

use crate::{BookMatch, Inline, Lookup, RenderBlock, RenderChapter, TextBlock, TocEntry};

pub fn share_at(lengths: &[u32], chapter: u32, offset: u32) -> f32 {
    let (before, total) = read_of_total(lengths, chapter, offset);
    if total == 0 {
        return 0.0;
    }
    (before as f64 / total as f64).clamp(0.0, 1.0) as f32
}

pub fn percent_at(lengths: &[u32], chapter: u32, offset: u32) -> u64 {
    let (before, total) = read_of_total(lengths, chapter, offset);
    (before * 100).checked_div(total).unwrap_or(0)
}

/// Its start and its end are both the offset 0 of the first chapter. Its end is thus the offset 1.
fn is_one_chapter_of_pictures(lengths: &[u32]) -> bool {
    *lengths == [0]
}

pub fn end_of_chapter(lengths: &[u32], chapter: u32) -> u32 {
    if is_one_chapter_of_pictures(lengths) {
        return 1;
    }
    lengths.get(chapter as usize).copied().unwrap_or(0)
}

/// In characters, or in chapters if the book has no text (only pictures).
fn read_of_total(lengths: &[u32], chapter: u32, offset: u32) -> (u64, u64) {
    if is_one_chapter_of_pictures(lengths) {
        return (u64::from(offset.min(1)), 1);
    }
    let total: u64 = lengths.iter().map(|l| u64::from(*l)).sum();
    if total == 0 {
        let last = lengths.len().saturating_sub(1) as u64;
        return (u64::from(chapter).min(last), last);
    }
    let before: u64 = lengths
        .iter()
        .take(chapter as usize)
        .map(|l| u64::from(*l))
        .sum::<u64>()
        + u64::from(offset);
    (before, total)
}

pub fn chapter_ticks(toc: &[TocEntry], lengths: &[u32]) -> Vec<f32> {
    if lengths.iter().all(|l| *l == 0) {
        return Vec::new();
    }
    let mut shares: Vec<f32> = toc
        .iter()
        .filter(|e| e.depth == 0)
        .map(|e| share_at(lengths, e.chapter, e.offset))
        .collect();
    shares.sort_by(f32::total_cmp);
    let mut ticks: Vec<f32> = Vec::new();
    for share in shares {
        let last = ticks.last().copied().unwrap_or(0.0);
        if share >= last + 0.005 && share < 1.0 {
            ticks.push((share * 10_000.0).round() / 10_000.0);
        }
    }
    ticks
}

pub fn place_at_share(share: f32, lengths: &[u32]) -> (u32, u32) {
    let total: u64 = lengths.iter().map(|l| u64::from(*l)).sum();
    let Some(last) = lengths.len().checked_sub(1) else {
        return (0, 0);
    };
    let share = share.clamp(0.0, 1.0) as f64;
    if is_one_chapter_of_pictures(lengths) {
        return (0, u32::from(share == 1.0));
    }
    if total == 0 {
        return ((share * last as f64).round() as u32, 0);
    }
    let mut rest = (share * total as f64).round() as u64;
    for (chapter, length) in lengths.iter().enumerate() {
        let length = u64::from(*length);
        if rest < length || chapter == last {
            return (chapter as u32, rest.min(length) as u32);
        }
        rest -= length;
    }
    (last as u32, lengths[last])
}

/// `percent` is the progress only if it came later than the stored place (a device sync, or "Set"
/// in the Details tab). Pass `None` for a progress that the reader recorded with its place.
pub fn open_place(
    lengths: &[u32],
    stored: Option<(u32, u32)>,
    percent: Option<f32>,
) -> Option<(u32, u32)> {
    let Some(percent) = percent
        .filter(|p| p.is_finite())
        .map(|p| p.clamp(0.0, 100.0))
    else {
        return stored;
    };
    let (_, total) = read_of_total(lengths, 0, 0);
    if total == 0 {
        return stored;
    }
    match stored {
        Some((chapter, offset)) => {
            let offset = offset.min(end_of_chapter(lengths, chapter));
            if percent_at(lengths, chapter, offset) == percent.floor() as u64 {
                return stored;
            }
        }
        None if percent == 0.0 => return None,
        None if is_one_chapter_of_pictures(lengths) && percent < 100.0 => return None,
        None => {}
    }
    Some(place_at_share(percent / 100.0, lengths))
}

pub fn current_entry(toc: &[TocEntry], chapter: u32, offset: u32) -> Option<usize> {
    toc.iter()
        .enumerate()
        .filter(|(_, e)| (e.chapter, e.offset) <= (chapter, offset))
        .fold(
            None,
            |best: Option<(usize, &TocEntry)>, (i, e)| match best {
                Some((_, b)) if (b.chapter, b.offset) > (e.chapter, e.offset) => best,
                _ => Some((i, e)),
            },
        )
        .map(|(i, _)| i)
}

fn short_title(title: &str) -> &str {
    [" · ", ": ", " — ", " – "]
        .iter()
        .filter_map(|separator| title.find(separator))
        .min()
        .map(|end| title[..end].trim())
        .filter(|short| !short.is_empty())
        .unwrap_or(title.trim())
}

pub fn chapter_path(toc: &[TocEntry], chapter: u32, offset: u32) -> Option<String> {
    let current = current_entry(toc, chapter, offset)?;
    let title = toc[current].title.trim();
    if title.is_empty() {
        return None;
    }
    let mut parts = vec![title];
    for entry in ancestors(toc, current).into_iter().rev() {
        let short = short_title(&toc[entry].title);
        if !short.is_empty() {
            parts.push(short);
        }
    }
    parts.reverse();
    Some(parts.join(" · "))
}

pub fn has_children(toc: &[TocEntry], index: usize) -> bool {
    toc.get(index + 1)
        .is_some_and(|next| next.depth > toc[index].depth)
}

pub fn ancestors(toc: &[TocEntry], index: usize) -> Vec<usize> {
    let Some(mut depth) = toc.get(index).map(|e| e.depth) else {
        return Vec::new();
    };
    let mut found = Vec::new();
    for (i, e) in toc[..index].iter().enumerate().rev() {
        if depth == 0 {
            break;
        }
        if e.depth < depth {
            depth = e.depth;
            found.push(i);
        }
    }
    found.reverse();
    found
}

pub fn range_text(chapter: &RenderChapter, range: Range<u32>) -> String {
    fn of_block(block: &TextBlock, range: &Range<u32>) -> String {
        let mut text = String::new();
        for inline in &block.inlines {
            match inline {
                Inline::Text(run) => {
                    for (at, c) in (run.start..=u32::MAX).zip(run.text.chars()) {
                        if range.contains(&at) {
                            text.push(c);
                        }
                    }
                }
                Inline::LineBreak => {
                    if !text.is_empty() {
                        text.push('\n');
                    }
                }
            }
        }
        text.trim().to_owned()
    }
    let mut paragraphs: Vec<String> = Vec::new();
    for block in &chapter.blocks {
        match block {
            RenderBlock::Text(block) => paragraphs.push(of_block(block, &range)),
            RenderBlock::Table { rows, .. } => {
                for cell in rows.iter().flatten().flatten() {
                    paragraphs.push(of_block(cell, &range));
                }
            }
            RenderBlock::Image(_) | RenderBlock::Rule { .. } => {}
        }
    }
    paragraphs.retain(|p| !p.is_empty());
    paragraphs.join("\n\n")
}

pub fn find_query(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

pub fn first_from(matches: &[BookMatch], chapter: u32, offset: u32) -> Option<usize> {
    if matches.is_empty() {
        return None;
    }
    let i = matches.partition_point(|m| (m.chapter, m.start) < (chapter, offset));
    Some(if i < matches.len() { i } else { 0 })
}

pub fn paragraph_at(chapter: &RenderChapter, offset: u32) -> Option<(String, Vec<u32>)> {
    fn of_block(block: &TextBlock, offset: u32) -> Option<(String, Vec<u32>)> {
        let mut text = String::new();
        let mut offsets = Vec::new();
        for inline in &block.inlines {
            match inline {
                Inline::Text(run) => {
                    for (at, c) in (run.start..=u32::MAX).zip(run.text.chars()) {
                        text.push(c);
                        offsets.push(at);
                    }
                }
                Inline::LineBreak => {
                    // White space in a row is one space of the canonical text.
                    let at = match offsets.last() {
                        Some(last) if text.ends_with(char::is_whitespace) => Some(*last),
                        Some(last) => last.checked_add(1),
                        None => Some(0),
                    };
                    if let Some(at) = at {
                        text.push('\n');
                        offsets.push(at);
                    }
                }
            }
        }
        offsets.contains(&offset).then_some((text, offsets))
    }
    find_in_texts(chapter, |block| of_block(block, offset))
}

pub fn first_word_start(chapter: &RenderChapter, range: Range<u32>) -> Option<u32> {
    find_in_texts(chapter, |block| {
        block
            .inlines
            .iter()
            .filter_map(|inline| match inline {
                Inline::Text(run) => Some((run.start..=u32::MAX).zip(run.text.chars())),
                Inline::LineBreak => None,
            })
            .flatten()
            .find(|(at, c)| range.contains(at) && c.is_alphanumeric())
            .map(|(at, _)| at)
    })
}

fn find_in_texts<T>(
    chapter: &RenderChapter,
    mut find: impl FnMut(&TextBlock) -> Option<T>,
) -> Option<T> {
    chapter.blocks.iter().find_map(|block| match block {
        RenderBlock::Text(text) => find(text),
        RenderBlock::Table { rows, .. } => rows.iter().flatten().flatten().find_map(&mut find),
        RenderBlock::Image(_) | RenderBlock::Rule { .. } => None,
    })
}

pub fn canonical_range(offsets: &[u32], start: u32, end: u32) -> Option<Range<u32>> {
    let first = *offsets.get(start as usize)?;
    let last = *offsets.get((end as usize).checked_sub(1)?)?;
    Some(first..last.checked_add(1)?)
}

pub fn lookup_ranges(lookup: &Lookup, offsets: &[u32]) -> Option<Vec<Range<u32>>> {
    lookup
        .readings
        .iter()
        .map(|r| canonical_range(offsets, r.start, r.end))
        .collect()
}

/// The layout of the reader adds the index of a character to the start of its run, so a chapter
/// from another Mac must pass this check.
pub fn runs_fit(chapter: &RenderChapter) -> bool {
    fn block_fits(block: &TextBlock) -> bool {
        block.inlines.iter().all(|inline| match inline {
            Inline::Text(run) => u32::try_from(run.text.chars().count())
                .ok()
                .and_then(|chars| run.start.checked_add(chars))
                .is_some(),
            Inline::LineBreak => true,
        })
    }
    chapter.blocks.iter().all(|block| match block {
        RenderBlock::Text(block) => block_fits(block),
        RenderBlock::Table { rows, .. } => rows.iter().flatten().flatten().all(block_fits),
        RenderBlock::Image(_) | RenderBlock::Rule { .. } => true,
    })
}

#[cfg(test)]
#[path = "reading_place_panic_tests.rs"]
mod panic_tests;
#[cfg(test)]
#[path = "reading_place_tests.rs"]
mod tests;
