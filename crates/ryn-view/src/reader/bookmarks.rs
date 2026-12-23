//! The bookmarks of the reader that every front end shares: the marks of the pages that
//! show, the place that a new bookmark marks, and the changes of the bookmarks.

use ryn_api::{
    ApiResult, Backend, BookId, Bookmark, LibraryId, ReadingPosition, ReadingView, Timestamp,
};

use ryn_text::text;

use super::flow::{self, Column, Place, Strip};
use super::geometry::Geometry;
use super::layout::ChapterLayout;
use super::model::ReaderModel;

/// The width and the height of the ribbon (`.ribbon`).
pub const RIBBON_WIDTH: f32 = 20.0;
pub const RIBBON_HEIGHT: f32 = 46.0;
/// The ribbon stands this far from the right edge of its page (`.ribbon`).
pub const RIBBON_RIGHT: f32 = 56.0;
/// The room that the ribbon keeps from the text in a narrow padding of the column.
const RIBBON_GAP: f32 = 8.0;

/// The right of the first line of a row: "p. 47", and on a row of the page that shows
/// "p. 196 · this page".
pub fn page_text(page: Option<usize>, here: bool) -> Option<String> {
    match (page, here) {
        (Some(page), true) => Some(text!("reader-bookmark-page-here", page = page)),
        (Some(page), false) => Some(text!("reader-bookmark-page", page = page)),
        (None, true) => Some(text!("reader-bookmark-here").to_owned()),
        (None, false) => None,
    }
}

/// The description of a row of the bookmarks for a screen reader: its `passage`, then
/// `hint`, the keys that reach its remove button. The passage ends as a sentence before the
/// keys: otherwise they run into its last word, and a screen reader reads them as one
/// sentence. A passage that ends a sentence gets no second full stop.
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

/// What a screen reader hears when a bookmark is set: "Bookmark added on page 12". On a
/// spread of two pages, `last` is the second page: the bookmark is at the start of the
/// spread, and the reader must hear that it does not mark the page beside it.
pub fn spoken_bookmark_added(page: Option<usize>, last: Option<usize>) -> String {
    match (page, last) {
        (Some(page), Some(last)) if last > page => {
            text!("reader-bookmark-added-spread", page = page, last = last)
        }
        (Some(page), _) => text!("reader-bookmark-added-page", page = page),
        (None, _) => text!("reader-bookmark-added").to_owned(),
    }
}

/// The tooltip of the bookmark button of a book of a library. `shortcut` is the label of the
/// key that sets a bookmark, for example "⌘D".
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

/// The bookmark button of a top bar.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BookmarkButton {
    /// The pages that show have a bookmark: the button is filled.
    pub marked: bool,
    pub tip: String,
    /// Private reading: the button is dimmed and takes no click.
    pub off: bool,
}

