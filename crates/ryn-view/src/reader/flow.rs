//! The column of the view Scroll (`ReaderScroll`): the pages of the chapters near the
//! view, put edge to edge.
//!
//! The column has no coordinates for the whole book: a place is a page of a chapter and a
//! distance under the top of that page. The reader lays out only the chapters near the
//! place, so a very long book costs what a short one costs, and a chapter that is laid
//! out later moves nothing that shows.

use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;

use super::geometry::Geometry;
use super::layout::{ChapterLayout, Measure, Need, Page};
use super::model::{ReaderModel, SpreadRef};

/// The height of the text of a page in the view Scroll. A page there is a measure of the
/// text, not a sheet: it gives the page numbers, so they do not change with the height of
/// the window. It is the text of a page of two in the window of the boards (1280 × 800).
pub const SCROLL_PAGE_HEIGHT: f32 = 568.0;
/// The space above the first line of a chapter (`.column .brk`, its `margin-top`).
pub const CHAPTER_SPACE: f32 = 40.0;
/// The room of the name of the part over a chapter: a line of 16 px and 6 px under it
/// (`.column .brk small`).
pub const PART_ROOM: f32 = 22.0;
pub const PART_HEIGHT: f32 = 16.0;
pub const BOOK_END_SPACE: f32 = 40.0;
pub const ARROW_LINES: f32 = 3.0;
pub const PAGE_OVERLAP_LINES: f32 = 2.0;
/// The band inside each edge of the view where a drag counts as at the edge.
pub const EDGE_BAND: f32 = 8.0;
/// The speed of a drag at the inner side of the band, in pixels a second: 4 lines.
pub const EDGE_SPEED: f32 = 120.0;
/// What each pixel past the inner side of the band adds to the speed.
pub const EDGE_GAIN: f32 = 12.0;
pub const EDGE_MAX_SPEED: f32 = 3000.0;
/// The time between two moves of a drag at an edge. The pointer can rest there, so a
/// timer moves the column, not the events of the mouse. The selection follows each move,
/// and the release stops the column.
pub const EDGE_TICK: Duration = Duration::from_millis(16);

/// The column above and under the view that the reader lays out and draws in the view
/// Scroll: its images load before they come into the view.
pub const COLUMN_MARGIN: f32 = 300.0;

/// How far a page key moves the column: the height of the view less two lines, so that
/// the eye finds its place.
pub fn page_step(view_height: f32, line: f32) -> f32 {
    (view_height - PAGE_OVERLAP_LINES * line).max(line)
}

/// The speed of the column under a drag, in pixels a second, for a pointer `y` under the
/// top of a view `height` high: down the book if positive, and 0 away from the edges.
/// It grows with the distance past the edge.
pub fn edge_speed(y: f32, height: f32) -> f32 {
    let (over, under) = (EDGE_BAND - y, y - (height - EDGE_BAND));
    let speed = |past: f32| (EDGE_SPEED + EDGE_GAIN * past).min(EDGE_MAX_SPEED);
    match (over >= 0.0, under >= 0.0) {
        (true, _) => -speed(over),
        (false, true) => speed(under),
        (false, false) => 0.0,
    }
}

/// A place in the column: `y` under the top of a page. The top of a chapter's first page
/// is the top of the space above the chapter.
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
    /// The top of the page in the view. Above the top of the view it is negative.
    pub top: f32,
    /// The space above the text of the page: the space above a chapter, on its first page.
    pub head: f32,
    /// The whole height of the page, with `head`.
    pub height: f32,
}

impl Strip {
    pub fn text_top(&self) -> f32 {
        self.top + self.head
    }
}

