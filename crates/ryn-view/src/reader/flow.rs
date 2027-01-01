//! The column has no coordinates for the whole book: the reader lays out only the chapters near the
//! place, and a chapter that is laid out later moves nothing that shows.

use std::collections::HashMap;
use std::ops::{Range, RangeInclusive};
use std::sync::Arc;
use std::time::Duration;

use super::blocks::{Spot, block_at, block_below};
use super::continuous::PicturePlace;
use super::geometry::Geometry;
use super::held::{CaretKeep, PlacedCaret};
use super::layout::{ChapterLayout, Line, Measure, Need, Page, PlacedImage};
use super::model::{ReaderModel, SpreadRef};

/// A page of the view Scroll is a measure of the text, not a sheet: it gives the page numbers, so
/// they do not change with the height of the window.
pub const SCROLL_PAGE_HEIGHT: f32 = 568.0;
pub const CHAPTER_SPACE: f32 = 40.0;
pub const PART_ROOM: f32 = 22.0;
pub const PART_HEIGHT: f32 = 16.0;
pub const BOOK_END_SPACE: f32 = 40.0;
pub const ARROW_LINES: f32 = 3.0;
pub const PAGE_OVERLAP_LINES: f32 = 2.0;
pub const EDGE_BAND: f32 = 8.0;
/// In pixels a second.
pub const EDGE_SPEED: f32 = 120.0;
pub const EDGE_GAIN: f32 = 12.0;
pub const EDGE_MAX_SPEED: f32 = 3000.0;
pub const EDGE_TICK: Duration = Duration::from_millis(16);

pub const COLUMN_MARGIN: f32 = 300.0;

pub fn page_step(view_height: f32, line: f32) -> f32 {
    (view_height - PAGE_OVERLAP_LINES * line).max(line)
}

pub fn edge_speed(y: f32, height: f32) -> f32 {
    let (over, under) = (EDGE_BAND - y, y - (height - EDGE_BAND));
    let speed = |past: f32| (EDGE_SPEED + EDGE_GAIN * past).min(EDGE_MAX_SPEED);
    match (over >= 0.0, under >= 0.0) {
        (true, _) => -speed(over),
        (false, true) => speed(under),
        (false, false) => 0.0,
    }
}

/// `y` is under the top of a page. The top of the first page of a chapter is the top of the space
/// above the chapter.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Place {
    pub chapter: u32,
    pub page: usize,
    pub y: f32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Strip {
    pub chapter: u32,
    pub page: usize,
    pub top: f32,
    pub head: f32,
    pub height: f32,
}

impl Strip {
    pub fn text_top(&self) -> f32 {
        self.top + self.head
    }
}

#[derive(Clone, Copy)]
pub struct Column<'a> {
    pub layouts: &'a HashMap<u32, Arc<ChapterLayout>>,
    pub heads: &'a [f32],
}

