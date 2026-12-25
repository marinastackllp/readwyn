#[path = "../support/mod.rs"]
mod support;

use std::collections::HashSet;
use std::sync::Arc;

use parking_lot::Mutex;
use ryn_api::calls::*;
use ryn_api::{DeveloperKeyState, ErrorKind, ServiceKey};
use ryn_core::{Core, MemorySecrets, SecretStore, Services};
use ryn_http::{Method, Response};
use ryn_store::StepClock;
use support::{Env, START};

const GR: &str = "https://www.goodreads.com";

const FAULT: &str = "The secret store did not answer.";

#[derive(Default)]
struct FlakySecrets {
    inner: MemorySecrets,
    unread: Mutex<HashSet<String>>,
    undeletable: Mutex<HashSet<String>>,
    lost: Mutex<HashSet<String>>,
}

impl FlakySecrets {
    fn fail_reads_of(&self, key: &str) {
        self.unread.lock().insert(key.to_owned());
    }

    fn fail_removals_of(&self, key: &str) {
        self.undeletable.lock().insert(key.to_owned());
    }

    /// As the store of Windows after a reset of the password: only a new value reads again.
    fn lose(&self, key: &str) {
        self.lost.lock().insert(key.to_owned());
    }

    fn heal(&self) {
        self.unread.lock().clear();
        self.undeletable.lock().clear();
    }
}

impl SecretStore for FlakySecrets {
    fn get(&self, key: &str) -> Result<Option<String>, String> {
        if self.unread.lock().contains(key) {
            return Err(FAULT.to_owned());
        }
        if self.lost.lock().contains(key) {
            return Err(ryn_text::text!("core-secret-not-decrypted").to_owned());
        }
        self.inner.get(key)
    }

    fn set(&self, key: &str, value: &str) -> Result<(), String> {
        self.lost.lock().remove(key);
        self.inner.set(key, value)
    }

    fn delete(&self, key: &str) -> Result<(), String> {
        if self.undeletable.lock().contains(key) {
            return Err(FAULT.to_owned());
        }
        self.inner.delete(key)
    }
}

fn core_with(env: &Env, secrets: &Arc<FlakySecrets>) -> Core {
    Core::new(
        env.paths.clone(),
        Services {
            clock: StepClock::at(START, 1000),
            secrets: secrets.clone(),
            http: env.http.clone(),
            metadata_sources: Vec::new(),
            sync_services: ryn_core::default_sync_services(
                env.http.clone(),
                ryn_sync::DeveloperKey {
                    key: "test-key".into(),
                    secret: "test-secret".into(),
                },
            ),
            dictionaries: ryn_dict::Dictionaries::default(),
            speaker: Arc::new(ryn_speech::Silent),
        },
    )
    .unwrap()
}

