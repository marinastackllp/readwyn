//! A book without an identifier of the service links to the edition that a shelf of the
//! account already has, if the ISBN search finds another edition of the same work.

use super::*;
use std::sync::Mutex;

/// A reading service whose ISBN search finds `found`, and whose works are `works`.
struct FakeService {
    found: Option<String>,
    works: HashMap<String, String>,
    /// The search of the works fails with this status.
    works_fail: Option<u16>,
    /// The book ids of each call of `work_ids`.
    asked: Mutex<Vec<Vec<String>>>,
    /// Each push: the remote id and the status.
    pushed: Mutex<Vec<(String, Option<ReadingStatus>)>>,
}

impl FakeService {
    fn new(found: Option<&str>, works: &[(&str, &str)]) -> FakeService {
        FakeService {
            found: found.map(str::to_owned),
            works: works
                .iter()
                .map(|(book, work)| ((*book).to_owned(), (*work).to_owned()))
                .collect(),
            works_fail: None,
            asked: Mutex::new(Vec::new()),
            pushed: Mutex::new(Vec::new()),
        }
    }

    fn asked(&self) -> Vec<Vec<String>> {
        self.asked.lock().unwrap().clone()
    }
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
    fn begin_auth(&self) -> Result<PendingAuth, SyncError> {
        Err(SyncError::NotConnected)
    }
    fn finish_auth(&self, _pending: &PendingAuth) -> Result<Credentials, SyncError> {
        Err(SyncError::NotConnected)
    }
    fn find_remote_id(&self, _: &Credentials, _isbn: &str) -> Result<Option<String>, SyncError> {
        Ok(self.found.clone())
    }
    fn work_ids(
        &self,
        _: &Credentials,
        book_ids: &[String],
    ) -> Result<HashMap<String, String>, SyncError> {
        self.asked.lock().unwrap().push(book_ids.to_vec());
        if let Some(status) = self.works_fail {
            return Err(SyncError::Status(status, "down".to_owned()));
        }
        Ok(book_ids
            .iter()
            .filter_map(|id| self.works.get(id).map(|w| (id.clone(), w.clone())))
            .collect())
    }
    fn fetch_library(&self, _: &Credentials) -> Result<Vec<RemoteBook>, SyncError> {
        Ok(Vec::new())
    }
    fn push(
        &self,
        _: &Credentials,
        remote_id: &str,
        _: Option<&RemoteBook>,
        local: &BookState,
    ) -> Result<(), SyncError> {
        let push = (remote_id.to_owned(), local.status);
        self.pushed.lock().unwrap().push(push);
        Ok(())
    }
    fn send_progress(&self, _: &Credentials, _: &str, _: u8) -> Result<(), SyncError> {
        Ok(())
    }
}

fn credentials() -> Credentials {
    Credentials {
        token: "token".to_owned(),
        secret: "secret".to_owned(),
    }
}

/// A read and rated book without an identifier of the service, with the ISBN of edition B.
fn edition_b_in_the_library() -> Candidate {
    Candidate {
        book: BookId(1),
        title: "Piranesi".to_owned(),
        remote_id: None,
        isbn: Some("9780000000222".to_owned()),
        local: BookState {
            status: Some(ReadingStatus::Read),
            rating: Some(8),
            ..BookState::default()
        },
        changed_at: Some(Timestamp(200)),
        last_synced: None,
        base: None,
        progress_sent: None,
        status_stays: false,
    }
}

/// Edition `remote_id` on the shelf "read" of the account, of the work `work_id`.
fn on_a_shelf(remote_id: &str, work_id: Option<&str>) -> RemoteBook {
    RemoteBook {
        remote_id: remote_id.to_owned(),
        work_id: work_id.map(str::to_owned),
        review_id: Some("9001".to_owned()),
        isbn13: Some("9780000000111".to_owned()),
        title: "Piranesi".to_owned(),
        authors: vec!["Susanna Clarke".to_owned()],
        state: BookState {
            status: Some(ReadingStatus::Read),
            ..BookState::default()
        },
        review_cut: false,
        updated_at: Some(Timestamp(100)),
    }
}

fn plan<'a>(
    service: &FakeService,
    remote: &'a [RemoteBook],
    left_out: &mut Vec<ServiceLeftOut>,
) -> Vec<Planned<'a>> {
    plan_books(
        service,
        &credentials(),
        vec![edition_b_in_the_library()],
        remote,
        &HashMap::new(),
        left_out,
    )
}

