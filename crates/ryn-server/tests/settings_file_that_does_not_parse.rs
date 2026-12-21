//! A `server.json` that does not parse (a newer version wrote it, or it is damaged) stays as
//! it is: the server runs with the defaults (Readwyn server off, so no other device
//! connects), its status gives the message of the file, and a change of a setting fails
//! with that message and writes nothing (`docs/storage.md`, "Readwyn server").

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

#[test]
fn a_settings_file_that_does_not_parse_stays() {
    let dir = tempfile::tempdir().unwrap();
    let paths = Paths::for_home(&dir.path().join("home"));
    std::fs::create_dir_all(&paths.app_support).unwrap();
    let file = ServerConfig::file(&paths.app_support);
    let damaged = br#"{"enabled": true, "listen": {"tunnel": "relay"}, "port": 0}"#;
    std::fs::write(&file, damaged).unwrap();
    let message = ryn_text::text!("core-file-unreadable", what = "server");

    let server = server(&paths);
    server.wait_for_key();
    let status = server.status();

    assert!(!status.enabled);
    assert_eq!(status.listen_error.as_deref(), Some(message.as_str()));
    assert_eq!(server.save_enabled(true).unwrap_err().message, message);
    assert_eq!(
        server.set_menu_bar_icon(false).unwrap_err().message,
        message
    );
    assert_eq!(
        server
            .set_listen(ListenAddress::AllNetworks, 7314)
            .unwrap_err()
            .message,
        message
    );
    assert_eq!(server.tcp_address(), None);
    server.release();
    assert_eq!(std::fs::read(&file).unwrap(), damaged);
    assert!(!ServerConfig::load(&paths.app_support).enabled);
}
