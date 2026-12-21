//! The requests of the merge sheet and the split sheet, and what their replies change. The
//! front end holds the form of an open sheet (`super::MergeForm`, `super::SplitForm`).

use ryn_api::{BookId, BookRow, LibraryId, MergeRequest, SplitOutline, SplitReport};

use super::{MergeForm, SplitForm, merged_message, split_message};
use crate::many::SelectionTarget;
use crate::state::ViewState;

/// The request of "Split into books…", and what the sheet shows after the reply.
#[derive(Debug, Clone, PartialEq)]
pub struct OpenSplitRequest {
    pub library: LibraryId,
    pub book: BookId,
    pub title: String,
    pub authors: Vec<String>,
}

impl ViewState {
    /// True if the selection can merge: the list shows two or more selected books, and each
    /// book is readable and has no comic format. A selected series tile stands for each
    /// book of its series ([`ViewState::selected_rows`]).
    pub fn selection_merges(&self) -> bool {
        let rows = self.selected_rows();
        rows.len() >= 2
            && rows
                .iter()
                .all(|r| r.readable && !r.formats.iter().any(|f| f.is_comic()))
    }

    pub fn selected_rows_count(&self) -> usize {
        self.selected_rows().len()
    }

    /// The request of "Merge into one book…", and the rows that the sheet shows after the
    /// reply. An Admin merges a selection that can merge. Without a library, the action
    /// does nothing.
    pub fn open_merge_request(&self) -> Option<(SelectionTarget, Vec<BookRow>)> {
        if !self.is_admin() || !self.selection_merges() {
            return None;
        }
        let library = self.library.current.clone()?;
        let rows: Vec<BookRow> = self.selected_rows().into_iter().cloned().collect();
        let books: Vec<BookId> = rows.iter().map(|r| r.id).collect();
        Some((SelectionTarget { library, books }, rows))
    }

    /// The form of the merge sheet after the read of the books of `asked`: the rows of the
    /// books and their page counts. A reply after a switch of the library opens no sheet:
    /// book IDs belong to one library, so a merge would go to other books.
    pub fn apply_open_merge(
        &self,
        asked: &SelectionTarget,
        rows: Vec<BookRow>,
        pages: Vec<Option<u32>>,
    ) -> Option<MergeForm> {
        if self.library.current.as_ref() != Some(&asked.library) {
            return None;
        }
        Some(MergeForm::new(asked.library.clone(), rows, pages))
    }

    /// "Merge with other books…" of the "…" menu of a book (`EpubMergeStart.dc.html`): the
    /// book of the book screen becomes the only selected book, and the selection bar gives
    /// the hint ([`ViewState::selection_shows_merge_hint`]). The front end then shows the
    /// library. `false`: nothing changes, for a book that cannot merge (no EPUB, a comic)
    /// or a device below the level Admin.
    pub fn merge_with_others(&mut self) -> bool {
        let Some(detail) = self.book.detail.as_ref() else {
            return false;
        };
        if !self.is_admin() || !detail.row.readable || detail.comic.is_some() {
            return false;
        }
        let book = detail.row.id;
        self.selection.start_merge(book);
        true
    }

    /// The selection goes at once if the merge removes its books.
    pub fn begin_merge_now(&mut self, request: &MergeRequest) {
        if request.remove_books {
            self.selection.clear();
        }
    }

    /// The toast of a merge. The window then reloads the list.
    pub fn apply_merge_now(&mut self, count: usize, title: &str) {
        self.notices.info(merged_message(count, title));
    }

    /// The request of "Split into books…". An Admin splits a readable book that is not a
    /// comic. Without a library or a book, the action does nothing.
    pub fn open_split_request(&self) -> Option<OpenSplitRequest> {
        let library = self.library.current.clone()?;
        let detail = self.book.detail.as_ref()?;
        if !self.is_admin() || !detail.row.readable || detail.comic.is_some() {
            return None;
        }
        Some(OpenSplitRequest {
            library,
            book: detail.row.id,
            title: detail.row.title.clone(),
            authors: detail.row.authors.clone(),
        })
    }

    /// The form of the split sheet. Without a contents entry that can start a book, the
    /// toast tells the user, and the sheet does not open. A reply after a switch of the
    /// library opens no sheet: book IDs belong to one library, so a split would go to
    /// another book.
    pub fn apply_open_split(
        &mut self,
        outline: SplitOutline,
        asked: &OpenSplitRequest,
    ) -> Option<SplitForm> {
        if self.library.current.as_ref() != Some(&asked.library) {
            return None;
        }
        if !outline.entries.iter().any(|e| e.splittable) {
            self.notices
                .error(ryn_text::text!("omnibus-no-entry-to-split"));
            return None;
        }
        Some(SplitForm::new(
            asked.library.clone(),
            asked.book,
            &asked.title,
            &asked.authors,
            outline,
        ))
    }

    /// The toast of a split. Returns true if the split removed the source book: the window
    /// goes to the library. The window then reloads the list.
    pub fn apply_split_now(&mut self, report: SplitReport, title: &str, removed: bool) -> bool {
        self.notices.info(split_message(report.books.len(), title));
        removed
    }
}

#[cfg(test)]
#[path = "state_grouped_series_tests.rs"]
mod grouped_series_tests;
#[cfg(test)]
#[path = "state_split_library_tests.rs"]
mod split_library_tests;
#[cfg(test)]
#[path = "state_tests.rs"]
mod tests;
