//! The read of a saved developer key again (`docs/library/sync-services.md`, "The developer key")
//! does not hold the set of the unread keys across the read of the secret store. The read
//! asks the keychain, and macOS can show a prompt that waits for the user: meanwhile every
//! other call of a reading service still answers.
//!
//! The test gives the core a secret store whose first read of the key after the start
//! does not finish until the test lets it.

#[path = "../support/mod.rs"]
mod support;

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, mpsc};
use std::time::Duration;

use parking_lot::Mutex;
use ryn_api::calls::*;
use ryn_core::{Core, MemorySecrets, SecretStore, Services};
use ryn_store::StepClock;
use support::{Env, START};

const KEY: &str = "goodreads.developer-key";
const LONG: Duration = Duration::from_secs(10);

/// A secret store whose reads of [`KEY`] fail until it is armed. Armed, the first read of
/// [`KEY`] waits for a message of the test; the reads after it answer at once.
struct PromptSecrets {
    inner: MemorySecrets,
    armed: AtomicBool,
    entered: Mutex<Option<mpsc::Sender<()>>>,
    release: Mutex<Option<mpsc::Receiver<()>>>,
}

impl SecretStore for PromptSecrets {
    fn get(&self, key: &str) -> Result<Option<String>, String> {
        if key == KEY {
            if !self.armed.load(Ordering::SeqCst) {
                // Not UI text: the fault of a test store.
                return Err("the store did not answer".to_owned());
            }
            // The first read takes the channels: it waits, as for the prompt.
            let release = self.release.lock().take();
            if let Some(release) = release {
                if let Some(entered) = self.entered.lock().take() {
                    let _ = entered.send(());
                }
                let _ = release.recv();
            }
        }
        self.inner.get(key)
    }

    fn set(&self, key: &str, value: &str) -> Result<(), String> {
        self.inner.set(key, value)
    }

    fn delete(&self, key: &str) -> Result<(), String> {
        self.inner.delete(key)
    }
}

#[test]
fn a_service_call_answers_while_another_reads_the_saved_key() {
    // The core of the test replaces the core of `Env` on its folders.
    let Env {
        dir,
        paths,
        http,
        core: first,
        ..
    } = Env::new();
    drop(first);
    let (entered_tx, entered_rx) = mpsc::channel();
    let (release_tx, release_rx) = mpsc::channel();
    let secrets = Arc::new(PromptSecrets {
        inner: MemorySecrets::default(),
        armed: AtomicBool::new(false),
        entered: Mutex::new(Some(entered_tx)),
        release: Mutex::new(Some(release_rx)),
    });
    // The read at the start fails: the key is unread, and the next call reads it again.
    let core = Core::new(
        paths,
        Services {
            clock: StepClock::at(START, 1000),
            secrets: secrets.clone(),
            http: http.clone(),
            metadata_sources: Vec::new(),
            sync_services: ryn_core::default_sync_services(
                http.clone(),
                ryn_sync::DeveloperKey {
                    key: "test-key".into(),
                    secret: "test-secret".into(),
                },
            ),
            dictionaries: ryn_dict::Dictionaries::default(),
            speaker: Arc::new(ryn_speech::Silent),
        },
    )
    .unwrap();
    // If the test fails, the threads of the calls may never end: they get a core that
    // lives for the rest of the test process.
    let core: &'static Core = Box::leak(Box::new(core));
    secrets.armed.store(true, Ordering::SeqCst);

    let (first_tx, first_done) = mpsc::channel();
    std::thread::spawn(move || {
        let _ = first_tx.send(core.services().is_ok());
    });
    entered_rx
        .recv_timeout(LONG)
        .expect("the first call reads the saved key");

    let (second_tx, second_done) = mpsc::channel();
    std::thread::spawn(move || {
        let _ = second_tx.send(core.services().is_ok());
    });
    let second = second_done.recv_timeout(LONG);
    let _ = release_tx.send(());
    assert_eq!(second, Ok(true), "the second call waited for the read");
    assert_eq!(first_done.recv_timeout(LONG), Ok(true));
    drop(dir);
}