fn fake_goodreads(env: &Env) {
    env.http.on(
        Method::Get,
        &format!("{GR}/oauth/request_token"),
        Response::ok("oauth_token=req-token&oauth_token_secret=req-secret"),
    );
    env.http.on(
        Method::Post,
        &format!("{GR}/oauth/access_token"),
        Response::ok("oauth_token=user-token&oauth_token_secret=user-secret"),
    );
    env.http.on(
        Method::Get,
        &format!("{GR}/api/auth_user"),
        Response::ok(r#"<?xml version="1.0"?><GoodreadsResponse><user id="4242"><name>R</name></user></GoodreadsResponse>"#),
    );
}

fn saved_key() -> ServiceKey {
    ServiceKey {
        key: "saved-key".to_owned(),
        secret: "saved-secret".to_owned(),
    }
}

fn other_key() -> ServiceKey {
    ServiceKey {
        key: "other-key".to_owned(),
        secret: "other-secret".to_owned(),
    }
}

fn consumer_keys(env: &Env) -> Vec<String> {
    env.http
        .requests()
        .iter()
        .filter_map(|r| {
            let header = r.header_value("Authorization")?;
            let start = header.find("oauth_consumer_key=\"")? + "oauth_consumer_key=\"".len();
            let rest = &header[start..];
            Some(rest[..rest.find('"')?].to_owned())
        })
        .collect()
}

fn connected_with_the_saved_key(env: &mut Env, secrets: &Arc<FlakySecrets>) {
    fake_goodreads(env);
    env.core = core_with(env, secrets);
    env.core.set_service_key("goodreads", &saved_key()).unwrap();
    env.core.begin_connect("goodreads").unwrap();
    env.core.finish_connect("goodreads").unwrap();
    assert!(env.core.services().unwrap()[0].connected);
}

fn stored(secrets: &FlakySecrets, key: &str) -> Option<String> {
    secrets.inner.get(key).unwrap()
}

#[test]
fn a_saved_key_that_does_not_read_at_the_start_gives_the_fault_until_it_reads() {
    let mut env = Env::new();
    let library = env.imported();
    let secrets = Arc::new(FlakySecrets::default());
    connected_with_the_saved_key(&mut env, &secrets);

    secrets.fail_reads_of("goodreads.developer-key");
    env.core = core_with(&env, &secrets);
    let requests = env.http.requests().len();

    let error = env.core.services().unwrap_err();
    assert_eq!(
        (error.kind, error.message.as_str()),
        (ErrorKind::Other, FAULT)
    );
    let error = env.core.begin_connect("goodreads").unwrap_err();
    assert_eq!(error.message, FAULT);
    let error = env
        .core
        .preview_service_sync(&library, "goodreads")
        .unwrap_err();
    assert_eq!(error.message, FAULT);
    let error = env
        .core
        .sync_service(&library, "goodreads", &[])
        .unwrap_err();
    assert_eq!(error.message, FAULT);
    assert_eq!(
        env.http.requests().len(),
        requests,
        "nothing went to Goodreads"
    );

    secrets.heal();
    let info = env.core.services().unwrap();
    assert_eq!(info[0].developer_key, DeveloperKeyState::Saved);
    assert!(info[0].connected, "the tokens of the saved key stay");
    env.core.begin_connect("goodreads").unwrap();
    let keys = consumer_keys(&env);
    assert_eq!(keys.last().map(String::as_str), Some("saved-key"));
}

#[test]
fn a_key_saved_while_the_saved_key_does_not_read_keeps_the_account() {
    let mut env = Env::new();
    let secrets = Arc::new(FlakySecrets::default());
    connected_with_the_saved_key(&mut env, &secrets);

    secrets.fail_reads_of("goodreads.developer-key");
    env.core = core_with(&env, &secrets);
    env.core.set_service_key("goodreads", &saved_key()).unwrap();
    assert!(
        stored(&secrets, "goodreads.credentials").is_some(),
        "the tokens of the account stay"
    );

    let info = env.core.services().unwrap();
    assert_eq!(info[0].developer_key, DeveloperKeyState::Saved);
    assert!(info[0].connected);
}

#[test]
fn an_account_that_can_never_be_decrypted_again_stays_in_the_list_and_connects_again() {
    let mut env = Env::new();
    let library = env.imported();
    let secrets = Arc::new(FlakySecrets::default());
    connected_with_the_saved_key(&mut env, &secrets);
    for key in ["goodreads.credentials", "goodreads.started-connection"] {
        secrets.lose(key);
    }
    env.core = core_with(&env, &secrets);

    let info = env.core.services().expect("the services are listed");
    assert_eq!(info[0].id, "goodreads");
    assert!(!info[0].connected && info[0].unreadable);
    let error = env
        .core
        .preview_service_sync(&library, "goodreads")
        .unwrap_err();
    assert_eq!(error.kind, ErrorKind::NotConnected);
    let error = env.core.finish_connect("goodreads").unwrap_err();
    assert_eq!(error.kind, ErrorKind::Invalid);

    env.core.begin_connect("goodreads").unwrap();
    env.core.finish_connect("goodreads").unwrap();
    let info = env.core.services().unwrap();
    assert!(info[0].connected && !info[0].unreadable);
}

#[test]
fn a_saved_key_that_can_never_be_decrypted_again_is_replaced_and_the_account_stays() {
    let mut env = Env::new();
    let secrets = Arc::new(FlakySecrets::default());
    connected_with_the_saved_key(&mut env, &secrets);
    secrets.lose("goodreads.developer-key");
    env.core = core_with(&env, &secrets);

    let info = env.core.services().expect("the services are listed");
    assert_eq!(info[0].developer_key, DeveloperKeyState::Configured);
    assert!(info[0].unreadable);
    env.core.set_service_key("goodreads", &saved_key()).unwrap();
    assert!(
        stored(&secrets, "goodreads.credentials").is_some(),
        "the tokens of the account stay"
    );
    let info = env.core.services().unwrap();
    assert_eq!(info[0].developer_key, DeveloperKeyState::Saved);
    assert!(info[0].connected && !info[0].unreadable);
}

#[test]
fn a_new_key_whose_old_tokens_do_not_go_changes_nothing() {
    let mut env = Env::new();
    let secrets = Arc::new(FlakySecrets::default());
    connected_with_the_saved_key(&mut env, &secrets);
    let before = stored(&secrets, "goodreads.developer-key");

    secrets.fail_removals_of("goodreads.credentials");
    let error = env
        .core
        .set_service_key("goodreads", &other_key())
        .unwrap_err();
    assert_eq!(error.message, FAULT);
    assert_eq!(stored(&secrets, "goodreads.developer-key"), before);
    assert!(stored(&secrets, "goodreads.credentials").is_some());

    let error = env.core.remove_service_key("goodreads").unwrap_err();
    assert_eq!(error.message, FAULT);
    assert_eq!(stored(&secrets, "goodreads.developer-key"), before);

    let info = env.core.services().unwrap();
    assert_eq!(info[0].developer_key, DeveloperKeyState::Saved);
    assert!(info[0].connected);
    env.core.begin_connect("goodreads").unwrap();
    let keys = consumer_keys(&env);
    assert_eq!(
        keys.last().map(String::as_str),
        Some("saved-key"),
        "the old key is still in use"
    );

    secrets.heal();
    env.core.set_service_key("goodreads", &other_key()).unwrap();
    assert!(stored(&secrets, "goodreads.credentials").is_none());
    assert!(!env.core.services().unwrap()[0].connected);
}

fn next_holder(env: &Env, secrets: &Arc<FlakySecrets>, change: impl FnOnce(&Core)) {
    env.core.close_all();
    let other = core_with(env, secrets);
    other.hold_libraries();
    change(&other);
    other.release_libraries();
    env.core.hold_libraries();
}

fn key_of_a_new_connection(env: &Env) -> Option<String> {
    env.core.begin_connect("goodreads").unwrap();
    consumer_keys(env).pop()
}

#[test]
fn a_core_that_takes_the_libraries_back_uses_the_developer_key_that_is_saved_now() {
    let mut env = Env::new();
    let secrets = Arc::new(FlakySecrets::default());
    fake_goodreads(&env);
    env.core = core_with(&env, &secrets);

    next_holder(&env, &secrets, |other| {
        other.set_service_key("goodreads", &saved_key()).unwrap();
        other.begin_connect("goodreads").unwrap();
        other.finish_connect("goodreads").unwrap();
    });
    let info = env.core.services().unwrap();
    assert_eq!(info[0].developer_key, DeveloperKeyState::Saved);
    assert_eq!(key_of_a_new_connection(&env).as_deref(), Some("saved-key"));
    env.core.set_service_key("goodreads", &saved_key()).unwrap();
    assert!(
        env.core.services().unwrap()[0].connected,
        "the same key again ended the connection"
    );

    next_holder(&env, &secrets, |other| {
        other.set_service_key("goodreads", &other_key()).unwrap();
    });
    assert_eq!(key_of_a_new_connection(&env).as_deref(), Some("other-key"));

    next_holder(&env, &secrets, |other| {
        other.remove_service_key("goodreads").unwrap();
    });
    let info = env.core.services().unwrap();
    assert_eq!(info[0].developer_key, DeveloperKeyState::Configured);
    assert_eq!(key_of_a_new_connection(&env).as_deref(), Some("test-key"));
}

#[test]
fn a_core_that_waited_for_the_libraries_uses_the_developer_key_that_is_saved_now() {
    let mut env = Env::new();
    let secrets = Arc::new(FlakySecrets::default());
    connected_with_the_saved_key(&mut env, &secrets);
    let waiting = core_with(&env, &secrets);
    env.core.set_service_key("goodreads", &other_key()).unwrap();
    env.core.release_libraries();

    waiting.hold_libraries();
    waiting.begin_connect("goodreads").unwrap();
    assert_eq!(consumer_keys(&env).pop().as_deref(), Some("other-key"));
}
