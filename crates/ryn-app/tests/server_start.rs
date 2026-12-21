//! A background server that cannot start (`readwyn --server`, `docs/engine/server.md`, "The
//! background server"): it ends with status 0, so the launch agent does not start it again
//! every 10 s, and the reason is in its log, `server.log` of the app folder.
//!
//! Linux only: the test runs the program in a home of its own, and the D-Bus address names
//! no bus, as on a computer without a desktop session.

#![cfg(target_os = "linux")]

use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use ryn_core::config::Paths;

#[test]
fn a_background_server_that_cannot_start_ends_with_status_0_and_logs_why() {
    let home = tempfile::tempdir().unwrap();
    let paths = Paths::for_home(home.path());
    // A folder in place of the lock file of the libraries: the lock does not open.
    std::fs::create_dir_all(ryn_server::lock_path(&paths.app_support)).unwrap();
    let mut child = Command::new(env!("CARGO_BIN_EXE_readwyn"))
        .arg("--server")
        .env("HOME", home.path())
        .env_remove("XDG_DATA_HOME")
        .env_remove("XDG_CACHE_HOME")
        .env_remove("XDG_CONFIG_HOME")
        .env_remove("READWYN_LIBRARY")
        .env(
            "DBUS_SESSION_BUS_ADDRESS",
            "unix:path=/nonexistent/readwyn-test-bus",
        )
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let start = Instant::now();
    let status = loop {
        if let Some(status) = child.try_wait().unwrap() {
            break status;
        }
        if start.elapsed() > Duration::from_secs(60) {
            let _ = child.kill();
            panic!("readwyn --server did not end");
        }
        std::thread::sleep(Duration::from_millis(20));
    };
    assert_eq!(status.code(), Some(0), "{status:?}");
    let log = std::fs::read_to_string(paths.app_support.join("server.log")).unwrap();
    assert!(log.contains("readwyn --server: start at"), "{log}");
    assert!(log.contains("Readwyn server could not start"), "{log}");
}
