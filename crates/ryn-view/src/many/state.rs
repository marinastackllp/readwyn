//! The requests and the replies of the actions on many books, and the rules that use the
//! selection together with the library and the device.

use std::path::PathBuf;

use ryn_api::{
    BookId, BookRow, BooksDetails, BooksEdit, BooksEditReport, DeviceKind, LibraryId, ReadingStatus,
};

use super::{ManyForm, remove_alert, shelf_share};
use crate::format::{device_label, grouped};
use crate::library::state::order_words;
use crate::state::{BookOpen, Screen, ViewState};

/// The selected books and their library: the request of an action on the selection.
#[derive(Debug, Clone, PartialEq)]
pub struct SelectionTarget {
    pub library: LibraryId,
    pub books: Vec<BookId>,
}

/// What the edit details sheet shows besides the values that the backend gives. The
/// books belong to `library`.
#[derive(Debug, Clone, PartialEq)]
pub struct ManyDraft {
    pub library: LibraryId,
    pub books: Vec<BookId>,
    pub titles: Vec<String>,
    pub covers: Vec<Option<PathBuf>>,
    pub authors: Vec<String>,
    pub on_device: usize,
    pub device: Option<String>,
    pub device_kind: DeviceKind,
    pub order: String,
}

impl ManyDraft {
    /// The form of the sheet, with the values that the books share. The front end opens
    /// the sheet with this form.
    pub fn apply_open_edit_many(self, shared: BooksDetails) -> ManyForm {
        let mut form = ManyForm::new(
            self.library,
            self.books,
            self.titles,
            self.covers,
            &self.authors,
            shared,
            self.order,
        );
        form.on_device = self.on_device;
        form.device = self.device;
        form.device_kind = self.device_kind;
        form
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct SaveManyRequest {
    pub library: LibraryId,
    pub books: Vec<BookId>,
    pub edit: BooksEdit,
}

/// A shelf of the menu "Add to shelf", and the number of selected books on it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SelectionShelf {
    pub name: String,
    pub on: usize,
}

/// The checkbox of a shelf of the menu "Add to shelf".
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShelfCheck {
    /// No selected book is on the shelf.
    Off,
    /// Every selected book is on the shelf.
    On,
    /// Some of the selected books are on the shelf.
    Mixed,
}

impl SelectionShelf {
    /// The checkbox of the shelf, for `count` selected books.
    pub fn check(&self, count: usize) -> ShelfCheck {
        match self.on {
            0 => ShelfCheck::Off,
            n if n == count => ShelfCheck::On,
            _ => ShelfCheck::Mixed,
        }
    }

    /// The second line of the shelf: "2 of the 5 books", only if some of the `count`
    /// selected books are on it.
    pub fn share_line(&self, count: usize) -> Option<String> {
        (self.on > 0 && self.on < count).then(|| shelf_share(self.on, count))
    }

    /// The description of the first shelf of the menu, on which the menu opens, for a
    /// screen reader: its second line, if any, and that the field of a new shelf and Add
    /// come after the shelves. The menu opens on its first shelf, not in the field, and
    /// nothing else says it. Orca says no description of a menu.
    pub fn first_spoken(&self, count: usize) -> String {
        if self.on > 0 && self.on < count {
            ryn_text::text!("many-shelf-first-share", on = self.on, count = count)
        } else {
            ryn_text::text!("many-shelves-after").to_owned()
        }
    }

    /// What a click on the shelf sets: a shelf with every book takes them off; else it
    /// takes them all.
    pub fn click_sets(&self, count: usize) -> bool {
        self.on != count
    }
}

/// A status of the menu "Status" of the selection bar. `None` is "No status".
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StatusChoice {
    pub status: Option<ReadingStatus>,
    /// Every selected book has this status.
    pub chosen: bool,
    /// The second line: on "Reading", that a book read to its end starts a new read at 0 %.
    pub sub: Option<&'static str>,
}

impl ViewState {
    /// A click on `book` in the library without a key that selects: the selection ends, and
    /// the book opens.
    pub fn plain_click_book(&mut self, book: BookId) -> BookOpen {
        self.selection.clear();
        self.book_open(book)
    }

