use std::collections::HashMap;
use std::collections::hash_map::Entry;

use ryn_api::{ApiResult, BookDetail, BookId, BookRow, LibraryId, ReadingStatus};
use ryn_text::text;

use super::state::BookTarget;
use crate::failure::{Place, Step};
use crate::open_stores::{OpenStore, OpenStores, StoreAtEnd, Touched};
use crate::state::ViewState;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum BookField {
    Rating,
    Status,
    Progress,
    Shelf(String),
    Spoilers,
}

impl BookField {
    pub fn changed_by_status(status: Option<ReadingStatus>) -> Vec<BookField> {
        match status {
            Some(ReadingStatus::CurrentlyReading | ReadingStatus::Read) => {
                vec![BookField::Status, BookField::Rating, BookField::Progress]
            }
            _ => vec![BookField::Status, BookField::Rating],
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum BookChange {
    /// In quarter stars, 1 to 20.
    Rating(Option<u8>),
    Status(Option<ReadingStatus>),
    /// 0 to 100.
    Progress(f32),
    Shelf {
        name: String,
        on: bool,
    },
    Spoilers(bool),
}

impl BookChange {
    pub fn field(&self) -> BookField {
        match self {
            BookChange::Rating(_) => BookField::Rating,
            BookChange::Status(_) => BookField::Status,
            BookChange::Progress(_) => BookField::Progress,
            BookChange::Shelf { name, .. } => BookField::Shelf(name.clone()),
            BookChange::Spoilers(_) => BookField::Spoilers,
        }
    }

    fn changed_fields(&self) -> Vec<BookField> {
        match self {
            BookChange::Status(status) => BookField::changed_by_status(*status),
            BookChange::Rating(Some(_)) => {
                vec![BookField::Rating, BookField::Status, BookField::Progress]
            }
            BookChange::Rating(None) => vec![BookField::Rating, BookField::Status],
            other => vec![other.field()],
        }
    }

    pub fn said(&self) -> Option<String> {
        match self {
            BookChange::Shelf { name, on } => Some(super::shelf_said(name, *on)),
            BookChange::Progress(percent) => Some(super::progress_said(*percent)),
            BookChange::Rating(_) | BookChange::Status(_) | BookChange::Spoilers(_) => None,
        }
    }

    fn value(&self) -> FieldValue {
        match self {
            BookChange::Rating(rating) => FieldValue::Rating(*rating),
            BookChange::Status(status) => FieldValue::Status(*status),
            BookChange::Progress(percent) => FieldValue::Progress(Some(*percent)),
            BookChange::Shelf { on, .. } => FieldValue::Shelf(*on),
            BookChange::Spoilers(on) => FieldValue::Spoilers(*on),
        }
    }

    fn refused_words(&self, title: &str, reason: &str) -> String {
        match self {
            BookChange::Rating(_) => {
                text!("book-rating-not-saved", title = title, reason = reason)
            }
            BookChange::Status(_) => {
                text!("book-status-not-saved", title = title, reason = reason)
            }
            BookChange::Progress(_) => {
                text!("book-progress-not-saved", title = title, reason = reason)
            }
            BookChange::Shelf { name, on: true } => text!(
                "book-shelf-on-not-saved",
                title = title,
                shelf = name.as_str(),
                reason = reason
            ),
            BookChange::Shelf { name, on: false } => text!(
                "book-shelf-off-not-saved",
                title = title,
                shelf = name.as_str(),
                reason = reason
            ),
            BookChange::Spoilers(_) => {
                text!("book-spoilers-not-saved", title = title, reason = reason)
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
enum FieldValue {
    Rating(Option<u8>),
    Status(Option<ReadingStatus>),
    Progress(Option<f32>),
    Shelf(bool),
    Spoilers(bool),
}

impl FieldValue {
    fn of(row: &BookRow, detail: Option<&BookDetail>, field: &BookField) -> Option<Self> {
        Some(match field {
            BookField::Rating => FieldValue::Rating(row.rating),
            BookField::Status => FieldValue::Status(row.status),
            BookField::Progress => FieldValue::Progress(row.percent_read),
            BookField::Shelf(name) => FieldValue::Shelf(row.shelves.contains(name)),
            BookField::Spoilers => FieldValue::Spoilers(detail?.review_spoilers),
        })
    }

    fn put(&self, row: &mut BookRow, field: &BookField) {
        match (field, self) {
            (_, FieldValue::Rating(rating)) => row.rating = *rating,
            (_, FieldValue::Status(status)) => row.status = *status,
            (_, FieldValue::Progress(percent)) => row.percent_read = *percent,
            (BookField::Shelf(name), FieldValue::Shelf(on)) => {
                if !*on {
                    row.shelves.retain(|shelf| shelf != name);
                } else if !row.shelves.contains(name) {
                    row.shelves.push(name.clone());
                }
            }
            (_, FieldValue::Shelf(_) | FieldValue::Spoilers(_)) => {}
        }
    }

    fn put_in_detail(&self, detail: &mut BookDetail, field: &BookField) {
        if let FieldValue::Spoilers(on) = self {
            detail.review_spoilers = *on;
        } else {
            self.put(&mut detail.row, field);
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct FieldChangeRequest {
    pub target: BookTarget,
    place: Place,
    pub change: BookChange,
    pub reread: Option<String>,
    pub(super) store: OpenStore<ApiResult<()>>,
}

impl FieldChangeRequest {
    pub fn store_at_end(&self) -> StoreAtEnd {
        self.store.without_reply()
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum FieldChangeApplied {
    Stale,
    Confirmed,
    RolledBack,
    /// The front end sends it also after a switch of the library.
    Next(FieldChangeRequest),
}

#[derive(Debug, Clone)]
struct Unconfirmed {
    sent: FieldChangeRequest,
    waiting: Option<FieldChangeRequest>,
    shown: FieldValue,
    confirmed: Option<FieldValue>,
    title: String,
}

/// A switch of the library keeps the fields: only the toast of a late refusal tells the user that
/// the change is lost.
#[derive(Debug, Clone, Default)]
pub struct UnconfirmedFields {
    fields: HashMap<(LibraryId, BookId, BookField), Unconfirmed>,
    refused: usize,
}

impl UnconfirmedFields {
    pub fn is_pending(&self, target: &BookTarget, field: &BookField) -> bool {
        self.fields
            .contains_key(&(target.library.clone(), target.book, field.clone()))
    }

    /// A load that the library answered before it stored a change holds the old value.
    pub(crate) fn show_in_detail(&self, library: &LibraryId, detail: &mut BookDetail) {
        for (field, shown) in self.shown_of(library, detail.row.id) {
            shown.put_in_detail(detail, field);
        }
    }

    fn shown_of(
        &self,
        library: &LibraryId,
        book: BookId,
    ) -> impl Iterator<Item = (&BookField, &FieldValue)> {
        self.fields
            .iter()
            .filter(move |((of, id, _), _)| of == library && *id == book)
            .map(|((_, _, field), unconfirmed)| (field, &unconfirmed.shown))
    }

    pub(crate) fn show_in_rows(&self, library: Option<&LibraryId>, rows: &mut [BookRow]) {
        let Some(library) = library else {
            return;
        };
        if self.fields.is_empty() {
            return;
        }
        for row in ryn_api::book_rows_mut(rows) {
            for (field, shown) in self.shown_of(library, row.id) {
                shown.put(row, field);
            }
        }
    }
}

impl ViewState {
    /// `None`: no book is selected, or the change waits for the reply of the one before it.
    pub fn begin_field_change(
        &mut self,
        stores: &OpenStores,
        change: BookChange,
    ) -> Option<FieldChangeRequest> {
        let target = self.book_target()?;
        let field = change.field();
        let shown = change.value();
        let detail = self.book.detail.as_ref();
        let detail = detail.filter(|d| d.row.id == target.book);
        let reread = match &change {
            BookChange::Status(status) => self.reread_said(*status),
            _ => None,
        };
        let before = self
            .shown_row(target.book)
            .map(|row| (FieldValue::of(row, detail, &field), row.title.clone()));
        self.show_field(target.book, &field, &shown);
        let changes = Touched::fields(&target.library, [target.book], change.changed_fields());
        let key = (target.library.clone(), target.book, field);
        let (book, value) = (target.clone(), change.clone());
        let store = stores.begin_change_without_limit(changes, move |backend| {
            super::actions::store_field_change(backend, &book, &value)
        });
        let request = FieldChangeRequest {
            place: self.place_of(&target.library),
            target,
            change,
            reread,
            store,
        };
        match self.book.unconfirmed.fields.entry(key) {
            Entry::Occupied(mut entry) => {
                let unconfirmed = entry.get_mut();
                unconfirmed.shown = shown;
                if let Some(older) = unconfirmed.waiting.replace(request) {
                    older.store.drop_if_not_begun();
                }
                None
            }
            Entry::Vacant(entry) => {
                let (confirmed, title) = before.unzip();
                entry.insert(Unconfirmed {
                    sent: request.clone(),
                    waiting: None,
                    shown,
                    confirmed: confirmed.flatten(),
                    title: title.unwrap_or_default(),
                });
                Some(request)
            }
        }
    }

    pub fn reread_said(&self, status: Option<ReadingStatus>) -> Option<String> {
        let detail = self.book.detail.as_ref();
        let detail = detail.filter(|d| self.book.is_selected(d.row.id))?;
        super::reread_said(detail, detail.row.status, status)
    }

    pub fn apply_field_change(
        &mut self,
        request: &FieldChangeRequest,
        result: ApiResult<()>,
    ) -> FieldChangeApplied {
        let target = &request.target;
        let key = (target.library.clone(), target.book, request.change.field());
        let Entry::Occupied(mut entry) = self.book.unconfirmed.fields.entry(key) else {
            return FieldChangeApplied::Stale;
        };
        if entry.get().sent.store != request.store {
            return FieldChangeApplied::Stale;
        }
        if let Some(next) = entry.get_mut().waiting.take() {
            if result.is_ok() {
                entry.get_mut().confirmed = Some(request.change.value());
            }
            entry.get_mut().sent = next.clone();
            return FieldChangeApplied::Next(next);
        }
        let ((library, book, field), unconfirmed) = entry.remove_entry();
        let on_screen = self.library.current.as_ref() == Some(&library);
        let tried = Step::quiet("book-field", request.place.clone(), (book, &field)).into();
        match &result {
            Ok(()) => self.notices.saved(&tried),
            Err(error) => {
                self.book.unconfirmed.refused += 1;
                let change = &request.change;
                let words = change.refused_words(&unconfirmed.title, &error.message);
                self.notices.refused(&tried, &words);
            }
        }
        match result {
            _ if !on_screen => FieldChangeApplied::Stale,
            Ok(()) => FieldChangeApplied::Confirmed,
            Err(_) => {
                if let Some(confirmed) = &unconfirmed.confirmed {
                    self.show_field(book, &field, confirmed);
                }
                FieldChangeApplied::RolledBack
            }
        }
    }

    /// The changes of one field are in the order of the user.
    pub fn open_field_changes(&self) -> Vec<FieldChangeRequest> {
        let open = self.book.unconfirmed.fields.values();
        open.flat_map(|one| [Some(&one.sent), one.waiting.as_ref()])
            .flatten()
            .cloned()
            .collect()
    }

    /// How many changes the library refused since the start of the app.
    pub fn refused_field_changes(&self) -> usize {
        self.book.unconfirmed.refused
    }

    pub fn is_pending(&self, book: BookId, field: &BookField) -> bool {
        self.library.current.clone().is_some_and(|library| {
            self.book
                .unconfirmed
                .is_pending(&BookTarget { library, book }, field)
        })
    }

    fn shown_row(&self, book: BookId) -> Option<&BookRow> {
        self.book
            .detail
            .as_ref()
            .map(|detail| &detail.row)
            .filter(|row| row.id == book)
            .or_else(|| ryn_api::book_rows(&self.library.rows).find(|row| row.id == book))
    }

    fn show_field(&mut self, book: BookId, field: &BookField, value: &FieldValue) {
        if let Some(detail) = self.book.detail.as_mut().filter(|d| d.row.id == book) {
            value.put_in_detail(detail, field);
        }
        for row in ryn_api::book_rows_mut(&mut self.library.rows).filter(|row| row.id == book) {
            value.put(row, field);
        }
    }
}

#[cfg(test)]
#[path = "pending_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "pending_library_switch_tests.rs"]
mod library_switch_tests;
