use super::server_upload_space_and_cleanup_tests::{MAC, server, wait_for};
use super::*;
use std::time::Duration;

use ryn_api::{BookId, LibraryId};
use ryn_protocol::keys::HybridKey;
use ryn_protocol::local::UnixStream;
use ryn_protocol::wire::{MAX_CALL_HEADER, read_frame};

use crate::client_side;

type Channel = ryn_protocol::tls::ClientChannel<UnixStream>;

struct Input {
    stream: UnixStream,
    server_waits: Arc<AtomicBool>,
}

impl Read for Input {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        self.server_waits.store(true, Ordering::SeqCst);
        let read = self.stream.read(buf);
        self.server_waits.store(false, Ordering::SeqCst);
        read
    }
}

impl Timeout for Input {
    fn set_read_timeout(&self, timeout: Option<Duration>) -> std::io::Result<()> {
        self.stream.set_read_timeout(timeout)
    }
}

fn connect_until_the_server_waits(server: &Arc<Server>, level: Level) -> Channel {
    let code = server.new_pairing_code(level).unwrap().code;
    let (mine, theirs) = UnixStream::pair().unwrap();
    mine.set_read_timeout(Some(Duration::from_secs(20)))
        .unwrap();
    let server_waits = Arc::new(AtomicBool::new(false));
    let input = Input {
        stream: theirs.try_clone().unwrap(),
        server_waits: server_waits.clone(),
    };
    let server = server.clone();
    let peer = Peer::Network("192.168.1.31:50000".parse().unwrap());
    thread::spawn(move || server.serve(input, theirs, peer));
    let mut channel = client_side::open(mine).unwrap();
    let key = HybridKey::generate();
    let (_, admission) =
        client_side::pair_with_code(&mut channel, MAC, "Mac B", &key, &code).unwrap();
    assert_eq!(admission, Admission::Welcome { level });
    assert!(wait_for(|| server_waits.load(Ordering::SeqCst)));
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
    let mut stream = connect_until_the_server_waits(&server, Level::Reading);
    let bytes = file_bytes(200_000);
    let wire = match call(&mut stream, &put("a.epub"), &bytes) {
        Reply::Ok(value) => PathBuf::from(value.as_str().expect("a path")),
        other => panic!("the upload failed: {other:?}"),
    };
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
    let mut stream = connect_until_the_server_waits(&server, Level::Guest);
    match call(&mut stream, &put("a.epub"), &file_bytes(200_000)) {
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
    let mut stream = connect_until_the_server_waits(&server, Level::Reading);
    server.set_mac_level(MAC, Level::Guest).unwrap();
    match call(&mut stream, &put("a.epub"), &file_bytes(200_000)) {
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
    let mut stream = connect_until_the_server_waits(&server, Level::Reading);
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
    let mut stream = connect_until_the_server_waits(&server, Level::Reading);
    server.set_mac_level(MAC, Level::Admin).unwrap();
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
            .put_file(&root, "a.epub", Some("d"), None, &mut body)
            .is_err()
    );
    assert!(!root.join("d").join("a.epub").exists());
    assert!(body.drain().is_err());
    let mut body = Body::new(&b"PKzip"[..], 5);
    let path = server
        .put_file(&root, "a.epub", Some("d"), None, &mut body)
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
fn sec_a_header_over_the_limit_is_answered_before_its_bytes_come() {
    let dir = tempfile::tempdir().unwrap();
    let server = server(&dir.path().join("home"));
    let mut stream = connect_until_the_server_waits(&server, Level::Guest);
    stream.write_all(&(256u32 << 20).to_be_bytes()).unwrap();
    stream.write_all(b"{\"call\":\"ping\"").unwrap();
    stream.flush().unwrap();
    match read_frame::<Reply>(&mut stream).unwrap().0 {
        Reply::Err(error) => {
            assert_eq!(error.kind, ErrorKind::Forbidden);
            assert_eq!(
                error.message,
                "This Mac has the Guest level on Mac A. A call at this level has at most 4 MiB. \
                 Send less at a time."
            );
        }
        other => panic!("the header was read: {other:?}"),
    }
}