    pub fn shown_order(&self) -> Vec<BookId> {
        self.visible_rows()
            .iter()
            .flat_map(|r| r.book_ids())
            .collect()
    }

    /// Shift+click on `book`, or on the row of a series that stands at `book`
    /// ([`super::Selection::extend_to`]).
    pub fn extend_selection_to(&mut self, book: BookId) {
        let rows: Vec<Vec<BookId>> = self.visible_rows().iter().map(|r| r.book_ids()).collect();
        self.selection.extend_to(book, &rows);
    }

    pub fn selected_rows(&self) -> Vec<&BookRow> {
        ryn_api::book_rows(&self.library.rows)
            .filter(|r| self.selection.contains(r.id) && self.row_visible(r.id))
            .collect()
    }

    pub fn selected_books(&self) -> Vec<BookId> {
        self.selected_rows().iter().map(|r| r.id).collect()
    }

    /// The number of selected books that the selection bar shows. `None`: the bar does
    /// not show. It shows on the library, with two or more selected books in the list, or
    /// with the hint of "Merge with other books…" ([`Self::selection_shows_merge_hint`]).
    pub fn selection_bar_count(&self) -> Option<usize> {
        if self.screen != Screen::Library {
            return None;
        }
        let count = self.selected_books().len();
        if count >= 2 {
            return Some(count);
        }
        self.selection_shows_merge_hint().then_some(count)
    }

    /// True if the selection bar gives the hint of "Merge with other books…" of the "…"
    /// menu of a book (`EpubMergeStart.dc.html`, [`super::merge_hint`]): while that book
    /// is the only selected book of the list. The bar then has only the count, the hint,
    /// and Clear.
    pub fn selection_shows_merge_hint(&self) -> bool {
        self.screen == Screen::Library
            && self.selection.merge_hint()
            && self.selected_books().len() == 1
    }

    /// True if the selection bar showed for the `before` books of a change of the bar, and
    /// no longer shows on the library: the selected books left the list (a status that the
    /// shown status tab does not show). The rows of the refresh drop these books from the
    /// selection (`ViewState::set_rows`), so the selection can be empty now. The focus then
    /// goes to the books, else to the status tab or the search.
    pub fn selection_left_the_list(&self, before: usize) -> bool {
        self.screen == Screen::Library && before >= 2 && self.selection_bar_count().is_none()
    }

    /// True if "Remove…" of the selection bar asks to remove the books: an Admin, with
    /// two or more selected books in the list.
    pub fn can_remove_selection(&self) -> bool {
        self.is_admin() && self.selected_books().len() >= 2
    }

    /// The choices of the menu "Status": each reading status in the order of the menu,
    /// then "No status". A status has the check if every selected book has it.
    pub fn selection_status_choices(&self) -> Vec<StatusChoice> {
        let rows = self.selected_rows();
        [
            Some(ReadingStatus::ToRead),
            Some(ReadingStatus::NextUp),
            Some(ReadingStatus::CurrentlyReading),
            Some(ReadingStatus::Read),
            Some(ReadingStatus::DidNotFinish),
            None,
        ]
        .into_iter()
        .map(|status| StatusChoice {
            status,
            chosen: rows.iter().all(|r| r.status == status),
            // "Reading" in the app starts a new read at 0 % for a book read to its end
            // (`ryn_host::reading::app_status_events`).
            sub: (status == Some(ReadingStatus::CurrentlyReading)
                && rows.iter().any(|r| r.read_to_end() && r.status != status))
            .then_some(ryn_text::text!("many-reread-line")),
        })
        .collect()
    }

    /// The request of an action on the selection. Without a library, the action does
    /// nothing.
    pub fn selection_target(&self) -> Option<SelectionTarget> {
        Some(SelectionTarget {
            library: self.library.current.clone()?,
            books: self.selected_books(),
        })
    }

