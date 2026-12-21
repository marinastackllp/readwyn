//! A new choice of the server goes to `connection.json` first. If the file cannot keep it
//! (another program holds it, a read-only folder), the call gives the message of the fault
//! and changes nothing: the app goes on with the server that the file names
//! (`docs/storage.md`, "The client and the server").
//!
//! The tests make the app folder read-only, so the new file cannot replace
//! `connection.json`. The superuser writes into a read-only folder: the tests then do
//! nothing. The module runs on Unix only (`client.rs`).

use super::*;

use ryn_core::config::Paths;
use ryn_core::{MemorySecrets, Services};
use ryn_store::StepClock;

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

/// True if the tests run as the superuser, who writes into a read-only folder.
fn superuser() -> bool {
    // SAFETY: geteuid has no preconditions.
    let uid = unsafe { libc::geteuid() };
    uid == 0
}

/// A folder that is read-only while the value lives.
struct ReadOnly(PathBuf);

impl ReadOnly {
    fn new(folder: &Path) -> ReadOnly {
        use std::os::unix::fs::PermissionsExt as _;
        fs::set_permissions(folder, fs::Permissions::from_mode(0o555)).unwrap();
        ReadOnly(folder.to_owned())
    }
}

impl Drop for ReadOnly {
    fn drop(&mut self) {
        use std::os::unix::fs::PermissionsExt as _;
        let _ = fs::set_permissions(&self.0, fs::Permissions::from_mode(0o755));
    }
}

/// The other Mac: Readwyn server on, on a free port of `127.0.0.1`, with the library
/// "There".
struct OtherMac {
    _dir: tempfile::TempDir,
    core: Arc<Core>,
    server: Arc<Server>,
}

impl OtherMac {
    fn new() -> OtherMac {
        let dir = tempfile::tempdir().unwrap();
        let paths = Paths::for_home(&dir.path().join("home"));
        ryn_server::ServerConfig {
            enabled: true,
            port: 0,
            ..ryn_server::ServerConfig::default()
        }
        .save(&paths.app_support)
        .unwrap();
        let core = test_core(&paths);
        core.create_library("There").unwrap();
        let lock = LibraryLock::try_take(&paths.app_support).unwrap().unwrap();
        let server = Server::with_lock(core.clone(), clock(), lock, "Other Mac".into()).unwrap();
        server.start().unwrap();
        server.wait_for_key();
        OtherMac {
            _dir: dir,
            core,
            server,
        }
    }

    fn address(&self) -> String {
        self.server.tcp_address().unwrap().to_string()
    }

    fn library_names(&self) -> Vec<String> {
        names(self.core.libraries().unwrap())
    }
}

/// This Mac, with the library "Here", and its app.
struct ThisMac {
    _dir: tempfile::TempDir,
    paths: Paths,
    core: Arc<Core>,
    client: Client,
}

impl ThisMac {
    fn new() -> ThisMac {
        let dir = tempfile::tempdir().unwrap();
        let paths = Paths::for_home(&dir.path().join("home"));
        fs::create_dir_all(&paths.app_support).unwrap();
        let core = test_core(&paths);
        core.create_library("Here").unwrap();
        let lock = LibraryLock::try_take(&paths.app_support).unwrap().unwrap();
        let server = Server::with_lock(core.clone(), clock(), lock, "Mac A".into()).unwrap();
        let client = Client::new(
            core.clone(),
            Host::InProcess(server),
            Identity {
                mac_id: core.device_id().to_owned(),
                mac_name: "Mac A".into(),
            },
            Arc::new(MemorySecrets::default()),
            Arc::new(NoAgent),
        );
        ThisMac {
            _dir: dir,
            paths,
            core,
            client,
        }
    }

    /// The app folder, which holds `connection.json`.
    fn app_folder(&self) -> &Path {
        &self.paths.app_support
    }

    /// The target that `connection.json` names.
    fn file_target(&self) -> Target {
        let bytes = fs::read(self.paths.app_support.join("connection.json")).unwrap();
        let file: ConnectionFile = serde_json::from_slice(&bytes).unwrap();
        file.target
    }

    /// The names of the libraries that the app shows.
    fn shown_names(&self) -> Vec<String> {
        names(self.client.libraries().unwrap())
    }

    fn library_names(&self) -> Vec<String> {
        names(self.core.libraries().unwrap())
    }

