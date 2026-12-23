//! The commands `allow` and `level` of `ryn-server` give a device no level that the owner
//! did not type or see.
//!
//! Linux only, the system of `ryn-server`: `HOME` gives the program a home of its own.

#![cfg(target_os = "linux")]

use std::process::{Command, Output};
use std::sync::Arc;

use ryn_api::{Level, ListenAddress};
use ryn_core::config::Paths;
use ryn_core::{Core, MemorySecrets};
use ryn_protocol::keys::HybridKey;
use ryn_server::macs::Macs;
use ryn_server::{LibraryLock, Server, ServerConfig};
use ryn_store::{Clock, SystemClock};

const DEVICE: &str = "device-b";

/// The server of a home of its own, with one paired device.
struct Home {
    dir: tempfile::TempDir,
    server: Arc<Server>,
}

impl Home {
    fn with_a_device(level: Level) -> Home {
        let dir = tempfile::tempdir().unwrap();
        let app_support = Paths::for_home(dir.path()).app_support;
        ServerConfig {
            enabled: true,
            listen: ListenAddress::ThisMac,
            port: 0,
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
        let core = Arc::new(Core::production_with_secrets(dir.path(), secrets).unwrap());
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

    /// Runs a command that must fail, and gives its message.
    fn refused(&self, args: &[&str]) -> String {
        let output = self.run(args);
        assert_eq!(output.status.code(), Some(1), "{args:?}: {output:?}");
        String::from_utf8(output.stderr).unwrap()
    }

    fn level(&self) -> Level {
        self.server.connected_macs().macs[0].level
    }

    /// The level that the device asks for, while its request waits.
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
fn allow_gives_the_level_of_the_access_request() {
    for typed in [None, Some("admin")] {
        let home = Home::with_a_device(Level::Reading);
        home.server.ask_for_level(DEVICE, Level::Admin).unwrap();
        let args: Vec<&str> = ["allow", DEVICE].into_iter().chain(typed).collect();
        let output = home.run(&args);
        assert!(output.status.success(), "{args:?}: {output:?}");
        assert_eq!(home.level(), Level::Admin, "{args:?}");
        assert_eq!(home.asked_for(), None);
    }
}

#[test]
fn level_without_a_level_changes_nothing_and_prints_the_usage() {
    for level in [Level::Guest, Level::Admin] {
        let home = Home::with_a_device(level);
        let message = home.refused(&["level", DEVICE]);
        assert!(message.contains("level DEVICE LEVEL"), "{message}");
        assert_eq!(home.level(), level);
    }
}