/// The chapters that are laid out, as one column.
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

    /// The height of a page in the column, with the space above a chapter and under the
    /// book. `None` while it is not laid out.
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

    /// The page before a page, if it is laid out. A chapter above the place must be laid
    /// out in full: its pages come from its start.
    pub fn previous(&self, chapter: u32, page: usize) -> Option<(u32, usize)> {
        if page > 0 {
            return Some((chapter, page - 1));
        }
        let before = self.layouts.get(&chapter.checked_sub(1)?)?;
        (before.complete && !before.pages.is_empty())
            .then_some((chapter - 1, before.pages.len() - 1))
    }

    /// The bottom of the column under the place, in the view, as far as `want`, and
    /// whether that is the end of the book.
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

    /// `place` moved down the column by `dy` (up if negative), in a view `height` high.
    /// It stops at what is laid out, and the view stays full at the end of the book.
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

    /// `dy`, cut so that the move ends with the start of `chapter` at the top of the view,
    /// or with its end at the bottom of the view. If that edge is in the view already, it
    /// is 0. While the end of the chapter is not laid out, `moved` stops the column. A drag
    /// stays in the chapter of its press, so a pointer past the edge then selects to the end
    /// of the chapter.
    pub fn within_chapter(&self, place: Place, chapter: u32, dy: f32, height: f32) -> f32 {
        if dy < 0.0 {
            return match place.chapter.cmp(&chapter) {
                std::cmp::Ordering::Less => 0.0,
                std::cmp::Ordering::Greater => dy,
                std::cmp::Ordering::Equal => {
                    let pages = (0..place.page).filter_map(|p| self.extent(chapter, p));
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

    /// `place`, moved up so that the view is full, if the book ends inside the view.
    pub fn filled(&self, place: Place, height: f32) -> Place {
        match self.reach(place, height) {
            (bottom, true) if bottom < height => self.moved(place, bottom - height, height),
            _ => place,
        }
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

    /// The canonical-text offset of the place in its chapter: the first line at or under
    /// the top of the view. After the last line of the chapter it is the end of the
    /// chapter.
    pub fn offset(&self, place: Place) -> Option<u32> {
        let layout = self.layouts.get(&place.chapter)?;
        let mut y = place.y;
        let mut end = None;
        for (index, page) in layout.pages.iter().enumerate().skip(place.page) {
            let head = self.head(place.chapter, index);
            if let Some(offset) = first_at(page, y - head) {
                return Some(offset);
            }
            end = Some(page.end);
            y -= head + page.height;
        }
        end
    }

    /// The chapter and the offset of the first line or picture that starts at or under the
    /// top of a view `height` high at `place`, on the pages in the view.
    pub fn first_start(&self, place: Place, height: f32) -> Option<(u32, u32)> {
        self.shown(place, height, 0.0).iter().find_map(|strip| {
            let page = self.layouts.get(&strip.chapter)?.pages.get(strip.page)?;
            Some((strip.chapter, first_at(page, -strip.text_top())?))
        })
    }

    /// True if the line of `offset` of `chapter` starts in a view `height` high at `place`.
    pub fn shows_line(&self, place: Place, height: f32, chapter: u32, offset: u32) -> bool {
        let Some(layout) = self.layouts.get(&chapter) else {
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

    /// The place that shows `offset` of `chapter`: its line at the top of the view, so
    /// that a place that opens again shows the same line at the same height. The first
    /// line of a chapter shows with the space above the chapter.
    pub fn place_of(&self, chapter: u32, offset: u32) -> Option<Place> {
        let layout = self.layouts.get(&chapter)?;
        let index = layout.page_for_offset(offset);
        let page = layout.pages.get(index)?;
        let top = top_of(page, offset);
        if index == 0 && top <= 0.5 {
            return Some(Place {
                chapter,
                page: 0,
                y: 0.0,
            });
        }
        Some(Place {
            chapter,
            page: index,
            y: self.head(chapter, index) + top,
        })
    }
}

/// The items of a page that start a place: each line with text, and each image, with
/// their offsets and their tops.
pub fn items(page: &Page) -> impl Iterator<Item = (u32, f32)> + '_ {
    let lines = page
        .lines
        .iter()
        .filter_map(|l| Some((l.fragments.first()?.start, l.top)));
    let images = page.images.iter().map(|i| (i.offset, i.rect.y));
    lines.chain(images)
}

pub fn first_at(page: &Page, y: f32) -> Option<u32> {
    items(page)
        .filter(|(_, top)| *top >= y - 0.5)
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(offset, _)| offset)
}

/// The top of the item of `page` that holds `offset`: the last one that starts at or
/// before it. A picture and the text after it start at one offset: that offset is the
/// picture, and each offset after it is in the text.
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
    /// Puts the place of the view Scroll at `place` of the column.
    pub fn set_column_place(&mut self, place: Place) {
        self.place.spread = SpreadRef {
            chapter: place.chapter,
            page: place.page,
        };
        self.place.scroll_y = place.y;
    }

    /// Moves the column of the view Scroll by `dy`, down the book if positive. It stops at
    /// what is laid out. The column does not move while a place waits to be found. It
    /// returns true if the place moved: the front end then closes what belongs to the place
    /// that went.
    pub fn scroll_by(&mut self, dy: f32) -> bool {
        let Some(geometry) = self.pages.geometry.filter(|g| g.scroll) else {
            return false;
        };
        if self.place.target.is_some() {
            return false;
        }
        let place = self.column_place();
        let moved = self.column().moved(place, dy, geometry.view_height);
        if moved == place {
            return false;
        }
        self.leave_kept_jump();
        self.set_column_place(moved);
        self.place.anchor = None;
        self.place.jumped = false;
        self.place.end = None;
        self.place.moved_in = Some(self.shown_in());
        true
    }

    /// True if a jump to `offset` of `chapter` leaves the same line at the top of the view
    /// Scroll. A place that waits to be found counts as the place of the column.
    pub fn column_stays(&self, chapter: u32, offset: u32) -> bool {
        let Some(geometry) = self.pages.geometry else {
            return false;
        };
        let column = self.column();
        let jump = |chapter: u32, offset: u32| {
            let place = column.place_of(chapter, offset)?;
            Some(column.filled(place, geometry.view_height))
        };
        let here = match self.place.target {
            Some(target) => jump(self.place.spread.chapter, target),
            None => Some(self.column_place()),
        };
        let line = |place: Place| Some((place.chapter, column.offset(place)?));
        jump(chapter, offset)
            .and_then(line)
            .is_some_and(|there| here.and_then(line) == Some(there))
    }

    /// Ends the selection and forgets the chapter of the last press: they belong to the
    /// place that went. A drag keeps them, so the front end calls this only without a
    /// press.
    pub fn leave_place(&mut self) {
        self.marks.selection = None;
        self.place.pressed_chapter = None;
    }

    /// The chapter near the view that the column wants in full and that is loaded: the
    /// chapter of the place, then the chapters around it. In the view Pages, only the
    /// chapter of the spread while a screen reader reads it (`ReaderPages::whole_chapter`).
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

    /// The view Scroll: finds a place that waits, lays out the column with `measure`, and
    /// keeps the view full at the end of the book.
    pub fn update_column(&mut self, geometry: Geometry, measure: &dyn Measure) {
        let height = geometry.view_height;
        if let Some(offset) = self.place.target {
            let chapter = self.place.spread.chapter;
            self.lay_out(chapter, Need::Offset(offset), None, measure);
            if let Some(layout) = self.pages.layouts.get(&chapter)
                && (layout.complete
                    || layout.page_for_offset(offset) + 1 < layout.pages.len()
                    || layout.pages.last().is_some_and(|p| p.end > offset))
                && let Some(place) = self.column().place_of(chapter, offset)
            {
                self.set_column_place(place);
                self.place.anchor = Some(offset);
                self.place.target = None;
            }
        }
        if self.place.target.is_none() {
            self.fill_column(height, measure);
            let filled = self.column().filled(self.column_place(), height);
            if filled.chapter != self.place.spread.chapter {
                // `anchor` is an offset of the chapter of the spread.
                self.place.anchor = None;
            }
            self.set_column_place(filled);
        }
        let strips = self
            .column()
            .shown(self.column_place(), height, COLUMN_MARGIN + height);
        if let (Some(first), Some(last)) = (strips.first(), strips.last()) {
            self.place.column_chapters = (first.chapter, last.chapter);
        }
        self.forget_far_chapters();
    }

    /// Lays out the column from the place to one view under the view, a page at a time:
    /// a frame lays out only what the next frames can show. The rest comes between frames.
    pub fn fill_column(&mut self, height: f32, measure: &dyn Measure) {
        let want = 2.0 * height + COLUMN_MARGIN;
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
#[path = "flow_tests.rs"]
mod tests;
