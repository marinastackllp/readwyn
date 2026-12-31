use std::ops::RangeInclusive;
use std::sync::Arc;

use ryn_api::{Inline, ReadingPosition, RenderBlock, RenderChapter};

use super::layout::{Fragment, Line, Page};
use super::structure::{render_range, text_blocks};

/// A view opens at the start of the picture that its top cuts. If only the edge of the picture
/// shows, the text below it is the place, or it would go out of view.
const PICTURE_EDGE: f32 = 8.0;

/// `block`: see [`ryn_api::ReadingPosition::block`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Spot {
    pub chapter: u32,
    pub offset: u32,
    pub block: u32,
}

impl Spot {
    pub fn text(chapter: u32, offset: u32) -> Spot {
        Spot {
            chapter,
            offset,
            block: 0,
        }
    }

    /// Without the block, as a caret, a voice, or a device knows the place.
    pub fn text_place(self) -> (u32, u32) {
        (self.chapter, self.offset)
    }
}

impl From<(u32, u32)> for Spot {
    fn from((chapter, offset): (u32, u32)) -> Spot {
        Spot::text(chapter, offset)
    }
}

/// A picture, a rule, or an empty line of a group, or the text line after it. A group has no text.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Mark {
    /// From 1 in each group, in the order of the document.
    pub block: u32,
    /// More than `block` for a line of more than one picture or blank.
    last: u32,
    /// The end of the text before the group.
    from: u32,
    /// The start of the text after the group, or `u32::MAX`.
    pub(super) to: u32,
    is_in_text_line: bool,
    /// Only for the search: a view that shows this picture is at its text.
    is_after_text: bool,
    pub top: f32,
    bottom: f32,
}

impl Mark {
    pub(super) fn moved(self, to: impl Fn(f32) -> f32) -> Mark {
        Mark {
            top: to(self.top),
            bottom: to(self.bottom),
            ..self
        }
    }

    pub(super) fn is_at(&self, offset: u32) -> bool {
        (self.from..=self.to).contains(&offset)
    }

    fn is_text(&self) -> bool {
        self.block == ReadingPosition::TEXT_AFTER_BLOCKS
    }

    /// The pages of one group can start at different offsets, and one of them can be in the text
    /// after it.
    pub(super) fn offset_near(&self, offset: u32) -> u32 {
        offset.clamp(self.from, self.to)
    }
}

fn text_starts(block: &RenderBlock) -> Vec<u32> {
    let texts = text_blocks(block).into_iter();
    let starts = texts.flat_map(|text| &text.inlines).filter_map(|inline| {
        let Inline::Text(run) = inline else {
            return None;
        };
        let before = run.text.chars().position(|c| !c.is_whitespace())?;
        Some(run.start + before as u32)
    });
    starts.collect()
}

pub(super) fn is_without_text_at(block: &RenderBlock, offset: u32) -> bool {
    render_range(block).is_some_and(|range| range.start == offset) && text_starts(block).is_empty()
}

pub(super) struct BlockCount {
    block: u32,
    text_end: u32,
    text_starts: Vec<u32>,
}

impl BlockCount {
    pub fn new(chapter: &RenderChapter) -> BlockCount {
        let mut text_starts: Vec<u32> = chapter.blocks.iter().flat_map(text_starts).collect();
        text_starts.sort_unstable();
        BlockCount {
            block: 0,
            text_end: 0,
            text_starts,
        }
    }

    fn mark(&self, blocks: RangeInclusive<u32>, top: f32, bottom: f32) -> Mark {
        let next = self.text_starts.partition_point(|s| *s < self.text_end);
        Mark {
            block: *blocks.start(),
            last: *blocks.end(),
            from: self.text_end,
            to: self.text_starts.get(next).copied().unwrap_or(u32::MAX),
            is_in_text_line: false,
            is_after_text: false,
            top,
            bottom,
        }
    }

    pub fn add(&mut self, top: f32, bottom: f32) -> Mark {
        self.add_many(1, top, bottom)
    }

    fn add_many(&mut self, blocks: u32, top: f32, bottom: f32) -> Mark {
        let last = self.block.saturating_add(blocks);
        let mark = self.mark(self.block.saturating_add(1)..=last, top, bottom);
        self.block = last;
        mark
    }

