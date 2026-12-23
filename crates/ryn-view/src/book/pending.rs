//! The changes of one book that show before the library stores them: the rating, the
//! reading status, a shelf, and the reading progress (`docs/features.md`, "Optimistic
//! changes"). The view shows the new value at once and marks it as pending. The reply
//! confirms it, or the view shows the value from before again and the toast says why. A
//! number in the request makes the reply of an older change of the same field stale. Only
//! the view holds the pending values: the cache of the library stays as the log builds it.

use std::collections::HashMap;

use ryn_api::{ApiResult, BookId, BookRow, LibraryId, ReadingStatus};
use ryn_text::text;

use super::state::BookTarget;
use crate::state::ViewState;

/// A field of a book that a change shows before its reply.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum BookField {
    Rating,
    Status,
    Progress,
    /// The shelf with this name holds the book or not.
    Shelf(String),
}

/// A change of one field of a book, as the backend stores it.
#[derive(Debug, Clone, PartialEq)]
pub enum BookChange {
    /// The rating in quarter stars, 1 to 20, or no rating.
    Rating(Option<u8>),
    Status(Option<ReadingStatus>),
    /// The reading progress, 0 to 100.
    Progress(f32),
    /// The shelf `name` holds the book (`on`) or not.
    Shelf {
        name: String,
        on: bool,
    },
}

impl BookChange {
    /// The field that the change sets.
    pub fn field(&self) -> BookField {
        match self {
            BookChange::Rating(_) => BookField::Rating,
            BookChange::Status(_) => BookField::Status,
            BookChange::Progress(_) => BookField::Progress,
            BookChange::Shelf { name, .. } => BookField::Shelf(name.clone()),
        }
    }

    /// The value that the change gives its field.
    fn value(&self) -> FieldValue {
        match self {
            BookChange::Rating(rating) => FieldValue::Rating(*rating),
            BookChange::Status(status) => FieldValue::Status(*status),
            BookChange::Progress(percent) => FieldValue::Progress(Some(*percent)),
            BookChange::Shelf { on, .. } => FieldValue::Shelf(*on),
        }
    }

    /// The words of the toast after the library refused the change of `title`.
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
        }
    }
}

/// The value of one field of a book.
#[derive(Debug, Clone, PartialEq)]
enum FieldValue {
    Rating(Option<u8>),
    Status(Option<ReadingStatus>),
    Progress(Option<f32>),
    /// True if the shelf of the field holds the book.
    Shelf(bool),
}

impl FieldValue {
    /// The value of `field` in `row`.
    fn of(row: &BookRow, field: &BookField) -> Self {
        match field {
            BookField::Rating => FieldValue::Rating(row.rating),
            BookField::Status => FieldValue::Status(row.status),
            BookField::Progress => FieldValue::Progress(row.percent_read),
            BookField::Shelf(name) => FieldValue::Shelf(row.shelves.contains(name)),
        }
    }

    /// Gives `field` of `row` this value.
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
            (_, FieldValue::Shelf(_)) => {}
        }
    }
}

/// What [`super::actions::send_field_change`] needs. `seq` numbers the request: the reply
/// to an older request of the same field is stale.
#[derive(Debug, Clone, PartialEq)]
pub struct FieldChangeRequest {
    pub target: BookTarget,
    pub change: BookChange,
    pub seq: u64,
}

/// What the front end does after [`ViewState::apply_field_change`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FieldChangeApplied {
    /// A later change of the field began after the request, or the window shows another
    /// library: no book on screen changes. The toast says why if the other library refused
    /// the latest change of the field.
    Stale,
    /// The library stored the change: the front end runs the steps of a stored change.
    Confirmed,
    /// The library refused the change: the screen shows the value from before again, and
    /// the toast says why.
    RolledBack,
}

/// One field of a book whose change waits for its reply.
#[derive(Debug, Clone)]
struct Unconfirmed {
    /// The number of the latest request of the field.
    latest: u64,
    /// The value that the latest request shows.
    shown: FieldValue,
    /// The last value that the library confirmed: the value before the first change, then
    /// the value of each stored request. `None` if the view had no value of the field (no
    /// detail and no row of the book).
    confirmed: Option<FieldValue>,
    /// The number of the request of `confirmed`, 0 for the value before the first change.
    confirmed_seq: u64,
    /// The title of the book, for the toast of a refusal.
    title: String,
}

