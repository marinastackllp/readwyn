//! The faults of the computer at the core (`docs/storage.md`, "Faults of the computer"):
//! each fault gives its message of `locales/en/fault.ftl`, and never a silent change.

#[path = "../support/mod.rs"]
mod support;

use ryn_api::calls::*;
use ryn_api::{BookQuery, ErrorKind};
use support::Env;

/// A library whose folder is gone (a disk that left, a folder that the user moved) says so,
/// and does not open as an empty library. When the folder comes back, the library is whole.
#[test]
fn a_library_whose_folder_is_gone_says_so() {
    let env = Env::new();
    let lib = env.imported();
    let books = env
        .core
        .list_books(&lib, &BookQuery::default())
        .unwrap()
        .len();
    assert!(books > 0);
    let folder = env
        .core
        .libraries()
        .unwrap()
        .into_iter()
        .find(|l| l.id == lib)
        .unwrap()
        .data_folder;
    env.core.close_all();
    let away = folder.with_extension("away");
    std::fs::rename(&folder, &away).unwrap();
    let error = env
        .core
        .list_books(&lib, &BookQuery::default())
        .unwrap_err();
    assert_eq!(error.kind, ErrorKind::Io);
    assert_eq!(error.message, ryn_text::text!("fault-folder-gone"));
    assert!(!folder.exists(), "the app made the folder again");
    std::fs::rename(&away, &folder).unwrap();
    assert_eq!(
        env.core
            .list_books(&lib, &BookQuery::default())
            .unwrap()
            .len(),
        books
    );
}

/// A library whose folder goes while it is open: a new book does not make the folder again
/// (a second, partial library under the old name), it gives the message of the fault.
#[test]
fn a_book_added_after_the_folder_went_does_not_make_it_again() {
    let env = Env::new();
    let lib = env.imported();
    let folder = env
        .core
        .libraries()
        .unwrap()
        .into_iter()
        .find(|l| l.id == lib)
        .unwrap()
        .data_folder;
    let spec = ryn_fixtures::books::BookSpec::new("Late Book", "Ann Lee");
    let file = env.file("late.epub", &ryn_fixtures::books::epub(&spec));
    let away = folder.with_extension("away");
    std::fs::rename(&folder, &away).unwrap();
    let result = env.core.add_books(&lib, &[file]);
    let failed = match result {
        Ok(report) => report.failed.first().map(|(_, reason)| reason.clone()),
        Err(e) => Some(e.message),
    };
    assert_eq!(
        failed.as_deref(),
        Some(ryn_text::text!("fault-folder-gone"))
    );
    assert!(!folder.exists(), "the app made the folder again");
}

/// A power loss or a kill in the middle of a save leaves a temporary file. The next start
/// removes it, and the temporary files of a process that runs stay (`ryn_api::fs_temp`).
#[cfg(unix)]
#[test]
fn a_start_removes_the_temporary_files_of_a_stopped_process() {
    let mut env = Env::new();
    let lib = env.imported();
    let folder = env
        .core
        .libraries()
        .unwrap()
        .into_iter()
        .find(|l| l.id == lib)
        .unwrap()
        .data_folder;
    let app = env.paths.app_support.clone();
    // A process ID that no process has: above the limit of Linux and macOS.
    let stopped = app.join(".settings.json.99999999-1a.tmp");
    let blob = folder.join("blobs/.tmp-99999999-0");
    let running = app.join(ryn_api::fs_temp::temporary_name("settings.json"));
    for file in [&stopped, &blob, &running] {
        std::fs::write(file, b"part").unwrap();
    }
    env.restart();
    env.core.list_books(&lib, &BookQuery::default()).unwrap();
    assert!(!stopped.exists());
    // The blobs have a sweep of their own, on a thread of its own after the open of the
    // library (`docs/storage.md`, "The first read of a library").
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
    while blob.exists() && std::time::Instant::now() < deadline {
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    assert!(!blob.exists());
    assert!(running.exists());
}

/// An import from calibre whose process stopped (a power loss, a kill) left a library with
/// the mark of an unfinished import. The next process that takes the libraries removes it,
/// and the import works again under the same name.
#[test]
fn a_start_undoes_an_import_that_did_not_end() {
    let mut env = Env::new();
    let lib = env.imported();
    let info = env
        .core
        .libraries()
        .unwrap()
        .into_iter()
        .find(|l| l.id == lib)
        .unwrap();
    // The identity file as an import that has not ended leaves it.
    let file = info.data_folder.join("library.json");
    let mut identity: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&file).unwrap()).unwrap();
    identity["importing"] = serde_json::Value::Bool(true);
    std::fs::write(&file, serde_json::to_vec(&identity).unwrap()).unwrap();
    env.restart();
    // The process takes the libraries (`Server::with_lock`).
    env.core.hold_libraries();
    assert!(env.core.libraries().unwrap().iter().all(|l| l.id != lib));
    assert!(!info.data_folder.exists());
    let again = env.core.import_calibre(None).unwrap();
    assert_eq!(again.library.name, info.name);
}

/// A second copy of the app starts while the first copy makes a new library. The new folder
/// has a temporary name with the ID of the process that makes it until its identity file is
/// in it, and then its own name (`Core::create_library_marked`). The start keeps such a
/// folder of a process that runs, also while it is empty, and removes the one of a process
/// that stopped. A library made in one step leaves no temporary folder.
#[test]
fn a_start_keeps_the_new_library_folder_of_a_process_that_runs() {
    let mut env = Env::new();
    let root = env.paths.libraries_root.clone();
    std::fs::create_dir_all(&root).unwrap();
    let running = root.join(ryn_api::fs_temp::temporary_name("library"));
    // A process ID that no process has: above the limit of Linux and macOS.
    let stopped = root.join(".library.99999999-1a.tmp");
    std::fs::create_dir(&running).unwrap();
    std::fs::create_dir(&stopped).unwrap();
    std::fs::write(stopped.join("library.json"), b"{}").unwrap();
    env.restart();
    env.core.hold_libraries();
    env.core.libraries().unwrap();
    assert!(
        running.exists(),
        "the start removed the new folder of a process that runs"
    );
    assert!(!stopped.exists());
    let made = env.core.create_library("Second").unwrap();
    assert!(made.data_folder.join("library.json").exists());
    let temporary: Vec<_> = std::fs::read_dir(&root)
        .unwrap()
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| path.to_string_lossy().ends_with(".tmp"))
        .collect();
    assert_eq!(temporary, vec![running]);
}
