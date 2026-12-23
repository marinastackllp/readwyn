use super::*;
use ryn_api::ReadRecord;
use ryn_host::zone::Fixed;
use std::sync::Mutex;

const BOOK: BookId = BookId(1);

/// A reading service that records the calls of the sync and changes nothing.
#[derive(Default)]
pub(super) struct FakeService {
    pushed: Mutex<Vec<String>>,
    looked_up: Mutex<Vec<String>>,
    /// The error of each push and each search of an ISBN, if any.
    fails: Option<fn() -> SyncError>,
}

impl SyncService for FakeService {
    fn id(&self) -> &'static str {
        "fake"
    }

    fn name(&self) -> &'static str {
        "Fake"
    }

    fn identifier_scheme(&self) -> &'static str {
        "fake"
    }
    fn developer_key(&self) -> ryn_api::DeveloperKeyState {
        ryn_api::DeveloperKeyState::NotNeeded
    }
    fn use_saved_key(&self, _key: Option<ryn_sync::DeveloperKey>) -> bool {
        false
    }
    fn changes_key(&self, _key: Option<&ryn_sync::DeveloperKey>) -> bool {
        false
    }
    fn check_key(&self, _key: &ryn_sync::DeveloperKey) -> Result<(), SyncError> {
        Ok(())
    }

    fn begin_auth(&self) -> Result<ryn_sync::PendingAuth, SyncError> {
        Err(SyncError::NotConnected)
    }

    fn finish_auth(&self, _pending: &ryn_sync::PendingAuth) -> Result<Credentials, SyncError> {
        Err(SyncError::NotConnected)
    }

    fn find_remote_id(
        &self,
        _credentials: &Credentials,
        isbn: &str,
    ) -> Result<Option<String>, SyncError> {
        self.looked_up.lock().unwrap().push(isbn.to_owned());
        if let Some(error) = self.fails {
            return Err(error());
        }
        Ok(None)
    }

    fn work_ids(
        &self,
        _credentials: &Credentials,
        _book_ids: &[String],
    ) -> Result<std::collections::HashMap<String, String>, SyncError> {
        Ok(std::collections::HashMap::new())
    }

    fn fetch_library(&self, _credentials: &Credentials) -> Result<Vec<RemoteBook>, SyncError> {
        Ok(Vec::new())
    }

    fn send_progress(
        &self,
        _: &ryn_sync::Credentials,
        _: &str,
        _: u8,
    ) -> Result<(), ryn_sync::SyncError> {
        Ok(())
    }

    fn push(
        &self,
        _credentials: &Credentials,
        remote_id: &str,
        _remote: Option<&RemoteBook>,
        _local: &BookState,
    ) -> Result<(), SyncError> {
        self.pushed.lock().unwrap().push(remote_id.to_owned());
        if let Some(error) = self.fails {
            return Err(error());
        }
        Ok(())
    }
}

pub(super) fn credentials() -> Credentials {
    Credentials {
        token: "token".to_owned(),
        secret: "secret".to_owned(),
    }
}

fn record(
    number: u32,
    started: Option<i64>,
    finished: Option<i64>,
    outcome: ReadOutcome,
) -> ReadRecord {
    ReadRecord {
        number,
        started: started.map(Timestamp),
        finished: finished.map(Timestamp),
        outcome,
        rating: None,
    }
}

/// The `ReadSet` records of `events` as (read, started, finished).
fn read_sets(events: &[Event]) -> Vec<(u32, Option<Timestamp>, Option<Timestamp>)> {
    events
        .iter()
        .filter_map(|e| match e {
            Event::ReadSet {
                read,
                started,
                finished,
                ..
            } => Some((*read, *started, *finished)),
            _ => None,
        })
        .collect()
}

#[test]
fn mut_book_state_takes_the_finish_date_of_the_last_finished_read() {
    // A finished read, then a read in progress: the finish date is the one of read 1.
    let state = ReadingState {
        status: Some(ReadingStatus::CurrentlyReading),
        reads: vec![
            record(1, Some(1_000), Some(2_000), ReadOutcome::Finished),
            record(2, Some(3_000), None, ReadOutcome::InProgress),
        ],
        ..ReadingState::default()
    };
    let local = book_state(&state);
    assert_eq!(local.read_at, Some(Timestamp(2_000)));
    assert_eq!(local.started_at, Some(Timestamp(3_000)));
}

