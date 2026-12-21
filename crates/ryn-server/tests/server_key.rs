//! The key of the server is made off the start path: `Server::with_lock` returns before
//! the secrets answer, and the key is still stored as `server-identity` at the first
//! start (`docs/engine/server.md`, `docs/storage.md`, "Keychain items").

use std::collections::HashMap;
use std::sync::mpsc;
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};

use ryn_core::config::Paths;
use ryn_core::{Core, SecretStore, Services};
use ryn_protocol::keys::HybridKey;
use ryn_server::server::SERVER_KEY_SECRET;
use ryn_server::{LibraryLock, Server, ServerConfig};
use ryn_store::StepClock;

/// Secrets that answer only after the test opens the gate, as a slow Keychain does.
#[derive(Default)]
struct GatedSecrets {
    open: Mutex<bool>,
    opened: Condvar,
    values: Mutex<HashMap<String, String>>,
}

impl GatedSecrets {
    fn wait(&self) {
        let mut open = self.open.lock().unwrap();
        while !*open {
            open = self.opened.wait(open).unwrap();
        }
    }

    fn open(&self) {
        *self.open.lock().unwrap() = true;
        self.opened.notify_all();
    }

    fn stored(&self) -> Option<String> {
        self.values.lock().unwrap().get(SERVER_KEY_SECRET).cloned()
    }

    fn wait_for_key(&self) -> String {
        let started = Instant::now();
        loop {
            if let Some(text) = self.stored() {
                return text;
            }
            assert!(
                started.elapsed() < Duration::from_secs(10),
                "the server stored no key within 10 s"
            );
            std::thread::sleep(Duration::from_millis(10));
        }
    }
}

impl SecretStore for GatedSecrets {
    fn get(&self, key: &str) -> Result<Option<String>, String> {
        self.wait();
        Ok(self.values.lock().unwrap().get(key).cloned())
    }

    fn set(&self, key: &str, value: &str) -> Result<(), String> {
        self.wait();
        self.values
            .lock()
            .unwrap()
            .insert(key.to_owned(), value.to_owned());
        Ok(())
    }

    fn delete(&self, key: &str) -> Result<(), String> {
        self.wait();
        self.values.lock().unwrap().remove(key);
        Ok(())
    }
}

fn start(secrets: Arc<GatedSecrets>) -> (tempfile::TempDir, mpsc::Receiver<Arc<Server>>) {
    let dir = tempfile::tempdir().unwrap();
    let paths = Paths::for_home(&dir.path().join("home"));
    ServerConfig {
        port: 0,
        ..ServerConfig::default()
    }
    .save(&paths.app_support)
    .unwrap();
    let core = Arc::new(
        Core::new(
            paths.clone(),
            Services {
                clock: StepClock::at(1_800_000_000_000, 1000),
                secrets,
                http: Arc::new(ryn_http::FakeHttp::new()),
                metadata_sources: Vec::new(),
                sync_services: Vec::new(),
                dictionaries: ryn_dict::Dictionaries::default(),
                speaker: Arc::new(ryn_speech::Silent),
            },
        )
        .unwrap(),
    );
    let lock = LibraryLock::try_take(&paths.app_support).unwrap().unwrap();
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let server = Server::with_lock(
            core,
            StepClock::at(1_800_000_000_000, 1000),
            lock,
            "Mac A".into(),
        )
        .unwrap();
        let _ = tx.send(server);
    });
    (dir, rx)
}

#[test]
fn with_lock_returns_before_the_secrets_answer_and_the_key_is_stored() {
    let secrets = Arc::new(GatedSecrets::default());
    let (_dir, started) = start(secrets.clone());
    let server = started.recv_timeout(Duration::from_secs(10));
    // Open the gate before the assert, so that a failure does not leave a thread waiting.
    secrets.open();
    let server = server.expect("Server::with_lock waited for the secrets of the server key");
    assert!(server.holds_libraries());
    let text = secrets.wait_for_key();
    assert!(
        HybridKey::from_secret(&text).is_some(),
        "the stored key of the server is not readable"
    );
    server.release();
    assert_eq!(secrets.stored(), Some(text), "the stored key changed");
}

#[test]
fn release_waits_until_the_key_is_stored() {
    let secrets = Arc::new(GatedSecrets::default());
    let (_dir, started) = start(secrets.clone());
    let server = match started.recv_timeout(Duration::from_secs(10)) {
        Ok(server) => server,
        Err(_) => {
            secrets.open();
            panic!("Server::with_lock waited for the secrets of the server key");
        }
    };
    let (tx, released) = mpsc::channel();
    let releasing = server.clone();
    std::thread::spawn(move || {
        releasing.release();
        let _ = tx.send(());
    });
    // The key thread waits at the gate: the server must not give up the lock before
    // its key is stored, or a second server of this process could store another key.
    let early = released.recv_timeout(Duration::from_millis(300));
    secrets.open();
    assert!(
        early.is_err(),
        "release returned while the key of the server was not stored"
    );
    released
        .recv_timeout(Duration::from_secs(10))
        .expect("release returned after the gate opened");
    let text = secrets
        .stored()
        .expect("the key of the server is stored when release returns");
    assert!(HybridKey::from_secret(&text).is_some());
    assert!(!server.holds_libraries());
}

/// A stored key that does not parse (a newer version stored it, or it is damaged) stays as
/// it is: the server makes no new key over it. While the key does not read, no other
/// device connects or pairs, and the status of the server says why (`docs/storage.md`,
/// "Keychain items").
#[test]
fn a_stored_key_that_does_not_parse_stays() {
    let secrets = Arc::new(GatedSecrets::default());
    let damaged = r#"{"type":"hybrid-v9","ed25519":"00"}"#;
    secrets
        .values
        .lock()
        .unwrap()
        .insert(SERVER_KEY_SECRET.to_owned(), damaged.to_owned());
    secrets.open();
    let (_dir, started) = start(secrets.clone());
    let server = started.recv_timeout(Duration::from_secs(10)).unwrap();
    server.wait_for_key();
    server.save_enabled(true).unwrap();
    server.restart_tcp();
    let message = ryn_text::text!("server-key-unreadable");

    assert_eq!(secrets.stored().as_deref(), Some(damaged));
    assert_eq!(server.status().listen_error.as_deref(), Some(message));
    assert_eq!(
        server
            .new_pairing_code(ryn_api::Level::Reading)
            .unwrap_err()
            .message,
        message
    );
    let address = server
        .tcp_address()
        .expect("the server listens on this computer");
    let stream = std::net::TcpStream::connect(address).unwrap();
    stream
        .set_read_timeout(Some(Duration::from_secs(10)))
        .unwrap();
    assert!(
        ryn_server::client_side::open(stream).is_err(),
        "a device connected with a key of this run"
    );
    server.release();
    assert_eq!(secrets.stored().as_deref(), Some(damaged));
}
