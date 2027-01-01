use std::ops::Range;
use std::sync::Arc;

use super::blocks::Spot;
use super::flow::{Place, SCROLL_PAGE_HEIGHT, has_text, is_blank, spoken_lines};
pub use super::held::ReadPoint;
use super::held::{CaretKeep, ReadPlace};
use super::layout::{ChapterLayout, PlacedImage};
use super::model::{ReaderModel, SpreadRef};
use super::turn::Direction;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Reach {
    Shown,
    Next,
    Previous,
    /// In pixels, down if positive.
    Scroll(f32),
    Go,
}

/// Where VoiceOver is: it asks the reader to show each line and each picture that it reads.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CursorAt {
    Line(u32),
    Picture(PicturePlace),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReadBy {
    ScreenReader,
    Voice,
}

const PAGE_KEY: u64 = 1 << 63;

/// Stays the same from page turn to page turn, so that the screen reader stays on its node.
pub fn run_key(chapter: u32, offset: u32) -> u64 {
    (u64::from(chapter & 0x7fff_ffff) << 32) | u64::from(offset)
}

pub fn run_place(key: u64) -> (u32, u32) {
    (((key >> 32) & 0x7fff_ffff) as u32, key as u32)
}

/// VoiceOver keeps the menus of its rotor (Headings, Links, Tables) for the node of the document
/// and does not ask that node again, so each chapter needs a new node.
/// No page has the index `0xffff_ffff`.
pub fn document_key(chapter: u32) -> u64 {
    PAGE_KEY | (u64::from(chapter & 0x7fff_ffff) << 32) | 0xffff_ffff
}

pub fn page_key(chapter: u32, page: usize) -> u64 {
    PAGE_KEY | (u64::from(chapter & 0x7fff_ffff) << 32) | (page as u64 & 0xffff_ffff)
}

const PICTURES: usize = 1 << 8;

/// The offset of a picture does not give its page: it is the offset of the text after the picture.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PicturePlace {
    pub page: usize,
    pub number: usize,
}

pub fn picture_key(chapter: u32, picture: PicturePlace) -> u64 {
    let number = picture.number.min(PICTURES - 1);
    page_key(chapter, picture.page * PICTURES + number)
}

pub fn picture_place(key: u64) -> Option<(u32, PicturePlace)> {
    let (chapter, at) = run_place(key);
    let at = at as usize;
    let picture = PicturePlace {
        page: at / PICTURES,
        number: at % PICTURES,
    };
    (key & PAGE_KEY != 0).then_some((chapter, picture))
}

impl ReaderModel {
    pub fn chapter_end(&self, chapter: u32) -> Option<u32> {
        self.pages
            .layouts
            .get(&chapter)
            .filter(|layout| layout.complete)
            .and_then(|layout| layout.pages.last())
            .map(|page| page.end)
    }

    /// The end of the chapter and past it is on its last page: Say All of Orca puts its caret there
    /// when it ends, and the reader must not jump to the start of the spread.
    pub fn reach(&self, chapter: u32, offset: u32, shown: &[(u32, Range<u32>)]) -> Reach {
        let end = self.chapter_end(chapter).filter(|end| offset >= *end);
        let shows = |shown: &[(u32, Range<u32>)]| {
            shown.iter().any(|(c, range)| {
                *c == chapter
                    && (range.contains(&offset) || end.is_some_and(|end| range.end == end))
            })
        };
        if self.scrolls() {
            if self.place.target().is_some() {
                return Reach::Go;
            }
            if let Some(dy) = self.scroll_to_end(chapter, offset, ReadBy::ScreenReader) {
                return Reach::Scroll(dy);
            }
            let at_end = end.is_some() && chapter == self.column().last_chapter();
            if shows(shown) || (at_end && self.at_last_spread()) {
                return Reach::Shown;
            }
            let top = self.near_top(self.column().line_at(chapter, offset));
            return top.map_or(Reach::Go, |(top, _)| Reach::Scroll(top));
        }
        let Some(layout) = self.pages.layouts.get(&chapter) else {
            return Reach::Go;
        };
        let line = self.column().line_at(chapter, offset);
        let page = match (end, line) {
            (None, Some(line)) => line.page,
            _ => layout.pages.len().saturating_sub(1),
        };
        // A page before the line can have its offset too. A turn finishes the book, a jump does not.
        let has_offset = || shows(shown) || layout.page_for_offset(offset) != page;
        match self.reach_page(chapter, page) {
            Reach::Next if has_offset() && !self.skips_no_line(chapter, offset) => Reach::Go,
            reach => reach,
        }
    }

