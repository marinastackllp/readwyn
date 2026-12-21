//! A `connection.json` that does not read at the start of the app (another program holds
//! it, no permission) is no choice of this Mac: each call that needs the libraries that
//! the app shows fails with the fault and changes nothing, until the file reads again
//! (`docs/storage.md`, "The client and the server").

use super::*;

use std::sync::atomic::{AtomicBool, Ordering};

use ryn_api::fault::Fault;
use ryn_core::config::Paths;
use ryn_core::{MemorySecrets, Services};
use ryn_store::StepClock;

/// The server ID that `connection.json` names: the device ID of the other Mac.
const SERVER: &str = "0123456789abcdef0123456789abcdef";
/// A port where nothing listens. No test sends a call to it.
const ADDRESS: &str = "127.0.0.1:1";

fn clock() -> Arc<StepClock> {
    StepClock::at(1_800_000_000_000, 1000)
}

fn test_core(paths: &Paths) -> Arc<Core> {
    let http = Arc::new(ryn_http::FakeHttp::new());
    Arc::new(
        Core::new(
            paths.clone(),
            Services {
                clock: clock(),
                secrets: Arc::new(MemorySecrets::default()),
                http: http.clone(),
                metadata_sources: Vec::new(),
                sync_services: ryn_core::default_sync_services(
                    http,
                    ryn_sync::DeveloperKey {
                        key: "k".into(),
                        secret: "s".into(),
                    },
                ),
                dictionaries: ryn_dict::Dictionaries::default(),
                speaker: Arc::new(ryn_speech::Silent),
            },
        )
        .unwrap(),
    )
}

/// A store of secrets whose reads fail with the message of `fault-file-in-use` while
/// `held` is true, as `secrets.json` that another program holds.
#[derive(Default)]
struct HeldSecrets {
    held: AtomicBool,
    inner: MemorySecrets,
}

