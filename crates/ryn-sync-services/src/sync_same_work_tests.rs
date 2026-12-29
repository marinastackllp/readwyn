use super::*;
use std::sync::Mutex;

pub(super) struct FakeService {
    found: Option<String>,
    works: HashMap<String, String>,
    search_fails: bool,
    index_of_failing_works_request: Option<usize>,
    asked: Mutex<Vec<Vec<String>>>,
    pub(super) pushed: Mutex<Vec<(String, Option<ReadingStatus>)>>,
    switched: Mutex<Vec<(String, String)>>,
    push_fails: bool,
}

impl FakeService {
    pub(super) fn new(found: Option<&str>, works: &[(&str, &str)]) -> FakeService {
        FakeService {
            found: found.map(str::to_owned),
            works: works
                .iter()
                .map(|(book, work)| ((*book).to_owned(), (*work).to_owned()))
                .collect(),
            search_fails: false,
            index_of_failing_works_request: None,
            asked: Mutex::new(Vec::new()),
            pushed: Mutex::new(Vec::new()),
            switched: Mutex::new(Vec::new()),
            push_fails: false,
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
        if self.search_fails {
            return Err(SyncError::Net {
                fault: ryn_sync::NetFault::Lost,
                detail: "connection reset by peer".to_owned(),
            });
        }
        Ok(self.found.clone())
    }
    fn work_ids(
        &self,
        _: &Credentials,
        book_ids: &[String],
    ) -> Result<HashMap<String, String>, SyncError> {
        let mut asked = self.asked.lock().unwrap();
        asked.push(book_ids.to_vec());
        if self.index_of_failing_works_request == Some(asked.len() - 1) {
            return Err(SyncError::Status(500, "down".to_owned()));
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
        if self.push_fails {
            return Err(SyncError::Status(500, "down".to_owned()));
        }
        let push = (remote_id.to_owned(), local.status);
        self.pushed.lock().unwrap().push(push);
        Ok(())
    }
    fn edition(&self, _: &Credentials, id: &str) -> Result<Option<ServiceEdition>, SyncError> {
        Ok(Some(ServiceEdition {
            id: id.to_owned(),
            title: format!("Edition {id}"),
            isbn: None,
        }))
    }
    fn switch_edition(
        &self,
        _: &Credentials,
        entry: &RemoteBook,
        to: &str,
    ) -> Result<(), SyncError> {
        let switch = (entry.remote_id.clone(), to.to_owned());
        self.switched.lock().unwrap().push(switch);
        Ok(())
    }
    fn send_progress(&self, _: &Credentials, _: &str, _: u8) -> Result<(), SyncError> {
        Ok(())
    }
}

pub(super) fn credentials() -> Credentials {
    Credentials {
        token: "token".to_owned(),
        secret: "secret".to_owned(),
    }
}

pub(super) fn edition_b_in_the_library() -> Candidate {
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
        last_read_has_no_day: false,
    }
}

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
        exclusive_shelf: None,
        review_cut: false,
        read_count: 0,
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
        &Known::default(),
        left_out,
    )
}

#[test]
fn a_book_links_to_the_edition_of_its_work_on_a_shelf_and_adds_no_other_edition() {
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
    let change = planned[0].change.as_ref().unwrap();
    assert_eq!(change.remote_id, "100");
    let to_service = change.to_service.as_ref().unwrap();
    assert!(to_service.before.is_some());
    assert_eq!(to_service.after.rating, Some(8));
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
    let another_work = [("200", "7")];
    for (works, shelved) in [(&another_work[..], "9"), (&[], "7")] {
        let fake = FakeService::new(Some("200"), works);
        let remote = [on_a_shelf("300", Some(shelved))];
        let mut left_out = Vec::new();
        let planned = plan(&fake, &remote, &mut left_out);
        assert!(left_out.is_empty(), "{left_out:?}");
        assert_eq!(planned.len(), 1);
        assert_eq!(planned[0].remote_id, "200");
        assert!(planned[0].remote_book.is_none());
        let change = planned[0].change.as_ref().unwrap();
        assert!(change.to_service.as_ref().unwrap().before.is_none());
    }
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
        assert_eq!(*fake.pushed.lock().unwrap(), [], "{link:?}");
        let synced: Vec<BookId> = outcomes.iter().map(|o| o.book).collect();
        assert_eq!(synced, [BookId(2)], "{link:?}");
        assert_eq!(errors.len(), 1, "{link:?}: {errors:?}");
    }
}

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
        &Known::default(),
        &mut left_out,
    );
    let books: Vec<BookId> = planned.iter().map(|p| p.candidate.book).collect();
    assert_eq!(books, [BookId(2)]);
    assert!(left_out.is_empty(), "{left_out:?}");
}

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
        (
            vec![
                copy(1, BookState::default(), empty()),
                copy(2, rated.clone(), None),
            ],
            &[],
        ),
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
            &Known::default(),
            &mut Vec::new(),
        );
        let books: Vec<BookId> = planned.iter().map(|p| p.candidate.book).collect();
        assert_eq!(books, [BookId(2)]);
    }
}

