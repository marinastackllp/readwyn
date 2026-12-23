//! The reading model: one exclusive status, non-exclusive shelves, progress, a history
//! of reads, time spent, rating, and review. These functions turn a change into log
//! records. They return no records if nothing changes.

use ryn_api::{
    AnnotationLocation, ApiError, ApiResult, BookId, PageNumber, ReadOutcome, ReadRecord,
    ReadingStatus, Timestamp,
};
use ryn_store::{Event, ReadingState};

pub use ryn_api::{MAX_REVIEW, MAX_SHELF_NAME};

pub fn check_review(review: Option<&str>) -> ApiResult<()> {
    match review {
        Some(review) if review.len() > MAX_REVIEW => Err(ApiError::invalid(format!(
            // Not UI text: an error for developers: the app checks the value first.
            "The review has {} bytes; a review has at most {MAX_REVIEW}.",
            review.len()
        ))),
        _ => Ok(()),
    }
}

/// The read in progress. The read with the highest number is not always the current
/// read: a merge of duplicates gives the reads of the other books the numbers after an
/// open read of the kept book.
fn open_read(state: &ReadingState) -> Option<&ReadRecord> {
    state
        .reads
        .iter()
        .rev()
        .find(|r| r.outcome == ReadOutcome::InProgress)
}

/// The last finished read: the read that finished last ([`last_dated_read`]), or a read
/// without a day of its end that came after it: the one with the highest number.
pub fn last_finished_read(state: &ReadingState) -> Option<&ReadRecord> {
    let dated = last_dated_read(state);
    state
        .reads
        .iter()
        .filter(|r| r.outcome == ReadOutcome::Finished && r.finished.is_none())
        .max_by_key(|r| r.number)
        .filter(|r| dated.is_none_or(|dated| r.number > dated.number))
        .or(dated)
}

/// The finished read with the last day of its end, of equal days the read with the highest
/// number. Its day is the date read of the book.
pub fn last_dated_read(state: &ReadingState) -> Option<&ReadRecord> {
    state
        .reads
        .iter()
        .filter(|r| r.outcome == ReadOutcome::Finished && r.finished.is_some())
        .max_by_key(|r| (r.finished, r.number))
}

/// The current read: the read in progress, else the read with the last day of its end, of
/// equal days the read with the highest number.
pub fn current_read(state: &ReadingState) -> Option<&ReadRecord> {
    open_read(state).or_else(|| state.reads.iter().max_by_key(|r| (r.finished, r.number)))
}

/// The number of a new read, or `None` if a read of a hostile log has the largest number:
/// then no new read is recorded.
pub fn next_read_number(state: &ReadingState) -> Option<u32> {
    state
        .reads
        .iter()
        .map(|r| r.number)
        .max()
        .unwrap_or(0)
        .checked_add(1)
}

/// Records for a status change at `at`. Starting to read opens a new read: a finished book
/// that gets the status "Currently reading" again starts its next read, and its earlier
/// reads stay. Finishing or abandoning closes the open read, or records a read without a
/// start date. A finished read gets the rating of the book. An abandoned read has no
/// rating.
pub fn status_events(
    book: BookId,
    state: &ReadingState,
    status: Option<ReadingStatus>,
    at: Timestamp,
) -> Vec<Event> {
    status_events_finished(book, state, status, at, Some(at))
}

/// [`status_events`] where the read that the change closes ends at `finished`: `None` is a
/// read without a day of its end.
fn status_events_finished(
    book: BookId,
    state: &ReadingState,
    status: Option<ReadingStatus>,
    at: Timestamp,
    finished: Option<Timestamp>,
) -> Vec<Event> {
    if state.status == status {
        return Vec::new();
    }
    let mut events = vec![Event::StatusSet { book, status }];
    match status {
        Some(ReadingStatus::CurrentlyReading) => {
            if open_read(state).is_none()
                && let Some(read) = next_read_number(state)
            {
                events.push(Event::ReadSet {
                    book,
                    read,
                    started: Some(at),
                    finished: None,
                    outcome: ReadOutcome::InProgress,
                    rating: None,
                });
            }
        }
        Some(ReadingStatus::Read) | Some(ReadingStatus::DidNotFinish) => {
            let outcome = if status == Some(ReadingStatus::Read) {
                ReadOutcome::Finished
            } else {
                ReadOutcome::Abandoned
            };
            let read = match open_read(state) {
                Some(open) => Some((open.number, open.started)),
                None => next_read_number(state).map(|number| (number, None)),
            };
            // A finished read keeps the rating of the book.
            if let Some((read, started)) = read {
                events.push(Event::ReadSet {
                    book,
                    read,
                    started,
                    finished,
                    outcome,
                    rating: state.rating.filter(|_| outcome == ReadOutcome::Finished),
                });
            }
            // The progress sets "Last read": a finish without a day leaves the day that it has.
            if outcome == ReadOutcome::Finished
                && state.percent_read != Some(100.0)
                && let Some(at) = finished.or(state.progress_at)
            {
                events.push(Event::ProgressRecorded {
                    book,
                    percent: 100.0,
                    at,
                    source: None,
                });
            }
        }
        _ => {}
    }
    events
}

