//! The reading services, for example Goodreads: the state of a service, its developer key,
//! the first step of connecting an account, and the report of a sync with the service.

use std::fmt;

use serde::{Deserialize, Serialize};

use crate::{BookId, Timestamp};

/// A reading service, for example Goodreads.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ServiceInfo {
    pub id: String,
    pub name: String,
    pub connected: bool,
    /// The time of the last sync with the service, of any library ("last synced
    /// yesterday").
    #[serde(default)]
    pub last_synced: Option<Timestamp>,
    /// Where the developer key of the service comes from (`docs/library/sync-services.md`).
    #[serde(default)]
    pub developer_key: DeveloperKeyState,
}

/// Where the developer key of a reading service comes from. Goodreads signs each request
/// with a developer key, and gives no new keys: the user enters a key that they have, or
/// the owner of the computer puts one in `config.json` (`docs/library/sync-services.md`).
/// It tells the front ends where the key in use comes from. No call gives a key or a
/// secret back.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum DeveloperKeyState {
    /// The service needs no developer key.
    #[default]
    NotNeeded,
    /// The service needs a key and has none: an account cannot connect.
    Missing,
    /// The key of `config.json`.
    Configured,
    /// The key that the user saved in the app. It wins over the key of `config.json`.
    Saved,
}

impl DeveloperKeyState {
    /// The service needs a key of the user before an account connects.
    pub fn is_missing(self) -> bool {
        self == DeveloperKeyState::Missing
    }

    /// The service takes a developer key, so the app offers the field of the key.
    pub fn takes_a_key(self) -> bool {
        self != DeveloperKeyState::NotNeeded
    }
}

/// A developer key and its secret that the user enters for a reading service. The app sends
/// it to the computer that holds the libraries, which checks it with the service and keeps
/// it in its secret store. No call gives it back. The debug form hides both values.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ServiceKey {
    pub key: String,
    pub secret: String,
}

impl fmt::Debug for ServiceKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // Not UI text: the debug form of a value.
        f.write_str("ServiceKey { .. }")
    }
}

/// The first step of connecting a reading service account.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AuthStart {
    /// The page that the user opens to grant access.
    pub url: String,
}

/// The report of a sync with a reading service.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct ServiceSyncReport {
    /// The books of which the sync sent a change.
    pub pushed: Vec<BookId>,
    /// The books of which the sync took a change.
    pub pulled: Vec<BookId>,
    pub errors: Vec<String>,
    /// What the sync sent and took, by book: each change holds only the fields that went.
    #[serde(default)]
    pub done: Vec<ServiceChange>,
    /// The ticked changes that the sync left out, by book, each with the reason. A change
    /// that the user did not tick is not here: the review knows it.
    #[serde(default)]
    pub left_out: Vec<ServiceChangeLeftOut>,
    /// The books with a change that the user did not tick.
    #[serde(default)]
    pub unticked: u32,
    /// The books that the sync could not send or plan, with the title and the reason. Each
    /// one is also in `errors`.
    #[serde(default)]
    pub failed: Vec<ServiceLeftOut>,
}

impl ServiceSyncReport {
    /// The number of books with a ticked change that changed after the review.
    pub fn changed_after_review(&self) -> usize {
        let mut books: Vec<BookId> = self
            .left_out
            .iter()
            .filter(|l| l.reason == ServiceLeftReason::Changed)
            .map(|l| l.change.book)
            .collect();
        books.sort();
        books.dedup();
        books.len()
    }
}

/// Ticked changes of one book that the sync left out, and the reason.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ServiceChangeLeftOut {
    /// The book with only the changes that the sync left out.
    pub change: ServiceChange,
    pub reason: ServiceLeftReason,
}

/// Why the sync left out a ticked change.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ServiceLeftReason {
    /// The change, or a change of its link, differs from the review: the book changed in
    /// the library or on the service after the review.
    Changed,
    /// The book changed in the library while the sync ran: the sync took nothing of it.
    WhileSyncing,
    /// The service refused the change: the message of the error.
    Failed(String),
}