    /// Pairs with `other` at the Admin level with a code, and shows its libraries.
    fn pair_with(&self, other: &OtherMac) {
        let code = other.server.new_pairing_code(Level::Admin).unwrap().code;
        let found = self.client.connect_to(&other.address()).unwrap();
        assert!(
            matches!(found.state, LinkState::NeedsPairing | LinkState::Removed),
            "{found:?}"
        );
        let paired = self.client.pair_with_code(&code).unwrap();
        assert_eq!(paired.state, LinkState::Connected, "{paired:?}");
    }
}

fn names(libraries: Vec<LibraryInfo>) -> Vec<String> {
    let mut names: Vec<String> = libraries.into_iter().map(|l| l.name).collect();
    names.sort();
    names
}

fn the_other_mac(other: &OtherMac) -> Target {
    Target::AnotherMac {
        address: other.address(),
    }
}

#[test]
fn a_choice_of_this_mac_that_the_file_cannot_keep_changes_nothing() {
    if superuser() {
        ryn_test_rules::skip("the test runs as the superuser, who writes into a read-only folder");
        return;
    }
    let other = OtherMac::new();
    let mac = ThisMac::new();
    mac.pair_with(&other);
    let before = mac.client.connection().unwrap();
    assert_eq!(mac.file_target(), the_other_mac(&other));

    let error = {
        let _read_only = ReadOnly::new(mac.app_folder());
        mac.client.use_this_mac().unwrap_err()
    };
    assert_eq!(error.kind, ErrorKind::Io, "{error:?}");
    // The app goes on with the other Mac, as the file says.
    assert_eq!(mac.client.connection().unwrap(), before);
    assert!(mac.client.remote_wired().is_some());
    assert_eq!(mac.shown_names(), other.library_names());
    assert_eq!(mac.file_target(), the_other_mac(&other));

    // The file can change again: the choice works.
    let now = mac.client.use_this_mac().unwrap();
    assert_eq!(now.target, Target::ThisMac);
    assert!(mac.client.remote_wired().is_none());
    assert_eq!(mac.shown_names(), mac.library_names());
    assert_eq!(mac.file_target(), Target::ThisMac);
}

#[test]
fn a_connection_that_the_file_cannot_keep_changes_nothing() {
    if superuser() {
        ryn_test_rules::skip("the test runs as the superuser, who writes into a read-only folder");
        return;
    }
    let other = OtherMac::new();
    let mac = ThisMac::new();
    mac.pair_with(&other);
    mac.client.use_this_mac().unwrap();
    let before = mac.client.connection().unwrap();

    let error = {
        let _read_only = ReadOnly::new(mac.app_folder());
        mac.client.connect_to(&other.address()).unwrap_err()
    };
    assert_eq!(error.kind, ErrorKind::Io, "{error:?}");
    // The app goes on with this Mac, as the file says: no call goes to the other Mac.
    assert_eq!(mac.client.connection().unwrap(), before);
    assert!(mac.client.remote_wired().is_none());
    assert_eq!(mac.shown_names(), mac.library_names());
    assert_eq!(mac.file_target(), Target::ThisMac);

    // The file can change again: the connection works.
    let now = mac.client.connect_to(&other.address()).unwrap();
    assert_eq!(now.state, LinkState::Connected, "{now:?}");
    assert_eq!(now.target, the_other_mac(&other));
    assert_eq!(mac.shown_names(), other.library_names());
    assert_eq!(mac.file_target(), the_other_mac(&other));
}

#[test]
fn a_pairing_that_the_file_cannot_keep_connects_at_the_next_try_without_a_code() {
    if superuser() {
        ryn_test_rules::skip("the test runs as the superuser, who writes into a read-only folder");
        return;
    }
    let other = OtherMac::new();
    let mac = ThisMac::new();
    let code = other.server.new_pairing_code(Level::Admin).unwrap().code;
    let found = mac.client.connect_to(&other.address()).unwrap();
    assert!(
        matches!(found.state, LinkState::NeedsPairing | LinkState::Removed),
        "{found:?}"
    );

    let error = {
        let _read_only = ReadOnly::new(mac.app_folder());
        mac.client.pair_with_code(&code).unwrap_err()
    };
    assert_eq!(error.kind, ErrorKind::Io, "{error:?}");
    assert!(mac.client.remote_wired().is_none());
    assert_ne!(mac.client.connection().unwrap().state, LinkState::Connected);
    assert_eq!(mac.shown_names(), mac.library_names());

    // The key of the pairing stayed: the next connection needs no code.
    let now = mac.client.connect_to(&other.address()).unwrap();
    assert_eq!(now.state, LinkState::Connected, "{now:?}");
    assert_eq!(mac.shown_names(), other.library_names());
    assert_eq!(mac.file_target(), the_other_mac(&other));
}