/// Records for a status change that the user makes in the app (the status menu of a book,
/// the menu "Status" of the selection bar). "Reading" on a book read to its end (100 %)
/// starts the new read at 0 %: the progress goes to 0 %, and the reader opens at the start.
/// A status from a sync (a device or a reading service) takes
/// [`status_events`] and keeps the progress.
pub fn app_status_events(
    book: BookId,
    state: &ReadingState,
    status: Option<ReadingStatus>,
    at: Timestamp,
) -> Vec<Event> {
    let mut events = status_events(book, state, status, at);
    if !events.is_empty()
        && status == Some(ReadingStatus::CurrentlyReading)
        && state.percent_read.is_some_and(|p| p >= 100.0)
    {
        events.push(Event::ProgressRecorded {
            book,
            percent: 0.0,
            at,
            source: None,
        });
    }
    events
}

/// Sets the status of `book` as the user does it in the app ([`app_status_events`]).
/// `changed` is the time of a change that another Mac queued offline (`Queued::Status`).
/// The progress and the read that the status brings take that time, at most the time of
/// now: the pages that the user read after the change are newer. If the book has a newer
/// place or progress, that progress stays. A read that started after the change ends at
/// its start, never before it. Without a time, the status is of now.
pub fn set_app_status(
    store: &mut ryn_store::Store,
    book: BookId,
    status: Option<ReadingStatus>,
    changed: Option<Timestamp>,
) -> ApiResult<()> {
    let state = crate::store::reading_state(store, book)?;
    let now = store.now();
    let at = changed.map_or(now, |changed| changed.min(now));
    let mut events = app_status_events(book, &state, status, at);
    if let Some(changed) = changed {
        let newer_place = has_newer_place(store, book, changed)?;
        events.retain_mut(|event| match event {
            Event::ProgressRecorded { .. } => !newer_place,
            Event::ReadSet {
                started: Some(started),
                finished: Some(finished),
                ..
            } => {
                *finished = (*finished).max(*started);
                true
            }
            _ => true,
        });
    }
    crate::store::append(store, events)
}

/// The shelf name as the library keeps it, or an error if `shelf` cannot be a shelf: a
/// blank name, a name longer than [`MAX_SHELF_NAME`], or the name of an exclusive shelf
/// (a status). The name gets the clean text rule (`ryn_parse::clean`), so a
/// character that hides letters or breaks the line makes no shelf that looks like
/// another. It is trimmed and in Unicode NFC, so the same name from two systems (macOS
/// gives some input in NFD) is one shelf.
pub fn check_shelf_name(shelf: &str) -> ApiResult<String> {
    use unicode_normalization::UnicodeNormalization;
    let Some(shelf) = ryn_parse::clean::clean_value(shelf) else {
        // Not UI text: an error for developers: the app checks the value first.
        return Err(ApiError::invalid("a shelf needs a name"));
    };
    let shelf: String = shelf.nfc().collect();
    if shelf.len() > MAX_SHELF_NAME {
        return Err(ApiError::invalid(format!(
            // Not UI text: an error for developers: the app checks the value first.
            "a shelf name has at most {MAX_SHELF_NAME} bytes"
        )));
    }
    if shelf.parse::<ReadingStatus>().is_ok() {
        return Err(ApiError::invalid(format!(
            // Not UI text: an error for developers: the app checks the value first.
            "`{shelf}` is an exclusive shelf; set it as the status"
        )));
    }
    Ok(shelf)
}

