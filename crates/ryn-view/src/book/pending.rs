use std::collections::HashMap;

use ryn_api::{ApiResult, BookDetail, BookId, BookRow, LibraryId, ReadingStatus};
use ryn_text::text;

use super::state::BookTarget;
use crate::state::ViewState;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum BookField {
    Rating,
    Status,
    Progress,
    Shelf(String),
    Spoilers,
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
    pub change: BookChange,
    pub seq: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FieldChangeApplied {
    Stale,
    Confirmed,
    RolledBack,
}

#[derive(Debug, Clone)]
struct Unconfirmed {
    latest: u64,
    shown: FieldValue,
    confirmed: Option<FieldValue>,
    confirmed_seq: u64,
    title: String,
}

/// A switch of the library keeps the fields: only the toast of a late refusal tells the user that
/// the change is lost.
#[derive(Debug, Clone, Default)]
pub struct UnconfirmedFields {
    asked: u64,
    fields: HashMap<(LibraryId, BookId, BookField), Unconfirmed>,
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
    pub fn begin_field_change(&mut self, change: BookChange) -> Option<FieldChangeRequest> {
        let target = self.book_target()?;
        let field = change.field();
        let shown = change.value();
        let detail = self.book.detail.as_ref();
        let detail = detail.filter(|d| d.row.id == target.book);
        let before = self
            .shown_row(target.book)
            .map(|row| (FieldValue::of(row, detail, &field), row.title.clone()));
        let pending = &mut self.book.unconfirmed;
        pending.asked += 1;
        let seq = pending.asked;
        let key = (target.library.clone(), target.book, field.clone());
        let unconfirmed = pending.fields.entry(key).or_insert_with(|| {
            let (confirmed, title) = before.unzip();
            Unconfirmed {
                latest: seq,
                shown: shown.clone(),
                confirmed: confirmed.flatten(),
                confirmed_seq: 0,
                title: title.unwrap_or_default(),
            }
        });
        unconfirmed.latest = seq;
        unconfirmed.shown = shown.clone();
        self.show_field(target.book, &field, &shown);
        Some(FieldChangeRequest {
            target,
            change,
            seq,
        })
    }

    pub fn apply_field_change(
        &mut self,
        request: &FieldChangeRequest,
        result: ApiResult<()>,
    ) -> FieldChangeApplied {
        let target = &request.target;
        let key = (target.library.clone(), target.book, request.change.field());
        let pending = &mut self.book.unconfirmed;
        let Some(unconfirmed) = pending.fields.get_mut(&key) else {
            return FieldChangeApplied::Stale;
        };
        if unconfirmed.latest != request.seq {
            if result.is_ok() && request.seq > unconfirmed.confirmed_seq {
                unconfirmed.confirmed = Some(request.change.value());
                unconfirmed.confirmed_seq = request.seq;
            }
            return FieldChangeApplied::Stale;
        }
        let Some(unconfirmed) = pending.fields.remove(&key) else {
            return FieldChangeApplied::Stale;
        };
        let (library, book, field) = key;
        let on_screen = self.library.current.as_ref() == Some(&library);
        if let Err(error) = &result {
            self.notices.error(
                request
                    .change
                    .refused_words(&unconfirmed.title, &error.message),
            );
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
