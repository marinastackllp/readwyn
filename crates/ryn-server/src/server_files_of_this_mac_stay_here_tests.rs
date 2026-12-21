// A book file from the desktop stays on this Mac. A paired Mac cannot ask the app of this
// Mac to open a path, and it cannot read the paths that the app was asked to open
// (`docs/security.md`, "The Readwyn server").

use super::server_upload_space_and_cleanup_tests::{call, pair, server};
use super::*;

use ryn_api::ErrorKind;

#[test]
fn sec_a_paired_admin_cannot_ask_the_app_to_open_a_file() {
    let dir = tempfile::tempdir().unwrap();
    let server = server(&dir.path().join("home"));
    let session = pair(&server, Level::Admin);
    let urls = vec!["file:///Users/me/private.epub".to_owned()];
    match call(&server, &session, Call::ShowUrls { urls }, &[]) {
        Reply::Err(error) => assert_eq!(error.kind, ErrorKind::Forbidden),
        other => panic!("a paired Mac opened a file: {other:?}"),
    }
    assert_eq!(server.status().show, None);
}

#[test]
fn sec_a_paired_admin_reads_no_request_to_show() {
    let dir = tempfile::tempdir().unwrap();
    let server = server(&dir.path().join("home"));
    let session = pair(&server, Level::Admin);
    server.request_show_all(&["file:///Users/me/private.epub".to_owned()]);
    assert!(server.status().show.is_some());
    match call(&server, &session, Call::ServerStatus, &[]) {
        Reply::Ok(value) => {
            let status: ryn_api::ServerStatus = serde_json::from_value(value).unwrap();
            assert_eq!(status.show, None);
        }
        other => panic!("the status does not answer: {other:?}"),
    }
}

#[test]
fn each_url_of_a_second_start_reaches_the_app() {
    let dir = tempfile::tempdir().unwrap();
    let server = server(&dir.path().join("home"));
    server.request_show_all(&["file:///a.epub".to_owned(), "file:///b.epub".to_owned()]);
    let show = server.status().show.unwrap();
    assert_eq!(show.url, "file:///a.epub");
    assert_eq!(show.more, ["file:///b.epub"]);
    server.request_show_all(&[]);
    assert_eq!(
        server.status().show.unwrap().id,
        1,
        "no URL asks for nothing"
    );
}