impl Column<'_> {
    pub fn last_chapter(&self) -> u32 {
        self.heads.len().saturating_sub(1) as u32
    }

    pub fn head(&self, chapter: u32, page: usize) -> f32 {
        match page {
            0 => self.heads.get(chapter as usize).copied().unwrap_or(0.0),
            _ => 0.0,
        }
    }

    pub fn is_last(&self, chapter: u32, page: usize) -> bool {
        chapter == self.last_chapter()
            && self
                .layouts
                .get(&chapter)
                .is_some_and(|l| l.complete && page + 1 >= l.pages.len())
    }

    pub fn extent(&self, chapter: u32, page: usize) -> Option<f32> {
        let height = self.layouts.get(&chapter)?.pages.get(page)?.height;
        let end = if self.is_last(chapter, page) {
            BOOK_END_SPACE
        } else {
            0.0
        };
        Some(self.head(chapter, page) + height + end)
    }

    pub fn next(&self, chapter: u32, page: usize) -> Option<(u32, usize)> {
        let layout = self.layouts.get(&chapter)?;
        if page + 1 < layout.pages.len() {
            return Some((chapter, page + 1));
        }
        let following = self.layouts.get(&(chapter + 1))?;
        (layout.complete && !following.pages.is_empty()).then_some((chapter + 1, 0))
    }

    pub fn previous(&self, chapter: u32, page: usize) -> Option<(u32, usize)> {
        // The last page of a chapter without a layout has no number yet.
        if page == usize::MAX {
            return None;
        }
        if page > 0 {
            return Some((chapter, page - 1));
        }
        let before = self.layouts.get(&chapter.checked_sub(1)?)?;
        (before.complete && !before.pages.is_empty())
            .then_some((chapter - 1, before.pages.len() - 1))
    }

    pub fn reach(&self, place: Place, want: f32) -> (f32, bool) {
        let (mut chapter, mut page) = (place.chapter, place.page);
        let mut bottom = -place.y;
        loop {
            let Some(extent) = self.extent(chapter, page) else {
                return (bottom, false);
            };
            bottom += extent;
            if self.is_last(chapter, page) {
                return (bottom, true);
            }
            if bottom >= want {
                return (bottom, false);
            }
            match self.next(chapter, page) {
                Some(next) => (chapter, page) = next,
                None => return (bottom, false),
            }
        }
    }

    pub fn moved(&self, place: Place, dy: f32, height: f32) -> Place {
        let mut y = place.y;
        y += if dy > 0.0 {
            let (bottom, _) = self.reach(place, height + dy);
            dy.min((bottom - height).max(0.0))
        } else {
            dy
        };
        let (mut chapter, mut page) = (place.chapter, place.page);
        while y < 0.0 {
            let Some((c, p)) = self.previous(chapter, page) else {
                y = 0.0;
                break;
            };
            (chapter, page) = (c, p);
            y += self.extent(c, p).unwrap_or(0.0);
        }
        while let Some(extent) = self.extent(chapter, page)
            && y >= extent
        {
            let Some(next) = self.next(chapter, page) else {
                y = extent;
                break;
            };
            y -= extent;
            (chapter, page) = next;
        }
        Place { chapter, page, y }
    }

    pub fn within_chapter(&self, place: Place, chapter: u32, dy: f32, height: f32) -> f32 {
        if dy < 0.0 {
            return match place.chapter.cmp(&chapter) {
                std::cmp::Ordering::Less => 0.0,
                std::cmp::Ordering::Greater => dy,
                std::cmp::Ordering::Equal => {
                    let laid_out = self.layouts.get(&chapter).map_or(0, |l| l.pages.len());
                    let above = 0..place.page.min(laid_out);
                    let pages = above.filter_map(|p| self.extent(chapter, p));
                    dy.max(-(place.y + pages.sum::<f32>()))
                }
            };
        }
        if place.chapter > chapter {
            return 0.0;
        }
        let Some(layout) = self.layouts.get(&chapter).filter(|l| l.complete) else {
            return dy;
        };
        let (mut at, mut page) = (place.chapter, place.page);
        let mut bottom = -place.y;
        while let Some(extent) = self.extent(at, page) {
            bottom += extent;
            if at == chapter && page + 1 >= layout.pages.len() {
                return dy.min((bottom - height).max(0.0));
            }
            if bottom >= height + dy {
                break;
            }
            let Some(next) = self.next(at, page) else {
                break;
            };
            (at, page) = next;
        }
        dy
    }

    pub fn filled(&self, place: Place, height: f32) -> Place {
        match self.reach(place, height) {
            (bottom, true) if bottom < height => self.moved(place, bottom - height, height),
            _ => place,
        }
    }

    pub fn knows_end(&self, place: Place, height: f32) -> bool {
        let below = height + 1.0;
        let (bottom, end) = self.reach(place, below);
        end || bottom >= below
    }

    pub fn at_end(&self, place: Place, height: f32) -> bool {
        let (bottom, end) = self.reach(place, height);
        end && bottom <= height + 0.5
    }

    pub fn shown(&self, place: Place, height: f32, margin: f32) -> Vec<Strip> {
        let strip = |chapter: u32, page: usize, top: f32| {
            self.extent(chapter, page).map(|extent| Strip {
                chapter,
                page,
                top,
                head: self.head(chapter, page),
                height: extent,
            })
        };
        let mut strips = Vec::new();
        let (mut chapter, mut page) = (place.chapter, place.page);
        let mut top = -place.y;
        while top > -margin {
            let Some((c, p)) = self.previous(chapter, page) else {
                break;
            };
            (chapter, page) = (c, p);
            top -= self.extent(c, p).unwrap_or(0.0);
            strips.extend(strip(c, p, top));
        }
        strips.reverse();
        let (mut chapter, mut page) = (place.chapter, place.page);
        let mut top = -place.y;
        while let Some(shown) = strip(chapter, page, top) {
            strips.push(shown);
            top += shown.height;
            if top >= height + margin {
                break;
            }
            match self.next(chapter, page) {
                Some(next) => (chapter, page) = next,
                None => break,
            }
        }
        strips
    }

    pub fn offset(&self, place: Place) -> Option<u32> {
        self.first_from(place, |page, y| {
            first_at(page, y).or_else(|| last_picture_at(page, y))
        })
        .or_else(|| self.end_from(place))
    }

    pub fn spot(&self, place: Place) -> Option<Spot> {
        let offset = self.offset(place)?;
        let at = self.first_from(place, |page, y| block_at(page, y, offset));
        let (offset, block) = at.unwrap_or((offset, 0));
        Some(Spot {
            block,
            ..Spot::text(place.chapter, offset)
        })
    }

    pub fn text_offset(&self, place: Place) -> Option<u32> {
        self.first_from(place, first_text_at)
            .or_else(|| self.end_from(place))
    }

    fn first_from<T>(&self, place: Place, first: impl Fn(&Page, f32) -> Option<T>) -> Option<T> {
        let layout = self.layouts.get(&place.chapter)?;
        let mut y = place.y;
        for (index, page) in layout.pages.iter().enumerate().skip(place.page) {
            let head = self.head(place.chapter, index);
            if let Some(found) = first(page, y - head) {
                return Some(found);
            }
            y -= head + page.height;
        }
        None
    }

    fn end_from(&self, place: Place) -> Option<u32> {
        let pages = &self.layouts.get(&place.chapter)?.pages;
        pages.get(place.page..)?.last().map(|page| page.end)
    }

    pub fn first_start(&self, place: Place, height: f32) -> Option<Spot> {
        self.shown(place, height, 0.0).iter().find_map(|strip| {
            let page = self.layouts.get(&strip.chapter)?.pages.get(strip.page)?;
            let offset = self.offset(Place {
                chapter: strip.chapter,
                page: strip.page,
                y: -strip.top,
            })?;
            let (offset, block) = block_below(page, -strip.text_top(), offset)?;
            Some(Spot {
                block,
                ..Spot::text(strip.chapter, offset)
            })
        })
    }

    pub fn shows_spot(&self, place: Place, height: f32, at: Spot) -> bool {
        let Some(to) = self.block_place(at) else {
            return self.shows_line(place, height, at.chapter, at.offset);
        };
        let top = self.top_of_place(place, height, 0.5, to);
        top.is_some_and(|top| top < height)
    }

    fn block_place(&self, at: Spot) -> Option<Place> {
        let layout = self.layouts.get(&at.chapter)?;
        let (page, top) = layout.block_place(at)?;
        Some(self.place_at(at.chapter, page, top))
    }

    pub fn shows_line(&self, place: Place, height: f32, chapter: u32, offset: u32) -> bool {
        let layout = self.layouts.get(&chapter);
        let Some(layout) = layout.filter(|layout| layout.reaches(offset)) else {
            return false;
        };
        let index = layout.page_for_offset(offset);
        let Some(page) = layout.pages.get(index) else {
            return false;
        };
        self.shown(place, height, 0.0)
            .iter()
            .filter(|strip| (strip.chapter, strip.page) == (chapter, index))
            .map(|strip| strip.text_top() + top_of(page, offset))
            .any(|top| -0.5 <= top && top < height)
    }

    /// Each line whose middle is in the view, to the start of the next line. Cells of a table stand
    /// side by side, also over two pages, so these lines are not one range.
    pub fn lines_in_view(&self, place: Place, height: f32) -> Vec<(u32, Range<u32>)> {
        let lines = self.view_lines(place, height).into_iter();
        lines.map(|(chapter, range, _)| (chapter, range)).collect()
    }

    pub fn text_lines_in_view(&self, place: Place, height: f32) -> Vec<(u32, Range<u32>)> {
        let lines = self.view_lines(place, height).into_iter();
        lines
            .filter(|(_, _, has_text)| *has_text)
            .map(|(chapter, range, _)| (chapter, range))
            .collect()
    }

    fn view_lines(&self, place: Place, height: f32) -> Vec<(u32, Range<u32>, bool)> {
        let mut shown = Vec::new();
        for strip in self.shown(place, height, 0.0) {
            let Some(layout) = self.layouts.get(&strip.chapter) else {
                continue;
            };
            let Some(page) = layout.pages.get(strip.page) else {
                continue;
            };
            let in_view = |middle: f32| (0.0..height).contains(&(strip.text_top() + middle));
            if is_blank(&layout.pages, strip.page) {
                if in_view(page.height / 2.0) {
                    shown.push((
                        strip.chapter,
                        page.start..page.end.max(page.start + 1),
                        false,
                    ));
                }
                continue;
            }
            let after = layout.pages.get(strip.page + 1).map(|next| next.start);
            let beside = layout.pages.iter();
            let beside = beside.filter(|p| p.start <= page.end && page.start <= p.end);
            let starts: Vec<u32> = beside
                .flat_map(|page| line_starts(page).map(|(start, _)| start))
                .chain(after)
                .collect();
            for line in page
                .lines
                .iter()
                .filter(|l| in_view(l.top + l.height / 2.0))
            {
                if let Some(start) = line.fragments.first().map(|f| f.start) {
                    let end = starts.iter().filter(|next| **next > start).min();
                    let range = start..end.copied().unwrap_or(page.end);
                    shown.push((strip.chapter, range, line.has_text()));
                }
            }
        }
        shown
    }

    /// The line that holds the offset, not a picture that has the offset of the text after it.
    pub fn line_at(&self, chapter: u32, offset: u32) -> Option<Place> {
        let pages = &self.layouts.get(&chapter)?.pages;
        let of_blank = |index: usize| pages[index].start == offset && is_blank(pages, index);
        if offset >= pages.last()?.end || (0..pages.len()).any(of_blank) {
            return self.page_place(chapter, offset);
        }
        // An empty line of the next cell can have the start of a line of text.
        let nearest_on = |page: &Page| {
            let starts = page.lines.iter().filter_map(|line| {
                let start = line.fragments.first()?.start;
                (start <= offset).then(|| ((start, line.has_text()), line.top))
            });
            starts.max_by_key(|(start, _)| *start)
        };
        let mut nearest: Option<((u32, bool), usize, f32)> = None;
        for (index, page) in pages.iter().enumerate().rev() {
            let is_before = nearest.is_some_and(|((start, _), ..)| page.end < start);
            if page.start > offset || is_before {
                continue;
            }
            if let Some((start, top)) = nearest_on(page)
                && nearest.is_none_or(|(of, ..)| start > of)
            {
                nearest = Some((start, index, top));
            }
        }
        match nearest {
            Some((_, index, top)) => Some(self.place_at(chapter, index, top)),
            None => self.page_place(chapter, offset),
        }
    }

    /// From the top of the view. `None` if `at` is more than `margin` outside the view.
    pub fn top_of_place(&self, place: Place, height: f32, margin: f32, at: Place) -> Option<f32> {
        self.shown(place, height, margin)
            .iter()
            .find(|strip| (strip.chapter, strip.page) == (at.chapter, at.page))
            .map(|strip| strip.top + at.y)
            .filter(|top| -margin <= *top && *top < height + margin)
    }

    pub fn is_last_line(
        &self,
        chapter: u32,
        offset: u32,
        skips: impl Fn(&PlacedImage) -> bool,
    ) -> bool {
        self.nothing_read(chapter, skips, |_, start, _| start > offset)
    }

    pub fn is_last_picture(&self, chapter: u32, picture: PicturePlace) -> bool {
        let layout = self.layouts.get(&chapter);
        let page = layout.and_then(|layout| layout.pages.get(picture.page));
        let image = page.and_then(|page| page.images.get(picture.number));
        image.is_some_and(|image| {
            self.nothing_read(chapter, PlacedImage::is_decoration, |page, _, top| {
                page > picture.page || (page == picture.page && top > image.rect.y)
            })
        })
    }

    fn nothing_read(
        &self,
        chapter: u32,
        skips: impl Fn(&PlacedImage) -> bool,
        after: impl Fn(usize, u32, f32) -> bool,
    ) -> bool {
        let layout = self.layouts.get(&chapter).filter(|l| l.complete);
        let reads = |(index, page): (usize, &Arc<Page>)| {
            let starts = |line: &Line| line.fragments.first().map(|f| f.start);
            let mut lines = page.lines.iter().filter(|line| line.has_text());
            let mut images = page.images.iter().filter(|image| !skips(image));
            lines.any(|l| starts(l).is_some_and(|start| after(index, start, l.top)))
                || images.any(|image| after(index, image.offset, image.rect.y))
        };
        chapter == self.last_chapter()
            && layout.is_some_and(|layout| !layout.pages.iter().enumerate().rev().any(reads))
    }

    pub fn place_of_spot(&self, at: Spot) -> Option<Place> {
        self.block_place(at)
            .or_else(|| self.place_of(at.chapter, at.offset))
    }

    pub fn place_of(&self, chapter: u32, offset: u32) -> Option<Place> {
        let layout = self.layouts.get(&chapter)?;
        if chapter == self.last_chapter() && layout.ends_at(offset) {
            let page = layout.pages.len().checked_sub(1)?;
            let y = self.extent(chapter, page)?;
            return Some(Place { chapter, page, y });
        }
        let mut images = layout.pages.iter().flat_map(|page| block_pictures(page));
        if images.any(|image| image.offset == offset) {
            return self.page_place(chapter, offset);
        }
        self.line_at(chapter, offset)
    }

    fn page_place(&self, chapter: u32, offset: u32) -> Option<Place> {
        let layout = self.layouts.get(&chapter)?;
        let index = layout.page_for_offset(offset);
        let page = layout.pages.get(index)?;
        Some(self.place_at(chapter, index, top_of(page, offset)))
    }

    pub fn place_of_picture(&self, chapter: u32, picture: PicturePlace) -> Option<Place> {
        let page = self.layouts.get(&chapter)?.pages.get(picture.page)?;
        let image = page.images.get(picture.number)?;
        Some(self.place_at(chapter, picture.page, image.rect.y))
    }

    /// A picture that is taller than the view shows from its top.
    pub fn shows_picture(
        &self,
        place: Place,
        height: f32,
        chapter: u32,
        picture: PicturePlace,
    ) -> bool {
        let rect = self
            .layouts
            .get(&chapter)
            .and_then(|layout| layout.pages.get(picture.page)?.images.get(picture.number))
            .map(|image| image.rect);
        let strips = self.shown(place, height, 0.0);
        let strip = strips
            .iter()
            .find(|strip| (strip.chapter, strip.page) == (chapter, picture.page));
        rect.zip(strip).is_some_and(|(rect, strip)| {
            let top = strip.text_top() + rect.y;
            top >= -0.5 && (top <= 0.5 || top + rect.height <= height + 0.5)
        })
    }

    fn place_at(&self, chapter: u32, page: usize, top: f32) -> Place {
        let y = if page == 0 && top <= 0.5 {
            0.0
        } else {
            self.head(chapter, page) + top
        };
        Place { chapter, page, y }
    }
}

