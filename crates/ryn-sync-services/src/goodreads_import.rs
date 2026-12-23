//! "Import from Goodreads": the library export of Goodreads into the books of a library
//! (`ImportGoodreadsReview.dc.html`).
//!
//! Each row of the export finds at most one book of the library (`find`):
//!
//! 1. By the Goodreads ID: the identifier `goodreads` of the book.
//! 2. By the ISBN: the same edition (`MatchIndex::find_every`, "Same edition").
//! 3. By the title without the series and an author: another edition of the same book
//!    ("Same book, other edition"). Two titles with different subtitles are two books.
//!
//! A row that finds two books or more, and a row that finds no book, are not imported. A
//! stronger match takes a book first (`plan`).
//!
//! The import never adds a book, and never removes a value: each change takes a value of the
//! export (`change_of`):
//!
//! - A value that the library lacks starts with a tick: a status, a shelf, a rating, a
//!   review, the spoiler flag of a review. A review of which the library has only the start
//!   is no other value: the whole review starts with a tick.
//! - A value that the library has with another value starts without a tick.
//! - The date read comes only if the library has no finished read, and only on a book that
//!   is read after the import. A read book without a date read gets a finished read without
//!   a day ([`import_events`]).
//! - The status and the date read come in together, and so do a review and its spoiler flag
//!   (`links`). A link starts without a tick if one of its changes does.
//! - The book gets the Goodreads ID of its row if it has none, with its first change.
//!
//! The import reads the export again and plans each book again in one hold of the library
//! (`Backend::import_goodreads`): a ticked change that differs now is left out ([`import`]).
use std::collections::HashMap;

use ryn_api::health::MatchStrength;
use ryn_api::{
    ApiError, ApiResult, BookId, GoodreadsImportPreview, ImportFoundBy, ImportLeftReason,
    ImportNotImported, ReadingStatus, ServiceBookState, ServiceChange, ServiceChangeLeftOut,
    ServiceDirection, ServiceField, ServiceLeftReason, ServiceLink, ServiceStateChange,
    ServiceSyncReport, Timestamp, same_review, same_review_on_service,
};
use ryn_store::{Event, HealthRow, ReadingState, Store};
use ryn_sync::goodreads_export::{self, ExportBook, ExportError};
use ryn_sync::{BookState, RemoteBook, SyncService};
use ryn_text::text;

use crate::sync::{self, Candidate};
use ryn_host::zone::Zone;
use ryn_match::duplicates::{self, Facts, Keys, MatchIndex};
use ryn_match::names;

/// The books of the export, read from `export`. A text that is no export is
/// [`ryn_api::ErrorKind::Invalid`] with the reason.
pub(crate) fn read(export: &str) -> ApiResult<Vec<ExportBook>> {
    goodreads_export::read_export(export).map_err(|error| {
        ApiError::invalid(match error {
            ExportError::NoColumn(column) => {
                text!("core-goodreads-export-no-column", column = column)
            }
            ExportError::NotCsv(_) => text!("core-goodreads-export-not-csv").to_owned(),
            ExportError::TooLarge => text!(
                "core-goodreads-export-too-large",
                size = (goodreads_export::MAX_EXPORT_BYTES >> 20) as u64
            ),
        })
    })
}

/// A row of the export that found a book of the library, and its change.
pub(crate) struct Found {
    pub candidate: Candidate,
    pub row: ExportBook,
    pub found_by: ImportFoundBy,
    /// `None` if the book has each value of the row.
    pub change: Option<ServiceChange>,
}

/// The rows of the export by the books that they found, and the rows that found none.
pub(crate) struct ImportPlan {
    pub found: Vec<Found>,
    pub not_imported: Vec<ImportNotImported>,
}

