//! `GetFile` streams the file into the reply (`docs/security.md`): the server writes the
//! frame while it reads the file, and never holds the whole file in memory. A reply that
//! the server built in memory would hold the bytes of the file as they were before the
//! first byte of the frame went out.
//!
//! The test reads only the head of the reply, then changes the end of the file in place,
//! then reads the rest of the body. The socket and the buffers of the server hold some
//! KiB: a server that streams has not read the end of an 8 MiB file yet, so the body
//! ends with the new bytes. A server that read the whole file first sends the old ones.

use super::server_upload_space_and_cleanup_tests::server;
use super::*;
use std::io::{Seek, SeekFrom};
use std::time::Duration;

use ryn_protocol::local::UnixStream;
use ryn_protocol::wire::read_frame;

const LEN: usize = 8 << 20;
const TAIL: usize = 1 << 20;

/// The app of this Mac on the Unix socket: the handshake of `Opening::Local`.
fn local_app(server: &Arc<Server>) -> (UnixStream, thread::JoinHandle<()>) {
    let (mut client, server_end) = UnixStream::pair().unwrap();
    client
        .set_read_timeout(Some(Duration::from_secs(10)))
        .unwrap();
    let serving = {
        let server = server.clone();
        thread::spawn(move || {
            let write = server_end.try_clone().unwrap();
            server.serve(server_end, write, Peer::Local { same_user: true });
        })
    };
    let hello = Hello {
        protocol: PROTOCOL,
        mac_id: "app".into(),
        mac_name: "Mac A".into(),
        ..Default::default()
    };
    write_frame(&mut client, &hello, &[]).unwrap();
    read_frame::<Greeting>(&mut client).unwrap();
    write_frame(&mut client, &Opening::Local, &[]).unwrap();
    let (admission, _) = read_frame::<Admission>(&mut client).unwrap();
    assert_eq!(
        admission,
        Admission::Welcome {
            level: Level::Admin
        }
    );
    (client, serving)
}

#[test]
fn sec_get_file_writes_the_reply_while_it_reads_the_file() {
    let dir = tempfile::tempdir().unwrap();
    let server = server(&dir.path().join("home"));
    let cache_root = server.core.paths().cache_root.clone();
    fs::create_dir_all(&cache_root).unwrap();
    let path = cache_root.join("large.bin");
    fs::write(&path, vec![0u8; LEN]).unwrap();
    let (mut client, serving) = local_app(&server);

    write_frame(&mut client, &Call::GetFile { path: path.clone() }, &[]).unwrap();
    // The head of the reply: the length of the header, the header, the length of the body.
    let mut len = [0u8; 4];
    client.read_exact(&mut len).unwrap();
    let mut header = vec![0u8; u32::from_be_bytes(len) as usize];
    client.read_exact(&mut header).unwrap();
    let reply: Reply = serde_json::from_slice(&header).unwrap();
    assert_eq!(reply, Reply::Ok(serde_json::json!({ "len": LEN })));
    let mut body_len = [0u8; 8];
    client.read_exact(&mut body_len).unwrap();
    assert_eq!(u64::from_be_bytes(body_len), LEN as u64);

    // The end of the file changes in place, with the same length.
    let mut file = File::options().write(true).open(&path).unwrap();
    file.seek(SeekFrom::Start((LEN - TAIL) as u64)).unwrap();
    file.write_all(&vec![0xFFu8; TAIL]).unwrap();
    drop(file);

    let mut body = vec![0u8; LEN];
    client.read_exact(&mut body).unwrap();
    assert!(
        body[LEN - TAIL..].iter().all(|b| *b == 0xFF),
        "the server read the whole file into memory before it wrote the reply"
    );
    assert!(body[..LEN - TAIL - (1 << 20)].iter().all(|b| *b == 0));

    // The connection goes on with the next call.
    write_frame(&mut client, &Call::Ping, &[]).unwrap();
    let (reply, _) = read_frame::<Reply>(&mut client).unwrap();
    assert!(matches!(reply, Reply::Ok(_)), "{reply:?}");
    drop(client);
    serving.join().unwrap();
}

#[test]
fn a_file_that_ends_early_ends_the_connection() {
    let dir = tempfile::tempdir().unwrap();
    let server = server(&dir.path().join("home"));
    let cache_root = server.core.paths().cache_root.clone();
    fs::create_dir_all(&cache_root).unwrap();
    let path = cache_root.join("large.bin");
    fs::write(&path, vec![0u8; LEN]).unwrap();
    let (mut client, serving) = local_app(&server);

    write_frame(&mut client, &Call::GetFile { path: path.clone() }, &[]).unwrap();
    let mut head = [0u8; 4];
    client.read_exact(&mut head).unwrap();
    // The file gets shorter while the server sends it: the frame cannot end right, so
    // the server closes the connection.
    File::options()
        .write(true)
        .open(&path)
        .unwrap()
        .set_len(TAIL as u64)
        .unwrap();
    let mut rest = Vec::new();
    let _ = client.read_to_end(&mut rest);
    assert!(rest.len() < LEN, "{} bytes", rest.len());
    serving.join().unwrap();
}

#[test]
fn hash_tree_gives_the_sha256_of_each_file() {
    let dir = tempfile::tempdir().unwrap();
    fs::create_dir_all(dir.path().join("a")).unwrap();
    fs::write(dir.path().join("a").join("b.txt"), b"abc").unwrap();
    fs::write(dir.path().join("empty"), b"").unwrap();
    let hashes = hash_tree(dir.path()).unwrap();
    assert_eq!(
        hashes,
        BTreeMap::from([
            (
                "a/b.txt".to_owned(),
                "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad".to_owned()
            ),
            (
                "empty".to_owned(),
                "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855".to_owned()
            ),
        ])
    );
}