pub fn has_text(page: &Page) -> bool {
    page.lines.iter().any(Line::has_text)
}

/// A blank page gives a screen reader one line, at the start of the page, so no page with text may
/// hold that start.
pub fn is_blank(pages: &[Arc<Page>], index: usize) -> bool {
    let Some(page) = pages.get(index) else {
        return false;
    };
    !has_text(page)
        && !pages.iter().any(|other| {
            other.start <= page.start
                && page.start < other.end.max(other.start + 1)
                && has_text(other)
        })
}

/// Of the pages that have an offset of `offsets`.
pub(super) fn spoken_lines(
    pages: &[Arc<Page>],
    offsets: RangeInclusive<u32>,
) -> impl DoubleEndedIterator<Item = Range<u32>> + '_ {
    let pages_there = pages
        .iter()
        .enumerate()
        .filter(move |(_, page)| page.start <= *offsets.end() && page.end >= *offsets.start());
    pages_there.flat_map(|(index, page)| {
        let blank = is_blank(pages, index).then_some(page.start..page.start);
        let texts = page.lines.iter().filter(|line| line.has_text());
        let texts = texts.filter_map(|line| {
            let (first, last) = (line.fragments.first()?, line.fragments.last()?);
            Some(first.start..last.end())
        });
        blank.into_iter().chain(texts)
    })
}

