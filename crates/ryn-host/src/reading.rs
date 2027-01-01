use ryn_api::{
    AnnotationLocation, ApiError, ApiResult, BookId, PageNumber, ReadOutcome, ReadRecord,
    ReadingStatus, ReviewAnswer, ReviewChange, Timestamp,
};
use ryn_store::{Event, ReadingState, Store};

use crate::store::{append, reading_state};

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

/// Not always the read with the highest number: a merge of duplicates gives the reads of the other
/// books the numbers after an open read of the kept book.
fn open_read(state: &ReadingState) -> Option<&ReadRecord> {
    state
        .reads
        .iter()
        .rev()
        .find(|r| r.outcome == ReadOutcome::InProgress)
}

pub fn last_finished_read(state: &ReadingState) -> Option<&ReadRecord> {
    let dated = last_dated_read(state);
    state
        .reads
        .iter()
        .filter(|r| r.outcome == ReadOutcome::Finished && r.finished.is_none())
        .filter(|r| dated.is_none_or(|dated| r.number > dated.number || r.started > dated.finished))
        .max_by_key(|r| r.number)
        .or(dated)
}

pub fn last_dated_read(state: &ReadingState) -> Option<&ReadRecord> {
    state
        .reads
        .iter()
        .filter(|r| r.outcome == ReadOutcome::Finished && r.finished.is_some())
        .max_by_key(|r| (r.finished, r.number))
}

pub fn current_read(state: &ReadingState) -> Option<&ReadRecord> {
    open_read(state).or_else(|| state.reads.iter().max_by_key(|r| (r.finished, r.number)))
}

pub fn next_read_number(state: &ReadingState) -> Option<u32> {
    state
        .reads
        .iter()
        .map(|r| r.number)
        .max()
        .unwrap_or(0)
        .checked_add(1)
}

pub fn status_events(
    book: BookId,
    state: &ReadingState,
    status: Option<ReadingStatus>,
    at: Timestamp,
) -> Vec<Event> {
    status_events_on(book, state, (status, Some(at)), Some(at), Some(at))
}

/// `at` is `None` if the e-reader gave no last-read date: the read then has no day.
pub fn device_status_events(
    book: BookId,
    state: &ReadingState,
    status: ReadingStatus,
    at: Option<Timestamp>,
) -> Vec<Event> {
    status_events_on(book, state, (Some(status), at), at, at)
}

fn status_events_on(
    book: BookId,
    state: &ReadingState,
    (status, at): (Option<ReadingStatus>, Option<Timestamp>),
    started: Option<Timestamp>,
    finished: Option<Timestamp>,
) -> Vec<Event> {
    if state.status == status {
        return Vec::new();
    }
    let mut events = vec![Event::StatusSet { book, status, at }];
    match status {
        Some(ReadingStatus::CurrentlyReading) => {
            if open_read(state).is_none()
                && let Some(read) = next_read_number(state)
            {
                events.push(Event::ReadSet {
                    book,
                    read,
                    started,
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
                    undated: finished.is_none(),
                });
            }
        }
        _ => {}
    }
    events
}

/// Only for a change that the user makes in the app. A status from a sync takes [`status_events`]
/// and keeps the progress.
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
            undated: false,
        });
    }
    events
}

/// `changed` is the time of a change that another Mac queued offline (`Queued::Status`): a progress
/// that the user made after it stays.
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

