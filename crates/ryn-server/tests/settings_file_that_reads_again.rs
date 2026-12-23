//! A `server.json` that did not read or parse at the start of the server, and that reads
//! again later (the other program closed it, or the user corrected it by hand): the first
//! change of a setting keeps the other values of the file, and the server then runs with
//! them.

use std::sync::Arc;

use ryn_api::{ApiResult, ListenAddress};
use ryn_core::config::Paths;
use ryn_core::{Core, MemorySecrets, Services};
use ryn_server::network_marks::Attached;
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
    let server = Server::with_lock(core, clock(), lock, "Mac A".into()).unwrap();
    server.set_attached_networks(Vec::new);
    server.wait_for_key();
    server
}

/// Why `server.json` gave no settings at the start.
#[derive(Debug, Clone, Copy)]
enum Fault {
    DoesNotParse,
    DoesNotRead,
}

/// A server that started while its `server.json` had the fault `fault`. The file holds
/// `settings` now.
fn server_before_the_file_reads(
    fault: Fault,
    settings: &ServerConfig,
    start: bool,
) -> (tempfile::TempDir, Paths, Arc<Server>) {
    let dir = tempfile::tempdir().unwrap();
    let paths = Paths::for_home(&dir.path().join("home"));
    std::fs::create_dir_all(&paths.app_support).unwrap();
    let file = ServerConfig::file(&paths.app_support);
    match fault {
        Fault::DoesNotParse => std::fs::write(&file, b"{\"enabled\": tr").unwrap(),
        // A folder in the place of the file: a read of it fails on each system.
        Fault::DoesNotRead => std::fs::create_dir(&file).unwrap(),
    }
    let server = server(&paths);
    if start {
        server.start().unwrap();
    }
    assert!(server.status().listen_error.is_some(), "{fault:?}");
    assert!(!server.status().enabled, "{fault:?}");
    match fault {
        Fault::DoesNotParse => std::fs::remove_file(&file).unwrap(),
        Fault::DoesNotRead => std::fs::remove_dir(&file).unwrap(),
    }
    settings.save(&paths.app_support).unwrap();
    (dir, paths, server)
}

type Change = fn(&Arc<Server>) -> ApiResult<()>;

#[test]
fn the_first_change_keeps_the_values_of_a_file_that_reads_again() {
    let settings = ServerConfig {
        enabled: true,
        listen: ListenAddress::AllNetworks,
        port: 7999,
        menu_bar_icon: true,
        opds: true,
        opds_port: 8999,
        opds_names: vec!["mac.example".to_owned()],
        shared_networks: vec!["home".to_owned()],
    };
    let changes: [(&str, Change, ServerConfig); 3] = [
        (
            "the menu bar icon",
            |server| server.set_menu_bar_icon(false),
            ServerConfig {
                menu_bar_icon: false,
                ..settings.clone()
            },
        ),
        (
            "the other names of the catalogue",
            |server| server.set_reader_app_names(&["books.example".to_owned()]),
            ServerConfig {
                opds_names: vec!["books.example".to_owned()],
                ..settings.clone()
            },
        ),
        (
            "Readwyn server",
            |server| server.save_enabled(true),
            settings.clone(),
        ),
    ];
    for fault in [Fault::DoesNotParse, Fault::DoesNotRead] {
        for (what, change, expected) in &changes {
            let (_dir, paths, server) = server_before_the_file_reads(fault, &settings, false);

            change(&server).unwrap();

            let held = ServerConfig::read(&paths.app_support).unwrap();
            assert_eq!(held, *expected, "the file after {what}, {fault:?}");
            assert_eq!(server.config(), *expected, "{what}, {fault:?}");
            assert_eq!(server.status().listen_error, None, "{what}, {fault:?}");
            server.release();
        }
    }
}

/// The file says that Readwyn server and the catalogue are on: the first change of another
/// setting opens their ports.
#[test]
fn the_server_listens_as_the_file_that_reads_again_says() {
    let settings = ServerConfig {
        enabled: true,
        listen: ListenAddress::ThisMac,
        port: 0,
        opds: true,
        opds_port: 0,
        ..ServerConfig::default()
    };
    let (_dir, _paths, server) = server_before_the_file_reads(Fault::DoesNotRead, &settings, true);
    assert_eq!(server.tcp_address(), None);

    server.set_menu_bar_icon(false).unwrap();

    assert!(server.status().enabled);
    assert!(server.tcp_address().is_some(), "the port of the server");
    assert!(server.opds_address().is_some(), "the port of the catalogue");
    server.release();
}

#[test]
fn a_file_that_reads_again_opens_no_port_on_a_network_that_is_not_shared() {
    let settings = ServerConfig {
        enabled: true,
        listen: ListenAddress::AllNetworks,
        port: 0,
        opds: true,
        opds_port: 0,
        shared_networks: vec!["home".to_owned()],
        ..ServerConfig::default()
    };
    let (_dir, _paths, server) = server_before_the_file_reads(Fault::DoesNotRead, &settings, true);
    server.set_attached_networks(|| vec![Attached::new("192.168.1.20", "café")]);

    server.set_menu_bar_icon(false).unwrap();

    assert_eq!(server.tcp_address(), None);
    assert_eq!(server.opds_address(), None);
    assert!(server.status().network_paused);
    server.release();
}