fn line_starts(page: &Page) -> impl Iterator<Item = (u32, f32)> + '_ {
    let lines = page.lines.iter();
    lines.filter_map(|l| Some((l.fragments.first()?.start, l.top)))
}

pub(super) fn block_pictures(page: &Page) -> impl Iterator<Item = &PlacedImage> {
    page.images.iter().filter(|image| !image.in_line)
}

pub fn items(page: &Page) -> impl Iterator<Item = (u32, f32)> + '_ {
    line_starts(page).chain(block_pictures(page).map(|i| (i.offset, i.rect.y)))
}

pub fn first_at(page: &Page, y: f32) -> Option<u32> {
    items(page)
        .filter(|(_, top)| *top >= y - 0.5)
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(offset, _)| offset)
}

/// The last picture of a chapter can be taller than the view: while it shows, its end is not read.
fn last_picture_at(page: &Page, y: f32) -> Option<u32> {
    let shows = |image: &&PlacedImage| image.rect.y + image.rect.height > y + 0.5;
    let last = block_pictures(page).filter(|image| image.offset + 1 == page.end);
    last.filter(shows).map(|image| image.offset).next()
}

/// A page without text has one line for a screen reader, which starts with the page.
fn first_text_at(page: &Page, y: f32) -> Option<u32> {
    let texts: Vec<(u32, f32)> = page
        .lines
        .iter()
        .filter_map(|line| {
            let text = line.fragments.iter().find(|f| !f.text.trim().is_empty())?;
            Some((text.start, line.top))
        })
        .collect();
    if texts.is_empty() {
        return Some(page.start);
    }
    texts
        .into_iter()
        .filter(|(_, top)| *top >= y - 0.5)
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(offset, _)| offset)
}

