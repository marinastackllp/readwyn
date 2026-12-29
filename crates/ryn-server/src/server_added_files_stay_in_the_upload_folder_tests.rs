use super::server_upload_space_and_cleanup_tests::{MAC, call, pair, put, server, uploaded};
use super::*;

use ryn_api::health::{AddAction, AddChoice};
use ryn_api::{ErrorKind, LibraryId};

fn book(title: &str) -> Vec<u8> {
    ryn_fixtures::books::epub(&ryn_fixtures::books::showcase(title, "An Author"))
}

fn first_library(server: &Server) -> LibraryId {
    server.core.libraries().unwrap().remove(0).id
}

fn books(server: &Server, library: &LibraryId) -> u32 {
    server.core.library_stats(library).unwrap().books
}

fn add_reviewed(library: &LibraryId, path: PathBuf) -> Call {
    Call::AddReviewed {
        library: library.clone(),
        choices: vec![AddChoice {
            path,
            action: AddAction::NewBook,
        }],
    }
}

fn assert_refused(answer: &Reply) {
    match answer {
        Reply::Err(error) => {
            assert_eq!(error.kind, ErrorKind::Forbidden, "{error:?}");
            assert_eq!(
                error.message,
                "This Mac can use only the files that it sends. It cannot use a file of Mac A."
            );
        }
        other => panic!("the server used a file that the Mac did not send: {other:?}"),
    }
}

fn add_books(library: &LibraryId, path: PathBuf) -> Call {
    Call::AddBooks {
        library: library.clone(),
        files: vec![path],
    }
}

#[test]
fn sec_a_paired_mac_adds_no_file_outside_its_upload_folder() {
    let dir = tempfile::tempdir().unwrap();
    let server = server(&dir.path().join("home"));
    let session = pair(&server, Level::Admin);
    let library = first_library(&server);
    put(&server, &session, "a.epub", "one", &book("Sent"));
    let outside = server.uploads_of(MAC).with_file_name("private.epub");
    fs::write(&outside, book("Private")).unwrap();
    for path in [outside, uploaded("one/../../private.epub")] {
        for add in [add_reviewed, add_books] {
            let answer = call(&server, &session, add(&library, path.clone()), &[]);
            assert_refused(&answer);
            assert_eq!(books(&server, &library), 0, "the server added the file");
        }
    }
}

#[test]
fn sec_add_reviewed_of_a_paired_mac_adds_a_file_in_its_upload_folder() {
    let dir = tempfile::tempdir().unwrap();
    let server = server(&dir.path().join("home"));
    let session = pair(&server, Level::Admin);
    let library = first_library(&server);
    let sent = put(&server, &session, "a.epub", "one", &book("Sent"));
    let answer = call(&server, &session, add_reviewed(&library, sent), &[]);
    let Reply::Ok(value) = answer else {
        panic!("the server refused a file that the Mac sent: {answer:?}");
    };
    let report: ryn_api::AddReport = serde_json::from_value(value).unwrap();
    assert_eq!(report.added.len(), 1, "{report:?}");
    assert_eq!(books(&server, &library), 1);
    assert!(
        !server.uploads_of(MAC).join("one").exists(),
        "the upload folder stayed after the call"
    );
}

#[cfg(unix)]
#[test]
fn sec_a_paired_mac_adds_no_file_through_a_link_out_of_its_upload_folder() {
    let dir = tempfile::tempdir().unwrap();
    let server = server(&dir.path().join("home"));
    let session = pair(&server, Level::Admin);
    let library = first_library(&server);
    let outside = dir.path().join("private");
    fs::create_dir_all(&outside).unwrap();
    fs::write(outside.join("b.epub"), book("Private")).unwrap();
    for (link, target, path) in [
        ("link.epub", outside.join("b.epub"), "one/link.epub"),
        ("folder", outside, "one/folder/b.epub"),
    ] {
        put(&server, &session, "a.epub", "one", &book("Sent"));
        std::os::unix::fs::symlink(&target, server.uploads_of(MAC).join("one").join(link)).unwrap();
        for add in [add_reviewed, add_books] {
            let answer = call(&server, &session, add(&library, uploaded(path)), &[]);
            assert_refused(&answer);
            assert_eq!(books(&server, &library), 0, "the server added {path}");
        }
    }
}

#[test]
fn sec_add_reviewed_of_the_app_of_this_mac_adds_any_file() {
    let dir = tempfile::tempdir().unwrap();
    let server = server(&dir.path().join("home"));
    let library = first_library(&server);
    let local = Session {
        mac: None,
        key: None,
    };
    let file = dir.path().join("mine.epub");
    fs::write(&file, book("Mine")).unwrap();
    let answer = call(&server, &local, add_reviewed(&library, file), &[]);
    assert!(matches!(answer, Reply::Ok(_)), "{answer:?}");
    assert_eq!(books(&server, &library), 1);
}