    /// A picture before the line can have its offset: only the next offset is then in the line.
    pub fn offset_in_line(&self, chapter: u32, offset: u32) -> u32 {
        let column = self.column();
        let line = column.line_at(chapter, offset);
        let shows_line = |at: &u32| column.place_of(chapter, *at) == line;
        let in_line = [offset, offset + 1].into_iter().find(shows_line);
        in_line.unwrap_or(offset)
    }

    pub fn reach_picture(&self, chapter: u32, picture: PicturePlace) -> Reach {
        if self.scrolls() {
            return self.reach_picture_in_column(chapter, picture);
        }
        self.reach_page(chapter, picture.page)
    }

    fn reach_page(&self, chapter: u32, page: usize) -> Reach {
        let per = self.pages.pages_per_spread().max(1);
        let start = page - page % per;
        let spread = self.place.spread;
        if self.place.target().is_none() && (spread.chapter, spread.page) == (chapter, start) {
            return Reach::Shown;
        }
        if let Some(to) = self.place.turn_target()
            && to.chapter == chapter
            && to.page == start
        {
            return Reach::Shown;
        }
        if self.place.target().is_some() || spread.chapter != chapter || spread.page == usize::MAX {
            return Reach::Go;
        }
        if start == spread.page.saturating_add(per) {
            Reach::Next
        } else if start.saturating_add(per) == spread.page {
            Reach::Previous
        } else {
            Reach::Go
        }
    }

    /// Call it before the move.
    pub fn end_ahead_of(&self, chapter: u32, offset: u32) -> Option<ReadPlace> {
        let from_page = self.reads_on_from_page(chapter, offset);
        self.end_ahead_if(from_page || self.is_from_last_read(ReadPoint::text(chapter, offset)))
            .or_else(|| self.end_after_each_line(chapter, offset))
    }

    fn end_after_each_line(&self, chapter: u32, offset: u32) -> Option<ReadPlace> {
        if self.place.target().is_some() {
            return None;
        }
        let end = self.end_place().filter(|end| end.at.chapter == chapter)?;
        let layout = self.pages.layouts.get(&chapter).filter(|l| l.complete)?;
        let line = self.column().line_at(chapter, offset)?;
        let shows_end = if self.scrolls() {
            self.column().at_end(line, self.pages.geometry?.view_height)
        } else {
            let start = self.pages.spread_start(line.page);
            start + self.pages.pages_per_spread().max(1) >= layout.pages.len()
        };
        let ends = shows_end || self.is_last_spoken_line(chapter, offset);
        (ends && self.skips_no_line(chapter, offset)).then_some(end)
    }

    fn is_last_spoken_line(&self, chapter: u32, offset: u32) -> bool {
        let layout = self.pages.layouts.get(&chapter);
        let goes_on = |layout: &Arc<ChapterLayout>| {
            let mut from_end = spoken_lines(&layout.pages).rev();
            from_end.any(|line| line.start > offset)
        };
        !layout.is_none_or(goes_on) && self.on_last_line(chapter, offset, ReadBy::ScreenReader)
    }

    fn end_after_each_picture(&self, chapter: u32, picture: PicturePlace) -> Option<ReadPlace> {
        let last = self.place.held.last_read()?;
        let pages = &self.pages.layouts.get(&chapter)?.pages;
        let places = pages.iter().enumerate().flat_map(|(page, of)| {
            let images = of.images.iter().enumerate();
            let images = images.filter(|(_, image)| !image.is_decoration());
            images.map(move |(number, _)| PicturePlace { page, number })
        });
        let before = places.take_while(|place| *place != picture).last();
        let before = before.and_then(|place| self.picture_point(chapter, place));
        let offset = pages.get(picture.page)?.images.get(picture.number)?.offset;
        let ends = self.place.target().is_none()
            && self.column().is_last_picture(chapter, picture)
            && before.is_none_or(|before| before <= last)
            && self.skips_no_line(chapter, offset);
        self.end_place().filter(|_| ends)
    }

