//! The process that takes the libraries undoes each import from calibre that did not end
//! (`Core::hold_libraries`, called by `Server::with_lock`). A core of a process that does
//! not hold them (a command of `readwyn-cli`) keeps the library and its mark
//! (`docs/storage.md`, "An import that did not end").

use std::sync::Arc;

use ryn_api::calls::*;
use ryn_core::config::Paths;
use ryn_core::{Core, MemorySecrets, Services};
use ryn_server::{LibraryLock, Server};
use ryn_store::StepClock;

fn core(paths: &Paths) -> Arc<Core> {
    Arc::new(
        Core::new(
            paths.clone(),
            Services {
                clock: StepClock::at(1_800_000_000_000, 1000),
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

#[test]
fn the_server_that_takes_the_libraries_removes_a_library_of_a_stopped_import() {
    let dir = tempfile::tempdir().unwrap();
    let paths = Paths::for_home(dir.path());
    let first = core(&paths);
    let info = first.create_library("Imported").unwrap();
    drop(first);
    // The mark of an import whose process ended.
    let file = info.data_folder.join("library.json");
    let mut identity: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&file).unwrap()).unwrap();
    let mut ended = std::process::Command::new(if cfg!(windows) { "cmd" } else { "true" })
        .args(if cfg!(windows) {
            &["/C", "exit"][..]
        } else {
            &[][..]
        })
        .spawn()
        .unwrap();
    identity["importing"] = true.into();
    identity["importer"] = ended.id().into();
    ended.wait().unwrap();
    std::fs::write(&file, identity.to_string()).unwrap();

    let next = core(&paths);
    assert!(
        next.libraries().unwrap().iter().any(|l| l.id == info.id),
        "a core that does not hold the libraries removed the library"
    );
    let lock = LibraryLock::try_take(&paths.app_support)
        .unwrap()
        .expect("no other process holds the libraries");
    let server = Server::with_lock(
        next.clone(),
        StepClock::at(1_800_000_000_000, 1000),
        lock,
        "Mac A".into(),
    )
    .unwrap();
    assert!(
        next.libraries().unwrap().iter().all(|l| l.id != info.id),
        "the server kept the library of a stopped import"
    );
    assert!(!info.data_folder.exists());
    drop(server);
}
