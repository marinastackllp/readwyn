use ryn_api::{
    ApiError, ApiResult, Backend, BookId, Bookmark, LibraryId, ReadingPosition, ReadingView,
    Timestamp,
};

use ryn_text::text;

use super::blocks::{Spot, opening, page_changes, place_of_block};
use super::flow::{self, Column, Place, Strip};
use super::geometry::Geometry;
use super::layout::ChapterLayout;
use super::model::ReaderModel;

pub const RIBBON_WIDTH: f32 = 20.0;
pub const RIBBON_HEIGHT: f32 = 46.0;
pub const RIBBON_RIGHT: f32 = 56.0;
const RIBBON_GAP: f32 = 8.0;

pub fn page_text(page: Option<usize>, here: bool) -> Option<String> {
    match (page, here) {
        (Some(page), true) => Some(text!("reader-bookmark-page-here", page = page)),
        (Some(page), false) => Some(text!("reader-bookmark-page", page = page)),
        (None, true) => Some(text!("reader-bookmark-here").to_owned()),
        (None, false) => None,
    }
}

pub fn row_description(passage: Option<&str>, hint: Option<&str>) -> Option<String> {
    match (passage, hint) {
        (Some(passage), Some(hint)) if super::find::ends_sentence(passage) => Some(text!(
            "reader-bookmark-row-described-ended",
            passage = passage,
            hint = hint
        )),
        (Some(passage), Some(hint)) => Some(text!(
            "reader-bookmark-row-described",
            passage = passage,
            hint = hint
        )),
        (passage, hint) => passage.or(hint).map(str::to_owned),
    }
}

pub fn spoken_bookmark_added(page: Option<usize>, last: Option<usize>) -> String {
    match (page, last) {
        (Some(page), Some(last)) if last > page => {
            text!("reader-bookmark-added-spread", page = page, last = last)
        }
        (Some(page), _) => text!("reader-bookmark-added-page", page = page),
        (None, _) => text!("reader-bookmark-added").to_owned(),
    }
}

