use super::server_upload_space_and_cleanup_tests::{
    MAC, call, on_disk, pair, put, server, upload_folder, uploaded, wait_for,
};
use super::*;

use ryn_api::{ErrorKind, ImportInto};

const INTERRUPTED: &str = "The upload was interrupted. Start it again.";

fn drop_all_connections(server: &Server) {
    let now = server.clock.now();
    server.macs.lock().connected(MAC, now);
    server.connection_closed(MAC);
}

fn assert_interrupted(answer: &Reply) {
    match answer {
        Reply::Err(error) => {
            assert_eq!(error.kind, ErrorKind::Invalid, "{error:?}");
            assert_eq!(error.message, INTERRUPTED);
        }
        other => panic!("the server used an interrupted upload: {other:?}"),
    }
}

fn put_call(name: &str, dir: Option<&str>) -> Call {
    Call::PutFile {
        name: name.into(),
        dir: dir.map(str::to_owned),
        modified: None,
        folder: false,
    }
}

#[test]
fn sec_an_import_does_not_run_on_a_folder_that_a_drop_interrupted() {
    let dir = tempfile::tempdir().unwrap();
    let server = server(&dir.path().join("home"));
    let session = pair(&server, Level::Admin);
    let libraries = server.core.libraries().unwrap().len();
    let calibre = dir.path().join("Calibre Library");
    ryn_fixtures::calibre::write_standard_library(&calibre);
    let metadata = fs::read(calibre.join("metadata.db")).unwrap();
    put(&server, &session, "metadata.db", "lib", &metadata);
    drop_all_connections(&server);
    let folder = server.uploads_of(MAC).join("lib");
    assert!(
        !folder.exists(),
        "the uploads stayed after the last connection"
    );
    let answer = call(
        &server,
        &session,
        put_call("Author/Book (1)/cover.jpg", Some("lib")),
        b"jpeg",
    );
    assert_interrupted(&answer);
    assert!(!folder.exists(), "the refused upload made the folder again");
    let answer = call(
        &server,
        &session,
        Call::StartImport {
            source: Some(uploaded("lib")),
            into: ImportInto::NewLibrary("Imported".into()),
            skip: Vec::new(),
        },
        &[],
    );
    assert_interrupted(&answer);
    assert!(server.core.jobs().unwrap().is_empty(), "an import started");
    assert_eq!(server.core.libraries().unwrap().len(), libraries);
}

#[test]
fn sec_a_call_that_names_a_folder_that_a_drop_removed_is_refused() {
    let dir = tempfile::tempdir().unwrap();
    let server = server(&dir.path().join("home"));
    let session = pair(&server, Level::Admin);
    let library = server.core.libraries().unwrap().remove(0).id;
    let calibre = dir.path().join("Calibre Library");
    ryn_fixtures::calibre::write_standard_library(&calibre);
    // The whole folder went up, and the drop came before the call that uses it.
    let folder = upload_folder(&server, &session, &calibre, "lib");
    let book = put(&server, &session, "a.epub", "book", b"PK");
    let mount = dir.path().join("KOBOeReader");
    ryn_fixtures::kobo::write_device(&mount, &[]);
    let device = upload_folder(&server, &session, &mount, "dev");
    drop_all_connections(&server);
    let calls = [
        Call::ImportCalibre {
            source: Some(folder.clone()),
        },
        Call::ScanCalibre {
            source: Some(folder.clone()),
        },
        Call::StartImport {
            source: Some(folder.clone()),
            into: ImportInto::NewLibrary("Imported".into()),
            skip: Vec::new(),
        },
        Call::AddBooks {
            library: library.clone(),
            files: vec![book.clone()],
        },
        Call::AddReviewed {
            library: library.clone(),
            choices: vec![ryn_api::health::AddChoice {
                path: book.clone(),
                action: ryn_api::health::AddAction::NewBook,
            }],
        },
        Call::DeviceBooks {
            library: library.clone(),
            device: device.clone(),
        },
        Call::DeviceChanges {
            device: device.clone(),
        },
    ];
    for one in calls {
        let answer = call(&server, &session, one.clone(), &[]);
        assert!(
            matches!(&answer, Reply::Err(e) if e.message == INTERRUPTED),
            "{one:?}: {answer:?}"
        );
    }
}

