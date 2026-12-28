use std::collections::{HashMap, HashSet};

use ryn_api::health::MatchStrength;
use ryn_api::{
    ApiError, ApiResult, BookId, BookKind, GoodreadsImportPreview, ImportFoundBy, ImportLeftReason,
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

pub(crate) struct Found {
    pub candidate: Candidate,
    pub row: ExportBook,
    pub found_by: ImportFoundBy,
    pub change: Option<ServiceChange>,
}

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

fn subtitle(title: &str) -> Option<String> {
    let mut title = title.trim_end();
    while let Some(open) = last_brackets(title) {
        title = title[..open].trim_end();
    }
    let (_, subtitle) = title.split_once(':')?;
    Some(names::fold(subtitle)).filter(|s| !s.is_empty())
}

type Match = Result<(BookId, ImportFoundBy), ImportLeftReason>;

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
    left.sort_by_key(|(i, _)| *i);
    ImportPlan {
        found,
        not_imported: left.into_iter().map(|(_, n)| n).collect(),
    }
}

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

struct Books<'a> {
    by_id: HashMap<&'a str, Vec<BookId>>,
    index: MatchIndex,
    subtitles: HashMap<BookId, String>,
    comics: HashSet<BookId>,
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
            comics: rows
                .iter()
                .filter(|row| BookKind::of(&row.formats) == BookKind::Comic)
                .map(|row| row.id)
                .collect(),
        }
    }
}

fn find(library: &Books<'_>, book: &RemoteBook) -> Match {
    let one = |books: &[BookId], by: ImportFoundBy| match books {
        [book] => Ok((*book, by)),
        _ => Err(ImportLeftReason::SeveralBooks(books.len() as u32)),
    };
    if let Some(books) = library.by_id.get(book.remote_id.as_str()) {
        return one(books, ImportFoundBy::GoodreadsId);
    }
    let title = title_without_series(&book.title);
    // Goodreads names a translator or an illustrator as an additional author, and a book file names
    // only the author.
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
    if let Some((books, ImportFoundBy::TitleAndAuthor)) = &mut found
        && let Some(subtitle) = subtitle(title)
    {
        books.retain(|book| library.subtitles.get(book).is_none_or(|s| *s == subtitle));
    }
    if let Some((books, ImportFoundBy::TitleAndAuthor)) = &mut found
        && books.iter().any(|book| !library.comics.contains(book))
    {
        books.retain(|book| !library.comics.contains(book));
    }
    match found {
        Some((books, by)) if !books.is_empty() => one(&books, by),
        _ => Err(ImportLeftReason::NotInLibrary),
    }
}

fn shown(state: &BookState) -> ServiceBookState {
    ServiceBookState {
        edition: None,
        status: state.status,
        shelves: state.shelves.clone(),
        rating: state.rating,
        review: state.review.clone(),
        review_spoilers: state.review_spoilers,
        read_at: state.read_at,
    }
}

fn is_start_of_review(review: Option<&str>, row: &ExportBook) -> bool {
    let count = |text: &str| text.chars().filter(|c| !c.is_whitespace()).count();
    let long = |text: &str| row.review_start.is_some_and(|start| count(text) >= start);
    review.is_some_and(long) && same_review_on_service(row.book.state.review.as_deref(), review)
}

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
        if before.review.is_some() && !is_start_of_review(before.review.as_deref(), row) {
            unticked.push(ServiceField::Review);
        }
    }
    if export.review_spoilers && !before.review_spoilers {
        after.review_spoilers = true;
    }
    // The date goes with the status. Another date starts without a tick, and it would take the tick
    // from the status that a book without a status gets.
    if let Some(read_at) = export.read_at
        && before.read_at != Some(read_at)
        && after.status == Some(ReadingStatus::Read)
        && (before.read_at.is_none() || before.status.is_some())
    {
        after.read_at = Some(read_at);
        if before.read_at.is_some() {
            unticked.push(ServiceField::DateRead);
        }
    }
    let fields = before.fields_that_differ(&after);
    if fields.is_empty() {
        return None;
    }
    let links = links(&fields);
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
        cuts_review: false,
        leaves_reads: false,
    })
}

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

/// The base takes the values of the export: else the next sync sends them back, and Goodreads dates
/// a review with the day of the sync.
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
    // Without the date read of the export, a read that the status finishes has no day: not the day
    // of the last finished read.
    let finishes = fields.contains(&ServiceField::Status);
    pulled.read_at = if finishes && !fields.contains(&ServiceField::DateRead) {
        None
    } else {
        taken.read_at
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
            let same_review = new_base.state.same(&base.state, &ServiceField::Review)
                || is_start_of_review(base.state.review.as_deref(), &found.row);
            if !same_review || !new_base.state.same(&base.state, &ServiceField::Spoilers) {
                // The export has no date of a review: the next sync takes the one of the service.
                events.push(Event::ServiceReviewUpdated {
                    book,
                    service: service.to_owned(),
                    updated: None,
                });
            }
        }
    }
    Ok(events)
}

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
