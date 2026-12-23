use ryn_api::{BookId, BookRow, LibraryId, MergeRequest, SplitOutline, SplitReport};

use super::{MergeForm, SplitForm, merged_message, split_message};
use crate::many::SelectionTarget;
use crate::state::ViewState;

#[derive(Debug, Clone, PartialEq)]
pub struct OpenSplitRequest {
    pub library: LibraryId,
    pub book: BookId,
    pub title: String,
    pub authors: Vec<String>,
}

impl ViewState {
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

    pub fn open_merge_request(&self) -> Option<(SelectionTarget, Vec<BookRow>)> {
        if !self.is_admin() || !self.selection_merges() {
            return None;
        }
        let library = self.library.current.clone()?;
        let rows: Vec<BookRow> = self.selected_rows().into_iter().cloned().collect();
        let books: Vec<BookId> = rows.iter().map(|r| r.id).collect();
        Some((SelectionTarget { library, books }, rows))
    }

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

    pub fn begin_merge_now(&mut self, request: &MergeRequest) {
        if request.remove_books {
            self.selection.clear();
        }
    }

    pub fn apply_merge_now(&mut self, count: usize, title: &str) {
        self.notices.info(merged_message(count, title));
    }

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