/// The fields of books whose changes wait for their replies. A switch of the library keeps
/// them: the reply of the library before can be a refusal, and only its toast tells the user
/// that the change is lost. Book IDs belong to one library, so each field has its library.
#[derive(Debug, Clone, Default)]
pub struct UnconfirmedFields {
    /// The number of the last request.
    asked: u64,
    fields: HashMap<(LibraryId, BookId, BookField), Unconfirmed>,
}

impl UnconfirmedFields {
    /// True if a change of `field` of the book of `target` waits for its reply.
    pub fn is_pending(&self, target: &BookTarget, field: &BookField) -> bool {
        self.fields
            .contains_key(&(target.library.clone(), target.book, field.clone()))
    }

    /// Shows the pending values of the books of `library` in `row`: a load that the
    /// library answered before it stored a change holds the value from before.
    pub(crate) fn show_in(&self, library: &LibraryId, row: &mut BookRow) {
        for ((of, book, field), unconfirmed) in &self.fields {
            if of == library && *book == row.id {
                unconfirmed.shown.put(row, field);
            }
        }
    }

    /// [`Self::show_in`] for each book of `rows`, also the books of a series group.
    pub(crate) fn show_in_rows(&self, library: Option<&LibraryId>, rows: &mut [BookRow]) {
        let Some(library) = library else {
            return;
        };
        if self.fields.is_empty() {
            return;
        }
        for row in ryn_api::book_rows_mut(rows) {
            self.show_in(library, row);
        }
    }
}

// These methods span the book component and the library component.
impl ViewState {
    /// Begins `change` of the selected book: the detail and the row of the book show the
    /// new value at once, and the field is pending until the reply. `None` without a
    /// selected book or a library.
    pub fn begin_field_change(&mut self, change: BookChange) -> Option<FieldChangeRequest> {
        let target = self.book_target()?;
        let field = change.field();
        let shown = change.value();
        let before = self
            .shown_row(target.book)
            .map(|row| (FieldValue::of(row, &field), row.title.clone()));
        let pending = &mut self.book.unconfirmed;
        pending.asked += 1;
        let seq = pending.asked;
        let key = (target.library.clone(), target.book, field.clone());
        let unconfirmed = pending.fields.entry(key).or_insert_with(|| {
            let (confirmed, title) = before.unzip();
            Unconfirmed {
                latest: seq,
                shown: shown.clone(),
                confirmed,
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

    /// Takes the reply of [`super::actions::send_field_change`]. The reply of the latest
    /// request of its field confirms the change, or shows the confirmed value again and
    /// gives the toast of the refusal. An older reply changes nothing on screen: a stored
    /// change only becomes the value that a later refusal shows again. If the window shows
    /// another library, no book on screen changes, and a refusal gives its toast still.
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

    /// True if a change of `field` of `book` of the current library waits for its reply.
    pub fn is_pending(&self, book: BookId, field: &BookField) -> bool {
        self.library.current.clone().is_some_and(|library| {
            self.book
                .unconfirmed
                .is_pending(&BookTarget { library, book }, field)
        })
    }

    /// The row of `book` that the screen shows: the row of its detail, else its row in the
    /// list.
    fn shown_row(&self, book: BookId) -> Option<&BookRow> {
        self.book
            .detail
            .as_ref()
            .map(|detail| &detail.row)
            .filter(|row| row.id == book)
            .or_else(|| ryn_api::book_rows(&self.library.rows).find(|row| row.id == book))
    }

    /// Gives `field` of `book` the value `value` in the detail and in the rows of the list.
    fn show_field(&mut self, book: BookId, field: &BookField, value: &FieldValue) {
        if let Some(detail) = self.book.detail.as_mut().filter(|d| d.row.id == book) {
            value.put(&mut detail.row, field);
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
