//! A book file must not choose the remote book of a reading service.
//! "Add books" keeps no identifier of a reading service from a book file (`books.rs`).
//! The sync itself trusts the stored identifier: it comes from the calibre importer, an
//! edit by the user, a metadata fetch, or an earlier sync. These tests keep that trust,
//! so that a book with such an identifier still syncs.

use super::*;
use std::sync::Mutex;

/// A reading service that records the calls of the sync. It finds `found` for any ISBN.
struct FakeService {
    found: Option<String>,
    pushed: Mutex<Vec<String>>,
    looked_up: Mutex<Vec<String>>,
    /// Each push fails with the status 500.
    refuses: bool,
}

impl FakeService {
    fn new(found: Option<&str>) -> FakeService {
        FakeService {
            found: found.map(str::to_owned),
            pushed: Mutex::new(Vec::new()),
            looked_up: Mutex::new(Vec::new()),
            refuses: false,
        }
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
        Ok(self.found.clone())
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
        if self.refuses {
            return Err(SyncError::Status(500, "down".to_owned()));
        }
        self.pushed.lock().unwrap().push(remote_id.to_owned());
        Ok(())
    }
}

fn credentials() -> Credentials {
    Credentials {
        token: "token".to_owned(),
        secret: "secret".to_owned(),
    }
}

/// A read and rated book that never synced, with the stored remote id `remote_id`.
fn candidate(remote_id: Option<&str>, isbn: Option<&str>) -> Candidate {
    Candidate {
        book: BookId(1),
        title: String::new(),
        remote_id: remote_id.map(str::to_owned),
        isbn: isbn.map(str::to_owned),
        local: BookState {
            status: Some(ReadingStatus::Read),
            rating: Some(10),
            review: Some("Private thoughts.".to_owned()),
            ..BookState::default()
        },
        changed_at: Some(Timestamp(200)),
        last_synced: None,
        base: None,
        progress_sent: None,
        status_stays: false,
    }
}

fn remote(remote_id: &str) -> RemoteBook {
    RemoteBook {
        remote_id: remote_id.to_owned(),
        work_id: None,
        review_id: None,
        isbn13: None,
        title: "Book A".to_owned(),
        authors: vec!["Some Author".to_owned()],
        state: BookState::default(),
        review_cut: false,
        updated_at: Some(Timestamp(100)),
    }
}

#[test]
fn fix_a_stored_remote_id_without_an_isbn_is_sent() {
    // An identifier that the calibre importer kept, for a book that is off the user's
    // shelves, never synced, and has no ISBN.
    let fake = Arc::new(FakeService::new(Some("678")));
    let service: Arc<dyn SyncService> = fake.clone();
    let mut errors = Vec::new();
    let outcomes = exchange_all(
        &service,
        &credentials(),
        vec![candidate(Some("12345"), None)],
        &[],
        &mut errors,
    );
    assert!(errors.is_empty(), "{errors:?}");
    assert!(fake.looked_up.lock().unwrap().is_empty());
    assert_eq!(outcomes.len(), 1);
    assert_eq!(outcomes[0].remote_id.as_deref(), Some("12345"));
    assert!(!outcomes[0].new_identifier);
    assert_eq!(
        fake.pushed.lock().unwrap().clone(),
        vec!["12345".to_owned()]
    );
}

#[test]
fn fix_a_stored_remote_id_is_not_replaced_by_the_book_of_the_isbn() {
    // The ISBN lookup could give another edition: the identifier that the calibre user or
    // the owner chose stays.
    let fake = Arc::new(FakeService::new(Some("678")));
    let service: Arc<dyn SyncService> = fake.clone();
    let mut errors = Vec::new();
    let outcomes = exchange_all(
        &service,
        &credentials(),
        vec![candidate(Some("12345"), Some("9780000000111"))],
        &[],
        &mut errors,
    );
    assert!(errors.is_empty(), "{errors:?}");
    assert!(fake.looked_up.lock().unwrap().is_empty());
    assert_eq!(outcomes.len(), 1);
    assert_eq!(outcomes[0].remote_id.as_deref(), Some("12345"));
    assert!(!outcomes[0].new_identifier);
}

#[test]
fn fix_a_book_without_a_stored_remote_id_gets_the_book_of_the_isbn() {
    let fake = Arc::new(FakeService::new(Some("678")));
    let service: Arc<dyn SyncService> = fake.clone();
    let mut errors = Vec::new();
    let outcomes = exchange_all(
        &service,
        &credentials(),
        vec![candidate(None, Some("9780000000111"))],
        &[],
        &mut errors,
    );
    assert!(errors.is_empty(), "{errors:?}");
    assert_eq!(
        fake.looked_up.lock().unwrap().clone(),
        vec!["9780000000111".to_owned()]
    );
    assert_eq!(outcomes.len(), 1);
    assert_eq!(outcomes[0].remote_id.as_deref(), Some("678"));
    assert!(outcomes[0].new_identifier);
}

