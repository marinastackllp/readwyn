//! Continuous reading with a screen reader: the document of the page holds the text of the
//! whole chapter (`docs/information/reader.md`, "The page for a screen reader"), and the
//! reader shows the page of a line that the screen reader reaches. This module gives the
//! stable keys of the parts of that document and what the reader does for a reach.

use std::ops::Range;

use super::model::ReaderModel;

/// What the reader does when a screen reader reaches a place of the book: it asks to
/// scroll a line into view (VoiceOver while it reads, and `ScrollSubstringTo` of Orca's Say
/// All for each line), or puts its caret there.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reach {
    /// The place shows, or a turn to it runs: nothing.
    Shown,
    /// The place is on the next spread: a turn forward, as a reader turns the page.
    Next,
    /// The place is on the spread before: a turn back.
    Previous,
    /// The place is farther: the spread of the place shows at once.
    Go,
}

/// The top bit of a key of a page: no key of a run has it.
const PAGE_KEY: u64 = 1 << 63;

/// The key of a run of the document of a chapter: the chapter and the canonical-text
/// offset of the first character of the run. A run stays the same run from page turn to
/// page turn, so the screen reader keeps its place in it: a page turn moves the line from a
/// page outside the window to the page that shows, and the screen reader stays on its node.
pub fn run_key(chapter: u32, offset: u32) -> u64 {
    (u64::from(chapter & 0x7fff_ffff) << 32) | u64::from(offset)
}

/// The chapter and the offset of the run of `key` ([`run_key`]).
pub fn run_place(key: u64) -> (u32, u32) {
    (((key >> 32) & 0x7fff_ffff) as u32, key as u32)
}

/// The key of the document of `chapter`: each chapter is a new node of the document. On
/// macOS the document is web content, and VoiceOver keeps the menus of its rotor (Headings,
/// Links, Tables) for the node: it asks each kind once, with the limit 1, and does not ask
/// the same node again, so a chapter with the node of the chapter before had the menus of
/// that chapter. No page has the index `0xffff_ffff`.
///
/// The document of a chapter ends at the end of the chapter. A screen reader stops there:
/// the next chapter is a new document after a turn, with a node of its own. The node stays
/// through the turns of a chapter.
pub fn document_key(chapter: u32) -> u64 {
    PAGE_KEY | (u64::from(chapter & 0x7fff_ffff) << 32) | 0xffff_ffff
}

/// The key of the part of the document that holds page `page` of `chapter`.
pub fn page_key(chapter: u32, page: usize) -> u64 {
    PAGE_KEY | (u64::from(chapter & 0x7fff_ffff) << 32) | (page as u64 & 0xffff_ffff)
}

impl ReaderModel {
    /// The end of the text of `chapter`: the end of the last page of its complete layout.
    /// `None` while the chapter is not laid out in full.
    pub fn chapter_end(&self, chapter: u32) -> Option<u32> {
        self.pages
            .layouts
            .get(&chapter)
            .filter(|layout| layout.complete)
            .and_then(|layout| layout.pages.last())
            .map(|page| page.end)
    }

    /// What the reader does when a screen reader reaches `offset` of `chapter`. `shown`
    /// gives the text of the pages that show: a chapter and a range of offsets for each.
    /// The end of the chapter (and past it) is on its last page: Say All of Orca puts its
    /// caret there when it ends, and the reader must not jump back to the start of the
    /// spread for it.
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
        let per = self.pages.pages_per_spread().max(1);
        let page = layout.page_for_offset(offset);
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

    /// The caret of the document of the chapter after a reach of `offset` of `chapter`:
    /// there if the screen reader put it there (`moves_caret`), else where it was before
    /// the reach, else at the start of the spread before the reach. A turn of the reader
    /// moves the caret to the start of the new spread ([`ReaderModel::begin_turn`]), and the
    /// screen reader hears a moved caret: VoiceOver then ends its reading. So a turn that
    /// the screen reader asks for keeps the caret.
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
