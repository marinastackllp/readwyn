//! The errors of a reading service under a fault of the network, and the finish of a
//! connection that two copies of the app run.

use super::*;
use parking_lot::Mutex;
use ryn_secrets::MemorySecrets;
use ryn_sync::{NetFault, PendingAuth};
use std::sync::atomic::{AtomicUsize, Ordering};

#[test]
fn a_fault_of_the_network_of_a_service_gives_the_message_of_the_fault() {
    for (fault, message) in [
        (NetFault::Lost, text!("fault-network-lost")),
        (NetFault::Slow, text!("fault-network-slow")),
        (NetFault::NoName, text!("fault-network-offline")),
        (NetFault::Portal, text!("fault-network-portal")),
    ] {
        let error = SyncError::Net {
            fault,
            detail: "network error: io: Connection reset by peer (os error 104)".to_owned(),
        };
        assert_eq!(sync_words("Goodreads", &error), message);
        let error = sync_error("Goodreads")(error);
        assert_eq!(error.message, message);
        // A service that does not answer is no loss of the server (`web_fault_error`).
        assert_eq!(error.kind, ErrorKind::Other);
    }
}

#[test]
fn another_error_of_a_service_keeps_its_words() {
    let error = sync_error("Goodreads")(SyncError::Parse(
        "the review list has no reviews".to_owned(),
    ));
    assert_eq!(error.kind, ErrorKind::Other);
    // The message gives the words of the app, not the detail of the parse.
    assert_eq!(
        error.message,
        ryn_text::text!("core-service-unreadable", service = "Goodreads")
    );
    assert!(!error.message.contains("the review list has no reviews"));
    let error = sync_error("Goodreads")(SyncError::Status(500, "down".to_owned()));
    // A service that answers with an error is no loss of the server either.
    assert_eq!(error.kind, ErrorKind::Other);
}

/// A reading service whose exchange of the tokens takes some time, as a request does.
#[derive(Default)]
struct SlowService {
    exchanges: AtomicUsize,
    fails: bool,
}

impl SyncService for SlowService {
    fn id(&self) -> &'static str {
        "slow"
    }

    fn name(&self) -> &'static str {
        "Slow"
    }

    fn identifier_scheme(&self) -> &'static str {
        "slow"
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
        Ok(pending())
    }

    fn finish_auth(&self, _pending: &PendingAuth) -> Result<Credentials, SyncError> {
        self.exchanges.fetch_add(1, Ordering::SeqCst);
        std::thread::sleep(std::time::Duration::from_millis(100));
        if self.fails {
            return Err(SyncError::Net {
                fault: NetFault::Lost,
                detail: "Peer disconnected".to_owned(),
            });
        }
        Ok(Credentials {
            token: "token".to_owned(),
            secret: "secret".to_owned(),
        })
    }

    fn find_remote_id(
        &self,
        _credentials: &Credentials,
        _isbn: &str,
    ) -> Result<Option<String>, SyncError> {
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
        _remote_id: &str,
        _remote: Option<&RemoteBook>,
        _local: &BookState,
    ) -> Result<(), SyncError> {
        Ok(())
    }
}

fn pending() -> PendingAuth {
    PendingAuth {
        url: "https://example.com/authorize".to_owned(),
        token: "request-token".to_owned(),
        secret: "request-secret".to_owned(),
    }
}

const NOW: Timestamp = Timestamp(1_800_000_000_000);

/// A secret store that keeps a started connection of `service`.
fn with_a_start(service: &SlowService) -> MemorySecrets {
    let secrets = MemorySecrets::default();
    keep_started(&secrets, service, &pending(), NOW).unwrap();
    secrets
}

#[test]
fn two_finishes_of_one_connection_both_end_with_the_account_connected() {
    // Two copies of the app share the core that holds the libraries. The second copy
    // waits for the exchange of the first copy, then finds the account connected.
    let service = SlowService::default();
    let pending_auth = Mutex::new(());
    let secrets = with_a_start(&service);
    let results = std::thread::scope(|scope| {
        let first = scope.spawn(|| finish_connect(&pending_auth, &secrets, &service, NOW));
        let second = scope.spawn(|| finish_connect(&pending_auth, &secrets, &service, NOW));
        [first.join().unwrap(), second.join().unwrap()]
    });
    for result in results {
        assert_eq!(result, Ok(()));
    }
    assert_eq!(service.exchanges.load(Ordering::SeqCst), 1);
    assert!(secrets.get(&secret_key(&service)).unwrap().is_some());
    assert_eq!(started(&secrets, &service, NOW), Ok(None));
}

#[test]
fn a_finish_without_a_start_asks_the_user_to_connect_the_account() {
    let service = SlowService::default();
    let pending_auth = Mutex::new(());
    let secrets = MemorySecrets::default();
    let error = finish_connect(&pending_auth, &secrets, &service, NOW).unwrap_err();
    assert_eq!(
        error.message,
        text!("core-connect-account-first", service = "Slow")
    );
    assert_eq!(service.exchanges.load(Ordering::SeqCst), 0);
}

#[test]
fn a_finish_that_a_fault_stopped_can_be_tried_again() {
    let service = SlowService {
        fails: true,
        ..SlowService::default()
    };
    let pending_auth = Mutex::new(());
    let secrets = with_a_start(&service);
    let error = finish_connect(&pending_auth, &secrets, &service, NOW).unwrap_err();
    assert_eq!(error.message, text!("fault-network-lost"));
    assert!(secrets.get(&secret_key(&service)).unwrap().is_none());
    // The start of the connection stays: the user clicks Finish connecting again.
    assert_eq!(started(&secrets, &service, NOW), Ok(Some(pending())));
}
