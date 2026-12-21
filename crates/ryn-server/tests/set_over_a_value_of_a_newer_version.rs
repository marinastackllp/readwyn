//! The user sets the value that a value of a newer version of `server.json` reads as: the
//! file then holds the value of the user, and a newer version no longer gives the value
//! that the user replaced (`ryn_core::kept_json::kept`, `docs/storage.md`, "Files of the app
//! folder").

use std::sync::Arc;

use ryn_api::ListenAddress;
use ryn_core::config::Paths;
use ryn_core::{Core, MemorySecrets, Services};
use ryn_server::{LibraryLock, Server, ServerConfig};
use ryn_store::StepClock;

fn clock() -> Arc<StepClock> {
    StepClock::at(1_800_000_000_000, 1000)
}

fn server(paths: &Paths) -> Arc<Server> {
    let core = Arc::new(
        Core::new(
            paths.clone(),
            Services {
                clock: clock(),
                secrets: Arc::new(MemorySecrets::default()),
                http: Arc::new(ryn_http::FakeHttp::new()),
                metadata_sources: Vec::new(),
                sync_services: Vec::new(),
                dictionaries: ryn_dict::Dictionaries::default(),
                speaker: Arc::new(ryn_speech::Silent),
            },
        )
        .unwrap(),
    );
    let lock = LibraryLock::try_take(&paths.app_support)
        .unwrap()
        .expect("no other process holds the libraries");
    Server::with_lock(core, clock(), lock, "Mac A".into()).unwrap()
}

/// An address of a newer version reads as "This Mac". The user chooses "This Mac" with the
/// same port: the file holds `this-mac`, and the keys of a newer version stay.
#[test]
fn the_user_sets_this_mac_over_an_address_of_a_newer_version() {
    let dir = tempfile::tempdir().unwrap();
    let paths = Paths::for_home(&dir.path().join("home"));
    std::fs::create_dir_all(&paths.app_support).unwrap();
    let file = ServerConfig::file(&paths.app_support);
    std::fs::write(
        &file,
        br#"{"listen": {"kind": "tailnet", "address": "t1"}, "port": 7314, "future": 1}"#,
    )
    .unwrap();
    let server = server(&paths);
    server.wait_for_key();
    assert_eq!(server.config().listen, ListenAddress::ThisMac);
    server.set_listen(ListenAddress::ThisMac, 7314).unwrap();
    let written: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&file).unwrap()).unwrap();
    assert_eq!(written["listen"], serde_json::json!({"kind": "this-mac"}));
    assert_eq!(written["port"], 7314);
    assert_eq!(written["future"], 1);
    server.release();
}