/// A picture and the text after it start at one offset: that offset is the picture, and each offset
/// after it is in the text.
pub fn top_of(page: &Page, offset: u32) -> f32 {
    let started = items(page).filter(|(start, _)| *start <= offset);
    let Some(last) = started.map(|(start, _)| start).max() else {
        return 0.0;
    };
    let mut tops = items(page)
        .filter(|(start, _)| *start == last)
        .map(|(_, top)| top);
    // `items` gives the lines before the pictures.
    let top = if last == offset {
        tops.last()
    } else {
        tops.next()
    };
    top.unwrap_or(0.0)
}

impl ReaderModel {
    pub(super) fn set_column_place(&mut self, place: Place) {
        self.place.spread = SpreadRef {
            chapter: place.chapter,
            page: place.page,
        };
        self.place.scroll_y = place.y;
    }

    pub fn scroll_by(&mut self, dy: f32) -> bool {
        self.scroll_by_with(dy, true)
    }

    /// `moves_caret`: see [`ReaderModel::begin_turn_with`].
    pub fn scroll_by_with(&mut self, dy: f32, moves_caret: bool) -> bool {
        let Some(geometry) = self.pages.geometry.filter(|g| g.scroll) else {
            return false;
        };
        if self.place.target().is_some() {
            return false;
        }
        let place = self.column_place();
        let moved = self.column().moved(place, dy, geometry.view_height);
        if moved == place {
            return false;
        }
        self.leave_kept_jump();
        self.listen.page_moved();
        if !moves_caret {
            // Without a caret, the document puts it on the first line in view.
            if self.place.a11y_caret.is_none() {
                self.place.place_caret(self.first_line_in_view());
            }
        }
        let placed = self.place.placed_caret();
        self.set_column_place(moved);
        self.place.held.turn(dy > 0.0);
        self.move_caret_with_scroll(placed, moves_caret);
        self.keep_reading_position();
        true
    }