    /// True if a screen reader read each line between its last line and `offset`.
    fn skips_no_line(&self, chapter: u32, offset: u32) -> bool {
        let Some(last) = self.place.held.last_read() else {
            return false;
        };
        (last.chapter()..=chapter).all(|of| {
            let layout = self.pages.layouts.get(&of).filter(|l| l.complete);
            let is_skipped = |line: Range<u32>| {
                let is_before = of < chapter || (line.start < offset && line.end <= offset);
                is_before && last < ReadPoint::picture(of, line.start, 0)
            };
            layout.is_some_and(|layout| !spoken_lines(&layout.pages).any(is_skipped))
        })
    }

    /// Call it if a reading reached a line that showed already. In the view Scroll, a short last
    /// chapter never comes to the top of the view: the place goes on with the reading.
    pub fn read_shown_line(&mut self, chapter: u32, offset: u32) -> Option<ReadPlace> {
        let end = if self.is_last_spoken_line(chapter, offset) {
            self.end_after_each_line(chapter, offset)
        } else {
            None
        };
        self.read_in_view(chapter, offset, end)
    }

    pub fn read_shown_picture(&mut self, chapter: u32, picture: PicturePlace) -> Option<ReadPlace> {
        let pages = &self.pages.layouts.get(&chapter)?.pages;
        let offset = pages.get(picture.page)?.images.get(picture.number)?.offset;
        let end = self.end_after_each_picture(chapter, picture);
        self.read_in_view(chapter, offset, end)
    }

    fn read_in_view(
        &mut self,
        chapter: u32,
        offset: u32,
        end: Option<ReadPlace>,
    ) -> Option<ReadPlace> {
        if end.is_none() {
            let last = self.doc.chapter_length(chapter).saturating_sub(1);
            self.keep_line_of_reading(Spot::text(chapter, offset.min(last)));
        }
        end
    }

    fn reads_on_from_page(&self, chapter: u32, offset: u32) -> bool {
        let here = self.start_before_new_layout();
        here.unwrap_or_else(|| self.reading_place()) <= (chapter, offset)
    }

    fn is_from_last_read(&self, at: ReadPoint) -> bool {
        self.place.held.last_read().is_some_and(|last| last <= at)
    }

    pub fn picture_point(&self, chapter: u32, picture: PicturePlace) -> Option<ReadPoint> {
        let pages = &self.pages.layouts.get(&chapter)?.pages;
        let offset = pages.get(picture.page)?.images.get(picture.number)?.offset;
        let before = pages
            .iter()
            .take(picture.page)
            .map(|page| page.images.len());
        let number = before.sum::<usize>() + picture.number;
        Some(ReadPoint::picture(chapter, offset, number))
    }

    /// Call it after the move of a reading to `at`. `end`: of `end_ahead_of`, if the reading moved.
    pub fn finish_reading(&mut self, at: ReadPoint, end: Option<ReadPlace>) {
        self.place.held.read_to(at);
        if self.place.turn.is_some() {
            self.place.held.keep_end_after_turn(end);
        } else {
            self.keep_end(end);
        }
    }

    /// `None`: a layout shows the place, or no start is known. The place that waits can be the end of
    /// the book, after the line that was read last: VoiceOver moves no caret.
    fn start_before_new_layout(&self) -> Option<(u32, u32)> {
        let target = self.place.target();
        if target.is_none() && self.current_offset().is_some() {
            return None;
        }
        let held = &self.place.held;
        let showed = held.caret() != CaretKeep::CanBeOld;
        let caret = self.place.a11y_caret.filter(|_| showed);
        let target = target.map(|offset| (self.place.spread.chapter, offset));
        [caret, held.showed_from(), target]
            .into_iter()
            .flatten()
            .min()
    }

    pub fn end_ahead_of_picture(&self, chapter: u32, picture: PicturePlace) -> Option<ReadPlace> {
        let from_page = if self.place.target().is_some() {
            let start = self.pages.page_start(chapter, picture.page)?;
            self.reads_on_from_page(chapter, start)
        } else {
            // Pages of pictures can start at the same offset.
            let SpreadRef { chapter: of, page } = self.place.spread;
            (of, page) < (chapter, picture.page)
        };
        let at = self.picture_point(chapter, picture);
        self.end_ahead_if(from_page || at.is_some_and(|at| self.is_from_last_read(at)))
            .or_else(|| self.end_after_each_picture(chapter, picture))
    }