pub fn check_shelf_name(shelf: &str) -> ApiResult<String> {
    let Some(shelf) = ryn_api::smart::shelf_name(shelf) else {
        // Not UI text: an error for developers: the app checks the value first.
        return Err(ApiError::invalid("a shelf needs a name"));
    };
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

/// A removal takes `shelf` as it is written if the book has it: a log can hold a name that
/// [`check_shelf_name`] changes.
pub fn shelf_events_with(
    book: BookId,
    shelf: &str,
    on: bool,
    has: impl Fn(&str) -> ApiResult<bool>,
) -> ApiResult<Vec<Event>> {
    if !on && has(shelf)? {
        return Ok(shelf_change(book, shelf.to_owned(), true, false));
    }
    let shelf = check_shelf_name(shelf)?;
    let has = has(&shelf)?;
    Ok(shelf_change(book, shelf, has, on))
}

pub fn shelf_change(book: BookId, shelf: String, has: bool, on: bool) -> Vec<Event> {
    match (has, on) {
        (false, true) => vec![Event::ShelfAdded { book, shelf }],
        (true, false) => vec![Event::ShelfRemoved { book, shelf }],
        _ => Vec::new(),
    }
}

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

/// Only for a rating that the user gives in the app: a rated book without a status is a read book.
pub fn app_rating_events(
    book: BookId,
    state: &ReadingState,
    rating: Option<u8>,
    at: Timestamp,
) -> ApiResult<Vec<Event>> {
    if rating.is_none() || state.status.is_some() {
        return rating_events(book, state, rating, at);
    }
    let status = Some(ReadingStatus::Read);
    // The rating is of the read that the user finished before: a new read would count twice.
    if open_read(state).is_none() && last_finished_read(state).is_some() {
        let after = ReadingState {
            status,
            ..state.clone()
        };
        let mut events = vec![Event::StatusSet {
            book,
            status,
            at: Some(at),
        }];
        events.extend(rating_events(book, &after, rating, at)?);
        return Ok(events);
    }
    status_and_rating_events(book, state, (status, Some(at)), at, None, rating, at)
}

pub fn status_and_rating_events(
    book: BookId,
    state: &ReadingState,
    (status, status_at): (Option<ReadingStatus>, Option<Timestamp>),
    started: Timestamp,
    finished: Option<Timestamp>,
    rating: Option<u8>,
    rating_at: Timestamp,
) -> ApiResult<Vec<Event>> {
    let rated = ReadingState {
        rating,
        ..state.clone()
    };
    let mut events = status_events_on(book, &rated, (status, status_at), Some(started), finished);
    // Without reads, no other read takes the rating: a closed read without a day is not the last
    // finished read if a merge gave a finished read a higher number.
    let after = ReadingState {
        status,
        reads: Vec::new(),
        ..state.clone()
    };
    events.extend(rating_events(book, &after, rating, rating_at)?);
    Ok(events)
}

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
    let review = ryn_api::review_text(review.as_deref()).map(str::to_owned);
    if state.review == review {
        return Vec::new();
    }
    vec![Event::ReviewSet { book, review, at }]
}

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
        undated: false,
    }])
}

/// A progress whose order and last-read date differ needs two records: `at` of the last one orders
/// it against the place.
pub fn ordered_progress_events(
    (book, percent): (BookId, f32),
    source: Option<&str>,
    read_at: Option<Timestamp>,
    at: Timestamp,
) -> Vec<Event> {
    let record = |at, undated| Event::ProgressRecorded {
        book,
        percent,
        at,
        source: source.map(str::to_owned),
        undated,
    };
    let order = (read_at != Some(at)).then(|| record(at, true));
    let dated = read_at.map(|at| record(at, false));
    dated.into_iter().chain(order).collect()
}

/// The reader opens at the later of the place and the progress, and the progress of an applied
/// sync decides.
pub fn device_progress_events(
    store: &Store,
    (book, state): (BookId, &ReadingState),
    device: &str,
    percent: f32,
    read_at: Option<Timestamp>,
) -> ApiResult<Vec<Event>> {
    let after_place = place_time(store, book)?.map(|at| Timestamp(at.0.saturating_add(1)));
    let at = read_at.or(state.last_read).max(after_place);
    let at = at.unwrap_or_else(|| store.now());
    let progress = (book, percent);
    Ok(ordered_progress_events(progress, Some(device), read_at, at))
}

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

pub fn has_newer_place(store: &ryn_store::Store, book: BookId, than: Timestamp) -> ApiResult<bool> {
    let place_at = place_time(store, book)?;
    let progress_at = crate::store::reading_state(store, book)?.progress_at;
    Ok(place_at
        .max(progress_at)
        .is_some_and(|newest| newest > than))
}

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

pub fn set_app_rating(store: &mut Store, book: BookId, rating: Option<u8>) -> ApiResult<()> {
    let state = reading_state(store, book)?;
    let events = app_rating_events(book, &state, rating, store.now())?;
    append(store, events)
}

pub fn set_review(store: &mut Store, book: BookId, review: Option<String>) -> ApiResult<()> {
    check_review(review.as_deref())?;
    let state = reading_state(store, book)?;
    let events = review_events(book, &state, review, store.now());
    append(store, events)
}

pub fn change_review(
    store: &mut Store,
    book: BookId,
    change: &ReviewChange,
) -> ApiResult<ReviewAnswer> {
    let stored = reading_state(store, book)?.review;
    if !change.may_replace(stored.as_deref()) {
        return Ok(ReviewAnswer::Other(stored));
    }
    set_review(store, book, change.review.clone())?;
    Ok(ReviewAnswer::Stored)
}

pub fn set_spoilers(store: &mut Store, book: BookId, spoilers: bool) -> ApiResult<()> {
    let state = reading_state(store, book)?;
    let events = spoiler_events(book, &state, spoilers, store.now());
    append(store, events)
}