/// Records for a shelf change. Exclusive shelves are statuses, not shelves.
pub fn shelf_events(
    book: BookId,
    state: &ReadingState,
    shelf: &str,
    on: bool,
) -> ApiResult<Vec<Event>> {
    shelf_events_with(book, shelf, on, |name| {
        Ok(state.shelves.iter().any(|s| s == name))
    })
}

/// [`shelf_events`] where `has` tells if the book is on the checked shelf: a caller can
/// read that one row of the cache, not every shelf of the book.
pub fn shelf_events_with(
    book: BookId,
    shelf: &str,
    on: bool,
    has: impl FnOnce(&str) -> ApiResult<bool>,
) -> ApiResult<Vec<Event>> {
    let shelf = check_shelf_name(shelf)?;
    let has = has(&shelf)?;
    Ok(shelf_change(book, shelf, has, on))
}

/// The records that put the book on the checked shelf `shelf` (`on`) or take it off,
/// if the book `has` the shelf now: none if nothing changes.
pub fn shelf_change(book: BookId, shelf: String, has: bool, on: bool) -> Vec<Event> {
    match (has, on) {
        (false, true) => vec![Event::ShelfAdded { book, shelf }],
        (true, false) => vec![Event::ShelfRemoved { book, shelf }],
        _ => Vec::new(),
    }
}

/// The records that set the rating of the book to `rating`, in quarter stars
/// (`ryn_api::rating`): none if the rating does not change. While the book stays finished, its
/// rating is the rating of its last read. A book that is read again, or that the user put back
/// on "Next up", "To read", or no status, is not finished: the rating waits for the end of the
/// next read, and the earlier reads keep theirs.
pub fn rating_events(
    book: BookId,
    state: &ReadingState,
    rating: Option<u8>,
    at: Timestamp,
) -> ApiResult<Vec<Event>> {
    if let Some(r) = rating
        && !ryn_api::rating::is_valid(r)
    {
        // Not UI text: an error for developers: the app checks the value first.
        return Err(ApiError::invalid("a rating is 1 to 20 quarter stars"));
    }
    if state.rating == rating {
        return Ok(Vec::new());
    }
    let mut events = vec![Event::RatingSet { book, rating, at }];
    // A finished book: its last read takes the rating too.
    if state.status == Some(ReadingStatus::Read)
        && open_read(state).is_none()
        && let Some(last) = last_finished_read(state)
        && last.rating != rating
    {
        events.push(Event::ReadSet {
            book,
            read: last.number,
            started: last.started,
            finished: last.finished,
            outcome: last.outcome,
            rating,
        });
    }
    Ok(events)
}

/// Records for a status change and a rating that come together, from a reading-service
/// pull: the read that the change finishes gets `rating`, and earlier reads keep theirs.
/// That read ends at `finished`: `None` if the service gives no day.
pub fn status_and_rating_events(
    book: BookId,
    state: &ReadingState,
    status: Option<ReadingStatus>,
    status_at: Timestamp,
    finished: Option<Timestamp>,
    rating: Option<u8>,
    rating_at: Timestamp,
) -> ApiResult<Vec<Event>> {
    // The read that the status change closes takes the new rating, not the old one.
    let rated = ReadingState {
        rating,
        ..state.clone()
    };
    let mut events = status_events_finished(book, &rated, status, status_at, finished);
    // The closed read has the rating. No other read takes it: a closed read without a day is
    // not the last finished read if a merge gave a finished read a higher number.
    let after = ReadingState {
        status,
        reads: Vec::new(),
        ..state.clone()
    };
    events.extend(rating_events(book, &after, rating, rating_at)?);
    Ok(events)
}

/// `state` with the reads that the `ReadSet` records of `events` set.
pub fn with_reads(state: &ReadingState, events: &[Event]) -> ReadingState {
    let mut after = state.clone();
    for event in events {
        if let Event::ReadSet {
            read,
            started,
            finished,
            outcome,
            rating,
            ..
        } = event
        {
            let record = ReadRecord {
                number: *read,
                started: *started,
                finished: *finished,
                outcome: *outcome,
                rating: *rating,
            };
            match after.reads.iter_mut().find(|r| r.number == *read) {
                Some(existing) => *existing = record,
                None => after.reads.push(record),
            }
        }
    }
    after
}