#[test]
fn the_preview_counts_the_books_with_reading_data_that_the_service_does_not_have() {
    let book = |id: u64, isbn: Option<&str>| Candidate {
        book: BookId(id),
        isbn: isbn.map(str::to_owned),
        ..edition_b_in_the_library()
    };
    let without_data = Candidate {
        local: BookState::default(),
        ..book(3, None)
    };
    let on_the_service = Candidate {
        remote_id: Some("100".to_owned()),
        ..book(4, None)
    };
    let candidates = vec![
        book(1, Some("9780000000222")),
        book(2, None),
        without_data,
        on_the_service,
    ];
    let with_data = books_with_reading_data(&candidates);
    let fake = FakeService::new(None, &[]);
    let mut left_out = Vec::new();
    let planned = plan_books(
        &fake,
        &credentials(),
        candidates,
        &[],
        &Known::default(),
        &mut left_out,
    );
    let found = preview(&planned, left_out, with_data);
    assert_eq!(found.changes.len(), 1);
    assert!(found.left_out.is_empty(), "{:?}", found.left_out);
    assert_eq!(found.unmatched, 2);
}

fn with_the_id_of_edition_b(local: BookState) -> Candidate {
    Candidate {
        remote_id: Some("200".to_owned()),
        local,
        ..edition_b_in_the_library()
    }
}

fn only(status: ReadingStatus) -> BookState {
    BookState {
        status: Some(status),
        ..BookState::default()
    }
}

fn to_read_on_a_shelf() -> RemoteBook {
    RemoteBook {
        state: only(ReadingStatus::ToRead),
        ..on_a_shelf("100", Some("7"))
    }
}

fn plan_one<'a>(
    service: &FakeService,
    candidate: Candidate,
    remote: &'a [RemoteBook],
) -> Vec<Planned<'a>> {
    let mut left_out = Vec::new();
    let planned = plan_books(
        service,
        &credentials(),
        vec![candidate],
        remote,
        &Known::default(),
        &mut left_out,
    );
    assert!(left_out.is_empty(), "{left_out:?}");
    planned
}

fn edition_is_ticked(change: &ServiceChange) -> bool {
    change.is_picked(ServiceDirection::ToService, &ServiceField::Edition)
}

#[test]
fn a_book_with_the_id_of_another_edition_offers_the_switch_and_adds_no_book() {
    let fake = FakeService::new(None, &[("200", "7")]);
    let remote = [to_read_on_a_shelf()];
    let candidate = with_the_id_of_edition_b(only(ReadingStatus::ToRead));
    let planned = plan_one(&fake, candidate, &remote);
    let change = planned[0].change.as_ref().unwrap();
    assert_eq!(
        change.fields(ServiceDirection::ToService),
        [ServiceField::Edition]
    );
    assert_eq!(change.fields(ServiceDirection::FromService), []);
    let to = change.to_service.as_ref().unwrap();
    let edition = |state: &ServiceBookState| state.edition.clone().map(|e| (e.id, e.title));
    assert_eq!(
        to.before.as_ref().and_then(edition),
        Some(("100".to_owned(), "Piranesi".to_owned()))
    );
    assert_eq!(
        edition(&to.after),
        Some(("200".to_owned(), "Edition 200".to_owned()))
    );
    assert!(edition_is_ticked(change));
    assert!(!change.leaves_reads);
}