#[test]
fn mut_has_reading_data_needs_a_status_a_shelf_a_rating_or_a_review() {
    assert!(!has_reading_data(&BookState::default()));
    assert!(has_reading_data(&BookState {
        status: Some(ReadingStatus::ToRead),
        ..BookState::default()
    }));
    assert!(has_reading_data(&BookState {
        shelves: vec!["owned".to_owned()],
        ..BookState::default()
    }));
    assert!(has_reading_data(&BookState {
        rating: Some(6),
        ..BookState::default()
    }));
    assert!(has_reading_data(&BookState {
        review: Some("Good.".to_owned()),
        ..BookState::default()
    }));
    // Progress alone is no reading data.
    assert!(!has_reading_data(&BookState {
        percent_read: Some(40.0),
        ..BookState::default()
    }));
}

#[test]
fn mut_exchange_looks_up_an_isbn_only_for_a_book_with_reading_data() {
    let fake = Arc::new(FakeService::default());
    let service: Arc<dyn SyncService> = fake.clone();
    let with_data = Candidate {
        book: BookId(1),
        title: String::new(),
        remote_id: None,
        isbn: Some("9780000000111".to_owned()),
        local: BookState {
            status: Some(ReadingStatus::ToRead),
            ..BookState::default()
        },
        changed_at: Some(Timestamp(200)),
        last_synced: None,
        base: None,
        progress_sent: None,
        status_stays: false,
    };
    let without_data = Candidate {
        book: BookId(2),
        title: String::new(),
        remote_id: None,
        isbn: Some("9780000000222".to_owned()),
        local: BookState::default(),
        changed_at: Some(Timestamp(200)),
        last_synced: None,
        base: None,
        progress_sent: None,
        status_stays: false,
    };
    let mut errors = Vec::new();
    let outcomes = exchange_all(
        &service,
        &credentials(),
        vec![with_data, without_data],
        &[],
        &mut errors,
    );
    assert!(errors.is_empty(), "{errors:?}");
    // The service knows neither ISBN: no book gets a remote id.
    assert!(outcomes.is_empty());
    assert_eq!(
        fake.looked_up.lock().unwrap().clone(),
        vec!["9780000000111".to_owned()]
    );
    assert!(fake.pushed.lock().unwrap().is_empty());
}

#[test]
fn mut_exchange_does_not_add_back_a_book_that_left_the_remote_shelves() {
    // The book was on the service at its last sync and changed here since then. The
    // review offers to add it back and to clear it here, each without a tick: the sync
    // sends nothing by default.
    let fake = Arc::new(FakeService::default());
    let service: Arc<dyn SyncService> = fake.clone();
    let candidate = || Candidate {
        book: BOOK,
        title: String::new(),
        remote_id: Some("42".to_owned()),
        isbn: None,
        local: BookState {
            status: Some(ReadingStatus::Read),
            ..BookState::default()
        },
        changed_at: Some(Timestamp(200)),
        last_synced: Some(Timestamp(100)),
        base: None,
        progress_sent: None,
        status_stays: false,
    };
    let mut left_out = Vec::new();
    let planned = plan_books(
        fake.as_ref(),
        &credentials(),
        vec![candidate()],
        &[],
        &HashMap::new(),
        &mut left_out,
    );
    let change = planned[0].change.clone().expect("a change");
    assert!(change.removed);
    let to = change
        .to_service
        .as_ref()
        .expect("the way back to the service");
    assert_eq!(to.before, None);
    assert_eq!(to.after.status, Some(ReadingStatus::Read));
    let from = change
        .from_service
        .as_ref()
        .expect("the clear of the library");
    assert_eq!(from.after.status, None);
    for direction in [ServiceDirection::ToService, ServiceDirection::FromService] {
        assert!(!change.is_picked(direction, &ServiceField::Status));
    }
    let mut errors = Vec::new();
    let outcomes = exchange_all(
        &service,
        &credentials(),
        vec![candidate()],
        &[],
        &mut errors,
    );
    assert!(errors.is_empty(), "{errors:?}");
    assert!(outcomes.iter().all(|o| !o.pushed));
    assert!(fake.pushed.lock().unwrap().is_empty());
}

