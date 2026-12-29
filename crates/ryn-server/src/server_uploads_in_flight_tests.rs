use super::server_upload_space_and_cleanup_tests::{MAC, call, pair, server, wait_for};
use super::*;
use ryn_protocol::local::UnixStream;

#[test]
fn sec_two_uploads_at_once_cannot_fill_the_reserve_together() {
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
    let folder = server.uploads_of(MAC).join("first");
    assert!(
        wait_for(|| folder.exists()),
        "the first upload did not start"
    );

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
    assert_eq!(fs::read(folder.join("a.epub")).unwrap().len(), LEN);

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

fn put_in_lib(
    server: &Arc<Server>,
    session: &Session,
    len: usize,
) -> (UnixStream, std::thread::JoinHandle<Reply>) {
    let (sender, receiver) = UnixStream::pair().unwrap();
    let (server, session) = (server.clone(), session.clone());
    let answer = std::thread::spawn(move || {
        let mut body = Body::new(receiver, len as u64);
        let call = Call::PutFile {
            name: "a.epub".into(),
            dir: Some("lib".into()),
            modified: Some(1_700_000_000_000),
            folder: false,
        };
        server
            .answer(&session, call, &mut body, len as u64)
            .0
            .into_reply()
    });
    (sender, answer)
}

#[test]
fn an_upload_that_is_cut_off_keeps_the_file_that_its_repeat_stored() {
    let dir = tempfile::tempdir().unwrap();
    let server = server(&dir.path().join("home"));
    let session = pair(&server, Level::Reading);
    let folder = server.uploads_of(MAC).join("lib");
    let (mut cut_off, first) = put_in_lib(&server, &session, 5);
    cut_off.write_all(b"PK").unwrap();
    assert!(
        wait_for(|| folder.exists()),
        "the first upload did not start"
    );

    let (mut repeat, second) = put_in_lib(&server, &session, 5);
    repeat.write_all(b"PKzip").unwrap();
    let second = second.join().unwrap();
    assert!(matches!(second, Reply::Ok(_)), "{second:?}");
    drop(cut_off);
    let first = first.join().unwrap();
    assert!(matches!(first, Reply::Err(_)), "{first:?}");

    assert_eq!(
        fs::read(folder.join("a.epub")).ok().as_deref(),
        Some(&b"PKzip"[..])
    );
    let modified = fs::metadata(folder.join("a.epub"))
        .and_then(|meta| meta.modified())
        .unwrap();
    assert_eq!(
        modified.duration_since(std::time::UNIX_EPOCH).unwrap(),
        std::time::Duration::from_secs(1_700_000_000)
    );
}

#[test]
fn an_upload_that_is_cut_off_keeps_the_file_that_its_repeat_still_writes() {
    let dir = tempfile::tempdir().unwrap();
    let server = server(&dir.path().join("home"));
    let session = pair(&server, Level::Reading);
    let folder = server.uploads_of(MAC).join("lib");
    let (mut cut_off, first) = put_in_lib(&server, &session, 5);
    cut_off.write_all(b"PK").unwrap();
    assert!(
        wait_for(|| folder.exists()),
        "the first upload did not start"
    );

    let (mut repeat, second) = put_in_lib(&server, &session, 5);
    repeat.write_all(b"PKz").unwrap();
    let parts = server.uploads.join(".parts");
    let written = || {
        let mut lengths: Vec<u64> = fs::read_dir(&parts)
            .unwrap()
            .map(|part| part.unwrap().metadata().unwrap().len())
            .collect();
        lengths.sort();
        lengths
    };
    assert!(
        wait_for(|| written() == [2, 3]),
        "the repeat did not write: {:?}",
        written()
    );
    drop(cut_off);
    let first = first.join().unwrap();
    assert!(matches!(first, Reply::Err(_)), "{first:?}");
    assert!(
        !folder.join("a.epub").exists(),
        "an import can read a part of the file"
    );
    repeat.write_all(b"ip").unwrap();
    let second = second.join().unwrap();
    assert!(matches!(second, Reply::Ok(_)), "{second:?}");

    assert_eq!(
        fs::read(folder.join("a.epub")).ok().as_deref(),
        Some(&b"PKzip"[..])
    );
}
