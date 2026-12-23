use ryn_api::{
    ApiResult, Backend, BookId, Bookmark, LibraryId, ReadingPosition, ReadingView, Timestamp,
};

use ryn_text::text;

use super::flow::{self, Column, Place};
use super::layout::{ChapterLayout, Page};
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

pub fn on_page<'a>(
    marks: &'a [(u32, &'a Bookmark)],
    layout: &ChapterLayout,
    chapter: u32,
    page: usize,
) -> impl Iterator<Item = &'a Bookmark> + use<'a> {
    let start = layout.pages.get(page).map(|p| p.start);
    let next = match page.checked_add(1).and_then(|p| layout.pages.get(p)) {
        Some(following) => Some(following.start),
        None if layout.complete => None,
        None => layout.pages.get(page).map(|p| p.end),
    };
    marks
        .iter()
        .filter(move |(c, b)| {
            *c == chapter
                && match (page, start) {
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

/// The inner result holds the error, so that the apply method ends the wait.
pub fn add_bookmark(
    backend: &dyn Backend,
    request: &AddBookmark,
) -> ApiResult<ApiResult<Bookmark>> {
    Ok(backend.add_bookmark(&request.library, request.book, &request.position))
}

pub fn remove_bookmarks(
    backend: &dyn Backend,
    request: RemoveBookmarks,
) -> ApiResult<RemovedBookmarks> {
    let gone = request
        .ids
        .iter()
        .try_for_each(|id| backend.remove_bookmark(&request.library, request.book, id));
    Ok(RemovedBookmarks {
        ids: request.ids,
        gone,
    })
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

    pub fn ribbon_tops(&self, chapter: u32, number: usize, page: &Page) -> Vec<f32> {
        let Some(layout) = self.pages.layouts.get(&chapter) else {
            return Vec::new();
        };
        let marks = self.placed_marks();
        on_page(&marks, layout, chapter, number)
            .map(|b| flow::top_of(page, b.position.offset))
            .collect()
    }

    pub fn page_is_marked(&self, chapter: u32, number: usize) -> bool {
        let Some(layout) = self.pages.layouts.get(&chapter) else {
            return false;
        };
        let marks = self.placed_marks();
        on_page(&marks, layout, chapter, number).next().is_some()
    }

    pub fn shown_bookmarks(&self) -> Vec<String> {
        let Some(geometry) = self.pages.geometry else {
            return Vec::new();
        };
        let marks = self.placed_marks();
        let mut shown = Vec::new();
        if geometry.scroll {
            for strip in column(self).shown(place(self), geometry.view_height, RIBBON_HEIGHT) {
                let Some(layout) = self.pages.layouts.get(&strip.chapter) else {
                    continue;
                };
                let Some(page) = layout.pages.get(strip.page) else {
                    continue;
                };
                for bookmark in on_page(&marks, layout, strip.chapter, strip.page) {
                    let top = strip.text_top() + flow::top_of(page, bookmark.position.offset);
                    if top > -RIBBON_HEIGHT && top < geometry.view_height {
                        shown.push(bookmark.id.clone());
                    }
                }
            }
        } else if let Some(layout) = self.pages.layouts.get(&self.place.spread.chapter) {
            for index in 0..geometry.pages {
                let page = self.place.spread.page.saturating_add(index);
                shown.extend(
                    on_page(&marks, layout, self.place.spread.chapter, page).map(|b| b.id.clone()),
                );
            }
        }
        shown
    }

    fn mark_place(&self) -> Option<ReadingPosition> {
        if self.place.target.is_some() || self.place.turn.is_some() {
            return None;
        }
        let offset = if self.doc.settings.view == ReadingView::Scroll {
            self.place
                .anchor
                .or_else(|| column(self).offset(place(self)))?
        } else {
            let page = self.caret_page_index().unwrap_or(self.place.spread.page);
            self.pages
                .layouts
                .get(&self.place.spread.chapter)?
                .pages
                .get(page)?
                .start
        };
        Some(ReadingPosition {
            chapter: self
                .doc
                .book
                .chapters
                .get(self.place.spread.chapter as usize)?
                .clone(),
            offset,
        })
    }

    pub fn begin_toggle_bookmark(&mut self) -> Option<BookmarkToggle> {
        if self.doc.private || self.marks.bookmark_busy {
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
                let page = self.bookmark_chapter(&bookmark).and_then(|chapter| {
                    self.page_of(&self.page_counts(), chapter, bookmark.position.offset)
                });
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
        match removed.gone {
            Ok(()) => self
                .doc
                .book
                .bookmarks
                .retain(|b| !removed.ids.contains(&b.id)),
            Err(error) => self
                .doc
                .notices
                .show(crate::reader::source::Notice::failure(error.message)),
        }
    }

    pub fn bookmark_place(&self, id: &str) -> Option<(u32, u32)> {
        let bookmark = self.doc.book.bookmarks.iter().find(|b| b.id == id)?;
        Some((self.bookmark_chapter(bookmark)?, bookmark.position.offset))
    }

    fn bookmark_chapter(&self, bookmark: &Bookmark) -> Option<u32> {
        self.doc
            .chapter_numbers
            .get(&bookmark.position.chapter)
            .copied()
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
                    .bookmark_chapter(bookmark)
                    .and_then(|chapter| self.page_of(&counts, chapter, bookmark.position.offset));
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
#[path = "bookmarks_panic_tests.rs"]
mod panic_tests;

#[cfg(test)]
#[path = "bookmarks_repeated_spine_tests.rs"]
mod repeated_spine_tests;
