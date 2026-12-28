use std::fmt;

use serde::{Deserialize, Serialize};
use unicode_normalization::UnicodeNormalization;

use crate::{BookId, Timestamp};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ServiceInfo {
    pub id: String,
    pub name: String,
    pub connected: bool,
    /// This computer cannot decrypt the stored account or developer key: a new one replaces it.
    #[serde(default)]
    pub unreadable: bool,
    #[serde(default)]
    pub last_synced: Option<Timestamp>,
    #[serde(default)]
    pub developer_key: DeveloperKeyState,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum DeveloperKeyState {
    #[default]
    NotNeeded,
    Missing,
    Configured,
    Saved,
}

impl DeveloperKeyState {
    pub fn is_missing(self) -> bool {
        self == DeveloperKeyState::Missing
    }

    pub fn takes_a_key(self) -> bool {
        self != DeveloperKeyState::NotNeeded
    }
}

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

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AuthStart {
    pub url: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct ServiceSyncReport {
    pub pushed: Vec<BookId>,
    pub pulled: Vec<BookId>,
    pub errors: Vec<String>,
    #[serde(default)]
    pub done: Vec<ServiceChange>,
    #[serde(default)]
    pub left_out: Vec<ServiceChangeLeftOut>,
    #[serde(default)]
    pub unticked: u32,
    #[serde(default)]
    pub failed: Vec<ServiceLeftOut>,
}

impl ServiceSyncReport {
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

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ServiceChangeLeftOut {
    pub change: ServiceChange,
    pub reason: ServiceLeftReason,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ServiceLeftReason {
    Changed,
    WhileSyncing,
    Failed(String),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ServiceEdition {
    pub id: String,
    pub title: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub isbn: Option<String>,
}

/// `read_at` is a date: midnight UTC.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct ServiceBookState {
    /// Only in a [`ServiceChange`] that switches the edition.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub edition: Option<ServiceEdition>,
    pub status: Option<crate::ReadingStatus>,
    /// Sorted and without duplicates.
    pub shelves: Vec<String>,
    /// In quarter stars ([`crate::rating`]).
    pub rating: Option<u8>,
    pub review: Option<String>,
    pub review_spoilers: bool,
    pub read_at: Option<Timestamp>,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ServiceField {
    Edition,
    Status,
    Shelf(String),
    Rating,
    Review,
    Spoilers,
    DateRead,
}

impl ServiceBookState {
    pub fn fields_that_differ(&self, other: &ServiceBookState) -> Vec<ServiceField> {
        let mut out = Vec::new();
        if !self.same(other, &ServiceField::Edition) {
            out.push(ServiceField::Edition);
        }
        if self.status != other.status {
            out.push(ServiceField::Status);
        }
        let mut shelves: Vec<&String> = self.shelves.iter().chain(&other.shelves).collect();
        shelves.sort();
        shelves.dedup();
        for shelf in shelves {
            let field = ServiceField::Shelf(shelf.clone());
            let named =
                |f: &ServiceField| matches!(f, ServiceField::Shelf(s) if same_shelf(s, shelf));
            if !self.same(other, &field) && !out.iter().any(named) {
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

    pub fn same(&self, other: &ServiceBookState, field: &ServiceField) -> bool {
        let edition = |state: &ServiceBookState| state.edition.as_ref().map(|e| e.id.clone());
        match field {
            ServiceField::Edition => edition(self) == edition(other),
            ServiceField::Status => self.status == other.status,
            ServiceField::Shelf(name) => self.has_shelf(name) == other.has_shelf(name),
            ServiceField::Rating => self.rating == other.rating,
            ServiceField::Review => same_review(self.review.as_deref(), other.review.as_deref()),
            ServiceField::Spoilers => self.review_spoilers == other.review_spoilers,
            ServiceField::DateRead => self.read_at == other.read_at,
        }
    }

    pub fn same_on_service(
        &self,
        on_service: &ServiceBookState,
        field: &ServiceField,
        review_cut: bool,
    ) -> bool {
        match field {
            ServiceField::Review if review_cut => {
                same_review_on_service(self.review.as_deref(), on_service.review.as_deref())
            }
            _ => self.same(on_service, field),
        }
    }

    pub fn fields_that_differ_on_service(
        &self,
        on_service: &ServiceBookState,
        review_cut: bool,
    ) -> Vec<ServiceField> {
        let mut out = self.fields_that_differ(on_service);
        if !out.contains(&ServiceField::Review)
            || self.same_on_service(on_service, &ServiceField::Review, review_cut)
        {
            out.retain(|f| *f != ServiceField::Review);
        }
        out
    }

    pub fn take(&mut self, field: &ServiceField, from: &ServiceBookState) {
        match field {
            ServiceField::Edition => self.edition = from.edition.clone(),
            ServiceField::Status => self.status = from.status,
            ServiceField::Shelf(name) => {
                self.shelves.retain(|s| !same_shelf(s, name));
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
        self.shelves.iter().any(|s| same_shelf(s, name))
    }
}

/// The library keeps a shelf name in NFC, and a service keeps the form that the user gave it.
pub fn same_shelf(a: &str, b: &str) -> bool {
    a == b || (!(a.is_ascii() && b.is_ascii()) && a.nfc().eq(b.nfc()))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ReviewPart<'a> {
    Word(&'a str),
    Space,
    LineBreak,
}

fn is_line_break(c: char) -> bool {
    matches!(
        c,
        '\n' | '\r' | '\u{0B}' | '\u{0C}' | '\u{85}' | '\u{2028}' | '\u{2029}'
    )
}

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

/// Goodreads gives a blank line back as `<br /><br />`, which the parse makes one line break, and
/// it saves each run of plain spaces as one space. So the number of line breaks and the other white
/// space do not count, but a line break is not a space.
pub fn same_review(a: Option<&str>, b: Option<&str>) -> bool {
    review_parts(a.unwrap_or_default()) == review_parts(b.unwrap_or_default())
}

/// Goodreads gives only the first 300 characters of a review, so a review on the service that is
/// the start of `full` is `full`, also if it ends inside a word.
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

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ServiceDirection {
    ToService,
    FromService,
}

/// `before` is `None` if the book is on no shelf of the service.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ServiceStateChange {
    pub before: Option<ServiceBookState>,
    pub after: ServiceBookState,
}

impl ServiceStateChange {
    pub fn fields(&self) -> Vec<ServiceField> {
        self.before_or_empty().fields_that_differ(&self.after)
    }

    pub fn same_field(&self, other: &ServiceStateChange, field: &ServiceField) -> bool {
        self.before.is_none() == other.before.is_none()
            && self.before_or_empty().same(&other.before_or_empty(), field)
            && self.after.same(&other.after, field)
    }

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

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ServiceLink {
    pub direction: ServiceDirection,
    pub fields: Vec<ServiceField>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ServiceChange {
    pub book: BookId,
    pub title: String,
    pub remote_id: String,
    pub to_service: Option<ServiceStateChange>,
    pub from_service: Option<ServiceStateChange>,
    pub remote_updated: Option<Timestamp>,
    #[serde(default)]
    pub links: Vec<ServiceLink>,
    #[serde(default)]
    pub unpicked: Vec<(ServiceDirection, ServiceField)>,
    #[serde(default)]
    pub removed: bool,
    /// The service has a longer review than the library, and `to_service` replaces it.
    #[serde(default)]
    pub cuts_review: bool,
    #[serde(default)]
    pub leaves_reads: bool,
}

impl ServiceChange {
    pub fn is_picked(&self, direction: ServiceDirection, field: &ServiceField) -> bool {
        !self
            .unpicked
            .iter()
            .any(|(d, f)| *d == direction && f == field)
    }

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

    pub fn fields(&self, direction: ServiceDirection) -> Vec<ServiceField> {
        self.direction(direction)
            .map(ServiceStateChange::fields)
            .unwrap_or_default()
    }

    pub fn linked(&self, direction: ServiceDirection, field: &ServiceField) -> Vec<ServiceField> {
        self.links
            .iter()
            .find(|l| l.direction == direction && l.fields.contains(field))
            .map_or_else(|| vec![field.clone()], |l| l.fields.clone())
    }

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

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ServiceLeftOut {
    pub book: BookId,
    pub title: String,
    pub reason: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct ServiceSyncPreview {
    pub changes: Vec<ServiceChange>,
    pub left_out: Vec<ServiceLeftOut>,
    #[serde(default)]
    pub progress: Vec<ServiceProgressNote>,
    /// The books with reading data that the service has no match for.
    #[serde(default)]
    pub unmatched: u32,
}

impl ServiceSyncPreview {
    pub fn picked(&self) -> Vec<ServiceChange> {
        self.changes
            .iter()
            .filter_map(ServiceChange::picked)
            .collect()
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ServiceProgressNote {
    pub book: BookId,
    pub title: String,
    pub percent: u8,
    pub last_sent: Option<ServiceProgressSent>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ServiceProgressSent {
    pub percent: u8,
    pub at: Timestamp,
}

pub fn progress_percent(percent_read: f32) -> u8 {
    if percent_read.is_nan() {
        return 0;
    }
    percent_read.round().clamp(0.0, 100.0) as u8
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ServiceProgress {
    pub service: String,
    pub currently_reading: bool,
    pub last_sent: Option<ServiceProgressSent>,
}

#[cfg(test)]
#[path = "services_tests.rs"]
mod tests;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ImportFoundBy {
    GoodreadsId,
    Isbn,
    TitleAndAuthor,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ImportLeftReason {
    NotInLibrary,
    SeveralBooks(u32),
    AnotherEdition,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ImportNotImported {
    pub title: String,
    pub author: String,
    pub reason: ImportLeftReason,
}

/// 64 MiB. An export of 10,000 books with long reviews is some MB.
pub const MAX_GOODREADS_EXPORT_BYTES: usize = 64 << 20;

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct GoodreadsImportPreview {
    pub changes: Vec<ServiceChange>,
    pub found_by: Vec<(BookId, ImportFoundBy)>,
    pub not_imported: Vec<ImportNotImported>,
    pub same: u32,
}
