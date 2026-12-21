//! `Server::release` gives up the libraries, and the process that takes them reads
//! `reader-apps.json`, `macs.json`, and the settings once (`Server::with_lock`). After
//! the release, the server changes none of them: a change would never reach the other
//! process, and a later write would put back what that process changed
//! (`docs/engine/server.md`, "Which process holds the libraries").

use std::sync::Arc;

use ryn_api::{ErrorKind, ListenAddress};
use ryn_core::config::Paths;
use ryn_core::{Core, MemorySecrets, Services};
use ryn_server::{LibraryLock, Server, ServerConfig};
use ryn_store::StepClock;

fn clock() -> Arc<StepClock> {
    StepClock::at(1_800_000_000_000, 1000)
}

fn core(paths: &Paths) -> Arc<Core> {
    Arc::new(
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
    )
}

/// The server of a process that holds the libraries of `paths`.
fn server(paths: &Paths) -> Arc<Server> {
    let lock = LibraryLock::try_take(&paths.app_support)
        .unwrap()
        .expect("no other process holds the libraries");
    Server::with_lock(core(paths), clock(), lock, "Mac A".into()).unwrap()
}

#[test]
fn a_released_server_changes_no_reader_app_and_no_setting() {
    let dir = tempfile::tempdir().unwrap();
    let paths = Paths::for_home(&dir.path().join("home"));
    ServerConfig {
        port: 0,
        opds_port: 0,
        ..ServerConfig::default()
    }
    .save(&paths.app_support)
    .unwrap();
    let released = server(&paths);
    let added = released.add_reader_app("KOReader", false).unwrap();
    released.release();

    let changes = [
        (
            "Remove… of a reader app",
            released.remove_reader_app(&added.app.id),
        ),
        (
            "Add of a reader app",
            released.add_reader_app("Other", false).map(|_| ()),
        ),
        (
            "Currently reading of a reader app",
            released.set_reader_app_currently_reading(&added.app.id, true),
        ),
        (
            "Network",
            released.set_listen(ListenAddress::AllNetworks, 4567),
        ),
        ("the menu bar icon", released.set_menu_bar_icon(false)),
        (
            "Share with reader apps",
            released.set_reader_app_sharing(true),
        ),
        (
            "the port of the catalogue",
            released.set_reader_app_port(4568),
        ),
        (
            "the other names of the catalogue",
            released.set_reader_app_names(&["books.example".to_owned()]),
        ),
    ];
    for (what, result) in changes {
        let error = result.expect_err(what);
        assert_eq!(
            error.kind,
            ErrorKind::Network,
            "{what}: the window must send the change again to the process that holds the \
             libraries: {error:?}"
        );
    }

    // The process that takes the libraries next reads the files as they were at the
    // release.
    let next = server(&paths);
    let apps: Vec<String> = next.reader_apps().apps.into_iter().map(|a| a.id).collect();
    assert_eq!(apps, vec![added.app.id.clone()]);
    assert!(
        next.sign_in_reader_app(&added.app.user, &added.password)
            .is_some()
    );
    let config = next.config();
    assert_eq!(config.listen, ListenAddress::ThisMac);
    assert_eq!((config.port, config.opds_port), (0, 0));
    assert!(config.menu_bar_icon);
    assert!(!config.opds);
    assert!(config.opds_names.is_empty());
}