    /// A caret that stays behind is an old place: a screen reader that reads on from it brings that
    /// place back.
    fn move_caret_with_scroll(&mut self, placed: Option<PlacedCaret>, moves_caret: bool) {
        let Some((chapter, offset)) = self.place.a11y_caret else {
            return;
        };
        let stays = if moves_caret {
            placed.is_none() && self.spread_holds(chapter, offset, 1)
        } else {
            chapter == self.place.spread.chapter
        };
        if stays {
            self.place.held.leave_placed_caret(placed);
        } else {
            self.place.place_caret(self.first_line_in_view());
        }
    }

    /// The view also moves without a scroll: a window size and the end of a look move it.
    fn keep_placed_caret_in_view(&mut self) {
        if self.place.target().is_some() || self.place.held.caret() == CaretKeep::CanBeOld {
            return;
        }
        let Some(first) = self.first_line_in_view() else {
            return;
        };
        let column = self.column();
        let line = |(chapter, offset)| column.line_at(chapter, offset);
        let place = self.place_to_show().map(Spot::text_place);
        let place = place.filter(|place| line(*place) == line(first));
        self.place.place_caret(place.or(Some(first)));
    }

    pub fn first_line_in_view(&self) -> Option<(u32, u32)> {
        let place = self.column_place();
        Some((place.chapter, self.column().text_offset(place)?))
    }

