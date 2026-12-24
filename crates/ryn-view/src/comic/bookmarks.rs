use ryn_api::{ApiResult, Bookmark};

use super::layout::Spread;
use super::state::ComicState;
use crate::reader::bookmarks::{AddBookmark, BookmarkButton, RemoveBookmarks, RemovedBookmarks};
use crate::reader::source::OutsideFile;

pub use crate::reader::bookmarks::BookmarkToggle;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ComicMarks {
    pub open: bool,
    pub busy: bool,
}

impl ComicState {
    pub fn open_bookmarks(&mut self) {
        self.marks.open = true;
        self.asked.clear();
    }

    pub fn shown_bookmarks(&self) -> Vec<String> {
        let Some(spread) = self.spread(self.area_width()) else {
            return Vec::new();
        };
        self.comic
            .bookmarks_on(spread)
            .map(|b| b.id.clone())
            .collect()
    }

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

    pub fn apply_add_bookmark(&mut self, made: ApiResult<Bookmark>) {
        self.marks.busy = false;
        match made {
            Ok(bookmark) => self.comic.add_bookmark(bookmark),
            Err(error) => self.notice = Some(crate::reader::source::Notice::failure(error.message)),
        }
    }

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

    pub fn bookmark_pages_ready(&self) -> bool {
        self.comic
            .bookmarks
            .iter()
            .filter_map(|b| self.comic.marked_page(&b.position))
            .all(|page| self.files.contains_key(&page))
    }

    pub fn bookmark_title(&self, bookmark: &Bookmark) -> String {
        match self.comic.marked_page(&bookmark.position) {
            Some(page) => ryn_text::text!("comic-bookmark-page", page = page + 1),
            None => bookmark
                .title
                .clone()
                .unwrap_or_else(|| self.comic.title.clone()),
        }
    }

    pub fn bookmark_button(&self, shortcut: &str) -> BookmarkButton {
        BookmarkButton::new(
            !self.shown_bookmarks().is_empty(),
            self.file.is_some(),
            self.private,
            shortcut,
        )
    }

    pub fn empty_bookmarks_line(&self, shortcut: &str) -> String {
        if self.file.is_some() {
            OutsideFile::no_bookmarks().to_owned()
        } else if self.private {
            ryn_text::text!("comic-bookmarks-private").to_owned()
        } else {
            ryn_text::text!("comic-bookmarks-press", shortcut = shortcut)
        }
    }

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