pub fn button_tip(marked: bool, private: bool, shortcut: &str) -> String {
    if private {
        return text!("reader-bookmark-tip-private").to_owned();
    }
    if marked {
        text!("reader-bookmark-tip-remove", shortcut = shortcut)
    } else {
        text!("reader-bookmark-tip-add", shortcut = shortcut)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BookmarkButton {
    pub marked: bool,
    pub tip: String,
    pub off: bool,
}

impl BookmarkButton {
    pub fn new(marked: bool, outside_file: bool, private: bool, shortcut: &str) -> BookmarkButton {
        let tip = if outside_file {
            super::source::OutsideFile::bookmark().to_owned()
        } else {
            button_tip(marked, private, shortcut)
        };
        BookmarkButton {
            marked,
            tip,
            off: private,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct BookmarkRow {
    pub id: String,
    pub title: String,
    pub page: Option<String>,
    pub text: String,
    pub created: Timestamp,
    pub here: bool,
}

pub fn column_ribbon_right(padding: f32) -> f32 {
    RIBBON_RIGHT
        .min(padding - RIBBON_WIDTH - RIBBON_GAP)
        .max(0.0)
}

fn spot_of(chapter: u32, bookmark: &Bookmark) -> Spot {
    Spot {
        chapter,
        offset: bookmark.position.offset,
        block: bookmark.position.block,
    }
}

/// A page of a picture and the page after it can start at one offset: in one spread, a bookmark
/// there belongs only to the first.
pub fn on_page<'a, 'b>(
    marks: &'a [(u32, &'b Bookmark)],
    layout: &'a ChapterLayout,
    chapter: u32,
    page: usize,
    per: usize,
) -> impl Iterator<Item = &'b Bookmark> + use<'a, 'b> {
    let start = layout.pages.get(page).map(|p| p.start);
    let next = match page.checked_add(1).and_then(|p| layout.pages.get(p)) {
        Some(following) => Some(following.start),
        None if layout.complete => None,
        None => layout.pages.get(page).map(|p| p.end),
    };
    let before = page
        .checked_sub(1)
        .filter(|_| !page.is_multiple_of(per.max(1)))
        .and_then(|before| layout.pages.get(before))
        .map(|p| p.start);
    let opening = layout.pages.get(page).and_then(|page| opening(page));
    let starts_in_group = opening.is_some();
    let has_blocks = marks.iter().any(|(_, b)| b.position.block > 0);
    let changes = has_blocks.then(|| page_changes(&layout.pages));
    let page_of = move |at: Spot| {
        let changes = changes.iter().flatten().map(|(page, mark)| (*page, mark));
        let block = place_of_block(changes, at).map(|(page, _)| page);
        block.unwrap_or_else(|| layout.page_for_offset(at.offset))
    };
    marks
        .iter()
        .filter(move |(c, b)| {
            let at = spot_of(*c, b);
            let in_group = at.block > 0 || starts_in_group;
            *c == chapter
                && match (page, start) {
                    _ if in_group => layout.reaches_spot(at) && page_of(at) == page,
                    (_, Some(start)) if start == b.position.offset => before != Some(start),
                    (0, Some(_)) => next.is_none_or(|end| b.position.offset < end),
                    (_, Some(start)) => {
                        b.position.offset >= start && next.is_none_or(|end| b.position.offset < end)
                    }
                    _ => false,
                }
        })
        .map(|(_, b)| *b)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AddBookmark {
    pub library: LibraryId,
    pub book: BookId,
    pub position: ReadingPosition,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RemoveBookmarks {
    pub library: LibraryId,
    pub book: BookId,
    pub ids: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BookmarkToggle {
    Remove(RemoveBookmarks),
    Add(AddBookmark),
}

pub struct RemovedBookmarks {
    pub ids: Vec<String>,
    pub gone: ApiResult<()>,
}

pub fn add_bookmark(backend: &dyn Backend, request: &AddBookmark) -> ApiResult<Bookmark> {
    backend
        .add_bookmark(&request.library, request.book, &request.position)
        .map_err(|error| ApiError {
            message: ryn_text::text!("reader-bookmark-not-saved", reason = error.message.as_str()),
            ..error
        })
}

pub fn remove_bookmarks(backend: &dyn Backend, request: RemoveBookmarks) -> RemovedBookmarks {
    let mut ids = Vec::new();
    for id in request.ids {
        if let Err(error) = backend.remove_bookmark(&request.library, request.book, &id) {
            return RemovedBookmarks {
                ids,
                gone: Err(ApiError {
                    message: ryn_text::text!(
                        "reader-bookmark-not-removed",
                        reason = error.message.as_str()
                    ),
                    ..error
                }),
            };
        }
        ids.push(id);
    }
    RemovedBookmarks { ids, gone: Ok(()) }
}

fn in_library(model: &ReaderModel) -> Option<(LibraryId, BookId)> {
    Some((model.doc.source.library()?.clone(), model.doc.book.book))
}

fn column(model: &ReaderModel) -> Column<'_> {
    Column {
        layouts: &model.pages.layouts,
        heads: &model.pages.chapter_heads,
    }
}

fn place(model: &ReaderModel) -> Place {
    Place {
        chapter: model.place.spread.chapter,
        page: model.place.spread.page,
        y: model.place.scroll_y,
    }
}

impl ReaderModel {
    pub fn placed_marks(&self) -> Vec<(u32, &Bookmark)> {
        self.doc
            .book
            .bookmarks
            .iter()
            .filter_map(|b| Some((*self.doc.chapter_numbers.get(&b.position.chapter)?, b)))
            .collect()
    }

    pub fn column_ribbons(&self, strips: &[Strip], height: f32) -> Vec<(&Bookmark, f32)> {
        let marks = self.placed_marks();
        let mut ribbons: Vec<(&Bookmark, f32)> = Vec::new();
        for strip in strips {
            let Some(layout) = self.pages.layouts.get(&strip.chapter) else {
                continue;
            };
            let Some(page) = layout.pages.get(strip.page) else {
                continue;
            };
            for mark in marks.iter().filter(|(c, _)| *c == strip.chapter) {
                let bookmark = mark.1;
                if ribbons.iter().any(|(shown, _)| shown.id == bookmark.id) {
                    continue;
                }
                let offset = bookmark.position.offset;
                let block = layout.block_place(spot_of(mark.0, bookmark));
                let one = std::slice::from_ref(mark);
                let held = || on_page(one, layout, strip.chapter, strip.page, 1);
                let tops: Vec<f32> = match block {
                    Some((index, top)) => {
                        (index == strip.page).then_some(top).into_iter().collect()
                    }
                    None => flow::items(page)
                        .filter(|(start, _)| *start == offset)
                        .map(|(_, top)| top)
                        .chain(held().map(|_| flow::top_of(page, offset)))
                        .collect(),
                };
                let top = tops
                    .into_iter()
                    .map(|top| strip.text_top() + top)
                    .filter(|top| *top > -RIBBON_HEIGHT && *top < height)
                    .min_by(f32::total_cmp);
                ribbons.extend(top.map(|top| (bookmark, top)));
            }
        }
        ribbons
    }

    pub fn page_is_marked(&self, chapter: u32, number: usize) -> bool {
        let Some(layout) = self.pages.layouts.get(&chapter) else {
            return false;
        };
        let marks = self.placed_marks();
        let per = self.pages.pages_per_spread();
        on_page(&marks, layout, chapter, number, per)
            .next()
            .is_some()
    }

    pub fn shown_bookmarks(&self) -> Vec<String> {
        let Some(geometry) = self.pages.geometry else {
            return Vec::new();
        };
        if geometry.scroll {
            let strips = column(self).shown(place(self), geometry.view_height, RIBBON_HEIGHT);
            let ribbons = self.column_ribbons(&strips, geometry.view_height);
            if !ribbons.is_empty() {
                return ribbons.into_iter().map(|(b, _)| b.id.clone()).collect();
            }
            // A picture higher than the view: its ribbon is above the view.
            let here = self.mark_place();
            let bookmarks = self.doc.book.bookmarks.iter();
            return bookmarks
                .filter(|b| Some(&b.position) == here.as_ref())
                .map(|b| b.id.clone())
                .collect();
        }
        let Some(layout) = self.pages.layouts.get(&self.place.spread.chapter) else {
            return Vec::new();
        };
        let marks = self.placed_marks();
        (0..geometry.pages)
            .map(|index| self.place.spread.page.saturating_add(index))
            .flat_map(|page| {
                on_page(
                    &marks,
                    layout,
                    self.place.spread.chapter,
                    page,
                    geometry.pages,
                )
            })
            .map(|bookmark| bookmark.id.clone())
            .collect()
    }

    fn mark_place(&self) -> Option<ReadingPosition> {
        if self.place.target().is_some() || self.place.turn.is_some() {
            return None;
        }
        let here = self.place.spread.chapter;
        let at = if self.doc.settings.view == ReadingView::Scroll {
            let start = |g: Geometry| column(self).first_start(place(self), g.view_height);
            match self.anchor_in(here).filter(|at| self.is_at_top(*at)) {
                Some(anchor) => anchor,
                None => match self.pages.geometry.and_then(start) {
                    Some(start) => start,
                    None => column(self).spot(place(self))?,
                },
            }
        } else {
            let page = self.caret_page_index().unwrap_or(self.place.spread.page);
            let layout = self.pages.layouts.get(&here)?;
            layout.pages.get(page)?.spot(here)
        };
        self.position_of(at)
    }

    /// The end of the column can show the anchor below the top of the view.
    fn is_at_top(&self, at: Spot) -> bool {
        let (column, top) = (column(self), place(self));
        !self.at_last_spread()
            || column
                .place_of_spot(at)
                .is_some_and(|place| column.spot(place) == column.spot(top))
    }

    pub fn begin_toggle_bookmark(&mut self) -> Option<BookmarkToggle> {
        if self.doc.private || self.marks.bookmark_busy || self.place.target().is_some() {
            return None;
        }
        let shown = self.shown_bookmarks();
        if !shown.is_empty() {
            return self
                .begin_remove_bookmarks(shown)
                .map(BookmarkToggle::Remove);
        }
        let position = self.mark_place()?;
        let (library, book) = in_library(self)?;
        self.marks.bookmark_busy = true;
        Some(BookmarkToggle::Add(AddBookmark {
            library,
            book,
            position,
        }))
    }

    pub fn begin_remove_bookmark(&mut self, id: String) -> Option<RemoveBookmarks> {
        if !self.doc.private && !self.marks.bookmark_busy {
            self.begin_remove_bookmarks(vec![id])
        } else {
            None
        }
    }

    fn begin_remove_bookmarks(&mut self, ids: Vec<String>) -> Option<RemoveBookmarks> {
        let (library, book) = in_library(self)?;
        self.marks.bookmark_busy = true;
        Some(RemoveBookmarks { library, book, ids })
    }

    pub fn apply_add_bookmark(&mut self, made: ApiResult<Bookmark>) {
        self.marks.bookmark_busy = false;
        match made {
            Ok(bookmark) => {
                let page = self
                    .bookmark_spot(&bookmark)
                    .and_then(|at| self.page_of_spot(&self.page_counts(), at));
                let last = self
                    .pages()
                    .filter(|shown| Some(shown.first) == page)
                    .map(|shown| shown.last);
                self.doc.book.add_bookmark(bookmark);
                self.say(spoken_bookmark_added(page, last));
            }
            Err(error) => self
                .doc
                .notices
                .show(crate::reader::source::Notice::failure(error.message)),
        }
    }

    pub fn apply_remove_bookmarks(&mut self, removed: RemovedBookmarks) {
        self.marks.bookmark_busy = false;
        self.doc
            .book
            .bookmarks
            .retain(|b| !removed.ids.contains(&b.id));
        if let Err(error) = removed.gone {
            self.doc
                .notices
                .show(crate::reader::source::Notice::failure(error.message));
        }
    }

    pub fn bookmark_place(&self, id: &str) -> Option<Spot> {
        let bookmark = self.doc.book.bookmarks.iter().find(|b| b.id == id)?;
        self.bookmark_spot(bookmark)
    }

    fn bookmark_spot(&self, bookmark: &Bookmark) -> Option<Spot> {
        let numbers = &self.doc.chapter_numbers;
        let chapter = numbers.get(&bookmark.position.chapter)?;
        Some(spot_of(*chapter, bookmark))
    }

    pub fn bookmark_rows(&self) -> Vec<BookmarkRow> {
        let bookmarks = &self.doc.book.bookmarks;
        if bookmarks.is_empty() {
            return Vec::new();
        }
        let shown = self.shown_bookmarks();
        let counts = self.page_counts();
        bookmarks
            .iter()
            .map(|bookmark| {
                let here = shown.contains(&bookmark.id);
                let page = self
                    .bookmark_spot(bookmark)
                    .and_then(|at| self.page_of_spot(&counts, at));
                BookmarkRow {
                    id: bookmark.id.clone(),
                    title: bookmark
                        .title
                        .clone()
                        .unwrap_or_else(|| self.doc.book.title.clone()),
                    page: page_text(page, here),
                    text: bookmark.text.clone(),
                    created: bookmark.created,
                    here,
                }
            })
            .collect()
    }
}

impl ReaderModel {
    pub fn bookmark_button(&self, shortcut: &str) -> BookmarkButton {
        BookmarkButton::new(
            !self.shown_bookmarks().is_empty(),
            self.doc.file.is_some(),
            self.doc.private,
            shortcut,
        )
    }

    pub fn spoken_bookmark_target(&self) -> Option<String> {
        if self.doc.private
            || self.doc.file.is_some()
            || self.scrolls()
            || !self.shown_bookmarks().is_empty()
        {
            return None;
        }
        let page = self.caret_page().or_else(|| self.current_page())?;
        Some(text!("reader-bookmark-marks-page", page = page))
    }

    pub fn empty_bookmarks_line(&self, shortcut: &str) -> String {
        if self.doc.file.is_some() {
            super::source::OutsideFile::no_bookmarks().to_owned()
        } else if self.doc.private {
            text!("reader-bookmarks-empty-private").to_owned()
        } else if self.scrolls() {
            text!("reader-bookmarks-empty-place", shortcut = shortcut)
        } else {
            text!("reader-bookmarks-empty-page", shortcut = shortcut)
        }
    }
}

#[cfg(test)]
#[path = "bookmarks_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "bookmarks_column_tests.rs"]
mod column_tests;

#[cfg(test)]
#[path = "bookmarks_panic_tests.rs"]
mod panic_tests;

#[cfg(test)]
#[path = "bookmarks_repeated_spine_tests.rs"]
mod repeated_spine_tests;
