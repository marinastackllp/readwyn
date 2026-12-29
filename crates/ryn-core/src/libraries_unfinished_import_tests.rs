use std::fs;
use std::path::Path;

use ryn_api::BookId;
use ryn_api::calls::*;

use crate::Core;
use crate::test_support::{core as start, write_calibre_books};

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

#[test]
fn a_list_that_does_not_save_keeps_the_folder_for_the_next_start() {
    let dir = tempfile::tempdir().unwrap();
    let core = start(dir.path());
    let info = core.create_library_marked("Imported", true).unwrap();
    let list = core.paths().registry_file();
    let saved = fs::read(&list).unwrap();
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
    fs::write(
        info.data_folder.join(crate::config::LIBRARY_FILE),
        format!(r#"{{"id":"{}","format":1,"importing":true}}"#, info.id.0),
    )
    .unwrap();
    fs::remove_dir_all(&list).unwrap();
    fs::write(&list, &saved).unwrap();
    let core = hold(dir.path());
    assert!(core.libraries().unwrap().iter().all(|l| l.id != info.id));
    assert!(!info.data_folder.exists());
    let again = core.create_library_marked("Imported", true).unwrap();
    assert_eq!(again.data_folder, info.data_folder);
}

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

#[test]
fn an_import_of_a_call_that_panics_fails_and_leaves_the_library_free() {
    let dir = tempfile::tempdir().unwrap();
    let core = start(dir.path());
    let source = dir.path().join("Calibre Library");
    write_calibre_books(&source, &[BookId(7)]);
    ryn_add::doors::PANIC_AT_A_BOOK.set(true);
    let error = core.import_calibre(Some(source.clone())).unwrap_err();
    ryn_add::doors::PANIC_AT_A_BOOK.set(false);
    assert_eq!(
        error.message,
        ryn_text::text!("core-job-stopped-unexpectedly")
    );
    assert!(core.libraries().unwrap().is_empty());
    let report = core.import_calibre(Some(source)).unwrap();
    assert_eq!(report.books_imported, 1);
}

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
        // No event tells that the removal waits for the lock. A late thread makes this check
        // weaker, and never fails it.
        std::thread::sleep(std::time::Duration::from_millis(200));
        core.released
            .store(true, std::sync::atomic::Ordering::SeqCst);
        drop(stores);
        removal.join().unwrap();
    });
    assert_eq!(fs::read(&list).unwrap(), saved);
    assert!(ryn_add::import_marks::import_marked(&info.data_folder).unwrap());
}
