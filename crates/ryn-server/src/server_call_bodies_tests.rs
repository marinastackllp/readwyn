// Regression tests of the bodies of the calls of a paired Mac (`docs/security.md`): the
// server writes the body of a `PutFile` straight into its file and never keeps a whole
// body in memory; a body that the level does not allow goes to nothing and gets
// `Forbidden`, and the connection goes on; the limits of a call follow the level of the
// Mac when the call starts to come, not before the wait for it.

use super::*;
use std::time::Duration;

use ryn_api::{BookId, LibraryId};
use ryn_core::config::Paths;
use ryn_core::{MemorySecrets, Services};
use ryn_protocol::keys::HybridKey;
use ryn_protocol::wire::{MAX_CALL_HEADER, read_frame};

use crate::client_side;
use ryn_store::StepClock;

type Channel = ryn_protocol::tls::ClientChannel<TcpStream>;

fn server(home: &Path) -> Arc<Server> {
    let paths = Paths::for_home(home);
    ServerConfig {
        enabled: true,
        listen: ListenAddress::ThisMac,
        port: 0,
        ..ServerConfig::default()
    }
    .save(&paths.app_support)
    .unwrap();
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
    let server = Server::with_lock(core, clock, lock, "Mac A".into()).unwrap();
    server.restart_tcp();
    server
}

const MAC: &str = "mac-b";

fn connect(server: &Arc<Server>, level: Level) -> Channel {
    let code = server.new_pairing_code(level).unwrap().code;
    let key = HybridKey::generate();
    let stream = TcpStream::connect(server.tcp_address().expect("the server listens")).unwrap();
    stream
        .set_read_timeout(Some(Duration::from_secs(20)))
        .unwrap();
    let mut channel = client_side::open(stream).unwrap();
    let (_, admission) =
        client_side::pair_with_code(&mut channel, MAC, "Mac B", &key, &code).unwrap();
    assert_eq!(admission, Admission::Welcome { level });
    channel
}

fn call(stream: &mut Channel, call: &Call, body: &[u8]) -> Reply {
    write_frame(stream, call, body).unwrap();
    read_frame::<Reply>(stream).unwrap().0
}

fn assert_goes_on(stream: &mut Channel) {
    assert_eq!(
        call(stream, &Call::Ping, &[]),
        Reply::Ok(serde_json::Value::Null),
        "the connection goes on"
    );
}

fn put(name: &str) -> Call {
    Call::PutFile {
        name: name.into(),
        dir: Some("d".into()),
        modified: None,
        folder: false,
    }
}

fn review(len: usize) -> Call {
    Call::SetReview {
        library: LibraryId("l".into()),
        book: BookId(1),
        review: Some("a".repeat(len)),
    }
}

fn file_bytes(len: usize) -> Vec<u8> {
    (0..len).map(|i| (i % 251) as u8).collect()
}

#[test]
fn a_put_file_writes_its_body_into_its_file() {
    let dir = tempfile::tempdir().unwrap();
    let server = server(&dir.path().join("home"));
    let mut stream = connect(&server, Level::Reading);
    let bytes = file_bytes(3 << 20);
    let wire = match call(&mut stream, &put("a.epub"), &bytes) {
        Reply::Ok(value) => PathBuf::from(value.as_str().expect("a path")),
        other => panic!("the upload failed: {other:?}"),
    };
    // The reply names the file by its wire name (`server/wire_names.rs`).
    let rest = wire
        .strip_prefix("uploads")
        .expect("the wire name of an upload");
    let path = server.uploads_of(MAC).join(rest);
    assert_eq!(fs::read(&path).unwrap(), bytes);
    assert_goes_on(&mut stream);
}

#[test]
fn a_put_file_of_a_guest_goes_to_nothing_and_gets_forbidden() {
    let dir = tempfile::tempdir().unwrap();
    let server = server(&dir.path().join("home"));
    let mut stream = connect(&server, Level::Guest);
    match call(&mut stream, &put("a.epub"), &file_bytes(1 << 20)) {
        Reply::Err(error) => assert_eq!(error.kind, ErrorKind::Forbidden),
        other => panic!("a Guest uploaded a file: {other:?}"),
    }
    assert!(!server.uploads_of(MAC).join("d").join("a.epub").exists());
    assert_goes_on(&mut stream);
}

#[test]
fn a_put_file_after_the_level_went_down_gets_forbidden_on_the_open_connection() {
    let dir = tempfile::tempdir().unwrap();
    let server = server(&dir.path().join("home"));
    let mut stream = connect(&server, Level::Reading);
    // The connection waits for its next call while the owner lowers the level; the
    // client still knows the level Reading.
    std::thread::sleep(Duration::from_millis(200));
    server.set_mac_level(MAC, Level::Guest).unwrap();
    match call(&mut stream, &put("a.epub"), &file_bytes(1 << 20)) {
        Reply::Err(error) => assert_eq!(error.kind, ErrorKind::Forbidden),
        other => panic!("a Guest uploaded a file: {other:?}"),
    }
    assert!(!server.uploads_of(MAC).join("d").join("a.epub").exists());
    assert_goes_on(&mut stream);
}