/// The reading data of a book that a reading service keeps, as the review of a sync shows
/// it (`docs/library/sync-services.md`, "The review"). `read_at` is a date: midnight UTC. The
/// progress is no part of it: the sync never sends progress (`docs/library/sync-services.md`,
/// "Progress").
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct ServiceBookState {
    /// The exclusive shelf.
    pub status: Option<crate::ReadingStatus>,
    /// The other shelves, sorted and without duplicates.
    pub shelves: Vec<String>,
    /// The rating in quarter stars, 1 to 20 ([`crate::rating`]).
    pub rating: Option<u8>,
    pub review: Option<String>,
    pub review_spoilers: bool,
    pub read_at: Option<Timestamp>,
}

/// One field of the reading data of a book on a reading service: one change of the review
/// of a sync has one field. Each shelf other than the exclusive shelf is a field of its own.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ServiceField {
    Status,
    Shelf(String),
    Rating,
    Review,
    Spoilers,
    DateRead,
}

impl ServiceBookState {
    /// The fields whose values differ between `self` and `other`, in the order of the
    /// review: the status, each shelf by its name, the rating, the review, the spoiler flag,
    /// and the date read.
    pub fn fields_that_differ(&self, other: &ServiceBookState) -> Vec<ServiceField> {
        let mut out = Vec::new();
        if self.status != other.status {
            out.push(ServiceField::Status);
        }
        let mut shelves: Vec<&String> = self.shelves.iter().chain(&other.shelves).collect();
        shelves.sort();
        shelves.dedup();
        for shelf in shelves {
            let field = ServiceField::Shelf(shelf.clone());
            if !self.same(other, &field) {
                out.push(field);
            }
        }
        for field in [
            ServiceField::Rating,
            ServiceField::Review,
            ServiceField::Spoilers,
            ServiceField::DateRead,
        ] {
            if !self.same(other, &field) {
                out.push(field);
            }
        }
        out
    }

    /// True if `field` has the same value in `self` and in `other`.
    pub fn same(&self, other: &ServiceBookState, field: &ServiceField) -> bool {
        match field {
            ServiceField::Status => self.status == other.status,
            ServiceField::Shelf(name) => self.has_shelf(name) == other.has_shelf(name),
            ServiceField::Rating => self.rating == other.rating,
            ServiceField::Review => same_review(self.review.as_deref(), other.review.as_deref()),
            ServiceField::Spoilers => self.review_spoilers == other.review_spoilers,
            ServiceField::DateRead => self.read_at == other.read_at,
        }
    }

    /// True if `field` of `on_service`, a state as a reading service gives it, is the value
    /// of `field` in `self`. It is [`ServiceBookState::same`], but a review on the service
    /// may be the start of the review of `self` ([`same_review_on_service`]).
    pub fn same_on_service(&self, on_service: &ServiceBookState, field: &ServiceField) -> bool {
        match field {
            ServiceField::Review => {
                same_review_on_service(self.review.as_deref(), on_service.review.as_deref())
            }
            _ => self.same(on_service, field),
        }
    }

    /// The fields whose values differ between `self` and `on_service`, a state as a reading
    /// service gives it ([`ServiceBookState::same_on_service`]), in the order of
    /// [`ServiceBookState::fields_that_differ`].
    pub fn fields_that_differ_on_service(
        &self,
        on_service: &ServiceBookState,
    ) -> Vec<ServiceField> {
        let mut out = self.fields_that_differ(on_service);
        if !out.contains(&ServiceField::Review)
            || self.same_on_service(on_service, &ServiceField::Review)
        {
            out.retain(|f| *f != ServiceField::Review);
        }
        out
    }

    /// Takes the value of `field` from `from`. The shelves stay sorted.
    pub fn take(&mut self, field: &ServiceField, from: &ServiceBookState) {
        match field {
            ServiceField::Status => self.status = from.status,
            ServiceField::Shelf(name) => {
                self.shelves.retain(|s| s != name);
                if from.has_shelf(name) {
                    self.shelves.push(name.clone());
                    self.shelves.sort();
                }
            }
            ServiceField::Rating => self.rating = from.rating,
            ServiceField::Review => self.review = from.review.clone(),
            ServiceField::Spoilers => self.review_spoilers = from.review_spoilers,
            ServiceField::DateRead => self.read_at = from.read_at,
        }
    }

    pub fn has_shelf(&self, name: &str) -> bool {
        self.shelves.iter().any(|s| s == name)
    }
}