/// A book on the service at `remote_rating`, synced at 100 and changed here at 200 to
/// `local_rating`.
pub(super) fn rated_on_both_sides(local_rating: u8, remote_rating: u8) -> (Candidate, RemoteBook) {
    let candidate = Candidate {
        book: BOOK,
        title: "Book 1".to_owned(),
        remote_id: Some("42".to_owned()),
        isbn: None,
        local: BookState {
            status: Some(ReadingStatus::Read),
            rating: Some(local_rating),
            ..BookState::default()
        },
        changed_at: Some(Timestamp(200)),
        last_synced: Some(Timestamp(100)),
        base: None,
        progress_sent: None,
        status_stays: false,
    };
    let remote = RemoteBook {
        remote_id: "42".to_owned(),
        work_id: None,
        review_id: None,
        isbn13: None,
        title: "Book 1".to_owned(),
        authors: Vec::new(),
        state: BookState {
            status: Some(ReadingStatus::Read),
            rating: Some(remote_rating),
            ..BookState::default()
        },
        review_cut: false,
        updated_at: Some(Timestamp(50)),
    };
    (candidate, remote)
}

#[test]
fn a_change_stands_in_both_directions_and_only_the_picked_one_starts_ticked() {
    let fake = FakeService::default();
    let (candidate, remote) = rated_on_both_sides(8, 6);
    let remote = [remote];
    let mut left_out = Vec::new();
    let planned = plan_books(
        &fake,
        &credentials(),
        vec![candidate],
        &remote,
        &HashMap::new(),
        &mut left_out,
    );
    let change = planned[0].change.clone().expect("a change");
    assert!(!change.removed);
    assert_eq!(planned[0].plan.to_service, [ServiceField::Rating]);
    assert_eq!(
        change.fields(ServiceDirection::ToService),
        [ServiceField::Rating]
    );
    assert_eq!(
        change.fields(ServiceDirection::FromService),
        [ServiceField::Rating]
    );
    let from = change.from_service.as_ref().unwrap();
    assert_eq!(from.after.rating, Some(6));
    assert!(change.is_picked(ServiceDirection::ToService, &ServiceField::Rating));
    assert!(!change.is_picked(ServiceDirection::FromService, &ServiceField::Rating));
}

#[test]
fn a_tick_in_the_other_direction_takes_the_value_of_the_service() {
    let fake = Arc::new(FakeService::default());
    let service: Arc<dyn SyncService> = fake.clone();
    let (candidate, remote) = rated_on_both_sides(8, 6);
    let remote = [remote];
    let mut left_out = Vec::new();
    let planned = plan_books(
        fake.as_ref(),
        &credentials(),
        vec![candidate],
        &remote,
        &HashMap::new(),
        &mut left_out,
    );
    let change = planned[0].change.clone().unwrap();
    let chosen = change.only(&[], &[ServiceField::Rating]).unwrap();
    let mut report = ServiceSyncReport::default();
    let outcomes = exchange(&service, &credentials(), planned, &[chosen], &mut report);
    assert!(report.errors.is_empty(), "{:?}", report.errors);
    assert!(fake.pushed.lock().unwrap().is_empty());
    assert_eq!(outcomes.len(), 1);
    assert!(!outcomes[0].pushed);
    let (pulled, _) = outcomes[0].pull.as_ref().expect("a pull");
    assert_eq!(pulled.rating, Some(6));
    // The rating went one way: no change is left without a tick.
    assert_eq!(report.unticked, 0);
}

#[test]
fn the_start_of_the_review_on_the_service_is_no_change_to_take() {
    // The service gives only the start of a long review: taking it would cut the review.
    let fake = FakeService::default();
    let (mut candidate, mut remote) = rated_on_both_sides(8, 6);
    let long = "A long review. ".repeat(30);
    candidate.local.review = Some(long.trim().to_owned());
    remote.state.review = Some(long[..300].trim().to_owned());
    remote.review_cut = true;
    // The review changed here since the last sync: the plan sends it.
    let base = ServiceBookState {
        status: Some(ReadingStatus::Read),
        rating: Some(6),
        review: Some("A short review.".to_owned()),
        ..ServiceBookState::default()
    };
    candidate.base = Some(ryn_store::ServiceBase::new("", base));
    let remote = [remote];
    let mut left_out = Vec::new();
    let planned = plan_books(
        &fake,
        &credentials(),
        vec![candidate],
        &remote,
        &HashMap::new(),
        &mut left_out,
    );
    let change = planned[0].change.clone().expect("a change");
    assert!(planned[0].plan.to_service.contains(&ServiceField::Review));
    assert_eq!(
        change.fields(ServiceDirection::ToService),
        [ServiceField::Rating, ServiceField::Review]
    );
    assert_eq!(
        change.fields(ServiceDirection::FromService),
        [ServiceField::Rating]
    );
}