impl SecretStore for HeldSecrets {
    fn get(&self, key: &str) -> Result<Option<String>, String> {
        if self.held.load(Ordering::SeqCst) {
            return Err(Fault::FileInUse.message());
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

/// This Mac with one library, "Here", and the place of `connection.json`.
struct Mac {
    _dir: tempfile::TempDir,
    paths: Paths,
    core: Arc<Core>,
}

impl Mac {
    fn new() -> Mac {
        let dir = tempfile::tempdir().unwrap();
        let paths = Paths::for_home(&dir.path().join("home"));
        fs::create_dir_all(&paths.app_support).unwrap();
        let core = test_core(&paths);
        core.create_library("Here").unwrap();
        Mac {
            _dir: dir,
            paths,
            core,
        }
    }

    fn file(&self) -> PathBuf {
        self.paths.app_support.join("connection.json")
    }

    /// `connection.json` names the other Mac, and `secrets` holds the key for it.
    fn choose_the_other_mac(&self, secrets: &dyn SecretStore) {
        let chosen = ConnectionFile {
            target: Target::AnotherMac {
                address: ADDRESS.into(),
            },
            server_id: Some(SERVER.into()),
            server_name: Some("Other Mac".into()),
            level: Some(Level::Admin),
            waiting: None,
        };
        let json = serde_json::to_vec_pretty(&chosen).unwrap();
        fs::write(self.file(), json).unwrap();
        let item = KeyItem {
            mac: key_value(&HybridKey::generate()),
            server: Pinned {
                key: HybridKey::generate().public(),
                name: "Other Mac".into(),
            },
        };
        secrets
            .set(&secret_name(SERVER), &serde_json::to_string(&item).unwrap())
            .unwrap();
    }

    /// The start of the app.
    fn start(&self, secrets: Arc<dyn SecretStore>) -> Client {
        let lock = LibraryLock::try_take(&self.paths.app_support)
            .unwrap()
            .unwrap();
        let server = Server::with_lock(self.core.clone(), clock(), lock, "Mac A".into()).unwrap();
        Client::new(
            self.core.clone(),
            Host::InProcess(server),
            Identity {
                mac_id: self.core.device_id().to_owned(),
                mac_name: "Mac A".into(),
            },
            secrets,
            Arc::new(NoAgent),
        )
    }

    /// The copies `connection.json.unread-<time>` of a file that did not parse.
    fn unread_copies(&self) -> Vec<PathBuf> {
        let mut found: Vec<PathBuf> = fs::read_dir(&self.paths.app_support)
            .unwrap()
            .map(|e| e.unwrap().path())
            .filter(|p| {
                let name = p.file_name().unwrap().to_string_lossy();
                name.starts_with("connection.json.unread-")
            })
            .collect();
        found.sort();
        found
    }

    /// The names of the libraries of this Mac.
    fn libraries(&self) -> Vec<String> {
        self.core
            .libraries()
            .unwrap()
            .into_iter()
            .map(|library| library.name)
            .collect()
    }
}

fn the_other_mac() -> Target {
    Target::AnotherMac {
        address: ADDRESS.into(),
    }
}

/// True if the tests run as the superuser, who reads a file without permission.
#[cfg(unix)]
fn superuser() -> bool {
    // SAFETY: geteuid has no preconditions.
    let uid = unsafe { libc::geteuid() };
    uid == 0
}

#[test]
fn a_connection_file_that_does_not_read_stops_each_call_until_it_reads() {
    let mac = Mac::new();
    let secrets = Arc::new(MemorySecrets::default());
    // A folder in the place of the file: each system refuses to read it as a file.
    fs::create_dir_all(mac.file()).unwrap();
    let before = mac.libraries();
    let client = mac.start(secrets.clone());

    for error in [
        client.libraries().unwrap_err(),
        client.create_library("Not here").unwrap_err(),
        client.connection().unwrap_err(),
        client.pending_changes().unwrap_err(),
        client.connect_to(ADDRESS).unwrap_err(),
        client.check_connection().unwrap_err(),
    ] {
        assert_eq!(error.kind, ErrorKind::Io, "{error:?}");
    }
    assert_eq!(mac.libraries(), before, "a library changed");
    assert!(client.remote_wired().is_none());

    // The other program lets the file go: the file names the other Mac.
    fs::remove_dir(mac.file()).unwrap();
    mac.choose_the_other_mac(secrets.as_ref());

    let connection = client.connection().unwrap();
    assert_eq!(connection.target, the_other_mac());
    assert_eq!(connection.state, LinkState::Connected);
    assert!(client.remote_wired().is_some());
    assert_eq!(mac.libraries(), before);
}

#[cfg(unix)]
#[test]
fn a_connection_file_without_permission_gives_the_message_of_the_fault() {
    use std::os::unix::fs::PermissionsExt as _;
    if superuser() {
        ryn_test_rules::skip("the test runs as the superuser, who reads a file without permission");
        return;
    }
    let mac = Mac::new();
    let secrets = Arc::new(MemorySecrets::default());
    mac.choose_the_other_mac(secrets.as_ref());
    fs::set_permissions(mac.file(), fs::Permissions::from_mode(0o000)).unwrap();
    let before = mac.libraries();
    let client = mac.start(secrets.clone());

    let message = Fault::NoAccess.message();
    assert_eq!(client.connection().unwrap_err().message, message);
    assert_eq!(client.libraries().unwrap_err().message, message);
    assert_eq!(
        client.create_library("Not here").unwrap_err().message,
        message
    );
    assert_eq!(mac.libraries(), before);

    fs::set_permissions(mac.file(), fs::Permissions::from_mode(0o644)).unwrap();
    assert_eq!(client.connection().unwrap().target, the_other_mac());
    assert!(client.remote_wired().is_some());
}

#[cfg(unix)]
#[test]
fn the_choice_of_this_mac_replaces_a_connection_file_that_does_not_read() {
    use std::os::unix::fs::PermissionsExt as _;
    if superuser() {
        ryn_test_rules::skip("the test runs as the superuser, who reads a file without permission");
        return;
    }
    let mac = Mac::new();
    let secrets = Arc::new(MemorySecrets::default());
    mac.choose_the_other_mac(secrets.as_ref());
    fs::set_permissions(mac.file(), fs::Permissions::from_mode(0o000)).unwrap();
    let client = mac.start(secrets.clone());
    assert!(client.libraries().is_err());

    // The rename of the new file replaces the file without permission.
    let connection = client.use_this_mac().unwrap();
    assert_eq!(connection.target, Target::ThisMac);
    let names: Vec<String> = client
        .libraries()
        .unwrap()
        .into_iter()
        .map(|library| library.name)
        .collect();
    assert_eq!(names, mac.libraries());
    let bytes = fs::read(mac.file()).unwrap();
    let file: ConnectionFile = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(file.target, Target::ThisMac);
}

#[test]
fn a_key_that_does_not_read_stops_each_call_until_it_reads() {
    let mac = Mac::new();
    let secrets = Arc::new(HeldSecrets::default());
    mac.choose_the_other_mac(secrets.as_ref());
    secrets.held.store(true, Ordering::SeqCst);
    let before = mac.libraries();
    let client = mac.start(secrets.clone());

    let message = Fault::FileInUse.message();
    assert_eq!(client.connection().unwrap_err().message, message);
    assert_eq!(
        client.create_library("Not here").unwrap_err().message,
        message
    );
    assert_eq!(mac.libraries(), before);

    secrets.held.store(false, Ordering::SeqCst);
    let connection = client.connection().unwrap();
    assert_eq!(connection.target, the_other_mac());
    assert_eq!(connection.state, LinkState::Connected);
}

#[test]
fn a_connection_file_that_is_not_there_shows_this_mac() {
    let mac = Mac::new();
    let client = mac.start(Arc::new(MemorySecrets::default()));
    assert_eq!(client.connection().unwrap().target, Target::ThisMac);
    let names: Vec<String> = client
        .libraries()
        .unwrap()
        .into_iter()
        .map(|library| library.name)
        .collect();
    assert_eq!(names, mac.libraries());
}

/// A `connection.json` that does not parse (a newer version wrote it, or it is damaged) is
/// no choice of this Mac: each call that needs the libraries that the app shows fails with
/// the message of the file, and the file stays as it is. "Use this Mac" is the choice of
/// the user: it writes the new choice and keeps the old file beside it.
#[test]
fn a_connection_file_that_does_not_parse_stays() {
    let mac = Mac::new();
    let damaged = br#"{"target":{"kind":"another-mac","address":"#;
    fs::write(mac.file(), damaged).unwrap();
    let before = mac.libraries();
    let client = mac.start(Arc::new(MemorySecrets::default()));
    let message = text!("core-file-unreadable", what = "connection");

    assert_eq!(client.connection().unwrap_err().message, message);
    assert_eq!(client.libraries().unwrap_err().message, message);
    assert_eq!(
        client.create_library("Not here").unwrap_err().message,
        message
    );
    assert_eq!(client.connect_to(ADDRESS).unwrap_err().message, message);
    assert_eq!(mac.libraries(), before);
    assert_eq!(fs::read(mac.file()).unwrap(), damaged);

    let connection = client.use_this_mac().unwrap();
    assert_eq!(connection.target, Target::ThisMac);
    assert_eq!(client.libraries().unwrap().len(), before.len());
    let unread = mac.unread_copies();
    assert_eq!(unread.len(), 1, "{unread:?}");
    assert_eq!(fs::read(&unread[0]).unwrap(), damaged);
    let file: ConnectionFile = serde_json::from_slice(&fs::read(mac.file()).unwrap()).unwrap();
    assert_eq!(file.target, Target::ThisMac);
}

/// A key of a newer version stays in `connection.json` when the app writes the file again
/// (`ryn_core::kept_json`).
#[test]
fn a_rewrite_of_the_connection_file_keeps_the_keys_of_a_newer_version() {
    let mac = Mac::new();
    let secrets = Arc::new(MemorySecrets::default());
    mac.choose_the_other_mac(secrets.as_ref());
    let mut held: serde_json::Value =
        serde_json::from_slice(&fs::read(mac.file()).unwrap()).unwrap();
    held["future"] = serde_json::json!(1);
    fs::write(mac.file(), serde_json::to_vec(&held).unwrap()).unwrap();
    let client = mac.start(secrets);
    client.use_this_mac().unwrap();
    let after: serde_json::Value = serde_json::from_slice(&fs::read(mac.file()).unwrap()).unwrap();
    assert_eq!(after["future"], 1, "{after}");
    assert_eq!(after["target"]["kind"], "this-mac", "{after}");
}

/// A level of a newer version in `connection.json` reads as Guest: the app shows the other
/// Mac, and the file is not "damaged".
#[test]
fn an_unknown_level_in_the_connection_file_reads_as_guest() {
    let mac = Mac::new();
    let secrets = Arc::new(MemorySecrets::default());
    mac.choose_the_other_mac(secrets.as_ref());
    let mut held: serde_json::Value =
        serde_json::from_slice(&fs::read(mac.file()).unwrap()).unwrap();
    held["level"] = serde_json::json!("owner");
    fs::write(mac.file(), serde_json::to_vec(&held).unwrap()).unwrap();
    let client = mac.start(secrets);
    let connection = client.connection().unwrap();
    assert_eq!(connection.target, the_other_mac());
    assert_eq!(connection.level, Some(Level::Guest));
}

/// A second file that does not parse goes beside the first copy: no copy writes over an
/// earlier one (`ryn_core::config::set_aside`).
#[test]
fn a_copy_of_a_connection_file_that_does_not_parse_never_replaces_an_earlier_copy() {
    let mac = Mac::new();
    let first = b"{\"target\": ".to_vec();
    fs::write(mac.file(), &first).unwrap();
    mac.start(Arc::new(MemorySecrets::default()))
        .use_this_mac()
        .unwrap();
    let second = b"{\"server_id\": ".to_vec();
    fs::write(mac.file(), &second).unwrap();
    mac.start(Arc::new(MemorySecrets::default()))
        .use_this_mac()
        .unwrap();
    let copies: Vec<Vec<u8>> = mac
        .unread_copies()
        .iter()
        .map(|p| fs::read(p).unwrap())
        .collect();
    assert_eq!(copies.len(), 2, "{copies:?}");
    assert!(copies.contains(&first) && copies.contains(&second));
}

/// A byte order mark of UTF-8 in front of `connection.json` is not part of it: the file
/// reads, as the other files of the app.
#[test]
fn a_connection_file_with_a_byte_order_mark_reads() {
    let mac = Mac::new();
    let secrets = Arc::new(MemorySecrets::default());
    mac.choose_the_other_mac(secrets.as_ref());
    let mut bytes = b"\xef\xbb\xbf".to_vec();
    bytes.extend(fs::read(mac.file()).unwrap());
    fs::write(mac.file(), bytes).unwrap();
    let client = mac.start(secrets);
    assert_eq!(client.connection().unwrap().target, the_other_mac());
}

/// A target of a newer version in `connection.json` reads as this Mac, the safe side: the
/// app connects to no other Mac that it does not know how to reach. The file keeps the
/// target until the user chooses a server, and then the choice of the user goes into the
/// file, also when it is this Mac (`ryn_core::kept_json`).
#[test]
fn a_target_of_a_newer_version_shows_this_mac_and_stays_in_the_file() {
    let mac = Mac::new();
    let newer = serde_json::json!({
        "target": {"kind": "tunnel", "relay": "r.example"},
        "server_id": SERVER,
        "server_name": "Other Mac",
        "level": "admin"
    });
    fs::write(mac.file(), serde_json::to_vec(&newer).unwrap()).unwrap();
    let before = mac.libraries();
    let client = mac.start(Arc::new(MemorySecrets::default()));
    let connection = client.connection().unwrap();
    assert_eq!(connection.target, Target::ThisMac);
    assert_eq!(client.libraries().unwrap().len(), before.len());
    let file =
        || -> serde_json::Value { serde_json::from_slice(&fs::read(mac.file()).unwrap()).unwrap() };
    assert_eq!(file()["target"], newer["target"]);
    assert!(mac.unread_copies().is_empty());

    client.use_this_mac().unwrap();
    assert_eq!(file()["target"]["kind"], "this-mac", "{}", file());
}