/// One part of a review as the sync compares it ([`same_review`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ReviewPart<'a> {
    /// A run of characters that are not white space.
    Word(&'a str),
    /// A run of white space between two words without a line break: plain spaces, tabs,
    /// no-break spaces, wide spaces. Its length and its characters do not count.
    Space,
    /// A run of white space between two words with a line break in it. The number of line
    /// breaks does not count.
    LineBreak,
}

/// True if `c` ends a line: a line feed, a carriage return, a vertical tab, a form feed,
/// U+0085, or U+2028 and U+2029.
fn is_line_break(c: char) -> bool {
    matches!(
        c,
        '\n' | '\r' | '\u{0B}' | '\u{0C}' | '\u{85}' | '\u{2028}' | '\u{2029}'
    )
}

/// The parts of a review: its words, and the white space between them. The white space at
/// the start and at the end is no part.
fn review_parts(text: &str) -> Vec<ReviewPart<'_>> {
    let mut parts = Vec::new();
    let mut rest = text.trim();
    while let Some(c) = rest.chars().next() {
        let white = c.is_whitespace();
        let end = rest
            .find(|c: char| c.is_whitespace() != white)
            .unwrap_or(rest.len());
        let run = &rest[..end];
        parts.push(if !white {
            ReviewPart::Word(run)
        } else if run.contains(is_line_break) {
            ReviewPart::LineBreak
        } else {
            ReviewPart::Space
        });
        rest = &rest[end..];
    }
    parts
}

/// True if two reviews are the same review: the same words in the same order, with a line
/// break between the same two words. So "a\nb" is not "a b", and a reader who joins or
/// splits a paragraph sends the change. A line break is a line feed, a carriage return, a
/// vertical tab, a form feed, U+0085, U+2028, or U+2029. The number of line breaks does not
/// count: Goodreads gives a blank line back as `<br /><br />`, and the parse makes it one
/// line break.
///
/// Each other difference of white space between two words does not count: the number of
/// plain spaces, a tab, a no-break space, a wide space. Goodreads makes each run of plain
/// spaces one space when it saves a review, so a double space cannot go to Goodreads. The
/// other kinds of white space look like a space. The white space at the start and at the
/// end does not count, and a review without a word is no review.
pub fn same_review(a: Option<&str>, b: Option<&str>) -> bool {
    review_parts(a.unwrap_or_default()) == review_parts(b.unwrap_or_default())
}

/// True if `on_service`, a review as a reading service gives it, is the review `full`.
/// Goodreads gives only the start of a long review (`docs/library/sync-services.md`, "Facts
/// of the Goodreads API"), so the reviews compare up to the end of the shorter one: a
/// review on the service that is the start of `full` is `full`, also if it ends inside a
/// word. A review on the service that is longer than `full` is another review: it comes
/// into the library. A review without a word is the start of no review. So the sync cannot
/// see a change on Goodreads after the first 300 characters of a review.
pub fn same_review_on_service(full: Option<&str>, on_service: Option<&str>) -> bool {
    let (full, on_service) = (
        review_parts(full.unwrap_or_default()),
        review_parts(on_service.unwrap_or_default()),
    );
    if on_service.len() > full.len() || (on_service.is_empty() != full.is_empty()) {
        return false;
    }
    let last = on_service.len().saturating_sub(1);
    on_service.iter().zip(&full).enumerate().all(|(i, (s, f))| {
        s == f
            || (i == last
                && matches!((s, f), (ReviewPart::Word(s), ReviewPart::Word(f)) if f.starts_with(s)))
    })
}

/// A direction of a sync with a reading service.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ServiceDirection {
    /// From the library to the service.
    ToService,
    /// From the service to the library.
    FromService,
}

/// One direction of the change of a book: the state before (`None`: the book is on no
/// shelf of the service) and the state after.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ServiceStateChange {
    pub before: Option<ServiceBookState>,
    pub after: ServiceBookState,
}

impl ServiceStateChange {
    /// The fields that the change changes.
    pub fn fields(&self) -> Vec<ServiceField> {
        self.before_or_empty().fields_that_differ(&self.after)
    }

    /// True if `field` changes in the same way in `self` and in `other`: the same value
    /// before, the same value after, and the book on the service in both or in neither.
    pub fn same_field(&self, other: &ServiceStateChange, field: &ServiceField) -> bool {
        self.before.is_none() == other.before.is_none()
            && self.before_or_empty().same(&other.before_or_empty(), field)
            && self.after.same(&other.after, field)
    }

