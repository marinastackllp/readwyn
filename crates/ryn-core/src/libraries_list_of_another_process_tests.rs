//! A core that takes the libraries after another process held them can be older than the
//! changes of that process: the core of the app stays while the background server holds the
//! libraries, and the background server makes its core before it waits for the lock. The
//! undo of the imports that did not end (`Core::hold_libraries`) goes by the list of
//! libraries on disk, not by the list that this core read at its start (`docs/engine/server.md`,
//! "Which process holds the libraries").

use std::fs;
use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, Instant};

use ryn_api::calls::*;
use ryn_api::{ImportInto, Job, JobId, JobState, LibraryInfo};

use crate::Core;

fn start(home: &Path) -> Core {
    let http = Arc::new(ryn_http::FakeHttp::new());
    Core::new(
        crate::config::Paths::for_home(home),
        crate::Services {
            clock: Arc::new(ryn_store::SystemClock),
            secrets: Arc::new(crate::MemorySecrets::default()),
            http: http.clone(),
            metadata_sources: crate::default_metadata_sources(http.clone(), None),
            sync_services: crate::default_sync_services(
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
    .unwrap()
}

/// Gives the library the mark of an import of a process that no longer runs.
fn mark_of_an_ended_process(library: &LibraryInfo) {
    // A process ID that no process has: above the limit of Linux and macOS.
    let identity = format!(
        r#"{{"id":"{}","format":1,"importing":true,"importer":99999999}}"#,
        library.id.0
    );
    fs::write(
        library.data_folder.join(crate::config::LIBRARY_FILE),
        identity,
    )
    .unwrap();
}

fn wait_for(core: &Core, id: JobId, ready: impl Fn(&Job) -> bool) -> Job {
    let deadline = Instant::now() + Duration::from_secs(60);
    loop {
        let job = core
            .jobs()
            .unwrap()
            .into_iter()
            .find(|job| job.id == id)
            .expect("the job is in the list");
        if ready(&job) {
            return job;
        }
        assert!(Instant::now() < deadline, "{job:?}");
        std::thread::sleep(Duration::from_millis(10));
    }
}

/// The user turns Readwyn server off while the background server imports into a new library.
/// The core of the app is older than that library, and the process of the background server
/// ended. The import goes on in the app.
#[test]
fn an_import_into_a_library_that_the_older_core_does_not_know_goes_on() {
    let dir = tempfile::tempdir().unwrap();
    let source = dir.path().join("Calibre Library");
    ryn_fixtures::calibre::write_standard_library(&source);
    let app = start(dir.path());
    app.ensure_a_library().unwrap();
    app.release_libraries();

    let server = start(dir.path());
    server.hold_libraries();
    server.hold_jobs(true);
    server.let_jobs_take(1);
    let job = server
        .start_import(
            Some(source),
            &ImportInto::NewLibrary("Imported".into()),
            &[],
        )
        .unwrap();
    wait_for(&server, job.id, |job| job.done == 1);
    server.release_libraries();
    let library = server.library(&job.library).unwrap();
    mark_of_an_ended_process(&library);
    drop(server);

    app.hold_libraries();
    assert!(
        library.data_folder.exists(),
        "the folder of an import that waits to go on went"
    );
    app.ensure_a_library().unwrap();
    app.continue_handed_jobs();
    let ended = wait_for(&app, job.id, |job| job.state != JobState::Running);
    assert_eq!(ended.state, JobState::Done, "{ended:?}");
    assert_eq!(app.library_stats(&library.id).unwrap().books, 8);
}

/// The older core knows the library of an import that stopped, but not the library that the
/// other process made after it. The undo removes the first, and the list keeps the second.
#[test]
fn the_undo_of_an_import_keeps_a_library_that_the_older_core_does_not_know() {
    let dir = tempfile::tempdir().unwrap();
    let app = start(dir.path());
    let imported = app.create_library_marked("Imported", true).unwrap();
    app.release_libraries();

    let server = start(dir.path());
    let made = server.create_library("Essays").unwrap();
    drop(server);
    mark_of_an_ended_process(&imported);

    app.hold_libraries();
    let next = start(dir.path());
    let names: Vec<String> = next
        .libraries()
        .unwrap()
        .into_iter()
        .map(|library| library.name)
        .collect();
    assert_eq!(names, ["Essays"]);
    assert!(made.data_folder.exists());
    assert!(!imported.data_folder.exists());
}

/// A list of libraries that does not read is not a list without libraries: the undo removes
/// no folder, and the process that takes the libraries gets the error.
#[test]
fn a_list_of_libraries_that_does_not_read_undoes_no_import() {
    let dir = tempfile::tempdir().unwrap();
    let app = start(dir.path());
    app.release_libraries();

    let server = start(dir.path());
    let imported = server.create_library_marked("Imported", true).unwrap();
    drop(server);
    mark_of_an_ended_process(&imported);
    let list = app.paths().registry_file();
    fs::write(&list, b"{ not json").unwrap();

    app.hold_libraries();
    assert!(imported.data_folder.exists());
    assert!(app.ensure_a_library().is_err());
    assert_eq!(fs::read(&list).unwrap(), b"{ not json");
}