impl ImportPlan {
    pub fn preview(&self) -> GoodreadsImportPreview {
        GoodreadsImportPreview {
            changes: self.found.iter().filter_map(|f| f.change.clone()).collect(),
            found_by: self
                .found
                .iter()
                .filter(|f| f.change.is_some())
                .map(|f| (f.candidate.book, f.found_by))
                .collect(),
            not_imported: self.not_imported.clone(),
            same: self.found.iter().filter(|f| f.change.is_none()).count() as u32,
        }
    }
}

/// The start of the brackets at the end of `title`. They can hold other brackets.
fn last_brackets(title: &str) -> Option<usize> {
    if !title.ends_with([')', ']']) {
        return None;
    }
    let mut open = 0;
    title.char_indices().rev().find_map(|(at, c)| {
        match c {
            ')' | ']' => open += 1,
            '(' | '[' => open -= 1,
            _ => {}
        }
        (open == 0).then_some(at)
    })
}

/// The title of a row without its series: Goodreads names the series of a book after its
/// title, "Dune (Dune, #1)". A title that is only a series keeps it.
pub(crate) fn title_without_series(title: &str) -> &str {
    let title = title.trim();
    if let Some(open) = last_brackets(title)
        && title[..open].ends_with(' ')
        && title[open..].starts_with('(')
        && title[open..].contains('#')
    {
        return title[..open].trim_end();
    }
    title
}

/// The folded subtitle of a title: the text after the first ":", without the brackets at the
/// end of the title (a series, an edition).
fn subtitle(title: &str) -> Option<String> {
    let mut title = title.trim_end();
    while let Some(open) = last_brackets(title) {
        title = title[..open].trim_end();
    }
    let (_, subtitle) = title.split_once(':')?;
    Some(names::fold(subtitle)).filter(|s| !s.is_empty())
}

/// The book that a row of the export finds and how, or why it finds none.
type Match = Result<(BookId, ImportFoundBy), ImportLeftReason>;

/// The plan of `export` for the books of `store`. `service` is the Goodreads service: it
/// names the scheme of the Goodreads ID.
pub(crate) fn plan_in(
    store: &Store,
    service: &dyn SyncService,
    export: Vec<ExportBook>,
) -> ApiResult<ImportPlan> {
    let rows = store
        .cache()
        .health_rows()
        .map_err(ryn_host::store::store_error)?;
    let candidates = sync::candidates(store, service)?;
    Ok(plan(&rows, candidates, export, service.identifier_scheme()))
}

/// Finds the book of each row, and plans its change. `rows` are the books of the library
/// for the match; `candidates` give the reading data of each of them. A stronger match
/// wins a book: the Goodreads ID, then the ISBN, then the title and an author, each in the
/// order of the export. A later row that finds a book that an earlier row has is
/// [`ImportLeftReason::AnotherEdition`].
pub(crate) fn plan(
    rows: &[HealthRow],
    candidates: Vec<Candidate>,
    export: Vec<ExportBook>,
    scheme: &str,
) -> ImportPlan {
    let books = Books::new(rows, scheme);
    let mut matches: Vec<(usize, Match)> = export
        .iter()
        .enumerate()
        .map(|(i, row)| (i, find(&books, &row.book)))
        .collect();
    // The strongest match first; the order of the export within a strength.
    let rank = |m: &Match| match m {
        Ok((_, ImportFoundBy::GoodreadsId)) => 0,
        Ok((_, ImportFoundBy::Isbn)) => 1,
        Ok((_, ImportFoundBy::TitleAndAuthor)) => 2,
        Err(_) => 3,
    };
    matches.sort_by_key(|(i, m)| (rank(m), *i));
    let mut candidates: HashMap<BookId, Candidate> =
        candidates.into_iter().map(|c| (c.book, c)).collect();
    let mut export: Vec<Option<ExportBook>> = export.into_iter().map(Some).collect();
    let mut found = Vec::new();
    let mut left: Vec<(usize, ImportNotImported)> = Vec::new();
    for (i, matched) in matches {
        let Some(row) = export[i].take() else {
            continue;
        };
        let reason = match matched {
            Ok((book, found_by)) => match candidates.remove(&book) {
                Some(candidate) => {
                    let change = change_of(&candidate, &row);
                    found.push(Found {
                        candidate,
                        row,
                        found_by,
                        change,
                    });
                    continue;
                }
                None => ImportLeftReason::AnotherEdition,
            },
            Err(reason) => reason,
        };
        left.push((
            i,
            ImportNotImported {
                title: row.book.title.clone(),
                author: row.book.authors.first().cloned().unwrap_or_default(),
                reason,
            },
        ));
    }
    // The review shows the books in the order of the export.
    left.sort_by_key(|(i, _)| *i);
    ImportPlan {
        found,
        not_imported: left.into_iter().map(|(_, n)| n).collect(),
    }
}