    pub(super) fn column_stays(&self, at: Spot) -> bool {
        let Some(geometry) = self.pages.geometry else {
            return false;
        };
        let column = self.column();
        // Each place beyond the last line of a part of a layout would be that line.
        let jump = |at: Spot| {
            let layout = column.layouts.get(&at.chapter)?;
            layout.reaches_spot(at).then_some(())?;
            let place = column.place_of_spot(at)?;
            Some(column.filled(place, geometry.view_height))
        };
        let here = match self.place.target_spot() {
            Some(target) => jump(target),
            None => Some(self.column_place()),
        };
        let line = |place: Place| column.spot(place);
        jump(at)
            .and_then(line)
            .is_some_and(|there| here.and_then(line) == Some(there))
    }

    /// Call it only without a press: a drag keeps the selection and its chapter.
    pub fn leave_place(&mut self) {
        self.marks.end_selection();
        self.place.pressed_chapter = None;
    }

    pub fn near_chapter(&self) -> Option<u32> {
        if !self.scrolls() {
            let here = self.place.spread.chapter;
            let partial = self.pages.chapters.contains_key(&here)
                && !self.pages.layouts.get(&here).is_some_and(|l| l.complete);
            return (self.pages.whole_chapter && partial).then_some(here);
        }
        let (first, last) = self.place.column_chapters;
        let (first, last) = (first.saturating_sub(1), last + 1);
        let here = self.place.spread.chapter;
        let order = (here..=last).chain((first..here).rev());
        order
            .filter(|c| self.pages.chapters.contains_key(c))
            .find(|c| !self.pages.layouts.get(c).is_some_and(|l| l.complete))
    }

    pub fn near_chapter_missing(&self) -> bool {
        self.near_chapter().is_some()
    }