    /// The change with only `fields`: the state before, with the value of each of `fields`
    /// from the state after. `None` if none of `fields` changes.
    pub fn only(&self, fields: &[ServiceField]) -> Option<ServiceStateChange> {
        let mut after = self.before_or_empty();
        let mut any = false;
        for field in fields {
            if !after.same(&self.after, field) {
                after.take(field, &self.after);
                any = true;
            }
        }
        any.then(|| ServiceStateChange {
            before: self.before.clone(),
            after,
        })
    }

    fn before_or_empty(&self) -> ServiceBookState {
        self.before.clone().unwrap_or_default()
    }
}

/// Changes of one direction of a book that tick together: the service changes one field
/// with another (`docs/library/sync-services.md`, "Changes that tick together").
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ServiceLink {
    pub direction: ServiceDirection,
    pub fields: Vec<ServiceField>,
}

/// The change of one book in the review of a sync with a reading service. The sync sends
/// a ticked change only if the change is still the same when it plans the book again.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ServiceChange {
    pub book: BookId,
    pub title: String,
    /// The id of the book on the service.
    pub remote_id: String,
    /// What the sync sends to the service. `before` is the state on the service.
    pub to_service: Option<ServiceStateChange>,
    /// What the sync takes from the service. `before` is the state in the library.
    pub from_service: Option<ServiceStateChange>,
    /// The time of the last change of the book on the service.
    pub remote_updated: Option<Timestamp>,
    /// The changes that tick together. A change in no link ticks alone.
    #[serde(default)]
    pub links: Vec<ServiceLink>,
    /// The changes that start without a tick (`docs/library/sync-services.md`, "Both
    /// directions"): each field that differs stands in both directions, and the sync picks
    /// one of them. The change of the other direction starts without a tick. Each change of
    /// a book that left the service starts without a tick.
    #[serde(default)]
    pub unpicked: Vec<(ServiceDirection, ServiceField)>,
    /// The book was on the service at the last sync, and it is on no shelf there now: the
    /// review offers to add it back, or to clear it in the library.
    #[serde(default)]
    pub removed: bool,
}

impl ServiceChange {
    /// True if the change of `field` in `direction` starts with a tick: the sync picked
    /// that direction for it ([`ServiceChange::unpicked`]).
    pub fn is_picked(&self, direction: ServiceDirection, field: &ServiceField) -> bool {
        !self
            .unpicked
            .iter()
            .any(|(d, f)| *d == direction && f == field)
    }

    /// The change with only the changes that start with a tick, in both directions. `None`
    /// if nothing starts with a tick.
    pub fn picked(&self) -> Option<ServiceChange> {
        let picked = |direction: ServiceDirection| -> Vec<ServiceField> {
            self.fields(direction)
                .into_iter()
                .filter(|f| self.is_picked(direction, f))
                .collect()
        };
        self.only(
            &picked(ServiceDirection::ToService),
            &picked(ServiceDirection::FromService),
        )
    }

    pub fn direction(&self, direction: ServiceDirection) -> Option<&ServiceStateChange> {
        match direction {
            ServiceDirection::ToService => self.to_service.as_ref(),
            ServiceDirection::FromService => self.from_service.as_ref(),
        }
    }

    /// The fields of `direction` that the change changes.
    pub fn fields(&self, direction: ServiceDirection) -> Vec<ServiceField> {
        self.direction(direction)
            .map(ServiceStateChange::fields)
            .unwrap_or_default()
    }

    /// The fields that tick with `field` of `direction`: the fields of its link, or `field`
    /// alone.
    pub fn linked(&self, direction: ServiceDirection, field: &ServiceField) -> Vec<ServiceField> {
        self.links
            .iter()
            .find(|l| l.direction == direction && l.fields.contains(field))
            .map_or_else(|| vec![field.clone()], |l| l.fields.clone())
    }

    /// The change with only `to` of the direction to the service and `from` of the
    /// direction from it, and the links between them. `None` if nothing is left.
    pub fn only(&self, to: &[ServiceField], from: &[ServiceField]) -> Option<ServiceChange> {
        let to_service = self.to_service.as_ref().and_then(|d| d.only(to));
        let from_service = self.from_service.as_ref().and_then(|d| d.only(from));
        if to_service.is_none() && from_service.is_none() {
            return None;
        }
        let links = self
            .links
            .iter()
            .filter(|l| {
                let kept = match l.direction {
                    ServiceDirection::ToService => to,
                    ServiceDirection::FromService => from,
                };
                l.fields.iter().all(|f| kept.contains(f))
            })
            .cloned()
            .collect();
        Some(ServiceChange {
            to_service,
            from_service,
            links,
            ..self.clone()
        })
    }
}