#[test]
fn the_ticked_switch_moves_the_entry_and_the_other_changes_go_to_the_new_edition() {
    let fake = Arc::new(FakeService::new(None, &[("200", "7")]));
    let service: Arc<dyn SyncService> = fake.clone();
    let mut errors = Vec::new();
    let outcomes = exchange_all(
        &service,
        &credentials(),
        vec![with_the_id_of_edition_b(only(ReadingStatus::Read))],
        &[to_read_on_a_shelf()],
        &mut errors,
    );
    assert!(errors.is_empty(), "{errors:?}");
    let switch = ("100".to_owned(), "200".to_owned());
    assert_eq!(*fake.switched.lock().unwrap(), [switch]);
    let push = ("200".to_owned(), Some(ReadingStatus::Read));
    assert_eq!(*fake.pushed.lock().unwrap(), [push]);
    assert_eq!(outcomes[0].remote_id.as_deref(), Some("200"));
    let base = outcomes[0].base.as_ref().unwrap();
    assert_eq!(base.status, Some(ReadingStatus::Read));
    assert_eq!(base.edition, None);
    assert!(outcomes[0].complete);
}

fn exchange_with(
    fake: &Arc<FakeService>,
    remote: &[RemoteBook],
    fields: &[ServiceField],
) -> (Vec<Outcome>, ServiceSyncReport) {
    let service: Arc<dyn SyncService> = fake.clone();
    let candidate = with_the_id_of_edition_b(only(ReadingStatus::Read));
    let planned = plan_one(fake, candidate, remote);
    let change = planned[0].change.as_ref().unwrap();
    let chosen = vec![change.only(fields, &[]).unwrap()];
    let mut report = ServiceSyncReport::default();
    let outcomes = exchange(&service, &credentials(), planned, &chosen, &mut report);
    (outcomes, report)
}

#[test]
fn without_the_tick_of_the_switch_the_changes_go_to_the_edition_on_the_shelf() {
    let fake = Arc::new(FakeService::new(None, &[("200", "7")]));
    let remote = [to_read_on_a_shelf()];
    let (outcomes, report) = exchange_with(&fake, &remote, &[ServiceField::Status]);
    assert_eq!(*fake.switched.lock().unwrap(), []);
    let push = ("100".to_owned(), Some(ReadingStatus::Read));
    assert_eq!(*fake.pushed.lock().unwrap(), [push]);
    assert_eq!(outcomes[0].remote_id.as_deref(), Some("200"));
    assert_eq!(report.unticked, 1);
    let mut copy = copy_of(&remote);
    copy_after_pushes(&mut copy, &outcomes);
    assert_eq!(copy.books.len(), 1);
    assert_eq!(copy.books[0].remote_id, "100");
    assert_eq!(copy.books[0].state.status, Some(ReadingStatus::Read));
}

fn copy_of(books: &[RemoteBook]) -> RemoteCopy {
    RemoteCopy {
        account: "1".to_owned(),
        books: books.to_vec(),
        shelf_counts: Default::default(),
        full_read_at: Timestamp(0),
        read_at: Timestamp(0),
    }
}

#[test]
fn a_switch_stays_done_if_the_other_changes_fail_after_it() {
    let mut fake = FakeService::new(None, &[("200", "7")]);
    fake.push_fails = true;
    let fake = Arc::new(fake);
    let remote = [to_read_on_a_shelf()];
    let both = [ServiceField::Edition, ServiceField::Status];
    let (outcomes, report) = exchange_with(&fake, &remote, &both);
    let to = |change: &ServiceChange| change.fields(ServiceDirection::ToService);
    let done = outcomes[0].done.as_ref().unwrap();
    assert_eq!(to(done), [ServiceField::Edition]);
    assert_eq!(report.left_out.len(), 1);
    assert_eq!(to(&report.left_out[0].change), [ServiceField::Status]);
    assert!(!outcomes[0].complete);
    let mut copy = copy_of(&remote);
    copy_after_pushes(&mut copy, &outcomes);
    assert_eq!(copy.books.len(), 1);
    assert_eq!(copy.books[0].remote_id, "200");
    assert_eq!(copy.books[0].title, "Edition 200");
    assert_eq!(copy.books[0].state.status, Some(ReadingStatus::ToRead));
}

