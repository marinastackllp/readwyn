#![cfg(target_os = "linux")]

use std::process::{Command, Output};
use std::sync::Arc;

use ryn_api::{Level, ListenAddress};
use ryn_client::{Endpoint, Identity, Link};
use ryn_core::config::Paths;
use ryn_core::{Core, MemorySecrets};
use ryn_protocol::keys::HybridKey;
use ryn_server::macs::Macs;
use ryn_server::{LibraryLock, Server, ServerConfig};
use ryn_store::{Clock, SystemClock};

const DEVICE: &str = "device-b";

fn free_port() -> u16 {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    listener.local_addr().unwrap().port()
}

struct Home {
    dir: tempfile::TempDir,
    server: Arc<Server>,
}

impl Home {
    fn with_a_device(level: Level) -> Home {
        let dir = tempfile::tempdir().unwrap();
        let paths = Paths::for_home(dir.path());
        let app_support = paths.app_support.clone();
        ServerConfig {
            enabled: true,
            listen: ListenAddress::ThisMac,
            port: free_port(),
            ..ServerConfig::default()
        }
        .save(&app_support)
        .unwrap();
        let mut macs = Macs::load(&app_support.join("macs.json")).unwrap();
        let now = SystemClock.now();
        let (code, _) = macs.new_code(level, now);
        let key = HybridKey::generate().public();
        macs.pair_with_code(DEVICE, "Laptop", &key, "192.168.1.31", &code, now)
            .unwrap();
        drop(macs);

        let secrets = Arc::new(MemorySecrets::default());
        let core = Arc::new(Core::production_with_secrets(paths, secrets).unwrap());
        let lock = LibraryLock::try_take(&app_support).unwrap().unwrap();
        let server =
            Server::with_lock(core, Arc::new(SystemClock), lock, "home-nas".into()).unwrap();
        server.start().unwrap();
        Home { dir, server }
    }

    fn run(&self, args: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_ryn-server"))
            .args(args)
            .env("HOME", self.dir.path())
            .env_remove("XDG_DATA_HOME")
            .env_remove("XDG_CACHE_HOME")
            .output()
            .unwrap()
    }

    fn refused(&self, args: &[&str]) -> String {
        let output = self.run(args);
        assert_eq!(output.status.code(), Some(1), "{args:?}: {output:?}");
        String::from_utf8(output.stderr).unwrap()
    }

    fn level(&self) -> Level {
        self.server.connected_macs().macs[0].level
    }

    fn level_of(&self, id: &str) -> Option<Level> {
        let macs = self.server.connected_macs().macs;
        macs.iter().find(|mac| mac.id == id).map(|mac| mac.level)
    }

    fn asks_to_pair(&self, id: &str) -> String {
        let endpoint = Endpoint::tcp(&format!("127.0.0.1:{}", self.server.status().port));
        let identity = Identity {
            mac_id: id.to_owned(),
            mac_name: "Tablet".to_owned(),
        };
        let key = HybridKey::generate();
        let (_, asked) = Link::ask_to_pair(&endpoint.unwrap(), &identity, &key, &|_| None);
        asked.unwrap().number
    }

    fn asked_for(&self) -> Option<Level> {
        let requests = self.server.connected_macs().access_requests;
        requests.first().map(|request| request.level)
    }
}

#[test]
fn allow_with_another_level_than_the_access_request_changes_nothing() {
    let home = Home::with_a_device(Level::Reading);
    home.server.ask_for_level(DEVICE, Level::Admin).unwrap();
    for typed in ["guest", "reading", "xyz"] {
        home.refused(&["allow", DEVICE, typed]);
        assert_eq!(home.level(), Level::Reading, "allow DEVICE {typed}");
        assert_eq!(home.asked_for(), Some(Level::Admin));
    }
    let message = home.refused(&["allow", DEVICE, "reading"]);
    assert!(message.contains("asks for the level admin"), "{message}");
}

#[test]
fn sec_allow_gives_an_access_request_only_the_level_that_the_owner_types() {
    let home = Home::with_a_device(Level::Reading);
    home.server.ask_for_level(DEVICE, Level::Admin).unwrap();
    let message = home.refused(&["allow", DEVICE]);
    assert!(message.contains("allow device-b LEVEL"), "{message}");
    let message = home.refused(&["allow", DEVICE, "731054"]);
    assert!(message.contains("allow device-b LEVEL"), "{message}");
    assert_eq!(home.level(), Level::Reading);
    assert_eq!(home.asked_for(), Some(Level::Admin));

    let output = home.run(&["allow", DEVICE, "admin"]);
    assert!(output.status.success(), "{output:?}");
    assert_eq!(home.level(), Level::Admin);
    assert_eq!(home.asked_for(), None);
}

#[test]
fn sec_allow_of_a_new_device_needs_the_pairing_number() {
    let home = Home::with_a_device(Level::Reading);
    let number = home.asks_to_pair("device-c");
    let other = if number == "000000" {
        "000001"
    } else {
        "000000"
    };
    for typed in [None, Some("reading"), Some(other)] {
        let args: Vec<&str> = ["allow", "device-c"].into_iter().chain(typed).collect();
        let message = home.refused(&args);
        assert!(message.contains("pairing number"), "{args:?}: {message}");
        assert!(!message.contains(&number), "{args:?}: {message}");
        assert_eq!(home.level_of("device-c"), None, "{args:?}");
    }
    let output = home.run(&["allow", "device-c", &number]);
    assert!(output.status.success(), "{output:?}");
    assert_eq!(home.level_of("device-c"), Some(Level::Reading));

    let number = home.asks_to_pair("device-d");
    let (first, last) = number.split_at(3);
    let output = home.run(&["allow", "device-d", first, last, "guest"]);
    assert!(output.status.success(), "{output:?}");
    assert_eq!(home.level_of("device-d"), Some(Level::Guest));
}

#[test]
fn level_changes_a_level_only_to_the_level_that_the_owner_types() {
    for level in [Level::Guest, Level::Admin] {
        let home = Home::with_a_device(level);
        let message = home.refused(&["level", DEVICE]);
        assert!(message.contains("level DEVICE LEVEL"), "{message}");
        assert_eq!(home.level(), level);
        let output = home.run(&["level", DEVICE, "reading"]);
        assert!(output.status.success(), "{output:?}");
        assert_eq!(home.level(), Level::Reading);
    }
}

#[test]
fn guests_shows_and_changes_what_a_guest_sees() {
    let home = Home::with_a_device(Level::Guest);
    let printed = |args: &[&str]| {
        let output = home.run(args);
        assert!(output.status.success(), "{args:?}: {output:?}");
        String::from_utf8(output.stdout).unwrap()
    };
    assert_eq!(
        printed(&["guests"]),
        "status\toff\nprogress\toff\nrating\toff\n"
    );
    assert_eq!(
        printed(&["guests", "progress", "on"]),
        "status\toff\nprogress\ton\nrating\toff\n"
    );
    assert!(home.server.config().guest_sees.progress);
    for wrong in [
        &["guests", "highlights", "on"],
        &["guests", "status", "yes"],
    ] {
        home.refused(wrong);
    }
    let sees = home.server.config().guest_sees;
    assert!(!sees.status && sees.progress && !sees.rating);
}
