//! The folders of the offline files: a write makes only the folders below the app folder
//! (`Offline/`, the folder of the server, and the folders under it), never the app folder
//! (`docs/information/storage.md`, "Handle a fault").

use super::*;

fn word(term: &str) -> Queued {
    Queued::Word {
        term: term.into(),
        library: LibraryId("library".into()),
        book: BookId(1),
    }
}

#[test]
fn the_folders_below_the_app_folder_are_the_folders_that_a_write_can_make() {
    let app = Path::new("/home/.local/share/readwyn");
    let library = app.join("Offline/server/library");

    assert_eq!(folders_below(Some(app), &library), 3);
    assert_eq!(folders_below(Some(app), &app.join("Offline")), 1);
    assert_eq!(folders_below(Some(app), app), 0);
    assert_eq!(folders_below(Some(app), Path::new("/elsewhere/Offline")), 0);
    assert_eq!(folders_below(None, Path::new("Offline/server")), 2);
}

#[test]
fn a_first_write_makes_the_folders_of_the_offline_files() {
    let base = tempfile::tempdir().unwrap();
    let app = base.path().join("app");
    fs::create_dir(&app).unwrap();
    let offline = Offline::new(app.join("Offline"));
    offline.set_server(Some("server"));

    offline.push(&word("harbour")).unwrap();
    offline.remember_libraries(&[]);

    assert!(app.join("Offline/server/queue.jsonl").is_file());
    assert!(app.join("Offline/server/libraries.json").is_file());
}

#[test]
fn a_write_without_its_app_folder_makes_no_folder_and_gives_the_fault() {
    let base = tempfile::tempdir().unwrap();
    // The app folder is gone: a disk that left, or a folder that the user moved.
    let app = base.path().join("app");
    let offline = Offline::new(app.join("Offline"));
    offline.set_server(Some("server"));

    let pushed = offline.push(&word("harbour"));
    offline.remember_libraries(&[]);
    let made = offline.make_folder(&app.join("Offline/server/library/details"));

    assert_eq!(pushed.unwrap_err().message, Fault::FolderGone.message());
    assert_eq!(made.unwrap_err().message, Fault::FolderGone.message());
    assert!(!app.exists(), "the app folder was made again");
}

#[test]
fn a_write_whose_folder_above_offline_is_gone_makes_no_folder() {
    let base = tempfile::tempdir().unwrap();
    // The app folder is there, but the root of the offline files names a folder of it that
    // is gone: the write may make only the folders below the app folder.
    let app = base.path().join("app");
    fs::create_dir(&app).unwrap();
    let offline = Offline::new(app.join("Offline"));
    offline.set_server(Some("server"));
    let outside = base.path().join("away/Offline/server");

    let made = offline.make_folder(&outside);

    assert_eq!(made.unwrap_err().message, Fault::FolderGone.message());
    assert!(
        !base.path().join("away").exists(),
        "a folder above was made"
    );
}