impl BookmarkButton {
    /// The button of a book that a file outside the libraries opened (`outside_file`), or
    /// of a book of a library ([`button_tip`]).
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

/// A row of the list of the tab Bookmarks (`.bmk`).
#[derive(Debug, Clone, PartialEq)]
pub struct BookmarkRow {
    pub id: String,
    /// The title of the bookmark, or the title of the book.
    pub title: String,
    /// The right of the first line ([`page_text`]).
    pub page: Option<String>,
    pub text: String,
    pub created: Timestamp,
    /// The bookmark marks a page that shows: its row is `accent-wash`.
    pub here: bool,
}

/// The distance of the ribbon from the right edge of the column, for a padding of
/// `padding` px: the distance of a page, or less in a padding too narrow for it. In the view
/// Scroll, the ribbon stands at the top of the line of the bookmark, in the padding of the
/// column, and moves with the line.
pub fn column_ribbon_right(padding: f32) -> f32 {
    RIBBON_RIGHT
        .min(padding - RIBBON_WIDTH - RIBBON_GAP)
        .max(0.0)
}

/// The bookmarks of `marks` on page `page` of `chapter`, in spreads of `per` pages. A page of
/// a picture and the page after it can start at one offset: a place there belongs to both, and
/// in one spread only to the first.
pub fn on_page<'a, 'b>(
    marks: &'a [(u32, &'b Bookmark)],
    layout: &ChapterLayout,
    chapter: u32,
    page: usize,
    per: usize,
) -> impl Iterator<Item = &'b Bookmark> + use<'a, 'b> {
    let start = layout.pages.get(page).map(|p| p.start);
    // The last page of a chapter that is laid out in part ends where its text ends.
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
    marks
        .iter()
        .filter(move |(c, b)| {
            *c == chapter
                && match (page, start) {
                    (_, Some(start)) if start == b.position.offset => before != Some(start),
                    // The first page holds what comes before its first line too.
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

/// What ⌘D and the button do.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BookmarkToggle {
    Remove(RemoveBookmarks),
    Add(AddBookmark),
}

/// The reply of [`remove_bookmarks`]. `gone` holds the error, so that the apply method
/// ends the wait.
pub struct RemovedBookmarks {
    pub ids: Vec<String>,
    pub gone: ApiResult<()>,
}

/// Marks the place. The inner result holds the error, so that the apply method ends the
/// wait.
pub fn add_bookmark(
    backend: &dyn Backend,
    request: &AddBookmark,
) -> ApiResult<ApiResult<Bookmark>> {
    Ok(backend.add_bookmark(&request.library, request.book, &request.position))
}

/// Removes the bookmarks in order. It stops at the first error.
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

/// The library and the book of a change of the bookmarks. A file has no library.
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
    /// The bookmarks with the index of their chapter. A bookmark in a chapter that the
    /// book does not have stays out: it has no page.
    pub fn placed_marks(&self) -> Vec<(u32, &Bookmark)> {
        self.doc
            .book
            .bookmarks
            .iter()
            .filter_map(|b| Some((*self.doc.chapter_numbers.get(&b.position.chapter)?, b)))
            .collect()
    }

    /// The bookmarks whose ribbons show in `strips` of the column, in a view `height` high,
    /// with the top of each ribbon in the view. A picture and the text after it have one
    /// offset: the ribbon stands at the first of them that shows it.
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
                let one = std::slice::from_ref(mark);
                let held = on_page(one, layout, strip.chapter, strip.page, 1)
                    .map(|_| flow::top_of(page, offset));
                let top = flow::items(page)
                    .filter(|(start, _)| *start == offset)
                    .map(|(_, top)| top)
                    .chain(held)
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

    /// The bookmarks that show now: a ribbon of the view Scroll that is in the view, or a
    /// bookmark on a page of the spread. The button is filled while this has a bookmark,
    /// and its rows read "this page".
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

    /// The place that a new bookmark marks: the start of the left page of a spread, or of
    /// its right page while the caret of the screen reader is there, or the first line at
    /// the top of the view of the column ([`Column::first_start`]), or the offset that a jump
    /// put there (`anchor`). At the end of the book, a bookmark of the column marks that line
    /// too, not the end of the text. A bookmark marks the page of the line that the reader
    /// hears.
    fn mark_place(&self) -> Option<ReadingPosition> {
        if self.place.target.is_some() || self.place.turn.is_some() {
            return None;
        }
        let here = self.place.spread.chapter;
        let (chapter, offset) = if self.doc.settings.view == ReadingView::Scroll {
            let start = |g: Geometry| column(self).first_start(place(self), g.view_height);
            match self.place.anchor {
                Some(anchor) => (here, anchor),
                None => match self.pages.geometry.and_then(start) {
                    Some(start) => start,
                    None => (here, column(self).offset(place(self))?),
                },
            }
        } else {
            let page = self.caret_page_index().unwrap_or(self.place.spread.page);
            let layout = self.pages.layouts.get(&here)?;
            (here, layout.pages.get(page)?.start)
        };
        Some(ReadingPosition {
            chapter: self.doc.book.chapters.get(chapter as usize)?.clone(),
            offset,
        })
    }

    /// Starts ⌘D or the button: removes the bookmarks that show, or marks the place. The
    /// button never stays filled after a click. Private reading changes nothing, and a
    /// change waits for the answer of the one before it. If this returns a request, the
    /// change waits for its answer.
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

    /// Starts to remove one bookmark of the list. The reader can set it again: no question
    /// comes.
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

    /// Ends the wait of a new bookmark. The bookmark goes to its place in reading order.
    pub fn apply_add_bookmark(&mut self, made: ApiResult<Bookmark>) {
        self.marks.bookmark_busy = false;
        match made {
            Ok(bookmark) => {
                // A screen reader hears that the bookmark is set, and on which page: the
                // new name of the button alone does not say it.
                let page = self.bookmark_chapter(&bookmark).and_then(|chapter| {
                    self.page_of(&self.page_counts(), chapter, bookmark.position.offset)
                });
                // The spread that shows the page of the bookmark first.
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

    /// Ends the wait of a removal. If one removal failed, the list stays as it is.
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

    /// The chapter and the offset of bookmark `id`. A bookmark in a chapter that the book
    /// does not have goes nowhere.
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

    /// The rows of the list of the tab Bookmarks, in the order of the bookmarks.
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
    /// The bookmark button of the top bar. `shortcut` is the label of the key that sets a
    /// bookmark, for example "⌘D".
    pub fn bookmark_button(&self, shortcut: &str) -> BookmarkButton {
        BookmarkButton::new(
            !self.shown_bookmarks().is_empty(),
            self.doc.file.is_some(),
            self.doc.private,
            shortcut,
        )
    }

    /// What a screen reader hears of the bookmark button that adds a bookmark in the view
    /// Pages: the page of the book that the bookmark marks ("Marks page 13"), the page of
    /// the caret on a spread of two pages. The name "Add bookmark" does not say which page
    /// of the spread it marks. `None` for a button that removes, is off, or whose page is
    /// not known.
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

    /// The line of the empty list. `shortcut` is the label of the key that sets a
    /// bookmark, for example "⌘D".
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
