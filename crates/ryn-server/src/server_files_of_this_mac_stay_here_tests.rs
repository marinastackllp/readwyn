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
    server.request_show_all(&["file:///Users/me/another.epub".to_owned()]);
    assert!(server.status().show.is_some());
    match call(&server, &session, Call::ServerStatus, &[]) {
        Reply::Ok(value) => {
            let status: ryn_api::ServerStatus = serde_json::from_value(value).unwrap();
            assert_eq!(status.show, None);
            assert_eq!(status.earlier_shows, []);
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

#[test]
fn a_request_before_the_newest_one_still_reaches_the_app() {
    let dir = tempfile::tempdir().unwrap();
    let server = server(&dir.path().join("home"));
    server.request_show_all(&["file:///a.epub".to_owned()]);
    server.request_show_all(&["readwyn://".to_owned()]);
    let status = server.status();
    let shown: Vec<(u64, &str)> = (status.earlier_shows.iter().chain(&status.show))
        .map(|show| (show.id, show.url.as_str()))
        .collect();
    assert_eq!(shown, [(1, "file:///a.epub"), (2, "readwyn://")]);
}

#[test]
fn the_status_holds_a_limited_number_of_requests() {
    let dir = tempfile::tempdir().unwrap();
    let server = server(&dir.path().join("home"));
    for _ in 0..=MAX_SHOWS {
        server.request_show_all(&["file:///a.epub".to_owned()]);
    }
    let status = server.status();
    assert_eq!(status.earlier_shows.len(), MAX_SHOWS - 1);
    assert_eq!(status.earlier_shows[0].id, 2);
    assert_eq!(status.show.unwrap().id, MAX_SHOWS as u64 + 1);
}
