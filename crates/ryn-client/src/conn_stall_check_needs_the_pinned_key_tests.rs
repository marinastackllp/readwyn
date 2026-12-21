// The check of a stalled connection to a paired server asks the server to prove the
// pinned key again: another device at the address that proves another key does not hold
// the call open (`docs/security.md`).

use super::*;

fn identity() -> Identity {
    Identity {
        mac_id: "b".into(),
        mac_name: "Mac B".into(),
    }
}

#[test]
fn sec_a_check_answered_with_another_key_ends_a_stalled_call() {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap().to_string();
    std::thread::spawn(move || {
        let other = HybridKey::generate();
        let mut first = true;
        let mut kept = Vec::new();
        for stream in listener.incoming() {
            let Ok(stream) = stream else { return };
            if first {
                first = false;
                // The paired server: it lets the Mac in, takes the call, and never answers.
                let Ok((mut read, mut write)) = fake::tls(stream, "a") else {
                    return;
                };
                let _ = read_frame::<Hello>(&mut read);
                let _ = write_frame(&mut write, &fake::greeting("a", "Mac A"), &[]);
                let _ = read_frame::<Opening>(&mut read);
                let welcome = Admission::Welcome {
                    level: Level::Admin,
                };
                let _ = write_frame(&mut write, &welcome, &[]);
                let _ = read_frame::<Call>(&mut read);
                kept.push((read, write));
                continue;
            }
            // Each check: TLS and a correct proof of another key for the same server ID.
            let config = tls::server_config(&other.ed25519_seed());
            if let Ok(halves) = tls::accept_with_proof(config, &other, "a", stream) {
                kept.push(halves.0);
            }
        }
    });
    let (send, receive) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let pool = Pool::new(Endpoint::Tcp(address), identity(), Some(fake::paired("a")));
        let _ = send.send(pool.call_raw(&Call::Ping, &[]));
    });
    let result = receive
        .recv_timeout(STALL + PROBE_TIMEOUT * 4)
        .expect("the call fails within its stall time, not never");
    assert_eq!(result.unwrap_err().kind, ErrorKind::Network);
}
