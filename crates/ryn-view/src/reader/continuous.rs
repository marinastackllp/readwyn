use std::ops::Range;

use super::blocks::Spot;
use super::flow::{Place, SCROLL_PAGE_HEIGHT, has_text, is_blank};
use super::held::{CaretKeep, PointKind, ReadPlace};
pub use super::held::{ReadLines, ReadPoint};
use super::layout::ChapterLayout;
use super::model::{ReaderModel, SpreadRef};
use super::spoken::{
    BlankLine, NodePlace, PageNode, blank_line, blank_page, node_place, page_nodes,
};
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
    Blank(BlankLine),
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
    (u64::from(chapter & 0xffff) << 32) | u64::from(offset)
}

pub fn run_place(key: u64) -> (u32, u32) {
    (((key >> 32) & 0xffff) as u32, key as u32)
}

/// The first blank page of an offset has the key of a run: no text starts there.
pub fn blank_key(chapter: u32, line: BlankLine) -> u64 {
    run_key(chapter, line.start) | ((line.number as u64 & 0x7fff) << 48)
}

pub fn blank_place(key: u64) -> BlankLine {
    BlankLine {
        start: key as u32,
        number: (key >> 48) as usize & 0x7fff,
    }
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
    let chapter = ((key >> 32) & 0x7fff_ffff) as u32;
    let at = key as u32 as usize;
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
            let scroll = |dy| self.scroll_or_jump(ReadPoint::text(chapter, offset), dy);
            if let Some(dy) = self.scroll_to_end(chapter, offset, ReadBy::ScreenReader) {
                return scroll(dy);
            }
            let at_end = end.is_some() && chapter == self.column().last_chapter();
            if shows(shown) || (at_end && self.at_last_spread()) {
                return Reach::Shown;
            }
            let top = self.near_top(self.column().line_at(chapter, offset));
            return top.map_or(Reach::Go, |(top, _)| scroll(top));
        }
        let Some(layout) = self.pages.layouts.get(&chapter) else {
            return Reach::Go;
        };
        let page = self.page_of_reach(layout, chapter, offset);
        // A page before the line can have its offset too. A turn finishes the book, a jump does not.
        let has_offset = || shows(shown) || layout.page_for_offset(offset) != page;
        match self.reach_page(chapter, page) {
            Reach::Next if has_offset() && !self.reads_on_to(ReadPoint::text(chapter, offset)) => {
                Reach::Go
            }
            reach => reach,
        }
    }

    fn page_of_reach(&self, layout: &ChapterLayout, chapter: u32, offset: u32) -> usize {
        let last = layout.pages.len().saturating_sub(1);
        if layout.complete && layout.pages.last().is_some_and(|page| offset >= page.end) {
            return last;
        }
        let line = self.column().line_at(chapter, offset);
        line.map_or(last, |line| line.page)
    }

    /// A picture before the line can have its offset: only the next offset is then in the line.
    pub fn offset_in_line(&self, chapter: u32, offset: u32) -> u32 {
        let column = self.column();
        let line = column.line_at(chapter, offset);
        let shows_line = |at: &u32| column.place_of(chapter, *at) == line;
        let in_line = [offset, offset + 1].into_iter().find(shows_line);
        in_line.unwrap_or(offset)
    }

    pub fn reach_at(&self, chapter: u32, at: CursorAt, shown: &[(u32, Range<u32>)]) -> Reach {
        if let CursorAt::Line(offset) = at {
            return self.reach(chapter, offset, shown);
        }
        let point = self.point_of(chapter, at);
        let Some((point, node)) = point.and_then(|point| Some((point, self.node_of(point)?)))
        else {
            return Reach::Go;
        };
        if self.scrolls() {
            return self.reach_node_in_column(point, node);
        }
        let end = self.pages.spread_start(node.page) + self.pages.pages_per_spread().max(1);
        let is_last = self.column().is_last(chapter, end - 1);
        match self.reach_page(chapter, node.page) {
            Reach::Next if is_last && !self.reads_on_to(point) => Reach::Go,
            reach => reach,
        }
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
    pub fn end_ahead_of(&self, chapter: u32, at: CursorAt) -> Option<ReadPlace> {
        let point = self.point_of(chapter, at);
        let target = self.place.target().is_some();
        let from_page = match at {
            CursorAt::Line(offset) => self.reads_on_from_page(chapter, offset),
            _ if target => self.reads_on_from_page(chapter, self.page_start_of(chapter, at)?),
            // Pages without text can start at the same offset.
            _ => {
                let SpreadRef { chapter: of, page } = self.place.spread;
                (of, page) < (chapter, self.node_of(point?)?.page)
            }
        };
        let reads_on = || from_page || point.is_some_and(|point| self.is_from_last_read(point));
        self.end_ahead_if(reads_on)
            .or_else(|| self.end_after_each_node(point?))
    }

    /// The end, if a reading to `at` shows the last page and began before the first node of it.
    fn end_after_each_node(&self, at: ReadPoint) -> Option<ReadPlace> {
        let chapter = at.chapter();
        let end = self.end_place().filter(|end| end.at.chapter == chapter)?;
        let last_read = self.place.held.last_read()?;
        let here = self.node_of(at).filter(|_| self.place.target().is_none())?;
        if (at.is_picture() || !self.shows_end(at, here)) && !self.is_last(at, here) {
            return None;
        }
        let last_read = self.node_of(last_read)?;
        let lines = self.lines_to(at);
        let from = self.node_of(lines.from)?;
        let is_end = here.page >= self.pages.layouts.get(&chapter)?.pages.len();
        // After the last line, a screen reader can go to the end of the chapter.
        let line = if is_end {
            self.last_line(chapter)?
        } else {
            here
        };
        if last_read >= here || from >= line {
            return None;
        }
        let begins_before =
            |first: Option<NodePlace>, from| first.is_none_or(|first| from <= first);
        let reads_lines = begins_before(self.first_of_last_page(chapter, false), from);
        let reads_pictures = || {
            let from = self.node_of(lines.pictures_from);
            from.is_some_and(|from| {
                from < here && begins_before(self.first_of_last_page(chapter, true), from)
            })
        };
        let reads_page = reads_lines && (!at.is_picture() || reads_pictures());
        reads_page.then_some(end)
    }

    fn shows_end(&self, at: ReadPoint, node: NodePlace) -> bool {
        if self.scrolls() {
            let place = self.place_of_node(at, node);
            let height = self.pages.geometry.map_or(0.0, |g| g.view_height);
            return place.is_some_and(|place| self.column().at_end(place, height));
        }
        let end = self.pages.spread_start(node.page) + self.pages.pages_per_spread().max(1);
        self.column().is_last(node.chapter, end - 1)
    }

    fn is_last_node(&self, at: ReadPoint) -> bool {
        self.node_of(at).is_some_and(|node| self.is_last(at, node))
    }

    /// In the view Scroll, the end of the column shows the blank pages after the last text or
    /// picture with it.
    fn only_blank_pages_follow(&self, at: ReadPoint) -> bool {
        let is_blank = matches!(at.kind(), PointKind::Blank(_));
        let node = self.node_of(at);
        node.is_some_and(|node| {
            self.nothing_follows(at, node, |after| is_blank || after != PageNode::Blank)
        })
    }

    fn is_last(&self, at: ReadPoint, node: NodePlace) -> bool {
        self.nothing_follows(at, node, |_| true)
    }

    /// The line of a page without text names the pictures of the page.
    fn nothing_follows(
        &self,
        at: ReadPoint,
        node: NodePlace,
        counts: impl Fn(PageNode) -> bool,
    ) -> bool {
        let layout = self.pages.layouts.get(&node.chapter);
        let Some(layout) = layout.filter(|layout| layout.complete) else {
            return false;
        };
        let from = match at.kind() {
            PointKind::Blank(_) => NodePlace {
                index: usize::MAX,
                ..node
            },
            _ => node,
        };
        let end = NodePlace {
            page: layout.pages.len(),
            index: 0,
            ..node
        };
        node.chapter == self.column().last_chapter() && !self.has_between(from, end, counts)
    }

    fn last_line(&self, chapter: u32) -> Option<NodePlace> {
        let pages = &self.pages.layouts.get(&chapter)?.pages;
        (0..pages.len()).rev().find_map(|page| {
            let nodes = page_nodes(pages, page);
            let index = nodes.iter().rposition(|node| !node.is_picture())?;
            Some(NodePlace {
                chapter,
                page,
                index,
            })
        })
    }

    /// In the view Scroll, the last page is what the end of the column shows of the last chapter.
    fn first_of_last_page(&self, chapter: u32, picture: bool) -> Option<NodePlace> {
        let pages = &self.pages.layouts.get(&chapter)?.pages;
        let last = pages.len().checked_sub(1)?;
        let column = self.column();
        let end = self.pages.geometry.filter(|g| g.scroll).and_then(|g| {
            let y = column.extent(chapter, last)?;
            let end = Place {
                chapter,
                page: last,
                y,
            };
            Some((column.filled(end, g.view_height), g.view_height))
        });
        let first = match end {
            Some((place, _)) if place.chapter == chapter => place.page,
            Some(_) => 0,
            None => self.pages.spread_start(last),
        };
        let shows = |page: usize, node: PageNode| {
            end.is_none_or(|(place, height)| {
                column.shows_node(place, height, (chapter, page), node)
            })
        };
        (first..pages.len()).find_map(|page| {
            let nodes = page_nodes(pages, page);
            let index = nodes
                .iter()
                .position(|node| node.is_picture() == picture && shows(page, *node))?;
            Some(NodePlace {
                chapter,
                page,
                index,
            })
        })
    }

    /// Call it before the move of a reading to `at`.
    pub fn lines_to(&self, at: ReadPoint) -> ReadLines {
        let read = self.place.held.read_lines();
        let read = read.or_else(|| self.pictures_of_shown_page(at));
        read.and_then(|read| self.reads_on(read, at))
            .unwrap_or(ReadLines::begin(at))
    }

    /// `None`: the reading goes back to before its start, or it skips a node that is no picture.
    fn reads_on(&self, read: ReadLines, at: ReadPoint) -> Option<ReadLines> {
        let (to, here) = (self.node_of(read.to)?, self.node_of(at)?);
        let skips = self.has_between(to, here, |_| true);
        let skips_picture = skips && self.has_between(to, here, PageNode::is_picture);
        let pictures_from = if skips_picture {
            at
        } else {
            read.pictures_from
        };
        let goes_back = (here < to && here < self.node_of(read.from)?)
            || (at.is_picture() && here < self.node_of(pictures_from)?);
        if goes_back || (skips && self.has_between(to, here, |node| !node.is_picture())) {
            return None;
        }
        Some(ReadLines {
            from: read.from,
            pictures_from,
            to: if here > to { at } else { read.to },
            last: at,
        })
    }

    fn has_between(&self, from: NodePlace, to: NodePlace, is: impl Fn(PageNode) -> bool) -> bool {
        (from.chapter..=to.chapter).any(|chapter| {
            let layout = self.pages.layouts.get(&chapter);
            let Some(layout) = layout.filter(|layout| layout.complete) else {
                return true;
            };
            let first = if chapter == from.chapter {
                from.page
            } else {
                0
            };
            let until = match chapter == to.chapter {
                true => layout.pages.len().min(to.page + 1),
                false => layout.pages.len(),
            };
            (first..until).any(|page| {
                let nodes = page_nodes(&layout.pages, page).into_iter().enumerate();
                let mut between = nodes.filter(|(index, _)| {
                    let node = NodePlace {
                        chapter,
                        page,
                        index: *index,
                    };
                    from < node && node < to
                });
                between.any(|(_, node)| is(node))
            })
        })
    }

    /// A caret goes from the page that shows to the next one, if the page has only pictures.
    fn pictures_of_shown_page(&self, at: ReadPoint) -> Option<ReadLines> {
        let SpreadRef { chapter, page } = self.place.spread;
        if self.scrolls() || self.place.target().is_some() || chapter != at.chapter() {
            return None;
        }
        let pages = &self.pages.layouts.get(&chapter)?.pages;
        let goes_on = self.pages.spread_start(self.node_of(at)?.page) > page;
        let number = pages
            .get(page)?
            .images
            .iter()
            .position(|i| !i.is_decoration());
        let picture = PicturePlace {
            page,
            number: number.filter(|_| goes_on)?,
        };
        self.point_of(chapter, CursorAt::Picture(picture))
            .map(ReadLines::begin)
    }

    fn reads_on_to(&self, at: ReadPoint) -> bool {
        let read = self.lines_to(at);
        let skips_picture = at.is_picture() && read.pictures_from == at;
        self.place.held.read_lines().is_some() && read.from != at && !skips_picture
    }

    pub fn point_of(&self, chapter: u32, at: CursorAt) -> Option<ReadPoint> {
        let (offset, kind) = match at {
            CursorAt::Line(offset) => (offset, PointKind::Text),
            CursorAt::Blank(line) => (line.start, PointKind::Blank(line.number)),
            CursorAt::Picture(picture) => {
                let pages = &self.pages.layouts.get(&chapter)?.pages;
                let before = pages
                    .iter()
                    .take(picture.page)
                    .map(|page| page.images.len());
                let number = before.sum::<usize>() + picture.number;
                (self.offset_of(chapter, at)?, PointKind::Picture(number))
            }
        };
        Some(ReadPoint::new(chapter, offset, kind))
    }

    pub fn page_start_of(&self, chapter: u32, at: CursorAt) -> Option<u32> {
        let page = self.node_of(self.point_of(chapter, at)?)?.page;
        self.pages.page_start(chapter, page)
    }

    /// The page of the caret, if the screen reader put it in the line of a page without text.
    pub fn blank_caret(&self, chapter: u32) -> Option<usize> {
        let last = self.place.held.last_read()?;
        let is_caret = self.place.a11y_caret == Some((last.chapter(), last.offset()));
        let is_blank = matches!(last.kind(), PointKind::Blank(_)) && last.chapter() == chapter;
        let node = self.node_of(last).filter(|_| is_caret && is_blank)?;
        Some(node.page)
    }

    fn offset_of(&self, chapter: u32, at: CursorAt) -> Option<u32> {
        match at {
            CursorAt::Line(offset) => Some(offset),
            CursorAt::Blank(line) => Some(line.start),
            CursorAt::Picture(picture) => {
                let page = self.pages.layouts.get(&chapter)?.pages.get(picture.page)?;
                Some(page.images.get(picture.number)?.offset)
            }
        }
    }

    fn node_of(&self, at: ReadPoint) -> Option<NodePlace> {
        let layout = self.pages.layouts.get(&at.chapter())?;
        let pages = &layout.pages;
        let at_end = at.kind() == PointKind::Text
            && layout.complete
            && pages.last().is_some_and(|page| at.offset() >= page.end);
        let (page, index) = match at_end {
            true => (pages.len(), 0),
            false => node_place(pages, at)?,
        };
        Some(NodePlace {
            chapter: at.chapter(),
            page,
            index,
        })
    }

    fn place_of_node(&self, at: ReadPoint, node: NodePlace) -> Option<Place> {
        let (chapter, column) = (node.chapter, self.column());
        if at.kind() == PointKind::Text {
            return column.line_at(chapter, at.offset());
        }
        let pages = &self.pages.layouts.get(&chapter)?.pages;
        let node_on_page = *page_nodes(pages, node.page).get(node.index)?;
        column.place_of_node(chapter, node.page, node_on_page)
    }

    /// Call it if a reading reached a node that showed already. In the view Scroll, a short last
    /// chapter never comes to the top of the view: the place goes on with the reading.
    pub fn read_shown(&mut self, chapter: u32, at: CursorAt) -> Option<ReadPlace> {
        let point = self.point_of(chapter, at)?;
        let is_last = self.is_last_node(point);
        let end = is_last.then(|| self.end_after_each_node(point)).flatten();
        if end.is_none() {
            let last = self.doc.chapter_length(chapter).saturating_sub(1);
            self.keep_line_of_reading(Spot::text(chapter, point.offset().min(last)));
        }
        end
    }

    fn reads_on_from_page(&self, chapter: u32, offset: u32) -> bool {
        let here = self.start_before_new_layout();
        here.unwrap_or_else(|| self.reading_place()) <= (chapter, offset)
    }

    fn is_from_last_read(&self, at: ReadPoint) -> bool {
        let Some(last) = self.place.held.last_read() else {
            return false;
        };
        match (self.node_of(last), self.node_of(at)) {
            (Some(from), Some(to)) => (from, last.offset()) <= (to, at.offset()),
            _ => (last.chapter(), last.offset()) <= (at.chapter(), at.offset()),
        }
    }

    /// Call it after the move of a reading. `end`: of `end_ahead_of`, if the reading moved.
    pub fn finish_reading(&mut self, lines: ReadLines, end: Option<ReadPlace>) {
        self.place.held.keep_read_lines(lines);
        if self.place.turn.is_some() {
            self.place.held.keep_end_after_turn(end);
        } else {
            self.keep_end(end);
        }
    }

    /// The reader asked VoiceOver to start at this node. That is no reading back: VoiceOver can go on
    /// from the line before it.
    pub fn read_asked(&mut self, chapter: u32, at: CursorAt) {
        let Some(point) = self.point_of(chapter, at) else {
            return;
        };
        let before = self.place.held.last_read();
        let before = before.filter(|last| self.node_of(*last) < self.node_of(point));
        self.place.held.keep_read_lines(ReadLines {
            last: before.unwrap_or(point),
            ..self.lines_to(point)
        });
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

    fn end_ahead_if(&self, reads_on: impl Fn() -> bool) -> Option<ReadPlace> {
        let turn = self.place.turn.map(|turn| turn.direction);
        let end = if turn == Some(Direction::Backward) {
            self.place.held.end_after_turn()
        } else {
            self.end_ahead().or_else(|| self.stored_end())
        };
        end.filter(|_| reads_on())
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

    pub fn show_node(&mut self, chapter: u32, at: CursorAt) {
        let point = self.point_of(chapter, at);
        let Some((point, node)) = point.and_then(|point| Some((point, self.node_of(point)?)))
        else {
            return;
        };
        if self.scrolls() {
            let Some(place) = self.place_of_node(point, node) else {
                return;
            };
            self.set_column_place(place);
        } else {
            self.place.spread = SpreadRef {
                chapter,
                page: self.pages.spread_start(node.page),
            };
        }
        self.place.held.move_on(None, None);
    }

    fn reach_node_in_column(&self, at: ReadPoint, node: NodePlace) -> Reach {
        let (column, place) = (self.column(), self.column_place());
        let height = self.pages.geometry.map_or(0.0, |g| g.view_height);
        let pages = self
            .pages
            .layouts
            .get(&node.chapter)
            .map(|layout| &layout.pages);
        let Some(of) =
            pages.and_then(|pages| page_nodes(pages, node.page).get(node.index).copied())
        else {
            return Reach::Go;
        };
        let shows_from = |place| column.shows_node(place, height, (node.chapter, node.page), of);
        let near = self.near_top(column.place_of_node(node.chapter, node.page, of));
        let to_end = near
            .filter(|_| !self.at_last_spread() && self.only_blank_pages_follow(at))
            .map(|(top, near)| top.max(0.0) + near);
        let shows_after = |dy: &f32| shows_from(column.moved(place, *dy, height));
        let to_end = to_end.filter(|dy| !at.is_picture() || shows_after(dy));
        if to_end.is_none() && shows_from(place) && (at.is_picture() || near.is_some()) {
            return Reach::Shown;
        }
        let Some(dy) = to_end.or(near.map(|(top, _)| top)) else {
            return Reach::Go;
        };
        self.scroll_or_jump(at, dy)
    }

    /// A scroll to the end finishes the book, a jump over unread nodes does not.
    fn scroll_or_jump(&self, at: ReadPoint, dy: f32) -> Reach {
        let column = self.column();
        let height = self.pages.geometry.map_or(0.0, |g| g.view_height);
        let to_end = column.at_end(column.moved(self.column_place(), dy, height), height);
        let is_first = || {
            let node = self.node_of(at);
            node.is_some_and(|node| (node.page, node.index) == (0, 0))
        };
        let begins = || self.place.held.last_read().is_none() && (at.is_picture() || is_first());
        if to_end && !begins() && !self.reads_on_to(at) {
            return Reach::Go;
        }
        Reach::Scroll(dy)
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
        match by {
            ReadBy::ScreenReader => self.only_blank_pages_follow(ReadPoint::text(chapter, offset)),
            ReadBy::Voice => self.column().is_last_line(chapter, offset),
        }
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
            let layout = self.pages.layouts.get(chapter);
            let is_there = match at {
                CursorAt::Blank(line) => {
                    layout.is_some_and(|layout| blank_page(&layout.pages, *line).is_some())
                }
                _ => true,
            };
            is_there && self.reach_at(*chapter, *at, shown) == Reach::Shown
        });
        own.or_else(|| {
            let (page, (chapter, offset)) = if self.scrolls() {
                let (page, offset) = self.column().text_place(self.column_place())?;
                (page, (self.column_place().chapter, offset))
            } else {
                let SpreadRef { chapter, page } = self.place.spread;
                (page, (chapter, self.current_offset()?))
            };
            let moved = page > 0 || offset > 0 || self.place.a11y_cursor.is_some();
            let pages = &self.pages.layouts.get(&chapter)?.pages;
            let blank = blank_line(pages, page).map(CursorAt::Blank);
            let picture = || {
                let picture = self.picture_without_text(chapter, page);
                picture.map(CursorAt::Picture)
            };
            let start = blank.or_else(picture).unwrap_or(CursorAt::Line(offset));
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