    fn end_ahead_if(&self, reads_on: bool) -> Option<ReadPlace> {
        let turn = self.place.turn.map(|turn| turn.direction);
        let end = if turn == Some(Direction::Backward) {
            self.place.held.end_after_turn()
        } else {
            self.end_ahead().or_else(|| self.stored_end())
        };
        end.filter(|_| reads_on)
    }

    /// A voice begins at `start`. If it begins on the last page of a finished book, the end stays,
    /// also if a new layout moves the page before the first word.
    pub fn begin_voice(&mut self, start: (u32, u32)) {
        self.place.kept_heard = false;
        let end = self.stored_end().filter(|_| self.listen_start() <= start);
        self.keep_end(end);
    }

    /// The end of a book that was read before it opened. It is not in `end_ahead`: a voice that
    /// starts far before it reads the book again.
    fn stored_end(&self) -> Option<ReadPlace> {
        let read = self.place.held.read()?;
        self.is_end(read.at)
            .then_some(ReadPlace { end: true, ..read })
    }

    pub fn show_picture(&mut self, chapter: u32, picture: PicturePlace) {
        if self.scrolls() {
            let Some(place) = self.column().place_of_picture(chapter, picture) else {
                return;
            };
            self.set_column_place(place);
        } else {
            self.place.spread = SpreadRef {
                chapter,
                page: self.pages.spread_start(picture.page),
            };
        }
        self.place.held.move_on(None, None);
    }

    fn reach_picture_in_column(&self, chapter: u32, picture: PicturePlace) -> Reach {
        let (column, place) = (self.column(), self.column_place());
        let height = self.pages.geometry.map_or(0.0, |g| g.view_height);
        let shows_from = |place| column.shows_picture(place, height, chapter, picture);
        let near = self.near_top(column.place_of_picture(chapter, picture));
        let to_end = near
            .filter(|_| column.is_last_picture(chapter, picture) && !self.at_last_spread())
            .map(|(top, near)| top.max(0.0) + near)
            .filter(|dy| shows_from(column.moved(place, *dy, height)));
        match (to_end, near) {
            (Some(dy), _) => Reach::Scroll(dy),
            _ if shows_from(place) => Reach::Shown,
            (None, Some((top, _))) => Reach::Scroll(top),
            (None, None) => Reach::Go,
        }
    }

    /// The top of `at` from the top of the view, and how far from the view is near. `None` if `at`
    /// is not near.
    fn near_top(&self, at: Option<Place>) -> Option<(f32, f32)> {
        let geometry = self
            .pages
            .geometry
            .filter(|_| self.place.target().is_none())?;
        let near = geometry.view_height.max(SCROLL_PAGE_HEIGHT);
        let place = self.column_place();
        let top = self
            .column()
            .top_of_place(place, geometry.view_height, near, at?)?;
        Some((top, near))
    }

    /// Only the end of the column is 100 %. A line that this end moves out of the view keeps its
    /// place, unless `offset` is the end of the chapter: then all of the book is read.
    pub fn scroll_to_end(&self, chapter: u32, offset: u32, by: ReadBy) -> Option<f32> {
        if !self.reads_last_line(chapter, offset, by) || self.at_last_spread() {
            return None;
        }
        let column = self.column();
        let (top, near) = self.near_top(column.line_at(chapter, offset))?;
        let dy = top.max(0.0) + near;
        let height = self.pages.geometry?.view_height;
        let lines = column.lines_in_view(column.moved(self.column_place(), dy, height), height);
        let shows = lines
            .iter()
            .any(|(c, range)| *c == chapter && range.contains(&offset));
        let at_end = self.chapter_end(chapter).is_some_and(|end| offset >= end);
        (shows || at_end).then_some(dy)
    }

    pub fn reads_last_line(&self, chapter: u32, offset: u32, by: ReadBy) -> bool {
        self.scrolls() && self.on_last_line(chapter, offset, by)
    }

    pub(super) fn on_last_line(&self, chapter: u32, offset: u32, by: ReadBy) -> bool {
        let skips = |image: &PlacedImage| by == ReadBy::Voice || image.is_decoration();
        self.column().is_last_line(chapter, offset, skips)
    }