/// A book with a status to send, with the remote id `id`. It never synced: a book that
/// synced and is not on the service left it, and its change starts without a tick.
fn to_send(book: u64, id: &str) -> Candidate {
    Candidate {
        book: BookId(book),
        title: format!("Book {book}"),
        remote_id: Some(id.to_owned()),
        isbn: None,
        local: BookState {
            status: Some(ReadingStatus::Read),
            ..BookState::default()
        },
        changed_at: Some(Timestamp(200)),
        last_synced: None,
        base: None,
        progress_sent: None,
        status_stays: false,
    }
}

/// A refusal of the access (401, 403), too many requests (429), and a fault of the network
/// stop the sync at the first book: the later books send nothing and stay as they are,
/// and they are left out with the reason. Another error of one book does not stop the
/// sync.
#[test]
fn a_refusal_a_429_or_a_lost_connection_stops_the_sync() {
    let stops: [fn() -> SyncError; 4] = [
        || SyncError::Status(401, "Invalid OAuth Request".to_owned()),
        || SyncError::Status(403, "Forbidden".to_owned()),
        || SyncError::Status(429, "Too Many Requests".to_owned()),
        || SyncError::Net {
            fault: ryn_sync::NetFault::Lost,
            detail: "Connection reset by peer".to_owned(),
        },
    ];
    for error in stops {
        let fake = Arc::new(FakeService {
            fails: Some(error),
            ..FakeService::default()
        });
        let service: Arc<dyn SyncService> = fake.clone();
        let candidates = vec![to_send(1, "41"), to_send(2, "42"), to_send(3, "43")];
        let mut errors = Vec::new();
        let outcomes = exchange_all(&service, &credentials(), candidates, &[], &mut errors);
        assert_eq!(fake.pushed.lock().unwrap().clone(), ["41"], "{:?}", error());
        // The book that failed keeps its old base, and the later books get no outcome.
        let books: Vec<(BookId, bool)> = outcomes
            .iter()
            .map(|o| (o.book, o.base.is_some()))
            .collect();
        assert_eq!(books, [(BookId(1), false)]);
        let words = sync_words("Fake", &error());
        assert!(errors.iter().all(|e| e.contains(&words)), "{errors:?}");
        assert_eq!(errors.len(), 3, "{errors:?}");
    }

    // A book that the service cannot take (500) does not stop the sync.
    let fake = Arc::new(FakeService {
        fails: Some(|| SyncError::Status(500, "down".to_owned())),
        ..FakeService::default()
    });
    let service: Arc<dyn SyncService> = fake.clone();
    let candidates = vec![to_send(1, "41"), to_send(2, "42")];
    exchange_all(&service, &credentials(), candidates, &[], &mut Vec::new());
    assert_eq!(fake.pushed.lock().unwrap().clone(), ["41", "42"]);
}

/// A refusal of the access stops the searches of the ISBNs too: the later books are left
/// out with the reason, without a request.
#[test]
fn a_refusal_stops_the_searches_of_the_isbns() {
    let fake = Arc::new(FakeService {
        fails: Some(|| SyncError::Status(401, "Invalid OAuth Request".to_owned())),
        ..FakeService::default()
    });
    let service: Arc<dyn SyncService> = fake.clone();
    let searched = |book: u64| Candidate {
        remote_id: None,
        isbn: Some(format!("978000000{book:04}")),
        ..to_send(book, "")
    };
    let mut errors = Vec::new();
    let outcomes = exchange_all(
        &service,
        &credentials(),
        vec![searched(1), searched(2), searched(3)],
        &[],
        &mut errors,
    );
    assert!(outcomes.is_empty());
    assert_eq!(fake.looked_up.lock().unwrap().len(), 1);
    assert_eq!(errors.len(), 3, "{errors:?}");
}

