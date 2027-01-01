use std::collections::{BTreeSet, HashMap, HashSet};
use std::path::PathBuf;

use ryn_api::{
    BookId, BookQuery, BookRow, BooksDetails, BooksEdit, BooksEditReport, DeviceKind, LibraryId,
    ReadingStatus,
};

use super::{ManyForm, remove_alert, shelf_share};
use crate::book::BookField;
use crate::format::{device_label, grouped};
use crate::library::state::order_words;
use crate::open_stores::Touched;
use crate::state::{BookOpen, Screen, ViewState};

#[derive(Debug, Clone, PartialEq)]
pub struct SelectionTarget {
    pub library: LibraryId,
    pub books: Vec<BookId>,
}

impl SelectionTarget {
    pub fn change_of(&self, fields: Vec<BookField>) -> Touched {
        Touched::fields(&self.library, self.books.iter().copied(), fields)
    }

    pub fn sorted_books(&self) -> BTreeSet<BookId> {
        self.books.iter().copied().collect()
    }
}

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
    /// Set if the list shows a series as one row: such a row holds its books by number.
    pub ungrouped: Option<BookQuery>,
}

impl ManyDraft {
    pub(super) fn put_in_order(&mut self, rows: &[BookRow]) {
        let places: HashMap<BookId, usize> = rows.iter().map(|r| r.id).zip(0..).collect();
        let titles = std::mem::take(&mut self.titles);
        let covers = std::mem::take(&mut self.covers);
        let mut books: Vec<_> = std::mem::take(&mut self.books)
            .into_iter()
            .zip(titles.into_iter().zip(covers))
            .collect();
        books.sort_by_key(|(book, _)| places.get(book).copied().unwrap_or(usize::MAX));
        (self.books, (self.titles, self.covers)) = books.into_iter().unzip();
    }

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

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SelectionShelf {
    pub name: String,
    pub on: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShelfCheck {
    Off,
    On,
    Mixed,
}

impl SelectionShelf {
    pub fn check(&self, count: usize) -> ShelfCheck {
        match self.on {
            0 => ShelfCheck::Off,
            n if n == count => ShelfCheck::On,
            _ => ShelfCheck::Mixed,
        }
    }

    pub fn share_line(&self, count: usize) -> Option<String> {
        (self.on > 0 && self.on < count).then(|| shelf_share(self.on, count))
    }

    /// The menu opens on its first shelf, and Orca says no description of a menu.
    pub fn first_spoken(&self, count: usize) -> String {
        if self.on > 0 && self.on < count {
            ryn_text::text!("many-shelf-first-share", on = self.on, count = count)
        } else {
            ryn_text::text!("many-shelves-after").to_owned()
        }
    }

    pub fn click_sets(&self, count: usize) -> bool {
        self.on != count
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StatusChoice {
    pub status: Option<ReadingStatus>,
    pub chosen: bool,
    pub sub: Option<&'static str>,
}

impl ViewState {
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

    pub fn selection_shows_merge_hint(&self) -> bool {
        self.screen == Screen::Library
            && self.selection.merge_hint()
            && self.selected_books().len() == 1
    }

    /// `before` is the count before the change: the refresh drops the books that left the list from
    /// the selection.
    pub fn selection_left_the_list(&self, before: usize) -> bool {
        self.screen == Screen::Library && before >= 2 && self.selection_bar_count().is_none()
    }

    pub fn can_remove_selection(&self) -> bool {
        self.is_admin() && self.selected_books().len() >= 2
    }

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
            sub: (status == Some(ReadingStatus::CurrentlyReading)
                && rows.iter().any(|r| r.read_to_end() && r.status != status))
            .then_some(ryn_text::text!("many-reread-line")),
        })
        .collect()
    }

    pub fn selection_target(&self) -> Option<SelectionTarget> {
        Some(SelectionTarget {
            library: self.library.current.clone()?,
            books: self.selected_books(),
        })
    }

    pub fn open_edit_many_request(&self) -> Option<(SelectionTarget, ManyDraft)> {
        if !self.is_admin() || self.screen != Screen::Library {
            return None;
        }
        let rows = self.selected_rows();
        if rows.len() < 2 {
            return None;
        }
        let library = self.library.current.clone()?;
        let order = order_words(&self.list_query());
        let mut draft = self.many_draft(library.clone(), &rows, order);
        if self.library.rows.iter().any(|r| r.series_group.is_some()) {
            draft.ungrouped = Some(BookQuery {
                group_series: false,
                ..self.list_query()
            });
        }
        let target = SelectionTarget {
            library,
            books: draft.books.clone(),
        };
        Some((target, draft))
    }

    /// `rows` in the order of the sheet, and `order` has the words for it.
    pub fn many_draft(&self, library: LibraryId, rows: &[&BookRow], order: String) -> ManyDraft {
        let books: Vec<BookId> = rows.iter().map(|r| r.id).collect();
        let titles: Vec<String> = rows.iter().map(|r| r.title.clone()).collect();
        let covers: Vec<Option<PathBuf>> = rows
            .iter()
            .map(|r| crate::covers::picture(r).cloned())
            .collect();
        let mut authors: Vec<String> = Vec::new();
        for row in rows {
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
            ungrouped: None,
        }
    }

    /// `None` if the user went on to another library or to other books.
    pub fn apply_open_edit_many(&self, draft: ManyDraft, shared: BooksDetails) -> Option<ManyForm> {
        if self.library.current.as_ref() != Some(&draft.library)
            || !self.still_selects(&draft.books)
        {
            return None;
        }
        Some(draft.apply_open_edit_many(shared))
    }

    /// A refresh drops a book that left the list from the selection. That is no act of the user.
    fn still_selects(&self, asked: &[BookId]) -> bool {
        let asked: HashSet<BookId> = asked.iter().copied().collect();
        let removed = self.library.removing.hidden(self.library.current.as_ref());
        let mut listed = ryn_api::book_rows(&self.library.rows).filter(|r| self.row_visible(r.id));
        asked.is_disjoint(&removed)
            && listed.all(|row| self.selection.contains(row.id) == asked.contains(&row.id))
    }

    pub fn remove_selection_request(&mut self) -> Option<SelectionTarget> {
        let target = self.selection_target()?;
        self.selection.clear();
        Some(target)
    }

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