    /// Call it before the move of a reading that puts no caret. The document showed the caret at the
    /// start of the page, which can be before the place.
    pub fn pin_caret(&mut self) {
        if self.place.a11y_caret.is_none()
            && let Some(start) = self.current_offset()
        {
            let chapter = self.place.spread.chapter;
            self.place.place_caret(Some((chapter, start)));
        }
    }

    /// Call it after the move of that reading.
    pub fn put_back_caret(&mut self, caret: Option<(u32, u32)>) {
        if self.place.a11y_caret != caret {
            self.place.a11y_caret = caret;
            self.place.held.keep_caret(CaretKeep::CanBeOld);
        }
    }

    /// The start of what shows, if a move left the caret behind. Orca reads on from it, and the caret
    /// stays: after → and ←, Orca says a character for a move of the caret.
    pub fn reads_on_from(&self) -> Option<(u32, u32)> {
        let (chapter, caret) = self.place.a11y_caret?;
        let turn = self.place.turn.map(|turn| turn.to);
        let old = turn.is_some() || self.place.held.caret() == CaretKeep::CanBeOld;
        if !old || self.place.target().is_some() || chapter != self.place.spread.chapter {
            return None;
        }
        if self.scrolls() {
            let behind = !self.spread_holds(chapter, caret, 1);
            return self.first_line_in_view().filter(|_| behind);
        }
        let to = turn.unwrap_or(self.place.spread);
        let layout = self.pages.layouts.get(&chapter)?;
        let page = layout.page_for_offset(caret);
        let shown = to.page..to.page.saturating_add(self.pages.pages_per_spread().max(1));
        if to.chapter != chapter || shown.contains(&page) {
            return None;
        }
        Some((chapter, layout.pages.get(to.page)?.start))
    }

    pub fn reach_cursor(&mut self, chapter: u32, at: CursorAt) {
        self.place.a11y_cursor = Some((chapter, at));
    }

    /// Another chapter is another document, and VoiceOver enters it anew.
    pub fn leave_cursor_of_other_chapter(&mut self) {
        let chapter = self.place.spread.chapter;
        self.place.a11y_cursor = self.place.a11y_cursor.filter(|(of, _)| *of == chapter);
    }

    /// Where a new reading of VoiceOver starts: at its own cursor if that shows, else at the start of
    /// what shows. `None`: VoiceOver stays where it is.
    pub fn cursor_goes_to(&self, shown: &[(u32, Range<u32>)]) -> Option<(u32, CursorAt)> {
        // The voice of the reader says the text itself.
        if self.place.turn.is_some() || self.listen.plays() {
            return None;
        }
        let own = self.place.a11y_cursor.filter(|(chapter, at)| {
            let reach = match at {
                CursorAt::Line(offset) => self.reach(*chapter, *offset, shown),
                CursorAt::Picture(picture) => self.reach_picture(*chapter, *picture),
            };
            reach == Reach::Shown
        });
        own.or_else(|| {
            let (page, (chapter, offset)) = if self.scrolls() {
                (self.column_place().page, self.first_line_in_view()?)
            } else {
                let SpreadRef { chapter, page } = self.place.spread;
                (page, (chapter, self.current_offset()?))
            };
            let moved = page > 0 || offset > 0 || self.place.a11y_cursor.is_some();
            let picture = self.picture_without_text(chapter, page);
            let start = picture.map_or(CursorAt::Line(offset), CursorAt::Picture);
            moved.then_some((chapter, start))
        })
    }

    fn picture_without_text(&self, chapter: u32, page: usize) -> Option<PicturePlace> {
        let pages = &self.pages.layouts.get(&chapter)?.pages;
        let shown = pages.get(page).filter(|page| !has_text(page))?;
        let number = shown.images.iter().position(|i| !i.is_decoration())?;
        (!self.scrolls() && !is_blank(pages, page)).then_some(PicturePlace { page, number })
    }

    /// A turn that the screen reader asks for keeps the caret: VoiceOver ends its reading when the
    /// caret moves.
    pub fn caret_after_reach(
        &self,
        chapter: u32,
        offset: u32,
        moves_caret: bool,
    ) -> Option<(u32, u32)> {
        if moves_caret {
            return Some((chapter, offset));
        }
        self.place.a11y_caret.or_else(|| {
            self.current_offset()
                .map(|start| (self.place.spread.chapter, start))
        })
    }
}

#[cfg(test)]
#[path = "continuous_tests.rs"]
mod tests;