#[test]
fn sec_a_new_upload_after_a_drop_goes_on() {
    let dir = tempfile::tempdir().unwrap();
    let server = server(&dir.path().join("home"));
    let session = pair(&server, Level::Admin);
    put(&server, &session, "a.epub", "lib", b"PK");
    drop_all_connections(&server);
    let named = put(&server, &session, "a.epub", "lib2", b"PK");
    assert!(on_disk(&server, &named).exists());
    let answer = call(&server, &session, put_call("b.epub", None), b"PK");
    let Reply::Ok(value) = answer else {
        panic!("a new upload folder was refused: {answer:?}");
    };
    let path: PathBuf = serde_json::from_value(value).unwrap();
    assert!(on_disk(&server, &path).exists());
}

#[test]
fn sec_a_folder_that_a_call_used_and_removed_is_no_interrupted_upload() {
    // The client never sends into such a folder again. The rule names only the folders
    // that the last connection of the Mac removed.
    let dir = tempfile::tempdir().unwrap();
    let server = server(&dir.path().join("home"));
    let session = pair(&server, Level::Admin);
    let library = server.core.libraries().unwrap().remove(0).id;
    let book = put(&server, &session, "a.epub", "one", b"not a book");
    let answer = call(
        &server,
        &session,
        Call::AddBooks {
            library,
            files: vec![book],
        },
        &[],
    );
    assert!(matches!(answer, Reply::Ok(_)), "{answer:?}");
    let again = put(&server, &session, "a.epub", "one", b"PK");
    assert!(on_disk(&server, &again).exists());
}

#[test]
fn sec_the_server_remembers_a_bounded_number_of_removed_folders_of_a_mac() {
    let dir = tempfile::tempdir().unwrap();
    let server = server(&dir.path().join("home"));
    let names: Vec<String> = (0..=MAX_REMOVED_UPLOADS).map(|n| format!("d{n}")).collect();
    server.note_removed_uploads(MAC, names);
    assert!(
        !server.was_removed(MAC, "d0"),
        "the oldest name stayed over the bound"
    );
    assert!(server.was_removed(MAC, "d1"));
    assert!(server.was_removed(MAC, &format!("d{MAX_REMOVED_UPLOADS}")));
    assert!(
        !server.was_removed("mac-c", "d1"),
        "the names are of one Mac"
    );
}

#[test]
fn sec_the_folder_of_a_running_import_is_no_interrupted_upload() {
    let dir = tempfile::tempdir().unwrap();
    let server = server(&dir.path().join("home"));
    let session = pair(&server, Level::Admin);
    let calibre = dir.path().join("Calibre Library");
    ryn_fixtures::calibre::write_standard_library(&calibre);
    let folder = upload_folder(&server, &session, &calibre, "lib");
    put(&server, &session, "a.epub", "other", b"PK");
    server.core.hold_jobs(true);
    let answer = call(
        &server,
        &session,
        Call::StartImport {
            source: Some(folder.clone()),
            into: ImportInto::NewLibrary("Imported".into()),
            skip: Vec::new(),
        },
        &[],
    );
    assert!(matches!(answer, Reply::Ok(_)), "{answer:?}");
    drop_all_connections(&server);
    assert!(
        on_disk(&server, &folder).exists(),
        "the folder went while the import read it"
    );
    assert!(
        !server.was_removed(MAC, "lib"),
        "the folder of the running import counts as removed"
    );
    assert!(server.was_removed(MAC, "other"));
    server.core.hold_jobs(false);
    assert!(
        wait_for(|| server
            .core
            .jobs()
            .unwrap()
            .iter()
            .all(|job| job.state != ryn_api::JobState::Running)),
        "the import did not end"
    );
}

#[test]
fn sec_a_new_pairing_takes_no_upload_folder_of_the_earlier_key() {
    let dir = tempfile::tempdir().unwrap();
    let server = server(&dir.path().join("home"));
    let session = pair(&server, Level::Admin);
    put(&server, &session, "a.epub", "lib", b"PK");
    server.forget_state_of(MAC);
    let answer = call(&server, &session, put_call("b.epub", Some("lib")), b"PK");
    assert_interrupted(&answer);
}
