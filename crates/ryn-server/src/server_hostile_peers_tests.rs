//! Peers that send what the app of a Mac never sends (`docs/security.md`, "The Readwyn
//! server"): a Mac ID that is not plain, a device name that hides letters or breaks the
//! line, upload names that the system cannot hold, folders without end, and a peer that
//! never reads its answers.

use super::server_upload_space_and_cleanup_tests::{MAC, call, on_disk, pair, server};
use super::*;
use ryn_protocol::keys::HybridKey;
use ryn_protocol::local::UnixStream;

use crate::client_side;

/// A device at a network address that asks to pair as `mac_id` with `name`.
fn ask_to_pair(server: &Arc<Server>, mac_id: &str, name: &str) -> Admission {
    let (mine, theirs) = UnixStream::pair().unwrap();
    let serving = {
        let server = server.clone();
        thread::spawn(move || {
            let read = theirs.try_clone().unwrap();
            server.serve(
                read,
                theirs,
                Peer::Network("192.168.1.31:50000".parse().unwrap()),
            );
        })
    };
    let mut channel = client_side::open(mine).unwrap();
    let (_, admission, _) =
        client_side::ask_to_pair(&mut channel, mac_id, name, &HybridKey::generate()).unwrap();
    serving.join().unwrap();
    admission
}

#[test]
fn sec_a_device_with_a_mac_id_that_is_not_plain_cannot_ask_to_pair() {
    let home = tempfile::tempdir().unwrap();
    let server = server(home.path());
    for id in ["zoo-mac\nzoo-other-mac\u{0}/../x", "Mac-B", "a.b", ""] {
        let admission = ask_to_pair(&server, id, "Zoo Lines");
        assert!(
            matches!(admission, Admission::Refused { .. }),
            "{id:?}: {admission:?}"
        );
    }
    assert!(server.connected_macs().requests.is_empty());
    assert_eq!(ask_to_pair(&server, "zoo-mac", "Zoo"), Admission::Waiting);
}

#[test]
fn sec_the_name_of_a_device_shows_on_one_line_without_hidden_characters() {
    // A name with direction controls, a name that looks like a notice, and a blank name.
    let home = tempfile::tempdir().unwrap();
    let server = server(home.path());
    let bidi = "Sid\u{2019}s iPad \u{202e}daolnwod\u{202c} \u{2066}Admin\u{2069}";
    assert_eq!(ask_to_pair(&server, "zoo-bidi", bidi), Admission::Waiting);
    let notice = "your iPhone.\n\nPairing number 123 456.\tAllow now:\r\nSid\u{2019}s MacBook";
    assert_eq!(
        ask_to_pair(&server, "zoo-notice", notice),
        Admission::Waiting
    );
    let blank = "\u{200b}\u{2060}";
    assert_eq!(ask_to_pair(&server, "zoo-blank", blank), Admission::Waiting);
    let mut names: Vec<String> = server
        .connected_macs()
        .requests
        .into_iter()
        .map(|r| r.name)
        .collect();
    names.sort();
    assert_eq!(
        names,
        [
            "Sid\u{2019}s iPad daolnwod Admin",
            "your iPhone. Pairing number 123 456. Allow now: Sid\u{2019}s MacBook",
            "zoo-blank",
        ]
    );
    // The name that the owner allows is the name in `macs.json`.
    for request in server.connected_macs().requests {
        server
            .answer_request_shown(&request.id, request.at, true, Level::Reading)
            .unwrap();
    }
    let path = server.core.paths().app_support.join("macs.json");
    let mut macs = crate::macs::Macs::load(&path).unwrap();
    for mac in macs.list(server.clock.now()).macs {
        assert!(ryn_parse::clean::is_clean(&mac.name), "{:?}", mac.name);
    }
}

#[test]
fn sec_an_upload_name_that_the_system_cannot_hold_is_not_plain() {
    // A name with a NUL, a name of 2,100 folders, and a name part over the limit.
    let home = tempfile::tempdir().unwrap();
    let server = server(&home.path().join("home"));
    let session = pair(&server, Level::Reading);
    let deep = format!("{}book.epub", "a/".repeat(2_100));
    let long_part = format!("{}.epub", "a".repeat(MAX_UPLOAD_NAME_PART));
    for name in ["book.epub\u{0}.sh", deep.as_str(), long_part.as_str()] {
        let put = Call::PutFile {
            name: name.into(),
            dir: Some("zoo3".into()),
            modified: None,
            folder: false,
        };
        match call(&server, &session, put, b"zoo") {
            Reply::Err(error) => {
                assert_eq!(error.kind, ErrorKind::Invalid, "{name:?}");
                assert!(ryn_parse::clean::is_clean(&error.message), "{name:?}");
                assert!(error.message.chars().count() < 200, "{name:?}");
            }
            other => panic!("{name:?} was stored: {other:?}"),
        }
    }
    assert!(!server.uploads_of(MAC).join("zoo3").exists());
}