#[test]
fn mut_pull_events_a_pulled_finish_takes_the_remote_finish_date() {
    let state = ReadingState {
        status: Some(ReadingStatus::CurrentlyReading),
        reads: vec![record(1, Some(1_000), None, ReadOutcome::InProgress)],
        ..ReadingState::default()
    };
    let pulled = BookState {
        status: Some(ReadingStatus::Read),
        read_at: Some(Timestamp(5_000)),
        ..BookState::default()
    };
    let events = pull_events(
        BOOK,
        &state,
        &pulled,
        Some(Timestamp(7_000)),
        Timestamp(9_000),
        &Fixed(0),
    )
    .unwrap();
    // The read closes at the date of the finish, not at the time of the remote change.
    assert_eq!(
        read_sets(&events),
        [(1, Some(Timestamp(1_000)), Some(Timestamp(5_000)))]
    );
}

#[test]
fn mut_pull_events_a_pulled_start_takes_the_remote_start_date() {
    let state = ReadingState {
        status: Some(ReadingStatus::ToRead),
        ..ReadingState::default()
    };
    let pulled = BookState {
        status: Some(ReadingStatus::CurrentlyReading),
        started_at: Some(Timestamp(3_000)),
        ..BookState::default()
    };
    let events = pull_events(
        BOOK,
        &state,
        &pulled,
        Some(Timestamp(7_000)),
        Timestamp(9_000),
        &Fixed(0),
    )
    .unwrap();
    // The new read starts at the date of the start, not at the time of the remote change.
    assert_eq!(read_sets(&events), [(1, Some(Timestamp(3_000)), None)]);
}

#[test]
fn mut_pull_events_corrects_a_finish_date_only_for_a_finished_book() {
    // The book is read again: its status is not "read", so a finish date of the pulled
    // state does not change the earlier finished read.
    let state = ReadingState {
        status: Some(ReadingStatus::CurrentlyReading),
        reads: vec![
            record(1, Some(1_000), Some(2_000), ReadOutcome::Finished),
            record(2, Some(3_000), None, ReadOutcome::InProgress),
        ],
        ..ReadingState::default()
    };
    let pulled = BookState {
        status: Some(ReadingStatus::CurrentlyReading),
        read_at: Some(Timestamp(400_000_000)),
        ..BookState::default()
    };
    let events = pull_events(BOOK, &state, &pulled, None, Timestamp(9_000), &Fixed(0)).unwrap();
    assert!(read_sets(&events).is_empty(), "{events:?}");
    assert!(events.is_empty(), "{events:?}");
}

#[test]
fn mut_pull_events_removes_only_the_shelves_that_the_pulled_state_does_not_have() {
    let state = ReadingState {
        shelves: vec!["favorites".to_owned(), "owned".to_owned()],
        ..ReadingState::default()
    };
    let pulled = BookState {
        shelves: vec!["favorites".to_owned()],
        ..BookState::default()
    };
    let events = pull_events(BOOK, &state, &pulled, None, Timestamp(9_000), &Fixed(0)).unwrap();
    assert!(events.contains(&Event::ShelfRemoved {
        book: BOOK,
        shelf: "owned".to_owned(),
    }));
    assert!(!events.contains(&Event::ShelfRemoved {
        book: BOOK,
        shelf: "favorites".to_owned(),
    }));
}

const DAY: i64 = 86_400_000;

/// A book that was read until day 10 and is read again since day 400: the last sync left
/// both sides on "currently-reading" with the date read of day 10. The service has it now
/// with `status` and `read_at`, changed on day 420.
fn read_again(status: ReadingStatus, read_at: i64) -> (ReadingState, Candidate, RemoteBook) {
    let state = ReadingState {
        status: Some(ReadingStatus::CurrentlyReading),
        reads: vec![
            record(1, Some(DAY), Some(10 * DAY), ReadOutcome::Finished),
            record(2, Some(400 * DAY), None, ReadOutcome::InProgress),
        ],
        changed_at: Some(Timestamp(400 * DAY)),
        ..ReadingState::default()
    };
    let (mut candidate, mut remote) = rated_on_both_sides(8, 8);
    candidate.local = service_state(&state, &Fixed(0));
    candidate.changed_at = state.changed_at;
    candidate.last_synced = Some(Timestamp(401 * DAY));
    candidate.base = Some(ServiceBase::new("", candidate.local.shown()));
    remote.state = BookState {
        status: Some(status),
        read_at: Some(Timestamp(read_at)),
        ..BookState::default()
    };
    remote.updated_at = Some(Timestamp(420 * DAY));
    (state, candidate, remote)
}

