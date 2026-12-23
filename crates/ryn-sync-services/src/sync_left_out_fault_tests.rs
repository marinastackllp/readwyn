//! A book whose ISBN search meets a fault of the network is left out of the review with the
//! message of the fault, never with the text of the error.

use super::*;

/// A reading service that loses the connection: at the ISBN search if `search`, else at the
/// push.
struct Lost {
    search: bool,
}

fn lost() -> SyncError {
    SyncError::Net {
        fault: ryn_http::NetFault::Lost,
        detail: "connection reset by peer".to_owned(),
    }
}

impl SyncService for Lost {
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
    fn find_remote_id(
        &self,
        _credentials: &Credentials,
        _isbn: &str,
    ) -> Result<Option<String>, SyncError> {
        if self.search {
            Err(lost())
        } else {
            Ok(Some("9".to_owned()))
        }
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
        _remote_id: &str,
        _remote: Option<&RemoteBook>,
        _local: &BookState,
    ) -> Result<(), SyncError> {
        if self.search { Ok(()) } else { Err(lost()) }
    }
}

fn dune() -> Candidate {
    Candidate {
        book: BookId(1),
        title: "Dune".to_owned(),
        remote_id: None,
        isbn: Some("9780441013593".to_owned()),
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

fn credentials() -> Credentials {
    Credentials {
        token: "token".to_owned(),
        secret: "secret".to_owned(),
    }
}

#[test]
fn a_book_whose_isbn_search_loses_the_connection_is_left_out_with_the_message_of_the_fault() {
    let candidate = Candidate {
        book: BookId(1),
        title: "Dune".to_owned(),
        remote_id: None,
        isbn: Some("9780441013593".to_owned()),
        local: BookState {
            status: Some(ReadingStatus::Read),
            ..BookState::default()
        },
        changed_at: Some(Timestamp(200)),
        last_synced: None,
        base: None,
        progress_sent: None,
        status_stays: false,
    };
    let credentials = Credentials {
        token: "token".to_owned(),
        secret: "secret".to_owned(),
    };
    let mut left_out = Vec::new();
    let planned = plan_books(
        &Lost { search: true },
        &credentials,
        vec![candidate],
        &[],
        &HashMap::new(),
        &mut left_out,
    );
    assert!(planned.is_empty());
    assert_eq!(left_out.len(), 1);
    assert_eq!(left_out[0].book, BookId(1));
    assert_eq!(
        left_out[0].reason,
        ryn_host::network::net_fault(ryn_http::NetFault::Lost).message()
    );
}

/// A push that loses the connection names its book with the message of the fault.
#[test]
fn a_push_that_loses_the_connection_names_its_book_with_the_message_of_the_fault() {
    let service: Arc<dyn SyncService> = Arc::new(Lost { search: false });
    let mut left_out = Vec::new();
    let planned = plan_books(
        service.as_ref(),
        &credentials(),
        vec![dune()],
        &[],
        &HashMap::new(),
        &mut left_out,
    );
    let chosen: Vec<_> = planned.iter().filter_map(|p| p.change.clone()).collect();
    let mut report = ServiceSyncReport::default();
    exchange(&service, &credentials(), planned, &chosen, &mut report);
    assert_eq!(report.failed.len(), 1, "{left_out:?}");
    assert_eq!(
        report.failed[0].reason,
        ryn_host::network::net_fault(ryn_http::NetFault::Lost).message()
    );
}