#[test]
fn a_switch_that_hides_reads_says_so_and_starts_without_a_tick() {
    let shelved = |status, read_count| RemoteBook {
        state: only(status),
        read_count,
        ..on_a_shelf("100", Some("7"))
    };
    for (status, reads, warns, ticked) in [
        (ReadingStatus::ToRead, 0, false, true),
        (ReadingStatus::Read, 0, false, true),
        (ReadingStatus::Read, 1, true, true),
        (ReadingStatus::Read, 2, true, false),
        (ReadingStatus::CurrentlyReading, 1, true, false),
    ] {
        let fake = FakeService::new(None, &[("200", "7")]);
        let remote = [shelved(status, reads)];
        let planned = plan_one(&fake, with_the_id_of_edition_b(only(status)), &remote);
        let change = planned[0].change.as_ref().unwrap();
        assert_eq!(change.leaves_reads, warns, "{status:?} {reads}");
        assert_eq!(edition_is_ticked(change), ticked, "{status:?} {reads}");
    }
}

#[test]
fn an_edition_that_the_user_switched_on_the_service_is_no_removed_book() {
    let fake = FakeService::new(None, &[("200", "7")]);
    let remote = [to_read_on_a_shelf()];
    let state = only(ReadingStatus::ToRead);
    let synced = Candidate {
        last_synced: Some(Timestamp(150)),
        base: Some(ServiceBase::new("", state.shown())),
        ..with_the_id_of_edition_b(state)
    };
    let planned = plan_one(&fake, synced, &remote);
    let change = planned[0].change.as_ref().unwrap();
    assert!(!change.removed);
    assert!(!edition_is_ticked(change));
}

#[test]
fn no_switch_is_offered_for_an_edition_that_another_book_of_the_library_has() {
    let fake = FakeService::new(None, &[("200", "7")]);
    let (first, shelved) = edition_a_in_the_library(ReadingStatus::Read);
    let second = with_the_id_of_edition_b(only(ReadingStatus::Read));
    let remote = [shelved];
    let planned = plan_books(
        &fake,
        &credentials(),
        vec![second, first],
        &remote,
        &Known::default(),
        &mut Vec::new(),
    );
    let of_second = planned.iter().find(|p| p.remote_id == "200").unwrap();
    assert!(of_second.remote_book.is_none());
    let to = of_second.change.as_ref().unwrap().to_service.as_ref();
    assert!(to.unwrap().after.edition.is_none());
}

#[test]
fn a_fault_of_a_search_leaves_the_book_out_with_the_message_of_the_fault() {
    let failed = ryn_text::text!("core-service-failed", service = "Fake");
    let lost = ryn_text::text!("fault-network-lost").to_owned();
    let by_isbn = edition_b_in_the_library;
    let by_id = || with_the_id_of_edition_b(only(ReadingStatus::Read));
    let works = [("200", "7")];
    let found = || FakeService::new(Some("200"), &works);
    for (what, fake, candidate, work_on_the_shelf, reason) in [
        (
            "the search of the ISBN",
            FakeService {
                search_fails: true,
                ..found()
            },
            by_isbn(),
            Some("7"),
            &lost,
        ),
        (
            "the work of the book of the ISBN",
            FakeService {
                index_of_failing_works_request: Some(0),
                ..found()
            },
            by_isbn(),
            Some("7"),
            &failed,
        ),
        (
            "the works of the books on the shelves",
            FakeService {
                index_of_failing_works_request: Some(1),
                ..found()
            },
            by_isbn(),
            None,
            &failed,
        ),
        (
            "the work of the stored id",
            FakeService {
                index_of_failing_works_request: Some(0),
                ..found()
            },
            by_id(),
            Some("7"),
            &failed,
        ),
    ] {
        let remote = [on_a_shelf("100", work_on_the_shelf)];
        let mut left_out = Vec::new();
        let planned = plan_books(
            &fake,
            &credentials(),
            vec![candidate],
            &remote,
            &Known::default(),
            &mut left_out,
        );
        assert!(planned.is_empty(), "{what}");
        assert_eq!(left_out.len(), 1, "{what}");
        assert_eq!(left_out[0].book, BookId(1), "{what}");
        assert_eq!(left_out[0].reason, *reason, "{what}");
    }
}
