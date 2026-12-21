//! A signed-in connection that can make no more calls ends at once (`docs/security.md`):
//! when the owner removes its Mac, and when the owner turns Readwyn server off. Its
//! thread then runs the cleanup of the last connection: the uploads of the Mac go.

use super::server_upload_space_and_cleanup_tests::{on_disk, server, wait_for};
use super::*;
use std::time::{Duration, Instant};

use ryn_protocol::keys::HybridKey;
use ryn_protocol::tls::ClientChannel;
use ryn_protocol::wire::read_frame;

const MAC: &str = "mac-b";

/// A server that listens on a free port of 127.0.0.1, with Mac `MAC` paired with `key`.
fn listening(home: &Path, key: &HybridKey) -> Arc<Server> {
    let server = server(home);
    server.config.lock().port = 0;
    server.restart_tcp();
    let mut macs = server.macs.lock();
    let (code, _) = macs.new_code(Level::Reading, server.clock.now());
    macs.pair_with_code(
        MAC,
        "Mac B",
        &key.public(),
        "127.0.0.1",
        &code,
        server.clock.now(),
    )
    .unwrap();
    drop(macs);
    server
}

/// Signs in as Mac `MAC` over TCP and uploads one file. Returns the open connection, idle,
/// and the path of the upload on the server.
fn signed_in_with_an_upload(
    server: &Server,
    key: &HybridKey,
) -> (ClientChannel<TcpStream>, PathBuf) {
    let stream = TcpStream::connect(server.tcp_address().unwrap()).unwrap();
    let mut channel = crate::client_side::open(stream).unwrap();
    let (_, admission) = crate::client_side::sign_in(&mut channel, MAC, "Mac B", key).unwrap();
    assert_eq!(
        admission,
        Admission::Welcome {
            level: Level::Reading
        }
    );
    let put = Call::PutFile {
        name: "a.epub".into(),
        dir: Some("d".into()),
        modified: None,
        folder: false,
    };
    write_frame(&mut channel, &put, b"PK").unwrap();
    let (reply, _) = read_frame::<Reply>(&mut channel).unwrap();
    let Reply::Ok(value) = reply else {
        panic!("the upload failed: {reply:?}")
    };
    let wire: PathBuf = serde_json::from_value(value).unwrap();
    let path = on_disk(server, &wire);
    assert!(path.exists());
    channel
        .stream
        .sock
        .set_read_timeout(Some(Duration::from_secs(3)))
        .unwrap();
    (channel, path)
}

/// Reads from the idle connection: the server must have closed it within about 1 s.
fn assert_closed_soon(channel: &mut ClientChannel<TcpStream>, what: &str) {
    let started = Instant::now();
    let read = read_frame::<Reply>(channel);
    let waited = started.elapsed();
    if let Err(error) = &read {
        assert!(
            !matches!(
                error.kind(),
                std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut
            ),
            "the idle connection stayed open after {what}: {error}"
        );
    }
    assert!(read.is_err(), "the server sent a frame: {read:?}");
    assert!(
        waited < Duration::from_millis(1500),
        "the connection closed {waited:?} after {what}"
    );
}

#[test]
fn sec_removing_a_mac_ends_its_idle_connections_and_removes_its_uploads() {
    let dir = tempfile::tempdir().unwrap();
    let key = HybridKey::generate();
    let server = listening(&dir.path().join("home"), &key);
    let (mut channel, upload) = signed_in_with_an_upload(&server, &key);
    assert!(server.macs.lock().is_connected(MAC));

    server.remove_mac(MAC).unwrap();
    assert_closed_soon(&mut channel, "the removal of the Mac");
    assert!(
        wait_for(|| !server.macs.lock().is_connected(MAC) && !upload.exists()),
        "the cleanup of the last connection did not run"
    );
    assert!(server.signed_in.lock().macs.is_empty());
}

#[test]
fn sec_turning_readwyn_server_off_ends_the_idle_connections_of_paired_macs() {
    let dir = tempfile::tempdir().unwrap();
    let key = HybridKey::generate();
    let server = listening(&dir.path().join("home"), &key);
    let (mut channel, upload) = signed_in_with_an_upload(&server, &key);

    server.save_enabled(false).unwrap();
    assert_closed_soon(&mut channel, "Readwyn server turned off");
    assert!(
        wait_for(|| !server.macs.lock().is_connected(MAC) && !upload.exists()),
        "the cleanup of the last connection did not run"
    );
}

#[test]
fn mut_a_call_of_a_paired_mac_while_readwyn_server_is_off_gets_a_network_error() {
    // A connection that signs in while the owner turns Readwyn server off is not among
    // those that the switch closes: its first call ends it.
    let dir = tempfile::tempdir().unwrap();
    let key = HybridKey::generate();
    let server = listening(&dir.path().join("home"), &key);
    server.config.lock().enabled = false;
    let session = Session {
        mac: Some(MAC.into()),
        key: Some(key.public()),
    };
    let (reply, _) = server.answer(&session, Call::Ping, &mut std::io::empty(), 0);
    match &reply {
        RawReply::Err(error) => assert_eq!(error.kind, ErrorKind::Network, "{error:?}"),
        RawReply::Ok(value) => panic!("a paired Mac got {value} while Readwyn server is off"),
    }
    assert!(ends_connection(&reply));
}

#[test]
fn sec_giving_up_the_libraries_ends_the_idle_connections_of_paired_macs() {
    let dir = tempfile::tempdir().unwrap();
    let key = HybridKey::generate();
    let server = listening(&dir.path().join("home"), &key);
    let (mut channel, upload) = signed_in_with_an_upload(&server, &key);

    server.release();
    assert_closed_soon(&mut channel, "the server gave up the libraries");
    assert!(
        wait_for(|| !server.macs.lock().is_connected(MAC) && !upload.exists()),
        "the cleanup of the last connection did not run"
    );
}

/// An e-reader that leaves during a call of a paired Mac stops the call, not the connection:
/// `Fault::DeviceGone` has the kind `NotConnected`, as a Mac that the owner removed.
#[test]
fn an_e_reader_that_left_does_not_end_the_connection() {
    let gone = RawReply::Err(ryn_api::fault::Fault::DeviceGone.error());
    assert!(!ends_connection(&gone));
    let removed = RawReply::Err(ApiError::new(
        ErrorKind::NotConnected,
        ryn_text::text!("server-removed-this-mac", name = "Readwyn server"),
    ));
    assert!(ends_connection(&removed));
}
