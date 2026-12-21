use super::*;

use ryn_core::config::Paths;
use ryn_core::{MemorySecrets, Services};
use ryn_protocol::keys::HybridKey;
use ryn_store::StepClock;

/// The key of Mac `MAC`: a request of the same Mac ID with another key would not
/// replace a waiting request.
fn key() -> &'static HybridKey {
    static KEY: std::sync::OnceLock<HybridKey> = std::sync::OnceLock::new();
    KEY.get_or_init(HybridKey::generate)
}

const MAC: &str = "mac-b";

fn server(home: &Path) -> Arc<Server> {
    let paths = Paths::for_home(home);
    let clock = StepClock::at(1_800_000_000_000, 1000);
    let core = Arc::new(
        Core::new(
            paths.clone(),
            Services {
                clock: clock.clone(),
                secrets: Arc::new(MemorySecrets::default()),
                http: Arc::new(ryn_http::FakeHttp::new()),
                metadata_sources: Vec::new(),
                sync_services: Vec::new(),
                dictionaries: ryn_dict::Dictionaries::default(),
                speaker: Arc::new(ryn_speech::Silent),
            },
        )
        .unwrap(),
    );
    let lock = LibraryLock::try_take(&paths.app_support).unwrap().unwrap();
    Server::with_lock(core, clock, lock, "Mac A".into()).unwrap()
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
fn mut_an_allow_without_an_open_request_keeps_the_uploads() {
    let dir = tempfile::tempdir().unwrap();
    let server = server(dir.path());
    let file = upload(&server);

    let result = server.answer_request_shown(MAC, Timestamp(1), true, Level::Reading);
    assert_eq!(result.unwrap_err().kind, ErrorKind::NotFound);
    assert!(
        file.exists(),
        "an Allow that paired nothing deleted the uploads of the Mac"
    );
}

#[test]
fn mut_a_deny_keeps_the_uploads() {
    let dir = tempfile::tempdir().unwrap();
    let server = server(dir.path());
    let file = upload(&server);
    let shown = ask(&server);

    server
        .answer_request_shown(MAC, shown, false, Level::Reading)
        .unwrap();
    assert!(file.exists(), "a Deny deleted the uploads of the Mac");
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
fn mut_an_allow_of_a_changed_shown_request_keeps_the_uploads() {
    let dir = tempfile::tempdir().unwrap();
    let server = server(dir.path());
    let file = upload(&server);
    let shown = ask(&server);
    // The Mac asks again: the request that the owner saw is gone.
    let now = ask(&server);
    assert_ne!(shown, now);

    let result = server.answer_request_shown(MAC, shown, true, Level::Reading);
    assert_eq!(result.unwrap_err().kind, ErrorKind::Invalid);
    assert!(
        file.exists(),
        "an Allow of a changed request deleted the uploads of the Mac"
    );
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
    // The Mac asks again: Settings still shows the first request.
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

    // Allow of the shown request for Read: refused, also with the `at` of the request
    // that waits now.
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
