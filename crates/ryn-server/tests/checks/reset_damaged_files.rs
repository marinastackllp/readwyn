use std::collections::HashMap;
use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use parking_lot::Mutex;
use ryn_api::{DamagedFile, ErrorKind, Level};
use ryn_core::config::Paths;
use ryn_core::{Core, SecretStore, Services};
use ryn_protocol::keys::HybridKey;
use ryn_server::server::SERVER_KEY_SECRET;
use ryn_server::{LibraryLock, Server, ServerConfig};
use ryn_store::StepClock;

fn clock() -> Arc<StepClock> {
    StepClock::at(1_800_000_000_000, 1000)
}

#[derive(Default)]
struct Secrets {
    values: Mutex<HashMap<String, String>>,
    fail_aside: AtomicBool,
    fail_key: AtomicBool,
    lost_key: AtomicBool,
}

impl Secrets {
    fn with_key(text: &str) -> Arc<Secrets> {
        let secrets = Secrets::default();
        secrets
            .values
            .lock()
            .insert(SERVER_KEY_SECRET.to_owned(), text.to_owned());
        Arc::new(secrets)
    }

    fn stored(&self) -> Option<String> {
        self.values.lock().get(SERVER_KEY_SECRET).cloned()
    }

    fn aside(&self) -> Vec<(String, String)> {
        let mut aside: Vec<_> = self
            .values
            .lock()
            .iter()
            .filter(|(name, _)| name.starts_with("server-identity.damaged-"))
            .map(|(name, value)| (name.clone(), value.clone()))
            .collect();
        aside.sort();
        aside
    }
}

impl SecretStore for Secrets {
    fn get(&self, key: &str) -> Result<Option<String>, String> {
        if key == SERVER_KEY_SECRET && self.lost_key.load(Ordering::SeqCst) {
            return Err(ryn_text::text!("core-secret-not-decrypted").into());
        }
        Ok(self.values.lock().get(key).cloned())
    }

    fn set(&self, key: &str, value: &str) -> Result<(), String> {
        let fails = if key == SERVER_KEY_SECRET {
            self.fail_key.load(Ordering::SeqCst)
        } else {
            self.fail_aside.load(Ordering::SeqCst)
        };
        if fails {
            // Not UI text: the error of a test.
            return Err("the Keychain is locked".into());
        }
        if key == SERVER_KEY_SECRET {
            self.lost_key.store(false, Ordering::SeqCst);
        }
        self.values.lock().insert(key.to_owned(), value.to_owned());
        Ok(())
    }

    fn delete(&self, key: &str) -> Result<(), String> {
        self.values.lock().remove(key);
        Ok(())
    }
}