    fn end_group(&mut self, top: f32, text_end: u32) -> Option<Mark> {
        const TEXT: u32 = ReadingPosition::TEXT_AFTER_BLOCKS;
        let mark = (self.block > 0).then(|| self.mark(TEXT..=TEXT, top, top));
        self.block = 0;
        self.text_end = self.text_end.max(text_end);
        mark
    }

    /// The width of the page moves a picture or a blank of a paragraph to another line, but not past
    /// a text. So each of them counts, and not the line.
    pub fn add_line(&mut self, line: &Line) -> [Option<Mark>; 3] {
        let is_blank = |f: &&Fragment| f.text.trim().is_empty();
        let texts = line.fragments.iter().filter(|f| !is_blank(f));
        let texts: Vec<f32> = texts.map(|f| f.x).collect();
        let is_before = |x: f32| texts.iter().all(|text| x < *text);
        let is_after = |x: f32| texts.iter().all(|text| x > *text);
        let count = |is_there: &dyn Fn(f32) -> bool| {
            let pictures = pictures(line).filter(|f| is_there(f.x)).count();
            let blanks = line.fragments.iter().filter(is_blank);
            let blanks = blanks.filter(|f| is_there(f.x));
            let blanks: usize = blanks.map(|f| f.text.chars().count()).sum();
            (pictures > 0, (pictures + blanks) as u32)
        };
        let (top, bottom) = (line.top, line.top + line.height);
        let (starts_with_picture, before) = count(&is_before);
        if texts.is_empty() {
            let bottom = if starts_with_picture { bottom } else { top };
            return [Some(self.add_many(before.max(1), top, bottom)), None, None];
        }
        let first = starts_with_picture.then(|| Mark {
            is_in_text_line: true,
            ..self.add_many(before, top, bottom)
        });
        let text = self.end_group(top, text_end(line));
        let after = count(&is_after).1;
        let last = (after > 0).then(|| Mark {
            is_after_text: true,
            ..self.add_many(after, top, bottom)
        });
        [first, text, last]
    }
}

fn pictures(line: &Line) -> impl Iterator<Item = &Fragment> {
    line.generated.iter().filter(|f| f.picture.is_some())
}

fn text_end(line: &Line) -> u32 {
    let text = line.fragments.iter().filter(|f| !f.text.trim().is_empty());
    text.map(|f| f.end()).max().unwrap_or(0)
}

fn places(page: &Page) -> impl Iterator<Item = &Mark> {
    page.marks.iter().filter(|mark| !mark.is_after_text)
}

/// `None`: `page` starts in a text.
pub fn opening(page: &Page) -> Option<&Mark> {
    places(page).find(|mark| mark.is_at(page.start))
}

/// The offset and the block that give `page` again.
pub(super) fn place_of_page(page: &Page) -> (u32, u32) {
    let Some(mark) = opening(page) else {
        return (page.start, 0);
    };
    let marks = page.marks.iter().map(|mark| mark.top);
    let tops = marks.chain(page.lines.iter().map(|line| line.top));
    let top = tops.min_by(f32::total_cmp).unwrap_or(mark.top);
    place_at(page, mark, top, page.start)
}

/// Two cells of a table row can show at one `top`, and another width moves them apart: a person looks
/// at the text, then at the picture, and not at the empty line.
fn place_at(page: &Page, mark: &Mark, top: f32, offset: u32) -> (u32, u32) {
    let is_picture = |mark: &&Mark| (mark.top - top).abs() < 0.5 && mark.bottom > mark.top;
    text_beside(page, mark, top, offset).unwrap_or_else(|| {
        let mark = places(page).find(is_picture).unwrap_or(mark);
        (mark.offset_near(offset), mark.block)
    })
}

fn text_beside(page: &Page, mark: &Mark, top: f32, offset: u32) -> Option<(u32, u32)> {
    let lines = page.lines.iter().filter(|_| !mark.is_in_text_line);
    let lines = lines.filter(|line| (line.top - top).abs() < 0.5);
    let texts = lines.flat_map(|line| &line.fragments);
    let texts = texts.filter(|f| !f.text.trim().is_empty());
    let starts = texts.map(|f| f.start);
    let start = starts.filter(|start| *start >= mark.from).min()?;
    let mut marks = page.marks.iter().filter(|mark| mark.is_text());
    let Some(after) = marks.find(|mark| mark.to == start) else {
        return Some((start, 0));
    };
    let offset = if after.is_at(offset) { offset } else { start };
    Some((offset, after.block))
}

