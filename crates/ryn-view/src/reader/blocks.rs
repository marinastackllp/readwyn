use std::ops::Range;
use std::sync::Arc;

use ryn_api::{Inline, RenderBlock, RenderChapter};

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

/// A picture, a rule, or an empty line of a group without text, or the text line after the group.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Mark {
    /// From 1 in each group. A new layout keeps it.
    pub block: u32,
    /// The end of the text before the group.
    from: u32,
    /// The start of the text after the group, or `u32::MAX`.
    pub(super) to: u32,
    is_text: bool,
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

    fn mark(&self, top: f32, bottom: f32) -> Mark {
        let next = self.text_starts.partition_point(|s| *s < self.text_end);
        Mark {
            block: self.block.saturating_add(1),
            from: self.text_end,
            to: self.text_starts.get(next).copied().unwrap_or(u32::MAX),
            is_text: false,
            top,
            bottom,
        }
    }

    pub fn add(&mut self, top: f32, bottom: f32) -> Mark {
        self.add_many(1, top, bottom)
    }

    fn add_many(&mut self, blocks: u32, top: f32, bottom: f32) -> Mark {
        let mark = self.mark(top, bottom);
        self.block = self.block.saturating_add(blocks);
        mark
    }

    fn end_group(&mut self, top: f32, text_end: u32) -> Option<Mark> {
        let mark = (self.block > 0).then(|| Mark {
            is_text: true,
            ..self.mark(top, top)
        });
        self.block = 0;
        self.text_end = self.text_end.max(text_end);
        mark
    }

    /// The width of the page moves a picture of a paragraph to another line, but not past a text.
    pub fn add_line(&mut self, line: &Line) -> [Option<Mark>; 2] {
        let texts = line.fragments.iter().filter(|f| !f.text.trim().is_empty());
        let texts: Vec<f32> = texts.map(|f| f.x).collect();
        let (before, after): (Vec<f32>, Vec<f32>) = pictures(line)
            .map(|picture| picture.x)
            .filter(|x| texts.iter().all(|text| x < text) || texts.iter().all(|text| x > text))
            .partition(|x| texts.iter().all(|text| x < text));
        let (top, bottom) = (line.top, line.top + line.height);
        if texts.is_empty() {
            let mark = match before.len() {
                0 => self.add(top, top),
                pictures => self.add_many(pictures as u32, top, bottom),
            };
            return [Some(mark), None];
        }
        let first = (!before.is_empty()).then(|| self.add_many(before.len() as u32, top, bottom));
        let text = self.end_group(top, text_end(line));
        self.block = after.len() as u32;
        [first, text]
    }

    /// `cells`: the lines of each cell. Only the tallest cell that holds a picture or an empty line
    /// counts its blocks: a page of the row below that cell holds only texts.
    pub fn add_row(&mut self, lines: &[Line], cells: &[Range<usize>]) -> Vec<Mark> {
        let is_block = |line: &Line| !line.has_text() || pictures(line).next().is_some();
        let bottom = |cell: &Range<usize>| {
            let lines = lines[cell.clone()].iter();
            let bottoms = lines.map(|line| line.top + line.height);
            bottoms.max_by(f32::total_cmp).unwrap_or(0.0)
        };
        let with_blocks = cells
            .iter()
            .filter(|cell| lines[(*cell).clone()].iter().any(is_block));
        let counted = with_blocks.max_by(|a, b| bottom(a).total_cmp(&bottom(b)));
        let counted = counted.cloned().unwrap_or(lines.len()..lines.len());
        let end_of_texts = |lines: &[Line]| {
            let texts = lines.iter().filter(|line| line.has_text());
            texts.map(text_end).max()
        };
        let tops = lines.iter().map(|line| line.top);
        let top = tops.filter(|top| top.is_finite()).min_by(f32::total_cmp);
        let text_before = end_of_texts(&lines[..counted.start]);
        let before = text_before.and_then(|end| self.end_group(top.unwrap_or(0.0), end));
        let own = lines[counted.clone()].iter();
        let own = own.flat_map(|line| self.add_line(line)).flatten();
        let marks = before.into_iter().chain(own).collect();
        if let Some(end) = end_of_texts(&lines[counted.end..]) {
            self.end_group(0.0, end);
        }
        marks
    }
}

fn pictures(line: &Line) -> impl Iterator<Item = &Fragment> {
    line.generated.iter().filter(|f| f.picture.is_some())
}

fn text_end(line: &Line) -> u32 {
    let text = line.fragments.iter().filter(|f| !f.text.trim().is_empty());
    text.map(|f| f.end()).max().unwrap_or(0)
}

/// A line without text in a cell beside the one that counts its blocks: it has no mark, and its
/// offset can be far before the text beside it.
pub fn is_beside_group(page: &Page, line: &Line) -> bool {
    let marks = |f: &Fragment| {
        let here = |mark: &&Mark| (mark.top - line.top).abs() < 0.5;
        page.marks
            .iter()
            .filter(here)
            .any(|mark| mark.is_at(f.start))
    };
    !line.has_text() && !line.fragments.iter().any(marks)
}

/// `None`: `page` starts in a text.
pub fn opening(page: &Page) -> Option<&Mark> {
    let first = page.marks.first();
    first.filter(|mark| mark.is_at(page.start))
}

/// `None`: `pages` hold no mark of the group of `offset`.
pub(super) fn group_reaches(pages: &[Arc<Page>], offset: u32, block: u32) -> Option<bool> {
    let mut marks = pages.iter().rev().flat_map(|page| page.marks.iter().rev());
    let last = marks.find(|mark| mark.from <= offset)?;
    last.is_at(offset)
        .then_some(last.is_text || last.block >= block)
}

/// `None`: no page starts in the group, so the offset alone gives the page. A `block` after the last
/// one of the group is that last one: a new file of the book can have fewer pictures.
pub fn page_of_block(
    openings: impl Iterator<Item = (usize, Mark)>,
    offset: u32,
    block: u32,
) -> Option<usize> {
    let mut group = openings.filter(|(_, mark)| mark.is_at(offset)).peekable();
    let (first, _) = *group.peek()?;
    let before = group.take_while(|(_, mark)| mark.block <= block);
    let page = before.last().map(|(page, _)| page);
    Some(page.unwrap_or(first.saturating_sub(1)))
}

/// The offset and the block at `y` in a page of the view Scroll, or the first ones below it. The
/// block 0 is a text that no group comes before. `offset`: of the first line or picture below `y`.
pub fn block_at(page: &Page, y: f32, offset: u32) -> Option<(u32, u32)> {
    let shows = |mark: &&Mark| mark.top < y - 0.5 && mark.bottom > y + PICTURE_EDGE;
    let next = next_item(page, y);
    let is_place = |mark: &&Mark| mark.is_at(offset) || is_line_of_pictures(page, mark, next);
    let cut = page.marks.iter().filter(shows).find(is_place);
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
    let marks = page.marks.iter().filter(is_place);
    let mark = marks.min_by(|a, b| a.top.total_cmp(&b.top));
    mark.map(|mark| (mark.offset_near(offset), mark.block))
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