/// A book that the review of a sync leaves out, and the reason.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ServiceLeftOut {
    pub book: BookId,
    pub title: String,
    pub reason: String,
}

/// The review of a sync with a reading service: the changes of the books, the books that
/// the sync leaves out, and the books whose progress differs from the last progress sent.
/// A preview sends nothing to the service and writes nothing.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct ServiceSyncPreview {
    pub changes: Vec<ServiceChange>,
    pub left_out: Vec<ServiceLeftOut>,
    /// The books on currently-reading whose progress differs from the last progress sent
    /// to the service. The sync does not send it (`docs/library/sync-services.md`, "Progress").
    #[serde(default)]
    pub progress: Vec<ServiceProgressNote>,
}

impl ServiceSyncPreview {
    /// Each change with only the changes that start with a tick ([`ServiceChange::picked`]).
    pub fn picked(&self) -> Vec<ServiceChange> {
        self.changes
            .iter()
            .filter_map(ServiceChange::picked)
            .collect()
    }
}

/// A book whose progress in the library differs from the last progress sent to a reading
/// service.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ServiceProgressNote {
    pub book: BookId,
    pub title: String,
    /// The progress in the library, in percent.
    pub percent: u8,
    pub last_sent: Option<ServiceProgressSent>,
}

/// The last progress that the app sent to a reading service for a book, and when.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ServiceProgressSent {
    pub percent: u8,
    pub at: Timestamp,
}

/// A progress in percent as a reading service takes it: a whole number from 0 to 100.
pub fn progress_percent(percent_read: f32) -> u8 {
    if percent_read.is_nan() {
        return 0;
    }
    percent_read.round().clamp(0.0, 100.0) as u8
}

/// The progress of a book on a connected reading service, for "Send progress to
/// Goodreads" (`docs/library/sync-services.md`, "Progress").
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ServiceProgress {
    /// The id of the service, for example "goodreads".
    pub service: String,
    /// The book was on currently-reading on the service at the last sync. Only then can
    /// the app send its progress.
    pub currently_reading: bool,
    pub last_sent: Option<ServiceProgressSent>,
}

#[cfg(test)]
#[path = "services_tests.rs"]
mod tests;

/// How "Import from Goodreads" found the book of the library of a row of the export
/// (`docs/library/sync-services.md`, "The library export").
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ImportFoundBy {
    /// The book has the Goodreads ID of the row.
    GoodreadsId,
    /// The book has the ISBN of the row: the match "Same edition".
    Isbn,
    /// The book has the title and an author of the row: the match "Same book, other
    /// edition".
    TitleAndAuthor,
}

/// Why "Import from Goodreads" takes nothing of a row of the export.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ImportLeftReason {
    /// No book of the library matches the row.
    NotInLibrary,
    /// The row matches more than one book of the library: the number of them.
    SeveralBooks(u32),
    /// Another row of the export (another edition) found the same book of the library
    /// first.
    AnotherEdition,
}

/// A row of the export that the import takes nothing of: its title and first author as
/// Goodreads names them, and the reason.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ImportNotImported {
    pub title: String,
    pub author: String,
    pub reason: ImportLeftReason,
}

/// The most bytes of a library export of Goodreads that the app reads: 64 MiB. An export
/// of 10,000 books with long reviews is some MB (`docs/security.md`). The app reads no more
/// of the file, and the backend takes no longer text.
pub const MAX_GOODREADS_EXPORT_BYTES: usize = 64 << 20;

/// The review of "Import from Goodreads" (`ImportGoodreadsReview.dc.html`). Each change has
/// only the direction from the service: the value of the export. A change that starts
/// without a tick is in `unpicked`. The preview writes nothing.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct GoodreadsImportPreview {
    pub changes: Vec<ServiceChange>,
    /// How the import found the book of each change.
    pub found_by: Vec<(BookId, ImportFoundBy)>,
    pub not_imported: Vec<ImportNotImported>,
    /// The rows that found a book of the library that already has their values.
    pub same: u32,
}
