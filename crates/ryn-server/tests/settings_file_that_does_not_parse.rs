use std::sync::Arc;

use ryn_api::calls::LibraryCalls;
use ryn_api::{Level, ListenAddress};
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

fn home_that_shares() -> (tempfile::TempDir, Paths) {
    let dir = tempfile::tempdir().unwrap();
    let paths = Paths::for_home(&dir.path().join("home"));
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
fn a_list_of_paired_devices_that_does_not_parse_keeps_the_server_closed_and_the_libraries_open() {
    let (_dir, paths) = home_that_shares();
    let file = paths.app_support.join("macs.json");
    std::fs::write(&file, b"{").unwrap();

    let server = server(&paths);
    server.start().unwrap();

    assert_eq!(server.core().libraries().unwrap().len(), 1);
    let message = server.status().listen_error.expect("Settings says why");
    assert!(message.contains("paired devices"), "{message}");
    assert_eq!(server.status().addresses, Vec::<String>::new());
    assert_eq!(server.tcp_address(), None);
    assert!(server.opds_address().is_some());
    let refused = server.new_pairing_code(Level::Reading).unwrap_err();
    assert_eq!(refused.message, message);
    server.release();
    assert_eq!(std::fs::read(&file).unwrap(), b"{");
}

#[test]
fn a_list_of_reader_apps_that_does_not_parse_keeps_the_catalogue_closed_and_the_libraries_open() {
    let (_dir, paths) = home_that_shares();
    let file = paths.app_support.join("reader-apps.json");
    std::fs::write(&file, b"{").unwrap();

    let server = server(&paths);
    server.start().unwrap();

    assert_eq!(server.core().libraries().unwrap().len(), 1);
    let message = server
        .reader_apps()
        .listen_error
        .expect("Settings says why");
    assert!(message.contains("reader apps"), "{message}");
    assert_eq!(server.opds_address(), None);
    assert!(server.tcp_address().is_some());
    let refused = server.add_reader_app("KOReader", false).unwrap_err();
    assert_eq!(refused.message, message);
    server.release();
    assert_eq!(std::fs::read(&file).unwrap(), b"{");
}
