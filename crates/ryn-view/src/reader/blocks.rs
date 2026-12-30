use ryn_api::{Inline, RenderBlock, RenderChapter};

use super::layout::{Line, Page};
use super::structure::{render_range, text_blocks};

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
    pub top: f32,
    bottom: f32,
}

impl Mark {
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
        let mark = (self.block > 0).then(|| self.mark(top, top));
        self.block = 0;
        self.text_end = self.text_end.max(text_end);
        mark
    }

    /// The width of the page moves a picture of a paragraph to another line, but not past a text.
    pub fn add_line(&mut self, line: &Line) -> [Option<Mark>; 2] {
        let texts = line.fragments.iter().filter(|f| !f.text.trim().is_empty());
        let texts: Vec<f32> = texts.map(|f| f.x).collect();
        let pictures = line.generated.iter().filter(|f| f.picture.is_some());
        let (before, after): (Vec<f32>, Vec<f32>) = pictures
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

    /// `here` and `rest`: the lines of a table row, which can go on on the next page.
    pub fn add_row(&mut self, here: &[Line], rest: &[Line], top: f32) -> Option<Mark> {
        let lines = here.iter().chain(rest).filter(|line| line.has_text());
        match lines.map(text_end).max() {
            Some(end) => self.end_group(top, end),
            None => Some(self.add(top, top)),
        }
    }
}

fn text_end(line: &Line) -> u32 {
    let text = line.fragments.iter().filter(|f| !f.text.trim().is_empty());
    text.map(|f| f.end()).max().unwrap_or(0)
}

pub fn opening(page: &Page) -> Option<&Mark> {
    let mark = page.marks.first()?;
    let lines = page.lines.iter().map(|line| line.top);
    let mut tops = lines.chain(super::flow::block_pictures(page).map(|image| image.rect.y));
    tops.all(|top| top >= mark.top - 0.5).then_some(mark)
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

/// The block at `y` in a page of the view Scroll, or the first one below it: 0 is a text line that
/// no group comes before. A picture that shows in part counts as shown.
pub fn block_at(page: &Page, y: f32) -> Option<u32> {
    let shows = |mark: &&Mark| mark.top < y - 0.5 && mark.bottom > y + 0.5;
    let cut = page.marks.iter().find(shows);
    cut.map(|mark| mark.block).or_else(|| block_below(page, y))
}

pub fn block_below(page: &Page, y: f32) -> Option<u32> {
    let below = |top: &f32| *top >= y - 0.5;
    let marks = page.marks.iter().filter(|mark| below(&mark.top));
    let mark = marks.min_by(|a, b| a.top.total_cmp(&b.top));
    let item = super::flow::items(page).map(|(_, top)| top).filter(below);
    match (mark, item.min_by(f32::total_cmp)) {
        (Some(mark), item) if item.is_none_or(|top| mark.top <= top) => Some(mark.block),
        (_, item) => item.map(|_| 0),
    }
}