#[test]
fn sec_the_upload_folders_of_a_mac_are_counted_and_limited() {
    let home = tempfile::tempdir().unwrap();
    let server = server(&home.path().join("home"));
    let session = pair(&server, Level::Reading);
    let root = server.uploads_of(MAC);
    let count = |server: &Server| server.upload_folders.lock().get(&root).copied();
    let put = |dir: Option<&str>| Call::PutFile {
        name: "a".into(),
        dir: dir.map(str::to_owned),
        modified: None,
        folder: false,
    };
    let first = match call(&server, &session, put(None), b"x") {
        Reply::Ok(value) => on_disk(&server, Path::new(value.as_str().unwrap())),
        other => panic!("{other:?}"),
    };
    assert_eq!(count(&server), Some(1));
    // A second file in a folder that exists makes no folder.
    assert!(matches!(
        call(&server, &session, put(Some("d")), b"x"),
        Reply::Ok(_)
    ));
    assert!(matches!(
        call(&server, &session, put(Some("d")), b"y"),
        Reply::Ok(_)
    ));
    assert_eq!(count(&server), Some(2));
    // A refused name makes no folder and gives its place back.
    let bad = Call::PutFile {
        name: "../a".into(),
        dir: Some("e".into()),
        modified: None,
        folder: false,
    };
    assert!(matches!(call(&server, &session, bad, b"x"), Reply::Err(_)));
    assert_eq!(count(&server), Some(2));
    // A removed folder gives its place back.
    let folder = server.upload_folder_of(MAC, &first).unwrap();
    server.remove_upload(&folder);
    assert_eq!(count(&server), Some(1));
    // At the limit, a new folder is refused, and a folder that exists still takes files.
    server
        .upload_folders
        .lock()
        .insert(root.clone(), MAX_UPLOAD_FOLDERS);
    match call(&server, &session, put(None), b"x") {
        Reply::Err(error) => assert_eq!(error.kind, ErrorKind::Invalid),
        other => panic!("a folder over the limit was made: {other:?}"),
    }
    assert!(matches!(
        call(&server, &session, put(Some("d")), b"z"),
        Reply::Ok(_)
    ));
}

/// The handle that writes, with the write timeout that the server gave it.
struct Writer {
    stream: UnixStream,
    timeout: Arc<Mutex<Option<std::time::Duration>>>,
}

impl Write for Writer {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        self.stream.write(buf)
    }

    fn flush(&mut self) -> std::io::Result<()> {
        self.stream.flush()
    }
}

impl Timeout for Writer {
    fn set_read_timeout(&self, timeout: Option<std::time::Duration>) -> std::io::Result<()> {
        self.stream.set_read_timeout(timeout)
    }

    fn set_write_timeout(&self, timeout: Option<std::time::Duration>) -> std::io::Result<()> {
        *self.timeout.lock() = timeout;
        self.stream.set_write_timeout(timeout)
    }
}

#[test]
fn sec_the_writes_to_another_device_have_a_timeout() {
    // A device that never reads its answers. The
    // handle that writes gets the timeout itself: on Windows, a clone of the handle that
    // reads did not see the timeout of that handle (check of 2026-11-26 in the build VM).
    let home = tempfile::tempdir().unwrap();
    let server = server(&home.path().join("home"));
    let (mine, theirs) = UnixStream::pair().unwrap();
    let timeout = Arc::new(Mutex::new(None));
    let serving = {
        let server = server.clone();
        let timeout = timeout.clone();
        thread::spawn(move || {
            let read = theirs.try_clone().unwrap();
            server.serve(
                read,
                Writer {
                    stream: theirs,
                    timeout,
                },
                Peer::Network("192.168.1.31:50000".parse().unwrap()),
            );
        })
    };
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
    while *timeout.lock() != Some(SESSION_WRITE_TIMEOUT) {
        assert!(std::time::Instant::now() < deadline, "no write timeout");
        thread::sleep(std::time::Duration::from_millis(10));
    }
    drop(mine);
    serving.join().unwrap();
}