    /// The request of "Edit details…", and what the sheet shows after the reply. An
    /// Admin opens the sheet on the library, with two or more selected books.
    pub fn open_edit_many_request(&self) -> Option<(SelectionTarget, ManyDraft)> {
        if !self.is_admin() || self.screen != Screen::Library {
            return None;
        }
        let rows = self.selected_rows();
        if rows.len() < 2 {
            return None;
        }
        let library = self.library.current.clone()?;
        let books: Vec<BookId> = rows.iter().map(|r| r.id).collect();
        let titles: Vec<String> = rows.iter().map(|r| r.title.clone()).collect();
        let covers: Vec<Option<PathBuf>> = rows
            .iter()
            .take(3)
            .map(|r| crate::covers::picture(r).cloned())
            .collect();
        let mut authors: Vec<String> = Vec::new();
        for row in &rows {
            for author in ryn_api::details::named_authors(&row.authors) {
                if !authors.contains(author) {
                    authors.push(author.clone());
                }
            }
        }
        let on_device = rows
            .iter()
            .filter(|r| self.sync.on_device(r.id) && !r.formats.iter().any(|f| f.is_comic()))
            .count();
        let device = (on_device > 0).then(|| device_label(self.sync.device()));
        let order = order_words(&self.library.query);
        let target = SelectionTarget {
            library: library.clone(),
            books: books.clone(),
        };
        Some((
            target,
            ManyDraft {
                library,
                books,
                titles,
                covers,
                authors,
                on_device,
                device,
                device_kind: self.sync.device().map(|d| d.kind).unwrap_or_default(),
                order,
            },
        ))
    }

    /// Takes the reply of "Edit details…": the form of the sheet, or `None` if the window
    /// shows another library than the library of the books now. Book IDs belong to one
    /// library.
    pub fn apply_open_edit_many(&self, draft: ManyDraft, shared: BooksDetails) -> Option<ManyForm> {
        if self.library.current.as_ref() != Some(&draft.library) {
            return None;
        }
        Some(draft.apply_open_edit_many(shared))
    }

    /// The request of "Remove…". The selection goes at once. Without a library, the
    /// selection stays and the action does nothing. The books then leave the list at once
    /// ([`ViewState::pend_removal`]), and the held toast says [`super::removed`].
    pub fn remove_selection_request(&mut self) -> Option<SelectionTarget> {
        let target = self.selection_target()?;
        self.selection.clear();
        Some(target)
    }

    /// The shelves of the menu "Add to shelf": the shelves of the library, then the
    /// other shelves of the selected books.
    pub fn selection_shelves(&self) -> Vec<SelectionShelf> {
        let rows = self.selected_rows();
        let mut names: Vec<String> = self
            .library
            .facets
            .shelves
            .iter()
            .map(|f| f.value.clone())
            .collect();
        for row in &rows {
            for shelf in &row.shelves {
                if !names.contains(shelf) {
                    names.push(shelf.clone());
                }
            }
        }
        names
            .into_iter()
            .map(|name| {
                let on = rows.iter().filter(|r| r.shelves.contains(&name)).count();
                SelectionShelf { name, on }
            })
            .collect()
    }

    /// The title, the text, and the button label of the alert of "Remove…".
    pub fn remove_selection_alert(&self) -> (String, String, String) {
        let rows = self.selected_rows();
        let titles: Vec<String> = rows.iter().map(|r| r.title.clone()).collect();
        let highlights: u32 = rows.iter().map(|r| r.highlights).sum();
        let reviews = rows.iter().filter(|r| r.reviewed).count();
        let library = self.library.current_library().map_or_else(
            || ryn_text::text!("many-the-library").to_owned(),
            |l| l.name.clone(),
        );
        let device = rows
            .iter()
            .any(|r| self.sync.on_device(r.id))
            .then(|| device_label(self.sync.device()));
        remove_alert(&titles, &library, highlights, reviews, device.as_deref())
    }

    /// The toast of a save of the sheet. The window then reloads the list.
    pub fn apply_save_many(&mut self, report: BooksEditReport) {
        let message = match report.books_changed {
            0 => ryn_text::text!("many-nothing-changed").to_owned(),
            n => ryn_text::text!("many-saved", count = n, shown = grouped(u64::from(n))),
        };
        self.notices.info(message);
    }
}

#[cfg(test)]
#[path = "state_tests.rs"]
mod tests;
