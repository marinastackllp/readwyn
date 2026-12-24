use std::ops::Range;

use super::model::{ReaderModel, SpreadRef};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reach {
    Shown,
    Next,
    Previous,
    Go,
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
        if shown.iter().any(|(c, range)| {
            *c == chapter && (range.contains(&offset) || end.is_some_and(|end| range.end == end))
        }) {
            return Reach::Shown;
        }
        if self.scrolls() {
            return Reach::Go;
        }
        let Some(layout) = self.pages.layouts.get(&chapter) else {
            return Reach::Go;
        };
        self.reach_page(chapter, layout.page_for_offset(offset))
    }

    pub fn reach_picture(&self, chapter: u32, picture: PicturePlace) -> Reach {
        let page = picture.page;
        let spread = self.place.spread;
        let shows = if self.scrolls() {
            let height = self.pages.geometry.map_or(0.0, |g| g.view_height);
            self.column()
                .shows_picture(self.column_place(), height, chapter, picture)
        } else {
            (spread.chapter, spread.page) == (chapter, self.pages.spread_start(page))
        };
        if shows {
            Reach::Shown
        } else if self.scrolls() {
            Reach::Go
        } else {
            self.reach_page(chapter, page)
        }
    }

    fn reach_page(&self, chapter: u32, page: usize) -> Reach {
        let per = self.pages.pages_per_spread().max(1);
        let start = page - page % per;
        if let Some(to) = self.place.turn_target()
            && to.chapter == chapter
            && to.page == start
        {
            return Reach::Shown;
        }
        let spread = self.place.spread;
        if spread.chapter != chapter || spread.page == usize::MAX {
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
        self.place.target = None;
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