#[test]
fn a_book_links_to_the_edition_of_its_work_on_a_shelf_and_adds_no_other_edition() {
    // The shelf has edition A (100) of work 7. The ISBN of the library finds edition B
    // (200) of the same work.
    let fake = FakeService::new(Some("200"), &[("200", "7")]);
    let remote = [on_a_shelf("100", Some("7"))];
    let mut left_out = Vec::new();
    let planned = plan(&fake, &remote, &mut left_out);
    assert!(left_out.is_empty(), "{left_out:?}");
    assert_eq!(planned.len(), 1);
    assert_eq!(planned[0].remote_id, "100");
    assert!(planned[0].new_identifier);
    assert_eq!(
        planned[0].remote_book.map(|r| r.remote_id.as_str()),
        Some("100")
    );
    // The review shows the changes against edition A: an update, no "Add".
    let change = planned[0].change.as_ref().unwrap();
    assert_eq!(change.remote_id, "100");
    let to_service = change.to_service.as_ref().unwrap();
    assert!(to_service.before.is_some());
    assert_eq!(to_service.after.rating, Some(8));
    // The work of edition A came with the shelves: only edition B was asked.
    assert_eq!(fake.asked(), vec![vec!["200".to_owned()]]);
}

#[test]
fn the_work_of_a_shelved_edition_that_the_shelves_do_not_name_is_asked_once() {
    let fake = FakeService::new(Some("200"), &[("200", "7"), ("100", "7"), ("101", "8")]);
    let remote = [on_a_shelf("100", None), on_a_shelf("101", None)];
    let mut left_out = Vec::new();
    let planned = plan(&fake, &remote, &mut left_out);
    assert!(left_out.is_empty(), "{left_out:?}");
    assert_eq!(planned[0].remote_id, "100");
    let mut asked: Vec<String> = fake.asked().concat();
    asked.sort();
    assert_eq!(asked, ["100", "101", "200"]);
}

#[test]
fn without_the_work_on_a_shelf_the_book_links_to_the_edition_of_the_isbn_search() {
    // The API lists the editions of a work only with an extra permission
    // (`docs/information/conversion.md`, "Decisions of the owner"): the edition of the ISBN
    // search stays.
    let fake = FakeService::new(Some("200"), &[("200", "7")]);
    let remote = [on_a_shelf("300", Some("9"))];
    let mut left_out = Vec::new();
    let planned = plan(&fake, &remote, &mut left_out);
    assert!(left_out.is_empty(), "{left_out:?}");
    assert_eq!(planned.len(), 1);
    assert_eq!(planned[0].remote_id, "200");
    assert!(planned[0].remote_book.is_none());
    let change = planned[0].change.as_ref().unwrap();
    assert!(change.to_service.as_ref().unwrap().before.is_none());
}

#[test]
fn a_book_whose_work_is_not_known_links_to_the_edition_of_the_isbn_search() {
    let fake = FakeService::new(Some("200"), &[]);
    let remote = [on_a_shelf("100", Some("7"))];
    let mut left_out = Vec::new();
    let planned = plan(&fake, &remote, &mut left_out);
    assert!(left_out.is_empty(), "{left_out:?}");
    assert_eq!(planned[0].remote_id, "200");
}

#[test]
fn a_fault_of_the_search_of_the_works_leaves_the_book_out() {
    // Without its work, the sync cannot know that the shelf has no edition of it: an "Add"
    // could make a second edition on the account.
    let mut fake = FakeService::new(Some("200"), &[]);
    fake.works_fail = Some(500);
    let remote = [on_a_shelf("100", Some("7"))];
    let mut left_out = Vec::new();
    let planned = plan(&fake, &remote, &mut left_out);
    assert!(planned.is_empty());
    assert_eq!(left_out.len(), 1);
    assert_eq!(left_out[0].book, BookId(1));
    assert_eq!(
        left_out[0].reason,
        ryn_text::text!("core-service-failed", service = "Fake")
    );
}

#[test]
fn an_edition_of_the_isbn_search_on_a_shelf_or_none_asks_for_no_work() {
    let fake = FakeService::new(Some("100"), &[("100", "7")]);
    let remote = [on_a_shelf("100", None)];
    let mut left_out = Vec::new();
    let planned = plan(&fake, &remote, &mut left_out);
    assert_eq!(planned[0].remote_id, "100");
    let none = FakeService::new(None, &[]);
    let planned = plan(&none, &remote, &mut left_out);
    assert!(planned.is_empty());
    assert!(left_out.is_empty(), "{left_out:?}");
    assert!(fake.asked().is_empty());
    assert!(none.asked().is_empty());
}

