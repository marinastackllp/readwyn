// The app checks the user of the process at the other end of the Unix socket of the
// server of this Mac (`docs/security.md`). A test cannot run as a second user, so these
// tests check that the server of this user still opens, and that the peer user is read.

use super::*;
use ryn_protocol::wire::Reply;

fn identity() -> Identity {
    Identity {
        mac_id: "b".into(),
        mac_name: "Mac B".into(),
    }
}

/// Answers the handshake on `read` and `write` as the server of this Mac on its socket
/// (`local`), or as a server that knows this Mac over TCP, then answers each call with
/// `Reply::Ok(null)` and a body of `body_len` bytes.
fn serve_one(mut read: impl Read, mut write: impl Write, local: bool, body_len: usize) {
    if read_frame::<Hello>(&mut read).is_err() {
        return;
    }
    let greeting = Greeting {
        protocol: PROTOCOL,
        server_id: "a".into(),
        server_name: "Mac A".into(),
        status: MacStatus::Paired,
        local,
        version: String::new(),
        platform: String::new(),
        headless: false,
        build: String::new(),
    };
    if write_frame(&mut write, &greeting, &[]).is_err() {
        return;
    }
    if read_frame::<Opening>(&mut read).is_err() {
        return;
    }
    let welcome = Admission::Welcome {
        level: Level::Admin,
    };
    if write_frame(&mut write, &welcome, &[]).is_err() {
        return;
    }
    let body = vec![7u8; body_len];
    while read_frame::<Call>(&mut read).is_ok() {
        if write_frame(&mut write, &Reply::Ok(serde_json::Value::Null), &body).is_err() {
            return;
        }
    }
}

#[core::prelude::v1::test]
fn the_peer_of_a_socket_of_this_process_is_this_user() {
    let (one, _two) = UnixStream::pair().unwrap();
    assert!(ryn_protocol::local::peer_is_this_user(&one));
}

#[core::prelude::v1::test]
fn a_server_socket_of_this_user_still_opens() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("s.sock");
    let listener = ryn_protocol::local::UnixListener::bind(&path).unwrap();
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(stream) = stream else { return };
            std::thread::spawn(move || {
                let Ok(read) = stream.try_clone() else { return };
                serve_one(read, stream, true, 0);
            });
        }
    });
    let endpoint = Endpoint::Socket(path);
    match Link::open(&endpoint, &identity(), None) {
        Ok(link) => assert_eq!(link.welcome.server_id, "a"),
        Err(failure) => panic!("the server of this user did not open: {failure:?}"),
    }
}

#[core::prelude::v1::test]
fn an_answer_over_the_body_limit_fails_and_one_within_it_comes() {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap().to_string();
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(stream) = stream else { return };
            std::thread::spawn(move || {
                let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
                let Ok((read, write)) = fake::tls(stream, "a") else {
                    return;
                };
                serve_one(read, write, false, 64);
            });
        }
    });
    let pool = Pool::new(Endpoint::Tcp(address), identity(), Some(fake::paired("a")));
    let refused = pool.call_raw_within(&Call::Ping, &[], 16);
    assert!(
        refused.is_err(),
        "an answer with a body of 64 bytes passed a limit of 16 bytes"
    );
    let (_, body) = pool
        .call_raw_within(&Call::Ping, &[], 64)
        .expect("an answer within the limit comes");
    assert_eq!(body.len(), 64);
    let (_, body) = pool
        .call_raw(&Call::Ping, &[])
        .expect("a call without a limit of its own comes");
    assert_eq!(body.len(), 64);
}

/// Writes the header of a frame that announces a body of `body_len` bytes, and no body.
fn announce(write: &mut impl Write, header: &impl Serialize, body_len: u64) {
    let json = serde_json::to_vec(header).unwrap();
    let _ = write.write_all(&(json.len() as u32).to_be_bytes());
    let _ = write.write_all(&json);
    let _ = write.write_all(&body_len.to_be_bytes());
    let _ = write.flush();
}

/// A server that greets before any pairing with a frame that announces a body of 1 GiB
/// does not make this Mac wait for it: the greeting is a frame of the handshake, with no
/// body (`docs/security.md`).
#[core::prelude::v1::test]
fn sec_a_greeting_that_announces_a_body_fails_at_once() {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap().to_string();
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(stream) = stream else { return };
            std::thread::spawn(move || {
                let _ = stream.set_read_timeout(Some(Duration::from_secs(10)));
                // Each connection proves the key; the checks of a stalled read go no
                // further.
                let Ok((mut read, mut write)) = fake::tls(stream, "a") else {
                    return;
                };
                if read_frame::<Hello>(&mut read).is_err() {
                    return;
                }
                announce(&mut write, &fake::greeting("a", "Mac A"), 1 << 30);
                std::thread::sleep(Duration::from_secs(10));
            });
        }
    });
    let (send, receive) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let opened = Link::open(
            &Endpoint::Tcp(address),
            &identity(),
            Some(&fake::paired("a")),
        )
        .map(|_| ());
        let _ = send.send(opened);
    });
    let opened = receive
        .recv_timeout(STALL * 3)
        .expect("the open fails at once, without a wait for the body");
    assert!(
        opened.is_err(),
        "a greeting with a body of 1 GiB opened a link"
    );
}