pub fn spoiler_events(
    book: BookId,
    state: &ReadingState,
    spoilers: bool,
    at: Timestamp,
) -> Vec<Event> {
    if state.review_spoilers == spoilers {
        return Vec::new();
    }
    vec![Event::ReviewSpoilersSet { book, spoilers, at }]
}

pub fn review_events(
    book: BookId,
    state: &ReadingState,
    review: Option<String>,
    at: Timestamp,
) -> Vec<Event> {
    let review = review
        .map(|r| r.trim().to_owned())
        .filter(|r| !r.is_empty());
    if state.review == review {
        return Vec::new();
    }
    vec![Event::ReviewSet { book, review, at }]
}

/// Progress is a frequent value. A record is written only if the value changed, or if the
/// place of the book is newer than its progress (`place_is_newer`).
pub fn progress_events(
    book: BookId,
    state: &ReadingState,
    percent: f32,
    at: Timestamp,
    place_is_newer: bool,
) -> ApiResult<Vec<Event>> {
    if !(0.0..=100.0).contains(&percent) || percent.is_nan() {
        // Not UI text: an error for developers: the app checks the value first.
        return Err(ApiError::invalid("progress is 0 to 100 percent"));
    }
    if state.percent_read == Some(percent) && !place_is_newer {
        return Ok(Vec::new());
    }
    Ok(vec![Event::ProgressRecorded {
        book,
        percent,
        at,
        source: None,
    }])
}

/// Records the progress `percent` of `book` that the user sets, or that another Mac queued
/// at `changed` (`Queued::Progress`). If the book has a newer place or progress than
/// `changed`, nothing changes. Else the progress takes the time of the change, at most the
/// time of now. Without a time, the progress is of now.
pub fn set_progress(
    store: &mut ryn_store::Store,
    book: BookId,
    percent: f32,
    changed: Option<Timestamp>,
) -> ApiResult<()> {
    let state = crate::store::reading_state(store, book)?;
    let now = store.now();
    if let Some(changed) = changed
        && has_newer_place(store, book, changed)?
    {
        return Ok(());
    }
    let at = changed.map_or(now, |changed| changed.min(now));
    let place_is_newer = place_time(store, book)? > state.progress_at;
    let events = progress_events(book, &state, percent, at, place_is_newer)?;
    crate::store::append(store, events)
}

fn place_time(store: &ryn_store::Store, book: BookId) -> ApiResult<Option<Timestamp>> {
    let place = store.cache().reading_position_at(book);
    Ok(place.map_err(crate::store::store_error)?.map(|(_, at)| at))
}

/// True if `book` has a place or a progress that is newer than `than`: the time of a
/// change that another Mac queued offline (`Queued::Position`, `Queued::Progress`,
/// `Queued::Status`). The server keeps the newer place.
pub fn has_newer_place(store: &ryn_store::Store, book: BookId, than: Timestamp) -> ApiResult<bool> {
    let place_at = place_time(store, book)?;
    let progress_at = crate::store::reading_state(store, book)?.progress_at;
    Ok(place_at
        .max(progress_at)
        .is_some_and(|newest| newest > than))
}

/// The page of a highlight: the printed page if the book's page list gives one, else the
/// position applied to the book's page count, else the position as a percentage.
pub fn page_number(location: &AnnotationLocation, page_count: Option<u32>) -> PageNumber {
    let position = location.position.clamp(0.0, 1.0) as f64;
    match (&location.print_page, page_count) {
        (Some(page), _) => PageNumber::Print(page.clone()),
        (None, Some(of)) if of > 0 => PageNumber::Estimated {
            page: ((position * of as f64).floor() as u32)
                .saturating_add(1)
                .min(of),
            of,
        },
        _ => PageNumber::Percent((position * 100.0).floor() as u32),
    }
}

#[cfg(test)]
#[path = "reading_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "reading_pulled_finish_tests.rs"]
mod reading_pulled_finish_tests;

#[cfg(test)]
#[path = "reading_page_number_at_the_largest_count_tests.rs"]
mod reading_page_number_at_the_largest_count_tests;

#[cfg(test)]
#[path = "reading_panic_tests.rs"]
mod panic_tests;

#[cfg(test)]
#[path = "reading_shelf_names_tests.rs"]
mod shelf_names_tests;
