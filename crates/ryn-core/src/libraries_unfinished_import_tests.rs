//! A new library whose import from calibre did not end goes with its folder. The list of
//! libraries loses it first; a list that does not save keeps the folder with the mark of the
//! import, and the next start removes both (`Core::remove_unfinished_library`).

use std::fs;
use std::path::Path;
use std::sync::Arc;

use ryn_api::calls::*;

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

/// The core of the process that takes the libraries (`Server::with_lock`).
fn hold(home: &Path) -> Core {
    let core = start(home);
    core.hold_libraries();
    core
}

#[test]
fn the_list_and_the_folder_lose_the_library() {
    let dir = tempfile::tempdir().unwrap();
    let core = start(dir.path());
    let info = core.create_library_marked("Imported", true).unwrap();
    core.remove_unfinished_library(&info.id);
    assert!(core.libraries().unwrap().iter().all(|l| l.id != info.id));
    assert!(!info.data_folder.exists());
    drop(core);
    let core = start(dir.path());
    assert!(core.libraries().unwrap().iter().all(|l| l.id != info.id));
}

/// A full disk at the save of the list: the folder must not go while the list on disk
/// still names the library, else the next start meets a library without its folder.
#[test]
fn a_list_that_does_not_save_keeps_the_folder_for_the_next_start() {
    let dir = tempfile::tempdir().unwrap();
    let core = start(dir.path());
    let info = core.create_library_marked("Imported", true).unwrap();
    let list = core.paths().registry_file();
    let saved = fs::read(&list).unwrap();
    // A folder in place of the list: the save of the list fails at its rename.
    fs::remove_file(&list).unwrap();
    fs::create_dir_all(list.join("in the way")).unwrap();
    core.remove_unfinished_library(&info.id);
    assert!(
        info.data_folder.exists(),
        "the folder went before the list lost the library"
    );
    let marked = fs::read_to_string(info.data_folder.join(crate::config::LIBRARY_FILE)).unwrap();
    assert!(marked.contains("\"importing\": true"), "{marked}");
    drop(core);
    // The next start is another process: the mark of this one names no process that runs.
    fs::write(
        info.data_folder.join(crate::config::LIBRARY_FILE),
        format!(r#"{{"id":"{}","format":1,"importing":true}}"#, info.id.0),
    )
    .unwrap();
    // The disk has space again: the list on disk names the library, as before the save.
    fs::remove_dir_all(&list).unwrap();
    fs::write(&list, &saved).unwrap();
    let core = hold(dir.path());
    assert!(core.libraries().unwrap().iter().all(|l| l.id != info.id));
    assert!(!info.data_folder.exists());
    // The import works again under the same name.
    let again = core.create_library_marked("Imported", true).unwrap();
    assert_eq!(again.data_folder, info.data_folder);
}

/// A core that gave the libraries to another process writes nothing: the removal leaves the
/// list and the folder with its mark. The first process that takes the libraries after the
/// process of the import ends removes the library (`docs/engine/server.md`, "Which process holds the libraries").
#[test]
fn a_core_that_gave_the_libraries_away_removes_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let core = start(dir.path());
    let info = core.create_library_marked("Imported", true).unwrap();
    let list = core.paths().registry_file();
    let saved = fs::read(&list).unwrap();
    core.release_libraries();
    core.remove_unfinished_library(&info.id);
    assert_eq!(fs::read(&list).unwrap(), saved);
    assert!(ryn_add::import_marks::import_marked(&info.data_folder).unwrap());
}