#[test]
fn a_new_date_read_of_a_book_that_is_read_again_waits_for_its_finish() {
    // The library cannot take the date while the read is open. The base keeps the date of
    // the library, so the next sync does not send that date over the new one.
    let (_, candidate, remote) = read_again(ReadingStatus::CurrentlyReading, 12 * DAY);
    let fake = Arc::new(FakeService::default());
    let service: Arc<dyn SyncService> = fake.clone();
    let outcomes = exchange_all(
        &service,
        &credentials(),
        vec![candidate],
        std::slice::from_ref(&remote),
        &mut Vec::new(),
    );
    assert!(outcomes[0].pull.is_none());
    let (_, mut next, _) = read_again(ReadingStatus::CurrentlyReading, 12 * DAY);
    next.base = outcomes[0]
        .base
        .clone()
        .map(|state| ServiceBase::new("", state));
    exchange_all(
        &service,
        &credentials(),
        vec![next],
        &[remote],
        &mut Vec::new(),
    );
    assert!(fake.pushed.lock().unwrap().is_empty());
}

#[test]
fn a_status_taken_in_place_of_the_status_of_the_library_brings_its_date_read() {
    // At the first sync the status of the library goes to the service. The user ticks the
    // other direction: the finish of the service comes with its day.
    let state = ReadingState {
        status: Some(ReadingStatus::CurrentlyReading),
        reads: vec![record(1, Some(5 * DAY), None, ReadOutcome::InProgress)],
        ..ReadingState::default()
    };
    let (_, mut candidate, remote) = read_again(ReadingStatus::Read, 12 * DAY);
    candidate.local = service_state(&state, &Fixed(0));
    candidate.last_synced = None;
    candidate.base = None;
    let remote = [remote];
    let fake = Arc::new(FakeService::default());
    let service: Arc<dyn SyncService> = fake.clone();
    let planned = plan_books(
        fake.as_ref(),
        &credentials(),
        vec![candidate],
        &remote,
        &HashMap::new(),
        &mut Vec::new(),
    );
    let change = planned[0].change.clone().unwrap();
    // The date of the service goes nowhere with the status of the library.
    let picked = change.picked().unwrap();
    assert_eq!(
        picked.fields(ServiceDirection::ToService),
        [ServiceField::Status]
    );
    assert_eq!(picked.fields(ServiceDirection::FromService), []);
    let from = change.linked(ServiceDirection::FromService, &ServiceField::Status);
    let chosen = change.only(&[], &from).unwrap();
    let mut report = ServiceSyncReport::default();
    let outcomes = exchange(&service, &credentials(), planned, &[chosen], &mut report);
    let (pulled, updated) = outcomes[0].pull.as_ref().expect("the status comes");
    let now = Timestamp(430 * DAY);
    let events = pull_events(BOOK, &state, pulled, *updated, now, &Fixed(0)).unwrap();
    assert_eq!(
        read_sets(&events),
        [(1, Some(Timestamp(5 * DAY)), Some(Timestamp(12 * DAY)))]
    );
}

#[test]
fn a_date_read_makes_the_read_of_a_read_book_that_has_none() {
    // An import from calibre gives a status without a read.
    let state = ReadingState {
        status: Some(ReadingStatus::Read),
        rating: Some(8),
        ..ReadingState::default()
    };
    let pulled = BookState {
        status: Some(ReadingStatus::Read),
        rating: Some(8),
        read_at: Some(Timestamp(12 * DAY)),
        ..BookState::default()
    };
    let events = pull_events(BOOK, &state, &pulled, None, Timestamp(DAY), &Fixed(0)).unwrap();
    assert_eq!(read_sets(&events), [(1, None, Some(Timestamp(12 * DAY)))]);
}

/// The reads of a book on "read" with `reads` after the date read of the service changes to
/// `read_at` and the rating to 9, and the date read of the library then.
fn after_a_new_date_read(
    reads: Vec<ReadRecord>,
    read_at: Timestamp,
) -> (Vec<ReadRecord>, Option<Timestamp>) {
    let state = ReadingState {
        status: Some(ReadingStatus::Read),
        reads,
        ..ReadingState::default()
    };
    let pulled = BookState {
        read_at: Some(read_at),
        rating: Some(9),
        ..service_state(&state, &Fixed(0))
    };
    let now = Timestamp(500 * 86_400_000);
    let events = pull_events(BOOK, &state, &pulled, Some(now), now, &Fixed(0)).unwrap();
    let after = reading::with_reads(&state, &events);
    let local = service_state(&after, &Fixed(0)).read_at;
    (after.reads, local)
}

