use super::server_upload_space_and_cleanup_tests::{MAC, server};
use super::*;

use ryn_protocol::keys::HybridKey;

fn key() -> &'static HybridKey {
    static KEY: std::sync::OnceLock<HybridKey> = std::sync::OnceLock::new();
    KEY.get_or_init(HybridKey::generate)
}

fn upload(server: &Server) -> PathBuf {
    let folder = server.uploads_of(MAC);
    fs::create_dir_all(&folder).unwrap();
    let file = folder.join("book.epub");
    fs::write(&file, b"an upload").unwrap();
    file
}

fn ask(server: &Server) -> Timestamp {
    let now = server.clock.now();
    let mut macs = server.macs.lock();
    assert_eq!(
        macs.ask(MAC, "Mac B", "192.168.1.31", &key().public(), "1", now),
        crate::macs::Asked::Waits
    );
    let requests = macs.list(now).requests;
    assert_eq!(requests.len(), 1);
    requests[0].at
}

#[test]
fn mut_an_allow_that_pairs_forgets_the_uploads() {
    let dir = tempfile::tempdir().unwrap();
    let server = server(dir.path());
    let file = upload(&server);
    let shown = ask(&server);

    server
        .answer_request_shown(MAC, shown, true, Level::Reading)
        .unwrap();
    assert!(!file.exists(), "the uploads of the earlier pairing stayed");
}

#[test]
fn an_answer_that_pairs_nothing_keeps_the_uploads() {
    let dir = tempfile::tempdir().unwrap();
    let server = server(dir.path());
    let file = upload(&server);
    let answer = |at, allow| {
        server
            .answer_request_shown(MAC, at, allow, Level::Reading)
            .map_err(|error| error.kind)
    };

    assert_eq!(answer(Timestamp(1), true), Err(ErrorKind::NotFound));
    assert!(file.exists(), "an Allow without a request deleted them");

    let shown = ask(&server);
    let now = ask(&server);
    assert_ne!(shown, now);
    assert_eq!(answer(shown, true), Err(ErrorKind::Invalid));
    assert!(file.exists(), "an Allow of a changed request deleted them");

    assert_eq!(answer(now, false), Ok(()));
    assert!(file.exists(), "a Deny deleted them");
}

fn pair(server: &Server, level: Level) {
    let shown = ask(server);
    server
        .answer_request_shown(MAC, shown, true, level)
        .unwrap();
}

fn route_error(server: &Arc<Server>, call: Call) -> Option<ApiError> {
    match server.dispatch(call, Vec::new()).0 {
        Reply::Ok(_) => None,
        Reply::Err(error) => Some(error),
    }
}

#[test]
fn the_route_answers_only_the_shown_request_to_pair() {
    let dir = tempfile::tempdir().unwrap();
    let server = server(dir.path());
    let shown = ask(&server);
    let now = ask(&server);
    assert_ne!(shown, now);

    let error = route_error(
        &server,
        Call::AnswerRequest {
            id: MAC.into(),
            at: shown,
            allow: true,
            level: Level::Admin,
        },
    )
    .expect("the answer to a replaced request was refused");
    assert_eq!(error.kind, ErrorKind::Invalid);
    assert_eq!(server.macs.lock().level(MAC), None);

    assert_eq!(
        route_error(
            &server,
            Call::AnswerRequest {
                id: MAC.into(),
                at: now,
                allow: true,
                level: Level::Reading,
            },
        ),
        None
    );
    assert_eq!(server.macs.lock().level(MAC), Some(Level::Reading));
}

#[test]
fn the_route_answers_only_the_shown_access_request() {
    let dir = tempfile::tempdir().unwrap();
    let server = server(dir.path());
    pair(&server, Level::Guest);
    server.ask_for_level(MAC, Level::Reading).unwrap();
    let shown = server.connected_macs().access_requests[0].clone();
    server.ask_for_level(MAC, Level::Admin).unwrap();
    let pending = server.connected_macs().access_requests[0].clone();

    for at in [shown.at, pending.at] {
        let error = route_error(
            &server,
            Call::AnswerAccessRequest {
                id: MAC.into(),
                allow: true,
                level: shown.level,
                at,
            },
        )
        .expect("the answer to a replaced access request was refused");
        assert_eq!(error.kind, ErrorKind::Invalid);
        assert_eq!(server.macs.lock().level(MAC), Some(Level::Guest));
    }

    assert_eq!(
        route_error(
            &server,
            Call::AnswerAccessRequest {
                id: MAC.into(),
                allow: true,
                level: pending.level,
                at: pending.at,
            },
        ),
        None
    );
    assert_eq!(server.macs.lock().level(MAC), Some(Level::Admin));
}