/// The keys of a book of the library or of a row of the export. A comic has them too: the
/// export does not say which of its rows are comics.
fn keys(title: &str, authors: &[String], language: Option<&str>, isbn: Option<&str>) -> Keys {
    duplicates::keys(&Facts {
        title,
        authors,
        language,
        isbn,
        edition: None,
        work_id: None,
        print: None,
        series: None,
        volume: None,
        comic: false,
    })
}

/// The books of the library by the values that a row of the export finds them by.
struct Books<'a> {
    by_id: HashMap<&'a str, Vec<BookId>>,
    index: MatchIndex,
    subtitles: HashMap<BookId, String>,
}

impl<'a> Books<'a> {
    fn new(rows: &'a [HealthRow], scheme: &str) -> Books<'a> {
        let mut by_id: HashMap<&str, Vec<BookId>> = HashMap::new();
        let mut index = MatchIndex::default();
        for row in rows {
            if let Some(id) = row.identifiers.get(scheme) {
                by_id.entry(id.as_str()).or_default().push(row.id);
            }
            let isbn = row.identifiers.get("isbn").map(String::as_str);
            // The export gives no language: the key of its title keeps a foreign article.
            for language in [row.languages.first().map(String::as_str), None] {
                index.insert(row.id, &keys(&row.title, &row.authors, language, isbn));
            }
        }
        Books {
            by_id,
            index,
            subtitles: rows
                .iter()
                .filter_map(|row| Some((row.id, subtitle(&row.title)?)))
                .collect(),
        }
    }
}

/// The book of the library that `book`, a row of the export, finds, or why it finds none.
fn find(library: &Books<'_>, book: &RemoteBook) -> Match {
    let one = |books: &[BookId], by: ImportFoundBy| match books {
        [book] => Ok((*book, by)),
        _ => Err(ImportLeftReason::SeveralBooks(books.len() as u32)),
    };
    if let Some(books) = library.by_id.get(book.remote_id.as_str()) {
        return one(books, ImportFoundBy::GoodreadsId);
    }
    let title = title_without_series(&book.title);
    // The first author alone, and with the additional authors: Goodreads names a
    // translator or an illustrator as an additional author, and a book file names only the
    // author.
    let first: Vec<String> = book.authors.iter().take(1).cloned().collect();
    let mut found: Option<(Vec<BookId>, ImportFoundBy)> = None;
    for authors in [&first, &book.authors] {
        let keys = keys(title, authors, None, book.isbn13.as_deref());
        let Some((books, strength)) = library.index.find_every(&keys) else {
            continue;
        };
        let by = match strength {
            MatchStrength::SameEdition => ImportFoundBy::Isbn,
            _ => ImportFoundBy::TitleAndAuthor,
        };
        match &mut found {
            // The ISBN finds the same books with each list of authors.
            Some((_, ImportFoundBy::Isbn)) => {}
            Some((earlier, ImportFoundBy::TitleAndAuthor))
                if by == ImportFoundBy::TitleAndAuthor =>
            {
                for book in books {
                    if !earlier.contains(&book) {
                        earlier.push(book);
                    }
                }
            }
            _ => found = Some((books, by)),
        }
    }
    // The keys of the titles leave the subtitles out.
    if let Some((books, ImportFoundBy::TitleAndAuthor)) = &mut found
        && let Some(subtitle) = subtitle(title)
    {
        books.retain(|book| library.subtitles.get(book).is_none_or(|s| *s == subtitle));
    }
    match found {
        Some((books, by)) if !books.is_empty() => one(&books, by),
        _ => Err(ImportLeftReason::NotInLibrary),
    }
}

/// The reading data of a book as the review shows it.
fn shown(state: &BookState) -> ServiceBookState {
    ServiceBookState {
        status: state.status,
        shelves: state.shelves.clone(),
        rating: state.rating,
        review: state.review.clone(),
        review_spoilers: state.review_spoilers,
        read_at: state.read_at,
    }
}

/// The change of the book of `candidate` that `row` makes, or `None` if the book has each
/// value of the row. The import takes a value; it never removes one.
pub(crate) fn change_of(candidate: &Candidate, row: &ExportBook) -> Option<ServiceChange> {
    let before = shown(&candidate.local);
    let export = shown(&row.book.state);
    let mut after = before.clone();
    let mut unticked: Vec<ServiceField> = Vec::new();
    if let Some(status) = export.status
        && before.status != Some(status)
    {
        after.status = Some(status);
        if before.status.is_some() {
            unticked.push(ServiceField::Status);
        }
    }
    for shelf in &export.shelves {
        if !before.has_shelf(shelf) {
            after.take(&ServiceField::Shelf(shelf.clone()), &export);
        }
    }
    if let Some(rating) = export.rating
        && before.rating != Some(rating)
    {
        after.rating = Some(rating);
        if before.rating.is_some() {
            unticked.push(ServiceField::Rating);
        }
    }
    let same_text = same_review(before.review.as_deref(), export.review.as_deref());
    if export.review.is_some() && !same_text {
        after.review = export.review.clone();
        // A review of which the library has only the start: a sync gives only the first
        // 300 characters of a review.
        let long = |review: &String| {
            let count = review.chars().filter(|c| !c.is_whitespace()).count();
            row.review_start.is_some_and(|start| count >= start)
        };
        let start = before.review.as_ref().is_some_and(long)
            && same_review_on_service(export.review.as_deref(), before.review.as_deref());
        if before.review.is_some() && !start {
            unticked.push(ServiceField::Review);
        }
    }
    if export.review_spoilers && !before.review_spoilers {
        after.review_spoilers = true;
    }
    if let Some(read_at) = export.read_at
        && before.read_at.is_none()
        && after.status == Some(ReadingStatus::Read)
    {
        after.read_at = Some(read_at);
    }
    let fields = before.fields_that_differ(&after);
    if fields.is_empty() {
        return None;
    }
    let links = links(&fields);
    // A link starts with a tick only if each of its fields does.
    for link in &links {
        if link.fields.iter().any(|f| unticked.contains(f)) {
            for field in &link.fields {
                if !unticked.contains(field) {
                    unticked.push(field.clone());
                }
            }
        }
    }
    Some(ServiceChange {
        book: candidate.book,
        title: candidate.title.clone(),
        remote_id: row.book.remote_id.clone(),
        to_service: None,
        from_service: Some(ServiceStateChange {
            before: Some(before),
            after,
        }),
        remote_updated: None,
        links,
        unpicked: unticked
            .into_iter()
            .map(|f| (ServiceDirection::FromService, f))
            .collect(),
        removed: false,
    })
}

/// The changes that come in together: the status with the date read that finishes its
/// read, and the review with its spoiler flag.
fn links(fields: &[ServiceField]) -> Vec<ServiceLink> {
    [
        [ServiceField::Status, ServiceField::DateRead],
        [ServiceField::Review, ServiceField::Spoilers],
    ]
    .into_iter()
    .filter(|pair| pair.iter().all(|f| fields.contains(f)))
    .map(|pair| ServiceLink {
        direction: ServiceDirection::FromService,
        fields: pair.to_vec(),
    })
    .collect()
}

/// The records of the import of `fields` of `found` into its book, whose reading data is
/// `state`. A book without the Goodreads ID gets the ID of the row. A book with a base of
/// the sync keeps the values of the export as the values of Goodreads in its base: the
/// export is what Goodreads has, so the next sync sends none of them back: Goodreads would
/// date a review that the sync sends with the day of the sync.
pub(crate) fn import_events(
    found: &Found,
    fields: &[ServiceField],
    state: &ReadingState,
    scheme: &str,
    service: &str,
    now: Timestamp,
    zone: &dyn Zone,
) -> ApiResult<Vec<Event>> {
    let book = found.candidate.book;
    let export = shown(&found.row.book.state);
    let mut pulled = sync::service_state(state, zone);
    let mut taken = shown(&pulled);
    for field in fields {
        taken.take(field, &export);
    }
    pulled.status = taken.status;
    pulled.shelves = taken.shelves;
    pulled.rating = taken.rating;
    pulled.review = taken.review;
    pulled.review_spoilers = taken.review_spoilers;
    // Without the date read of the export, the import gives no date: a read that the status
    // finishes then has no day, neither the day of the last finished read nor the day of the
    // import. A read that the status starts begins now, as in a sync.
    pulled.read_at = if fields.contains(&ServiceField::DateRead) {
        taken.read_at
    } else {
        None
    };
    let mut events = sync::pull_events(book, state, &pulled, None, now, zone)?;
    if found.candidate.remote_id.is_none() {
        events.insert(
            0,
            Event::IdentifierSet {
                book,
                scheme: scheme.to_owned(),
                value: Some(found.row.book.remote_id.clone()),
            },
        );
    }
    if let Some(base) = &found.candidate.base {
        let mut new_base = base.clone();
        for field in fields {
            new_base.state.take(field, &export);
        }
        if &new_base != base {
            events.push(sync::base_event(
                book,
                service,
                found.candidate.remote_id.as_deref(),
                &new_base,
            ));
        }
    }
    Ok(events)
}

/// The report of an import of `chosen`, the ticked changes of the review, after the plan
/// `plan`: for each found book of `chosen`, the fields that are still the same. `apply`
/// writes the records of one book and its fields. A ticked change that differs now (the
/// book changed after the review) goes into `left_out` with the reason `Changed`.
pub(crate) fn import(
    plan: &ImportPlan,
    chosen: &[ServiceChange],
    mut apply: impl FnMut(&Found, &[ServiceField]) -> ApiResult<bool>,
) -> ApiResult<ServiceSyncReport> {
    let mut report = ServiceSyncReport::default();
    for ticked in chosen {
        let found = plan
            .found
            .iter()
            .find(|f| f.candidate.book == ticked.book && f.row.book.remote_id == ticked.remote_id);
        let change = found.and_then(|f| f.change.as_ref());
        let (accepted, changed) =
            sync::accepted(change, Some(ticked), ServiceDirection::FromService);
        if let (Some(found), Some(change)) = (found, change)
            && !accepted.is_empty()
            && apply(found, &accepted)?
        {
            report.pulled.push(found.candidate.book);
            report.done.extend(change.only(&[], &accepted));
        }
        if !changed.is_empty() {
            report.left_out.extend(
                ticked
                    .only(&[], &changed)
                    .map(|change| ServiceChangeLeftOut {
                        change,
                        reason: ServiceLeftReason::Changed,
                    }),
            );
        }
    }
    report.unticked = plan
        .found
        .iter()
        .filter_map(|f| f.change.as_ref())
        .filter(|change| {
            let ticked = chosen
                .iter()
                .find(|t| t.book == change.book)
                .map(|t| t.fields(ServiceDirection::FromService))
                .unwrap_or_default();
            change
                .fields(ServiceDirection::FromService)
                .iter()
                .any(|f| !ticked.contains(f))
        })
        .count() as u32;
    Ok(report)
}

#[cfg(test)]
#[path = "goodreads_import_tests.rs"]
mod tests;
