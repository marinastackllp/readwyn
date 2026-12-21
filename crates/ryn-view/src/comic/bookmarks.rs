//! The bookmarks of the page reader of a comic that every front end shares: the marks of
//! the spread, the page that a new bookmark marks, and the changes of the bookmarks. The
//! requests and the calls are the ones of the book reader.

use ryn_api::{ApiResult, Bookmark};

use super::layout::Spread;
use super::state::ComicState;
use crate::reader::bookmarks::{AddBookmark, BookmarkButton, RemoveBookmarks, RemovedBookmarks};
use crate::reader::source::OutsideFile;

pub use crate::reader::bookmarks::BookmarkToggle;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ComicMarks {
    pub open: bool,
    /// A change of the bookmarks waits for its answer: the next one waits for it.
    pub busy: bool,
}

impl ComicState {
    /// The bookmarks on the spread that shows.
    pub fn shown_bookmarks(&self) -> Vec<String> {
        let Some(spread) = self.spread(self.area_width()) else {
            return Vec::new();
        };
        self.comic
            .bookmarks_on(spread)
            .map(|b| b.id.clone())
            .collect()
    }

    /// Starts ⌘D or the button: removes the bookmarks of the spread, or marks the first page
    /// of the spread in reading order: the left page, or the right page of a comic that reads
    /// from right to left (`ComicReaderBookmarkManga.dc.html`). Private reading changes
    /// nothing, and a change waits for the answer of the one before it. If this returns a
    /// request, the change waits for its answer.
    pub fn begin_toggle_bookmark(&mut self) -> Option<BookmarkToggle> {
        if self.private || self.marks.busy {
            return None;
        }
        let shown = self.shown_bookmarks();
        if !shown.is_empty() {
            return self
                .begin_remove_bookmarks(shown)
                .map(BookmarkToggle::Remove);
        }
        let spread = self.spread(self.area_width())?;
        let library = self.source.library().cloned()?;
        let (book, position) = (self.comic.book, self.comic.position_of(spread.first));
        self.marks.busy = true;
        Some(BookmarkToggle::Add(AddBookmark {
            library,
            book,
            position,
        }))
    }

    /// Starts to remove one bookmark of the list. The reader can set it again: no question
    /// comes.
    pub fn begin_remove_bookmark(&mut self, id: String) -> Option<RemoveBookmarks> {
        if !self.private && !self.marks.busy {
            self.begin_remove_bookmarks(vec![id])
        } else {
            None
        }
    }

    fn begin_remove_bookmarks(&mut self, ids: Vec<String>) -> Option<RemoveBookmarks> {
        let library = self.source.library().cloned()?;
        let book = self.comic.book;
        self.marks.busy = true;
        Some(RemoveBookmarks { library, book, ids })
    }

    /// Ends the wait of a new bookmark. The bookmark goes to its place in page order.
    pub fn apply_add_bookmark(&mut self, made: ApiResult<Bookmark>) {
        self.marks.busy = false;
        match made {
            Ok(bookmark) => self.comic.add_bookmark(bookmark),
            Err(error) => self.notice = Some(crate::reader::source::Notice::failure(error.message)),
        }
    }

    /// Ends the wait of a removal. If one removal failed, the list stays as it is.
    pub fn apply_remove_bookmarks(&mut self, removed: RemovedBookmarks) {
        self.marks.busy = false;
        match removed.gone {
            Ok(()) => self
                .comic
                .bookmarks
                .retain(|b| !removed.ids.contains(&b.id)),
            Err(error) => self.notice = Some(crate::reader::source::Notice::failure(error.message)),
        }
    }

    /// The place of the spread of bookmark `id`. A bookmark without a page goes nowhere.
    pub fn bookmark_target(&self, id: &str) -> Option<usize> {
        let page = self
            .comic
            .bookmarks
            .iter()
            .find(|b| b.id == id)
            .and_then(|b| self.comic.marked_page(&b.position))?;
        let spreads = self.spreads(self.area_width());
        Some(spreads[ryn_api::spread_of(&spreads, page)].last)
    }

    /// True if the image of the page of each bookmark extracted, or failed to extract.
    pub fn bookmark_pages_ready(&self) -> bool {
        self.comic
            .bookmarks
            .iter()
            .filter_map(|b| self.comic.marked_page(&b.position))
            .all(|page| self.files.contains_key(&page))
    }

    /// The title of a row of the list: "Page 12", else the title of the bookmark, else the
    /// title of the comic.
    pub fn bookmark_title(&self, bookmark: &Bookmark) -> String {
        match self.comic.marked_page(&bookmark.position) {
            Some(page) => ryn_text::text!("comic-bookmark-page", page = page + 1),
            None => bookmark
                .title
                .clone()
                .unwrap_or_else(|| self.comic.title.clone()),
        }
    }

    /// The bookmark button of the top bar. `shortcut` is the label of the key that sets a
    /// bookmark, for example "⌘D".
    pub fn bookmark_button(&self, shortcut: &str) -> BookmarkButton {
        BookmarkButton::new(
            !self.shown_bookmarks().is_empty(),
            self.file.is_some(),
            self.private,
            shortcut,
        )
    }

    /// The line of the empty list. `shortcut` is the label of the key that sets a bookmark,
    /// for example "⌘D".
    pub fn empty_bookmarks_line(&self, shortcut: &str) -> String {
        if self.file.is_some() {
            OutsideFile::no_bookmarks().to_owned()
        } else if self.private {
            ryn_text::text!("comic-bookmarks-private").to_owned()
        } else {
            ryn_text::text!("comic-bookmarks-press", shortcut = shortcut)
        }
    }

    /// True if page `page` has a bookmark: it shows the ribbon.
    pub fn page_is_marked(&self, page: usize) -> bool {
        let spread = Spread {
            first: page,
            last: page,
        };
        self.comic.bookmarks_on(spread).next().is_some()
    }
}

#[cfg(test)]
#[path = "bookmarks_tests.rs"]
mod tests;