#[test]
fn fix_a_remote_id_on_the_users_shelves_needs_no_lookup() {
    let fake = Arc::new(FakeService::new(Some("678")));
    let service: Arc<dyn SyncService> = fake.clone();
    let mut errors = Vec::new();
    let outcomes = exchange_all(
        &service,
        &credentials(),
        vec![candidate(Some("12345"), Some("9780000000111"))],
        &[remote("12345")],
        &mut errors,
    );
    assert!(errors.is_empty(), "{errors:?}");
    assert!(fake.looked_up.lock().unwrap().is_empty());
    assert_eq!(outcomes.len(), 1);
    assert_eq!(outcomes[0].remote_id.as_deref(), Some("12345"));
    assert!(!outcomes[0].new_identifier);
}

#[test]
fn a_ticked_book_takes_the_remote_id_of_its_review_without_a_second_lookup() {
    // The review searched for the ISBN of the book: the sync takes the id that the user saw.
    let fake = Arc::new(FakeService::new(Some("678")));
    let known = HashMap::from([(BookId(1), "999".to_owned())]);
    let mut left_out = Vec::new();
    let planned = plan_books(
        fake.as_ref(),
        &credentials(),
        vec![candidate(None, Some("9780000000111"))],
        &[],
        &known,
        &mut left_out,
    );
    assert!(left_out.is_empty());
    assert!(fake.looked_up.lock().unwrap().is_empty());
    assert_eq!(planned.len(), 1);
    assert_eq!(planned[0].remote_id, "999");
    assert!(planned[0].new_identifier);
}

#[test]
fn a_change_that_differs_from_the_ticked_change_is_not_sent() {
    let fake = Arc::new(FakeService::new(None));
    let service: Arc<dyn SyncService> = fake.clone();
    let plan = |candidates: Vec<Candidate>| {
        let mut left_out = Vec::new();
        plan_books(
            service.as_ref(),
            &credentials(),
            candidates,
            &[],
            &HashMap::new(),
            &mut left_out,
        )
    };
    let reviewed = plan(vec![candidate(Some("12345"), None)]);
    let mut ticked = reviewed[0].change.clone().unwrap();
    // The user saw another rating: the book changed after the review.
    ticked.to_service.as_mut().unwrap().after.rating = Some(2);
    let mut report = ServiceSyncReport::default();
    let outcomes = exchange(
        &service,
        &credentials(),
        plan(vec![candidate(Some("12345"), None)]),
        &[ticked],
        &mut report,
    );
    assert!(outcomes.is_empty());
    assert_eq!(report.changed_after_review(), 1);
    assert_eq!(report.left_out[0].reason, ServiceLeftReason::Changed);
    assert_eq!(report.unticked, 0);
    assert!(fake.pushed.lock().unwrap().is_empty());
}

#[test]
fn a_change_without_a_tick_is_not_sent_and_counts() {
    let fake = Arc::new(FakeService::new(None));
    let service: Arc<dyn SyncService> = fake.clone();
    let mut left_out = Vec::new();
    let planned = plan_books(
        service.as_ref(),
        &credentials(),
        vec![candidate(Some("12345"), None)],
        &[],
        &HashMap::new(),
        &mut left_out,
    );
    let mut report = ServiceSyncReport::default();
    let outcomes = exchange(&service, &credentials(), planned, &[], &mut report);
    assert!(outcomes.is_empty());
    assert_eq!(report.unticked, 1);
    assert!(report.left_out.is_empty());
    assert!(fake.pushed.lock().unwrap().is_empty());
}

#[test]
fn a_push_that_fails_names_its_book_and_the_reason() {
    let fake = Arc::new(FakeService {
        refuses: true,
        ..FakeService::new(None)
    });
    let service: Arc<dyn SyncService> = fake.clone();
    let mut left_out = Vec::new();
    let mut book = candidate(Some("12345"), None);
    book.title = "Book A".to_owned();
    let planned = plan_books(
        service.as_ref(),
        &credentials(),
        vec![book],
        &[],
        &HashMap::new(),
        &mut left_out,
    );
    let chosen: Vec<_> = planned.iter().filter_map(|p| p.change.clone()).collect();
    let mut report = ServiceSyncReport::default();
    let outcomes = exchange(&service, &credentials(), planned, &chosen, &mut report);
    assert_eq!(outcomes.len(), 1);
    assert!(outcomes[0].base.is_none());
    assert!(!outcomes[0].complete);
    assert!(report.pushed.is_empty());
    assert_eq!(report.failed.len(), 1);
    assert_eq!(report.failed[0].book, BookId(1));
    assert_eq!(report.failed[0].title, "Book A");
    // The reason gives the words of the app, not the status of the service.
    assert_eq!(
        report.failed[0].reason,
        ryn_text::text!("core-service-failed", service = "Fake"),
        "{:?}",
        report.failed
    );
    assert_eq!(report.errors.len(), 1);
}