fn server(paths: &Paths, secrets: Arc<Secrets>) -> Arc<Server> {
    let core = Arc::new(
        Core::new(
            paths.clone(),
            Services {
                clock: clock(),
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
    let lock = ryn_test_rules::waits::until_the_lock_is_free(|| {
        LibraryLock::try_take(&paths.app_support).unwrap()
    });
    let server = Server::with_lock(core, clock(), lock, "Mac A".into()).unwrap();
    server.wait_for_key();
    server
}

fn home() -> (tempfile::TempDir, Paths) {
    let dir = tempfile::tempdir().unwrap();
    let paths = Paths::for_home(&dir.path().join("home"));
    ServerConfig {
        port: 0,
        ..ServerConfig::default()
    }
    .save(&paths.app_support)
    .unwrap();
    (dir, paths)
}

fn files_of(folder: &Path, prefix: &str) -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(folder)
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .filter(|name| name.starts_with(prefix))
        .collect();
    names.sort();
    names
}

const DAMAGED_SETTINGS: &[u8] = br#"{"enabled": true, "listen": {"tunnel": "relay"}, "port": 0}"#;
const DAMAGED_KEY: &str = r#"{"type":"hybrid-v9","ed25519":"00"}"#;

#[test]
fn a_reset_moves_settings_that_do_not_parse_aside_and_the_next_start_works() {
    let (_dir, paths) = home();
    let file = ServerConfig::file(&paths.app_support);
    std::fs::write(&file, DAMAGED_SETTINGS).unwrap();
    let server = server(&paths, Arc::new(Secrets::default()));
    assert_eq!(server.status().damaged, Some(DamagedFile::ServerSettings));

    server
        .reset_damaged_file(DamagedFile::ServerSettings)
        .unwrap();

    let aside = files_of(&paths.app_support, "server.json.damaged-");
    assert_eq!(aside.len(), 1, "{aside:?}");
    assert_eq!(
        std::fs::read(paths.app_support.join(&aside[0])).unwrap(),
        DAMAGED_SETTINGS
    );
    assert_eq!(
        ServerConfig::read(&paths.app_support).unwrap(),
        ServerConfig::default()
    );
    let status = server.status();
    assert_eq!(status.listen_error, None);
    assert_eq!(status.damaged, None);
    server.set_menu_bar_icon(false).unwrap();
    server.release();
    drop(server);

    let next = self::server(&paths, Arc::new(Secrets::default()));
    assert_eq!(next.status().listen_error, None);
    assert!(!next.config().menu_bar_icon);
    next.release();
}

#[test]
fn a_reset_of_settings_that_parse_is_refused() {
    let (_dir, paths) = home();
    let server = server(&paths, Arc::new(Secrets::default()));
    server.set_menu_bar_icon(false).unwrap();
    let file = ServerConfig::file(&paths.app_support);
    let before = std::fs::read(&file).unwrap();
    assert_eq!(server.status().damaged, None);

    let error = server
        .reset_damaged_file(DamagedFile::ServerSettings)
        .unwrap_err();

    assert_eq!(error.kind, ErrorKind::Invalid);
    assert_eq!(std::fs::read(&file).unwrap(), before);
    assert!(files_of(&paths.app_support, "server.json.damaged-").is_empty());
    server.release();
}

#[test]
fn settings_that_do_not_read_offer_no_reset() {
    let (_dir, paths) = home();
    let file = ServerConfig::file(&paths.app_support);
    std::fs::remove_file(&file).unwrap();
    std::fs::create_dir(&file).unwrap();
    let server = server(&paths, Arc::new(Secrets::default()));
    let status = server.status();
    assert!(status.listen_error.is_some());
    assert_eq!(status.damaged, None);
    assert!(
        server
            .reset_damaged_file(DamagedFile::ServerSettings)
            .is_err()
    );
    assert!(file.is_dir());
    server.release();
}

#[test]
fn a_reset_puts_a_stored_key_that_does_not_parse_aside_and_makes_a_new_key() {
    let (_dir, paths) = home();
    let secrets = Secrets::with_key(DAMAGED_KEY);
    let server = server(&paths, secrets.clone());
    server.save_enabled(true).unwrap();
    server.restart_tcp();
    assert_eq!(server.status().damaged, Some(DamagedFile::ServerKey));

    server.reset_damaged_file(DamagedFile::ServerKey).unwrap();

    let aside = secrets.aside();
    assert_eq!(aside.len(), 1, "{aside:?}");
    assert_eq!(aside[0].1, DAMAGED_KEY);
    let stored = secrets.stored().expect("a new key is stored");
    let key = HybridKey::from_secret(&stored).expect("the new key parses");
    let status = server.status();
    assert_eq!(status.listen_error, None);
    assert_eq!(status.damaged, None);
    server
        .new_pairing_code(Level::Reading)
        .expect("a device can pair again");
    let address = server.tcp_address().expect("the server listens");
    let stream = std::net::TcpStream::connect(address).unwrap();
    stream
        .set_read_timeout(Some(Duration::from_secs(10)))
        .unwrap();
    let channel = ryn_server::client_side::open(stream).expect("a device connects");
    assert_eq!(channel.proof.public_key, key.public());
    server.release();
    drop(server);

    let next = self::server(&paths, secrets.clone());
    assert_eq!(next.status().damaged, None);
    assert_eq!(next.status().listen_error, None);
    next.release();
    assert_eq!(secrets.stored(), Some(stored));
    assert_eq!(secrets.aside(), aside);
}

#[test]
fn a_reset_makes_a_new_key_when_the_stored_key_can_never_be_decrypted_again() {
    let (_dir, paths) = home();
    let old = HybridKey::generate().secret();
    let secrets = Secrets::with_key(&old);
    secrets.lost_key.store(true, Ordering::SeqCst);
    let server = server(&paths, secrets.clone());
    server.save_enabled(true).unwrap();
    server.restart_tcp();
    assert_eq!(server.status().damaged, Some(DamagedFile::ServerKey));
    let message = server.status().listen_error.expect("the server says why");
    assert!(
        message.contains(ryn_text::text!("core-secret-not-decrypted")),
        "{message}"
    );
    assert_eq!(secrets.stored().as_deref(), Some(old.as_str()));

    server.reset_damaged_file(DamagedFile::ServerKey).unwrap();

    assert_eq!(server.status().damaged, None);
    assert_eq!(server.status().listen_error, None);
    let stored = secrets.stored().expect("a new key is stored");
    assert_ne!(stored, old);
    assert!(HybridKey::from_secret(&stored).is_some());
    server
        .new_pairing_code(Level::Reading)
        .expect("a device can pair again");
    server.release();
}

#[test]
fn a_reset_of_a_key_that_parses_is_refused() {
    let (_dir, paths) = home();
    let secrets = Arc::new(Secrets::default());
    let server = server(&paths, secrets.clone());
    let stored = secrets.stored().expect("the first start stored a key");

    let error = server
        .reset_damaged_file(DamagedFile::ServerKey)
        .unwrap_err();

    assert_eq!(error.kind, ErrorKind::Invalid);
    assert_eq!(secrets.stored(), Some(stored));
    assert!(secrets.aside().is_empty());
    server.release();
}

#[test]
fn a_failure_in_the_middle_of_a_reset_of_the_key_leaves_the_old_key_in_place() {
    let (_dir, paths) = home();
    let secrets = Secrets::with_key(DAMAGED_KEY);
    let server = server(&paths, secrets.clone());

    secrets.fail_aside.store(true, Ordering::SeqCst);
    assert!(server.reset_damaged_file(DamagedFile::ServerKey).is_err());
    assert_eq!(secrets.stored().as_deref(), Some(DAMAGED_KEY));
    assert!(secrets.aside().is_empty());

    secrets.fail_aside.store(false, Ordering::SeqCst);
    secrets.fail_key.store(true, Ordering::SeqCst);
    assert!(server.reset_damaged_file(DamagedFile::ServerKey).is_err());
    assert_eq!(secrets.stored().as_deref(), Some(DAMAGED_KEY));
    assert_eq!(server.status().damaged, Some(DamagedFile::ServerKey));
    assert_eq!(
        server.status().listen_error.as_deref(),
        Some(ryn_text::text!("server-key-unreadable"))
    );
    server.release();
}

fn home_that_shares() -> (tempfile::TempDir, Paths) {
    let (dir, paths) = home();
    ServerConfig {
        enabled: true,
        port: 0,
        opds: true,
        opds_port: 0,
        ..ServerConfig::default()
    }
    .save(&paths.app_support)
    .unwrap();
    (dir, paths)
}

#[test]
fn a_reset_of_the_paired_devices_keeps_the_damaged_file_and_a_device_can_pair_again() {
    let (_dir, paths) = home_that_shares();
    let file = paths.app_support.join("macs.json");
    std::fs::write(&file, b"{").unwrap();
    let server = server(&paths, Arc::new(Secrets::default()));
    server.start().unwrap();
    let status = server.status();
    assert_eq!(status.damaged, Some(DamagedFile::PairedDevices));
    assert!(status.devices_unread);

    server
        .reset_damaged_file(DamagedFile::PairedDevices)
        .unwrap();

    let aside = files_of(&paths.app_support, "macs.json.damaged-");
    assert_eq!(aside.len(), 1, "{aside:?}");
    assert_eq!(
        std::fs::read(paths.app_support.join(&aside[0])).unwrap(),
        b"{"
    );
    let status = server.status();
    assert_eq!((status.listen_error, status.damaged), (None, None));
    assert!(!status.devices_unread);
    assert!(server.tcp_address().is_some());
    server.new_pairing_code(Level::Reading).unwrap();
    let again = server
        .reset_damaged_file(DamagedFile::PairedDevices)
        .unwrap_err();
    assert_eq!(again.kind, ErrorKind::Invalid);
    server.release();
}

#[test]
fn a_reset_of_the_reader_apps_keeps_the_damaged_file_and_an_app_can_be_added_again() {
    let (_dir, paths) = home_that_shares();
    let file = paths.app_support.join("reader-apps.json");
    std::fs::write(&file, b"{").unwrap();
    let server = server(&paths, Arc::new(Secrets::default()));
    server.start().unwrap();
    let apps = server.reader_apps();
    assert_eq!(apps.damaged, Some(DamagedFile::ReaderApps));
    assert!(apps.unread);

    server.reset_damaged_file(DamagedFile::ReaderApps).unwrap();

    let aside = files_of(&paths.app_support, "reader-apps.json.damaged-");
    assert_eq!(aside.len(), 1, "{aside:?}");
    assert_eq!(
        std::fs::read(paths.app_support.join(&aside[0])).unwrap(),
        b"{"
    );
    let apps = server.reader_apps();
    assert_eq!((apps.listen_error, apps.damaged), (None, None));
    assert!(!apps.unread);
    assert!(server.opds_address().is_some());
    server.add_reader_app("KOReader", false).unwrap();
    server.release();
}

#[test]
fn lists_that_another_program_held_open_the_ports_when_they_read() {
    let (_dir, paths) = home_that_shares();
    let files = ["macs.json", "reader-apps.json"].map(|name| paths.app_support.join(name));
    for file in &files {
        std::fs::create_dir(file).unwrap();
    }
    let server = server(&paths, Arc::new(Secrets::default()));
    server.start().unwrap();
    assert!(server.status().devices_unread && server.reader_apps().unread);
    assert_eq!(server.status().damaged, None);
    assert_eq!(server.reader_apps().damaged, None);
    assert_eq!(server.tcp_address(), None);
    assert_eq!(server.opds_address(), None);

    for file in &files {
        std::fs::remove_dir(file).unwrap();
        std::fs::write(file, b"{}").unwrap();
    }
    server.check_networks();

    assert_eq!(server.status().listen_error, None);
    assert_eq!(server.reader_apps().listen_error, None);
    assert!(server.tcp_address().is_some());
    assert!(server.opds_address().is_some());
    server.release();
}
