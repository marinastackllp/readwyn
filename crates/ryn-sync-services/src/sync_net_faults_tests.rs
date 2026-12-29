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
        assert_eq!(error.kind, ErrorKind::Other);
    }
}

#[test]
fn an_answer_that_does_not_read_shows_the_words_of_readwyn() {
    let error = sync_error("Goodreads")(SyncError::Parse(
        "the review list has no reviews".to_owned(),
    ));
    assert_eq!(error.kind, ErrorKind::Other);
    assert_eq!(
        error.message,
        ryn_text::text!("core-service-unreadable", service = "Goodreads")
    );
    assert!(!error.message.contains("the review list has no reviews"));
    let error = sync_error("Goodreads")(SyncError::Status(500, "down".to_owned()));
    assert_eq!(error.kind, ErrorKind::Other);
}

#[derive(Default)]
struct AuthService {
    exchanges: AtomicUsize,
    fails: bool,
    pending_auth: Mutex<()>,
}

impl SyncService for AuthService {
    fn id(&self) -> &'static str {
        "auth"
    }

    fn name(&self) -> &'static str {
        "Auth"
    }

    fn identifier_scheme(&self) -> &'static str {
        "auth"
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
        assert!(self.pending_auth.is_locked(), "the exchange");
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

    fn switch_edition(&self, _: &Credentials, _: &RemoteBook, _: &str) -> Result<(), SyncError> {
        Err(SyncError::Status(
            500,
            "no test switches an edition here".to_owned(),
        ))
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

fn with_a_start(service: &AuthService) -> MemorySecrets {
    let secrets = MemorySecrets::default();
    keep_started(&secrets, service, &pending(), NOW).unwrap();
    secrets
}

struct HeldSecrets<'a> {
    secrets: &'a MemorySecrets,
    pending_auth: &'a Mutex<()>,
}

impl SecretStore for HeldSecrets<'_> {
    fn get(&self, key: &str) -> Result<Option<String>, String> {
        assert!(self.pending_auth.is_locked(), "a read of {key}");
        self.secrets.get(key)
    }

    fn set(&self, key: &str, value: &str) -> Result<(), String> {
        assert!(self.pending_auth.is_locked(), "a write of {key}");
        self.secrets.set(key, value)
    }

    fn delete(&self, key: &str) -> Result<(), String> {
        assert!(self.pending_auth.is_locked(), "a delete of {key}");
        self.secrets.delete(key)
    }
}

/// Two threads would show a lock that ends early only by chance, so each step checks the lock.
#[test]
fn two_finishes_of_one_connection_both_end_with_the_account_connected() {
    let service = AuthService::default();
    let secrets = with_a_start(&service);
    let held = HeldSecrets {
        secrets: &secrets,
        pending_auth: &service.pending_auth,
    };
    for _ in 0..2 {
        let finish = finish_connect(&service.pending_auth, &held, &service, NOW);
        assert_eq!(finish, Ok(()));
    }
    assert_eq!(service.exchanges.load(Ordering::SeqCst), 1);
    assert!(secrets.get(&secret_key(&service)).unwrap().is_some());
    assert_eq!(started(&secrets, &service, NOW), Ok(None));
}

#[test]
fn a_finish_without_a_start_asks_the_user_to_connect_the_account() {
    let service = AuthService::default();
    let secrets = MemorySecrets::default();
    let error = finish_connect(&service.pending_auth, &secrets, &service, NOW).unwrap_err();
    assert_eq!(
        error.message,
        text!("core-connect-account-first", service = "Auth")
    );
    assert_eq!(service.exchanges.load(Ordering::SeqCst), 0);
}

#[test]
fn a_finish_that_a_fault_stopped_can_be_tried_again() {
    let service = AuthService {
        fails: true,
        ..AuthService::default()
    };
    let secrets = with_a_start(&service);
    let error = finish_connect(&service.pending_auth, &secrets, &service, NOW).unwrap_err();
    assert_eq!(error.message, text!("fault-network-lost"));
    assert!(secrets.get(&secret_key(&service)).unwrap().is_none());
    assert_eq!(started(&secrets, &service, NOW), Ok(Some(pending())));
}