/// Edition A of the library: it synced with edition 100, which is on `status` on both sides.
fn edition_a_in_the_library(status: ReadingStatus) -> (Candidate, RemoteBook) {
    let mut shelved = on_a_shelf("100", Some("7"));
    shelved.state.status = Some(status);
    let candidate = Candidate {
        book: BookId(2),
        remote_id: Some("100".to_owned()),
        isbn: Some("9780000000111".to_owned()),
        local: shelved.state.clone(),
        last_synced: Some(Timestamp(150)),
        base: Some(ServiceBase::new("", shelved.state.shown())),
        ..edition_b_in_the_library()
    };
    (candidate, shelved)
}

/// The library has two editions of a work, and the account has one: the edition of the book
/// that synced with it. The other book has an earlier place in the library, and links to the
/// same edition by the search of its ISBN, by its own ISBN, or by its identifier.
#[test]
fn two_books_of_the_library_never_sync_with_one_book_of_the_service() {
    let to_read = |remote_id: Option<&str>, isbn: &str| Candidate {
        remote_id: remote_id.map(str::to_owned),
        isbn: Some(isbn.to_owned()),
        local: BookState {
            status: Some(ReadingStatus::ToRead),
            ..BookState::default()
        },
        ..edition_b_in_the_library()
    };
    for second in [
        to_read(None, "9780000000222"),
        to_read(None, "9780000000111"),
        to_read(Some("100"), "9780000000222"),
    ] {
        let link = (second.remote_id.clone(), second.isbn.clone());
        let fake = Arc::new(FakeService::new(Some("200"), &[("200", "7")]));
        let service: Arc<dyn SyncService> = fake.clone();
        let (first, shelved) = edition_a_in_the_library(ReadingStatus::CurrentlyReading);
        let mut errors = Vec::new();
        let outcomes = exchange_all(
            &service,
            &credentials(),
            vec![second, first],
            &[shelved],
            &mut errors,
        );
        // Edition 100 stays on "currently-reading", and only its own book syncs with it.
        assert_eq!(*fake.pushed.lock().unwrap(), [], "{link:?}");
        let synced: Vec<BookId> = outcomes.iter().map(|o| o.book).collect();
        assert_eq!(synced, [BookId(2)], "{link:?}");
        // The other book is left out with its reason.
        assert_eq!(errors.len(), 1, "{link:?}: {errors:?}");
    }
}

/// Two copies of a book with one ISBN, new to the service: the copy with the reading data
/// syncs, also if it is the later one, and the copy without data is no failure.
#[test]
fn of_two_copies_the_copy_with_reading_data_syncs() {
    let fake = FakeService::new(None, &[]);
    let remote = [on_a_shelf("100", None)];
    let copy = |book: u64, local: BookState| Candidate {
        book: BookId(book),
        isbn: Some("9780000000111".to_owned()),
        local,
        ..edition_b_in_the_library()
    };
    let rated = edition_b_in_the_library().local;
    let mut left_out = Vec::new();
    let planned = plan_books(
        &fake,
        &credentials(),
        vec![copy(1, BookState::default()), copy(2, rated)],
        &remote,
        &HashMap::new(),
        &mut left_out,
    );
    let books: Vec<BookId> = planned.iter().map(|p| p.candidate.book).collect();
    assert_eq!(books, [BookId(2)]);
    assert!(left_out.is_empty(), "{left_out:?}");
}

/// A copy without reading data synced before: it kept an empty base. It never keeps the copy
/// that the user read out of the sync, whether the service has the book or not.
#[test]
fn a_copy_that_synced_without_reading_data_keeps_no_other_copy_out() {
    let fake = FakeService::new(None, &[]);
    let copy = |book: u64, local: BookState, base: Option<ServiceBookState>| Candidate {
        book: BookId(book),
        remote_id: Some("100".to_owned()),
        local,
        last_synced: base.is_some().then_some(Timestamp(150)),
        base: base.map(|state| ServiceBase::new("", state)),
        ..edition_b_in_the_library()
    };
    let rated = edition_b_in_the_library().local;
    let sent = rated.shown();
    let empty = || Some(ServiceBookState::default());
    let shelved = [on_a_shelf("100", None)];
    let cases: [(Vec<Candidate>, &[RemoteBook]); 2] = [
        // The other copy never synced, and the service does not have the book.
        (
            vec![
                copy(1, BookState::default(), empty()),
                copy(2, rated.clone(), None),
            ],
            &[],
        ),
        // The other copy synced since. The first copy got a rating later, and does not take
        // its place.
        (
            vec![copy(1, rated.clone(), empty()), copy(2, rated, Some(sent))],
            &shelved,
        ),
    ];
    for (candidates, remote) in cases {
        let planned = plan_books(
            &fake,
            &credentials(),
            candidates,
            remote,
            &HashMap::new(),
            &mut Vec::new(),
        );
        let books: Vec<BookId> = planned.iter().map(|p| p.candidate.book).collect();
        assert_eq!(books, [BookId(2)]);
    }
}