#[test]
fn a_call_over_the_header_limit_of_its_level_gets_forbidden() {
    let dir = tempfile::tempdir().unwrap();
    let server = server(&dir.path().join("home"));
    let mut stream = connect(&server, Level::Reading);
    match call(&mut stream, &review(MAX_CALL_HEADER as usize + 1), &[]) {
        Reply::Err(error) => assert_eq!(error.kind, ErrorKind::Forbidden),
        other => panic!("the call was read: {other:?}"),
    }
    assert_goes_on(&mut stream);
}

#[test]
fn the_header_limit_follows_a_level_that_went_up_on_the_open_connection() {
    let dir = tempfile::tempdir().unwrap();
    let server = server(&dir.path().join("home"));
    let mut stream = connect(&server, Level::Reading);
    std::thread::sleep(Duration::from_millis(200));
    server.set_mac_level(MAC, Level::Admin).unwrap();
    // The library does not exist: the core answers, the limit of the level does not.
    let answer = call(&mut stream, &review(MAX_CALL_HEADER as usize + 1), &[]);
    assert!(
        !matches!(&answer, Reply::Err(error) if error.kind == ErrorKind::Forbidden),
        "an Admin call was refused by the limit of the earlier level: {answer:?}"
    );
    assert_goes_on(&mut stream);
}

#[test]
fn a_body_that_ends_early_leaves_no_file() {
    let dir = tempfile::tempdir().unwrap();
    let server = server(&dir.path().join("home"));
    let root = dir.path().join("uploads");
    let mut body = Body::new(&b"PK"[..], 5);
    assert!(
        server
            .put_file(&root, "a.epub", Some("d"), &mut body)
            .is_err()
    );
    assert!(!root.join("d").join("a.epub").exists());
    assert!(body.drain().is_err());
    let mut body = Body::new(&b"PKzip"[..], 5);
    let path = server
        .put_file(&root, "a.epub", Some("d"), &mut body)
        .unwrap();
    assert_eq!(fs::read(path).unwrap(), b"PKzip");
    assert!(body.drain().is_ok());
}

#[test]
fn a_body_that_the_call_does_not_read_drains_up_to_its_end() {
    let bytes = b"12345next";
    let mut stream = &bytes[..];
    let mut body = Body::new(&mut stream, 5);
    body.drain().unwrap();
    assert_eq!(stream, b"next");
}

#[test]
fn a_call_outside_the_plain_list_gets_an_error_from_the_plain_route() {
    let dir = tempfile::tempdir().unwrap();
    let server = server(&dir.path().join("home"));
    let core: &dyn Backend = server.core.as_ref();
    let (answer, out) = answer_plain(&server, core, Call::Ping);
    let answer = answer.into_reply();
    assert!(matches!(answer, Reply::Err(_)), "{answer:?}");
    assert!(out.is_none());
}

#[test]
fn sec_a_header_over_the_limit_is_answered_before_its_bytes_come() {
    // A Guest announces MAX_HEADER and sends 14 bytes.
    let dir = tempfile::tempdir().unwrap();
    let server = server(&dir.path().join("home"));
    let mut stream = connect(&server, Level::Guest);
    stream.write_all(&(256u32 << 20).to_be_bytes()).unwrap();
    stream.write_all(b"{\"call\":\"ping\"").unwrap();
    stream.flush().unwrap();
    match read_frame::<Reply>(&mut stream).unwrap().0 {
        Reply::Err(error) => {
            assert_eq!(error.kind, ErrorKind::Forbidden);
            assert_eq!(
                error.message,
                text!(
                    "server-call-too-large",
                    level = Level::Guest.to_string(),
                    name = "Mac A",
                    size = MAX_CALL_HEADER >> 20
                )
            );
        }
        other => panic!("the header was read: {other:?}"),
    }
}

#[test]
fn sec_a_call_of_more_values_than_the_limit_is_not_decoded() {
    // An Admin sends more empty terms than MAX_VALUES.
    let dir = tempfile::tempdir().unwrap();
    let server = server(&dir.path().join("home"));
    let mut stream = connect(&server, Level::Admin);
    let count = ryn_protocol::wire::MAX_VALUES + 1;
    let mut json = b"{\"call\":\"words_saved\",\"terms\":[\"\"".to_vec();
    json.reserve(count * 3);
    for _ in 1..count {
        json.extend_from_slice(b",\"\"");
    }
    json.extend_from_slice(b"]}");
    stream
        .write_all(&(json.len() as u32).to_be_bytes())
        .unwrap();
    stream.write_all(&json).unwrap();
    stream.write_all(&0u64.to_be_bytes()).unwrap();
    stream.flush().unwrap();
    match read_frame::<Reply>(&mut stream).unwrap().0 {
        Reply::Err(error) => assert_eq!(error.kind, ErrorKind::Invalid),
        other => panic!("the call was decoded: {other:?}"),
    }
    assert_goes_on(&mut stream);
}