/// The core of a process that does not hold the libraries (a command of `readwyn-cli`, the
/// app next to the background server) writes no library: the mark of an import of the
/// process that holds them stays, so a kill of that process leaves a library that the next
/// holder removes.
#[cfg(unix)]
#[test]
fn a_core_that_does_not_hold_the_libraries_keeps_the_mark_of_an_import() {
    let dir = tempfile::tempdir().unwrap();
    let core = hold(dir.path());
    let info = core.create_library_marked("Imported", true).unwrap();
    drop(core);
    let mut importer = std::process::Command::new("sleep")
        .arg("30")
        .spawn()
        .unwrap();
    fs::write(
        info.data_folder.join(crate::config::LIBRARY_FILE),
        format!(
            r#"{{"id":"{}","format":1,"importing":true,"importer":{}}}"#,
            info.id.0,
            importer.id()
        ),
    )
    .unwrap();

    let command = start(dir.path());
    assert!(
        ryn_add::import_marks::import_marked(&info.data_folder).unwrap(),
        "a core that does not hold the libraries removed the mark"
    );
    drop(command);

    importer.kill().unwrap();
    importer.wait().unwrap();
    let holder = hold(dir.path());
    assert!(holder.libraries().unwrap().iter().all(|l| l.id != info.id));
    assert!(!info.data_folder.exists());
}

/// A start that keeps a library with the mark of an import, because the process that the
/// mark names runs, clears the mark: that process can be another program that got the
/// same process ID. A later start, when that process no longer runs, never removes the
/// library and the books that the user added since (`docs/storage.md`, "An import that
/// did not end").
#[cfg(unix)]
#[test]
fn a_start_that_keeps_a_marked_library_clears_the_mark() {
    let dir = tempfile::tempdir().unwrap();
    let core = start(dir.path());
    let info = core.create_library_marked("Imported", true).unwrap();
    drop(core);
    let mut other = std::process::Command::new("sleep")
        .arg("30")
        .spawn()
        .unwrap();
    fs::write(
        info.data_folder.join(crate::config::LIBRARY_FILE),
        format!(
            r#"{{"id":"{}","format":1,"importing":true,"importer":{}}}"#,
            info.id.0,
            other.id()
        ),
    )
    .unwrap();

    let core = hold(dir.path());
    assert!(core.libraries().unwrap().iter().any(|l| l.id == info.id));
    assert!(
        !ryn_add::import_marks::import_marked(&info.data_folder).unwrap(),
        "the start kept the mark"
    );
    drop(core);

    other.kill().unwrap();
    other.wait().unwrap();
    let core = hold(dir.path());
    assert!(
        core.libraries().unwrap().iter().any(|l| l.id == info.id),
        "a later start removed the library"
    );
    assert!(info.data_folder.exists());
}

/// The work of an import of a call that panics fails the call with a message of the UI, the
/// new library goes, and the next import of the folder is not refused as busy.
#[test]
fn an_import_of_a_call_that_panics_fails_and_leaves_the_library_free() {
    let dir = tempfile::tempdir().unwrap();
    let core = start(dir.path());
    let source = dir.path().join("Calibre Library");
    ryn_fixtures::calibre::write_standard_library(&source);
    ryn_add::doors::PANIC_AT_A_BOOK.set(true);
    let error = core.import_calibre(Some(source.clone())).unwrap_err();
    ryn_add::doors::PANIC_AT_A_BOOK.set(false);
    assert_eq!(
        error.message,
        ryn_text::text!("core-job-stopped-unexpectedly")
    );
    assert!(core.libraries().unwrap().is_empty());
    let report = core.import_calibre(Some(source)).unwrap();
    assert_eq!(report.books_imported, 8);
}

/// A release that comes while a removal waits for the lock of the stores: the removal checks
/// the release under that lock, so it writes nothing after the release. The removal also keeps
/// the lock until the list is saved; no test opens the gap between the check and the save,
/// as that needs a hook between the two steps.
#[test]
fn a_removal_that_waits_for_the_lock_of_a_release_writes_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let core = start(dir.path());
    let info = core.create_library_marked("Imported", true).unwrap();
    let list = core.paths().registry_file();
    let saved = fs::read(&list).unwrap();
    std::thread::scope(|scope| {
        let stores = core.stores.lock();
        let removal = scope.spawn(|| core.remove_unfinished_library(&info.id));
        // The removal reaches the lock and waits there.
        std::thread::sleep(std::time::Duration::from_millis(200));
        core.released
            .store(true, std::sync::atomic::Ordering::SeqCst);
        drop(stores);
        removal.join().unwrap();
    });
    assert_eq!(fs::read(&list).unwrap(), saved);
    assert!(ryn_add::import_marks::import_marked(&info.data_folder).unwrap());
}