    pub fn update_column(&mut self, geometry: Geometry, measure: &dyn Measure) {
        let height = geometry.view_height;
        if let Some(target) = self.place.target_spot() {
            self.lay_out(target.chapter, Need::of(target), None, measure);
            self.reach_in_column();
        }
        if self.place.target().is_none() {
            self.fill_column(height, measure);
            self.fill_view(height);
        }
        let strips = self
            .column()
            .shown(self.column_place(), height, COLUMN_MARGIN + height);
        if let (Some(first), Some(last)) = (strips.first(), strips.last()) {
            self.place.column_chapters = (first.chapter, last.chapter);
        }
        if self.place.placed_caret().is_some() {
            self.keep_placed_caret_in_view();
        } else {
            self.follow_caret(1);
        }
        self.keep_reading_position();
        self.forget_far_chapters();
    }

    pub(super) fn reach_in_column(&mut self) {
        if let Some(target) = self.place.target_spot()
            && let Some(layout) = self.pages.layouts.get(&target.chapter)
            && layout.reaches_spot(target)
            && let Some(place) = self.column().place_of_spot(target)
        {
            self.set_column_place(place);
            self.place.held.reach(target.chapter, target.offset);
        }
    }

    pub(super) fn fill_view(&mut self, height: f32) {
        let place = self.place_below_top().unwrap_or(self.column_place());
        let filled = self.column().filled(place, height);
        self.set_column_place(filled);
    }

    /// A higher view can move its top to a line before the place to show: a lower view then shows
    /// that place again.
    fn place_below_top(&self) -> Option<Place> {
        let to_show = self.place_to_show()?;
        let (column, here) = (self.column(), self.column_place());
        let top = column.spot(here)?;
        if to_show.block == 0 && top.text_place() >= to_show.text_place() {
            return None;
        }
        let place = column.place_of_spot(to_show)?;
        let order = |place: Place| (place.chapter, place.page);
        let above = to_show.block == 0
            || order(here) < order(place)
            || (order(here) == order(place) && here.y < place.y);
        // A note that goes can move the start of the line, and the view stays.
        (above && column.place_of_spot(top) != Some(place)).then_some(place)
    }

    /// A chapter gets shorter when a note goes: its last line then takes the top of the view.
    fn stay_on_a_page(&mut self) {
        let SpreadRef { chapter, page } = self.place.spread;
        let Some(layout) = self.pages.layouts.get(&chapter).filter(|l| l.complete) else {
            return;
        };
        if page < layout.pages.len() {
            return;
        }
        let Some(last) = layout.pages.last() else {
            return;
        };
        let top = items(last).map(|(_, top)| top).fold(0.0, f32::max);
        let place = self.column().place_at(chapter, layout.pages.len() - 1, top);
        self.set_column_place(place);
    }

    /// A frame lays out only what the next frames can show. The rest comes between frames.
    pub fn fill_column(&mut self, height: f32, measure: &dyn Measure) {
        let want = 2.0 * height + COLUMN_MARGIN;
        let here = self.place.spread;
        let need = here.page.checked_add(1).map_or(Need::All, Need::Pages);
        self.lay_out(here.chapter, need, None, measure);
        if here.page == usize::MAX {
            self.resolve_last_spread();
            if self.place.spread.page == usize::MAX {
                return;
            }
        }
        self.stay_on_a_page();
        loop {
            let strips = self.column().shown(self.column_place(), want, 0.0);
            let (chapter, pages) = match strips.last() {
                Some(last) if last.top + last.height >= want => return,
                Some(last) => (last.chapter, last.page + 1),
                None => (self.place.spread.chapter, self.place.spread.page),
            };
            let complete = self.pages.layouts.get(&chapter).is_some_and(|l| l.complete);
            let (chapter, pages) = if complete {
                (chapter + 1, 0)
            } else {
                (chapter, pages)
            };
            if chapter as usize >= self.doc.book.chapters.len() {
                return;
            }
            self.lay_out(chapter, Need::Pages(pages + 2), None, measure);
            let laid_out = self
                .pages
                .layouts
                .get(&chapter)
                .map_or(0, |l| l.pages.len());
            if laid_out <= pages {
                return;
            }
        }
    }
}

#[cfg(test)]
#[path = "flow_column_tests.rs"]
mod column_tests;
#[cfg(test)]
#[path = "flow_panic_tests.rs"]
mod panic_tests;
#[cfg(test)]
#[path = "flow_tests.rs"]
mod tests;