#[test]
fn a_new_date_read_goes_to_the_read_that_ended_last_without_a_day() {
    let day = |day: i64| Some(day * 86_400_000);
    let read = |number, started, finished, rating| ReadRecord {
        rating,
        ..record(number, started, finished, ReadOutcome::Finished)
    };
    let at = |day: i64| Timestamp(day * 86_400_000);
    let first = read(1, day(1), day(10), Some(6));
    let second = read(2, day(400), None, None);
    let both = || vec![first.clone(), second.clone()];
    // The second read ended last: it gets the day and the rating, and the first keeps its own.
    assert_eq!(
        after_a_new_date_read(both(), at(425)),
        (
            vec![first.clone(), read(2, day(400), day(425), Some(9))],
            Some(at(425))
        )
    );
    // Day 12 is before the start of the second read: it corrects the day of the first. The
    // rating is still of the read that ended last.
    assert_eq!(
        after_a_new_date_read(both(), at(12)),
        (
            vec![
                read(1, day(1), day(12), Some(6)),
                read(2, day(400), None, Some(9))
            ],
            Some(at(12))
        )
    );
    // A day before the finish of the first read is no day of a read after it. If the second
    // read took it, the date read here would still be day 10, and the next sync would send
    // day 10 back.
    let no_start = read(2, None, None, None);
    assert_eq!(
        after_a_new_date_read(vec![first.clone(), no_start], at(8)),
        (
            vec![
                read(1, day(1), day(8), Some(6)),
                read(2, None, None, Some(9))
            ],
            Some(at(8))
        )
    );
    // The library has only a read that started later: the day is of a read that it does not
    // have.
    let only = read(1, day(400), None, Some(6));
    assert_eq!(
        after_a_new_date_read(vec![only.clone()], at(10)),
        (vec![only, read(2, None, day(10), Some(9))], Some(at(10)))
    );
}

/// A book that the user did not finish. The account has no exclusive shelf for that status.
fn not_finished() -> Candidate {
    let (mut candidate, _) = rated_on_both_sides(8, 8);
    candidate.local.status = Some(ReadingStatus::DidNotFinish);
    candidate.status_stays = true;
    candidate
}

fn change_with(candidate: Candidate, remote: &[RemoteBook]) -> Option<ServiceChange> {
    let mut planned = plan_books(
        &FakeService::default(),
        &credentials(),
        vec![candidate],
        remote,
        &HashMap::new(),
        &mut Vec::new(),
    );
    planned.remove(0).change
}

#[test]
fn a_status_that_the_account_cannot_keep_changes_only_with_a_tick() {
    // Last synced on "currently-reading". The book then went onto "read" on the service,
    // after the change in the library.
    let (_, mut remote) = rated_on_both_sides(8, 8);
    remote.updated_at = Some(Timestamp(300));
    let mut candidate = not_finished();
    let mut base = remote.state.shown();
    base.status = Some(ReadingStatus::CurrentlyReading);
    candidate.base = Some(ServiceBase::new("", base));
    let change = change_with(candidate, &[remote]).expect("a change");
    assert_eq!(change.to_service, None);
    assert_eq!(
        change.fields(ServiceDirection::FromService),
        [ServiceField::Status]
    );
    assert_eq!(change.picked(), None);
}

#[test]
fn a_book_that_was_never_on_the_service_is_not_removed_from_it() {
    // The last sync sent nothing: the account cannot keep the status.
    let mut candidate = not_finished();
    candidate.local.rating = None;
    let fake = Arc::new(FakeService::default());
    let service: Arc<dyn SyncService> = fake.clone();
    let mut outcomes = exchange_all(
        &service,
        &credentials(),
        vec![candidate],
        &[],
        &mut Vec::new(),
    );
    assert!(fake.pushed.lock().unwrap().is_empty());
    let base = outcomes.remove(0).base.expect("a base");

    // The user finishes the book after all.
    let (mut candidate, _) = rated_on_both_sides(8, 8);
    candidate.base = Some(ServiceBase::new("", base));
    let change = change_with(candidate, &[]).expect("a change");
    assert!(!change.removed);
    assert!(change.is_picked(ServiceDirection::ToService, &ServiceField::Status));
}
