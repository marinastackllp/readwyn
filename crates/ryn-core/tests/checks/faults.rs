use crate::support::Env;
use ryn_api::calls::*;
use ryn_api::{BookId, BookQuery, ErrorKind};

const PIRANESI: BookId = BookId(7);

#[test]
fn a_library_whose_folder_is_gone_says_so() {
    let env = Env::new();
    let lib = env.imported_books(&[PIRANESI]);
    let books = env
        .core
        .list_books(&lib, &BookQuery::default())
        .unwrap()
        .len();
    assert_eq!(books, 1);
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

#[test]
fn a_book_added_after_the_folder_went_does_not_make_it_again() {
    let env = Env::new();
    let lib = env.core.create_library("Home").unwrap().id;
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
    env.move_folder(&folder, &away);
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

#[cfg(unix)]
#[test]
fn a_start_removes_the_temporary_files_of_a_stopped_process() {
    let mut env = Env::new();
    let lib = env.core.create_library("Home").unwrap().id;
    let folder = env
        .core
        .libraries()
        .unwrap()
        .into_iter()
        .find(|l| l.id == lib)
        .unwrap()
        .data_folder;
    let app = env.paths.app_support.clone();
    // The process ID is above the limit of Linux and macOS, so no process has it.
    let stopped = app.join(".settings.json.99999999-1a.tmp");
    let blob = folder.join("blobs/.tmp-99999999-0");
    let running = app.join(ryn_api::fs_temp::temporary_name("settings.json"));
    std::fs::create_dir_all(folder.join("blobs")).unwrap();
    for file in [&stopped, &blob, &running] {
        std::fs::write(file, b"part").unwrap();
    }
    env.restart();
    env.core.list_books(&lib, &BookQuery::default()).unwrap();
    assert!(!stopped.exists());
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
    while blob.exists() && std::time::Instant::now() < deadline {
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    assert!(!blob.exists());
    assert!(running.exists());
}

#[test]
fn a_start_undoes_an_import_that_did_not_end() {
    let mut env = Env::new();
    let lib = env.imported_books(&[PIRANESI]);
    let info = env
        .core
        .libraries()
        .unwrap()
        .into_iter()
        .find(|l| l.id == lib)
        .unwrap();
    let file = info.data_folder.join("library.json");
    let mut identity: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&file).unwrap()).unwrap();
    identity["importing"] = serde_json::Value::Bool(true);
    std::fs::write(&file, serde_json::to_vec(&identity).unwrap()).unwrap();
    env.restart();
    env.core.hold_libraries();
    assert!(env.core.libraries().unwrap().iter().all(|l| l.id != lib));
    assert!(!info.data_folder.exists());
    let again = env.core.import_calibre(None).unwrap();
    assert_eq!(again.library.name, info.name);
}

#[test]
fn a_start_keeps_the_new_library_folder_of_a_process_that_runs() {
    let mut env = Env::new();
    let root = env.paths.libraries_root.clone();
    std::fs::create_dir_all(&root).unwrap();
    let running = root.join(ryn_api::fs_temp::temporary_name("library"));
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