/// `pages` can be the first pages of the chapter.
pub(super) fn has_block(pages: &[Arc<Page>], offset: u32, block: u32) -> bool {
    let mut marks = pages.iter().rev().flat_map(|page| page.marks.iter().rev());
    let last = marks.find(|mark| mark.from <= offset);
    let last = last.filter(|mark| mark.is_at(offset));
    let end = last.map_or(offset, |mark| mark.to);
    let is_shown = |mark: &Mark| mark.is_at(offset) && (mark.block..=mark.last).contains(&block);
    // The search through each page is slow, and a layout asks after each block.
    last.is_some_and(|mark| mark.last >= block)
        && pages.iter().any(|page| page.marks.iter().any(is_shown))
        || pages.last().is_some_and(|page| page.start > end)
}

/// The page and the top of `at`. A `block` after the last one of the group is that last one: a new
/// file of the book can have fewer pictures. `None`: the offset alone gives the place.
pub fn place_of_block<'a>(
    marks: impl Iterator<Item = (usize, &'a Mark)>,
    at: Spot,
) -> Option<(usize, f32)> {
    let before = marks.filter(|(_, mark)| mark.is_at(at.offset) && mark.block <= at.block);
    let mark = before.max_by_key(|(_, mark)| mark.block);
    mark.map(|(page, mark)| (page, mark.top))
}

/// The marks where the page changes, which give the page of each block. The cells of a table row
/// stand side by side, so a page can come again in one group.
pub fn page_changes(pages: &[Arc<Page>]) -> Vec<(usize, Mark)> {
    let marks = |(index, page): (usize, &Arc<Page>)| {
        let marks = page.marks.clone();
        marks.into_iter().map(move |mark| (index, mark))
    };
    let mut marks: Vec<_> = pages.iter().enumerate().flat_map(marks).collect();
    marks.sort_by_key(|(_, mark)| (mark.from, mark.block));
    marks.dedup_by_key(|(page, mark)| (*page, mark.from));
    marks
}

/// The offset and the block at `y` in a page of the view Scroll, or the first ones below it. The
/// block 0 is a text that no group comes before. `offset`: of the first line or picture below `y`.
pub fn block_at(page: &Page, y: f32, offset: u32) -> Option<(u32, u32)> {
    let shows = |mark: &&Mark| mark.top < y - 0.5 && mark.bottom > y + PICTURE_EDGE;
    let next = next_item(page, y);
    let is_place = |mark: &&Mark| mark.is_at(offset) || is_line_of_pictures(page, mark, next);
    let cut = places(page).filter(shows).find(is_place);
    cut.map(|mark| (mark.offset_near(offset), mark.block))
        .or_else(|| block_below(page, y, offset))
}

pub fn block_below(page: &Page, y: f32, offset: u32) -> Option<(u32, u32)> {
    let next = next_item(page, y);
    let is_first = |mark: &Mark| next.is_none_or(|top| mark.top <= top);
    let is_place = |mark: &&Mark| {
        mark.top >= y - 0.5
            && (mark.is_at(offset) && is_first(mark) || is_line_of_pictures(page, mark, next))
    };
    let marks = places(page).filter(is_place);
    let mark = marks.min_by(|a, b| a.top.total_cmp(&b.top));
    mark.map(|mark| place_at(page, mark, mark.top, offset))
        .or(next.map(|_| (offset, 0)))
}

fn next_item(page: &Page, y: f32) -> Option<f32> {
    let tops = super::flow::items(page).map(|(_, top)| top);
    tops.filter(|top| *top >= y - 0.5).min_by(f32::total_cmp)
}

/// A line of pictures alone is no item, so `next` can be the top of a line after its group. A line
/// beside the pictures is a place of its own.
fn is_line_of_pictures(page: &Page, mark: &Mark, next: Option<f32>) -> bool {
    let is_beside = next.is_some_and(|top| top < mark.bottom - 0.5);
    let mut lines = page.lines.iter().filter(|l| l.fragments.is_empty());
    !is_beside && lines.any(|line| (line.top - mark.top).abs() < 0.5)
}

#[cfg(test)]
#[path = "blocks_tests.rs"]
mod tests;
