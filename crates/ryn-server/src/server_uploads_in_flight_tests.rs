//! The reserve of free space counts the uploads in flight (`docs/security.md`): uploads
//! of a paired Mac at once cannot fill the volume past [`UPLOAD_RESERVE_PERCENT`].

use super::server_upload_space_and_cleanup_tests::{MAC, call, pair, server, wait_for};
use super::*;
use ryn_protocol::local::UnixStream;

#[test]
fn sec_two_uploads_at_once_cannot_fill_the_reserve_together() {
    let dir = tempfile::tempdir().unwrap();
    let server = server(&dir.path().join("home"));
    let session = pair(&server, Level::Reading);
    // 1,000,000 bytes, 100,000 free: the reserve is 50,000. One upload of 30,000 bytes
    // fits; two at once would leave 40,000.
    server.set_volume_space(|_| {
        Ok(VolumeSpace {
            free: 100_000,
            total: 1_000_000,
        })
    });
    const LEN: usize = 30_000;

    // The first upload waits for its bytes.
    let (mut sender, receiver) = UnixStream::pair().unwrap();
    let first = {
        let server = server.clone();
        let session = session.clone();
        std::thread::spawn(move || {
            let mut body = Body::new(receiver, LEN as u64);
            let call = Call::PutFile {
                name: "a.epub".into(),
                dir: Some("first".into()),
                modified: None,
                folder: false,
            };
            server
                .answer(&session, call, &mut body, LEN as u64)
                .0
                .into_reply()
        })
    };
    let in_flight = server.uploads_of(MAC).join("first").join("a.epub");
    assert!(
        wait_for(|| in_flight.exists()),
        "the first upload did not start"
    );

    // The second upload comes while the first one writes.
    let second = call(
        &server,
        &session,
        Call::PutFile {
            name: "b.epub".into(),
            dir: Some("second".into()),
            modified: None,
            folder: false,
        },
        &[2u8; LEN],
    );
    assert!(
        matches!(&second, Reply::Err(e) if e.message == "Mac A is almost out of space."),
        "the second upload went into the reserve: {second:?}"
    );

    sender.write_all(&[1u8; LEN]).unwrap();
    let first = first.join().unwrap();
    assert!(matches!(first, Reply::Ok(_)), "{first:?}");
    assert_eq!(fs::read(&in_flight).unwrap().len(), LEN);

    // The first upload ended: its bytes no longer count as in flight.
    let third = call(
        &server,
        &session,
        Call::PutFile {
            name: "c.epub".into(),
            dir: Some("third".into()),
            modified: None,
            folder: false,
        },
        &[3u8; LEN],
    );
    assert!(matches!(third, Reply::Ok(_)), "{third:?}");
}

#[test]
fn sec_an_upload_that_fails_no_longer_counts_as_in_flight() {
    let dir = tempfile::tempdir().unwrap();
    let server = server(&dir.path().join("home"));
    let session = pair(&server, Level::Reading);
    server.set_volume_space(|_| {
        Ok(VolumeSpace {
            free: 100_000,
            total: 1_000_000,
        })
    });
    const LEN: usize = 30_000;
    // The connection of the first upload ends before its last byte.
    let (mut sender, receiver) = UnixStream::pair().unwrap();
    sender.write_all(&[1u8; 10]).unwrap();
    drop(sender);
    let mut body = Body::new(receiver, LEN as u64);
    let call_put = Call::PutFile {
        name: "a.epub".into(),
        dir: Some("first".into()),
        modified: None,
        folder: false,
    };
    let first = server
        .answer(&session, call_put, &mut body, LEN as u64)
        .0
        .into_reply();
    assert!(matches!(first, Reply::Err(_)), "{first:?}");
    for name in ["b", "c"] {
        let answer = call(
            &server,
            &session,
            Call::PutFile {
                name: format!("{name}.epub"),
                dir: Some(name.into()),
                modified: None,
                folder: false,
            },
            &[2u8; LEN],
        );
        assert!(matches!(answer, Reply::Ok(_)), "{answer:?}");
    }
}
