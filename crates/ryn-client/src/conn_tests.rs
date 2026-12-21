use super::*;
use ryn_protocol::wire::Reply;

fn identity() -> Identity {
    Identity {
        mac_id: "b".into(),
        mac_name: "Mac B".into(),
    }
}

/// Answers the handshake on `stream` as the server of this Mac would: TLS and the
/// proof of the fake key, then the greeting to a paired Mac. Gives the halves of the stream.
fn welcome(stream: std::net::TcpStream) -> (fake::Side, fake::Side) {
    let (mut read, mut write) = fake::tls(stream, "a").unwrap();
    let _ = read_frame::<Hello>(&mut read).unwrap();
    write_frame(&mut write, &greeting(), &[]).unwrap();
    let _ = read_frame::<Opening>(&mut read).unwrap();
    write_frame(
        &mut write,
        &Admission::Welcome {
            level: Level::Admin,
        },
        &[],
    )
    .unwrap();
    (read, write)
}

fn greeting() -> Greeting {
    fake::greeting("a", "Mac A")
}

/// Runs a call to `address` on a thread, and gives its result if it comes within
/// `wait`.
fn call_within(address: String, wait: Duration) -> Option<ApiResult<(Box<RawValue>, Vec<u8>)>> {
    let (send, receive) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let pool = Pool::new(Endpoint::Tcp(address), identity(), Some(fake::paired("a")));
        let _ = send.send(pool.call_raw(&Call::Ping, &[]));
    });
    receive.recv_timeout(wait).ok()
}

#[test]
fn a_call_fails_soon_when_the_other_mac_stops_answering() {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap().to_string();
    let (keep, kept) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let (stream, _) = listener.accept().unwrap();
        let (mut read, write) = welcome(stream);
        // The other Mac goes away: it takes no new connection, and the open one
        // gets no answer and no reset.
        drop(listener);
        let _ = read_frame::<Call>(&mut read);
        let _ = keep.send((read, write));
    });
    let result = call_within(address, STALL + PROBE_TIMEOUT * 4)
        .expect("the call fails within a few seconds, not never");
    assert_eq!(result.unwrap_err().kind, ErrorKind::Network);
    drop(kept);
}

#[test]
fn after_a_call_that_found_the_other_mac_gone_the_next_call_fails_at_once() {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap().to_string();
    let (keep, kept) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        // Two connections that the pool keeps idle.
        for _ in 0..2 {
            let (stream, _) = listener.accept().unwrap();
            let _ = keep.send(welcome(stream));
        }
        // Then the other Mac goes away without a reset.
        drop(listener);
    });
    let pool = Pool::new(Endpoint::Tcp(address), identity(), Some(fake::paired("a")));
    let links = [pool.open().unwrap(), pool.open().unwrap()];
    pool.idle.lock().extend(links);
    let first = pool.call_raw(&Call::Ping, &[]).unwrap_err();
    assert_eq!(first.kind, ErrorKind::Network);
    let start = std::time::Instant::now();
    let second = pool.call_raw(&Call::Ping, &[]).unwrap_err();
    assert_eq!(second.kind, ErrorKind::Network);
    // Windows tries a refused connection again for about 2 s before it fails; macOS and
    // Linux fail at once. The second call still waits on no dead connection.
    let refused = if cfg!(windows) {
        std::time::Duration::from_secs(3)
    } else {
        std::time::Duration::ZERO
    };
    assert!(
        start.elapsed() < STALL + refused,
        "the second call waited {:?} on another dead connection",
        start.elapsed()
    );
    drop(kept);
}

/// A server that answers the handshake on each connection, counts the calls, and
/// closes the connection after `answer` decides not to answer.
fn counting_server(
    answer: impl Fn(usize) -> bool + Send + 'static,
) -> (String, std::sync::Arc<std::sync::atomic::AtomicUsize>) {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap().to_string();
    let calls = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let counted = calls.clone();
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(stream) = stream else { break };
            let (mut read, mut write) = welcome(stream);
            while read_frame::<Call>(&mut read).is_ok() {
                let n = counted.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                if !answer(n) {
                    // The call is done here, and the connection ends before the
                    // answer goes out.
                    break;
                }
                let _ = write_frame(&mut write, &Reply::Ok(serde_json::Value::Null), &[]);
            }
        }
    });
    (address, calls)
}

#[test]
fn a_call_whose_answer_is_lost_is_not_sent_again() {
    let (address, calls) = counting_server(|_| false);
    let pool = Pool::new(Endpoint::Tcp(address), identity(), Some(fake::paired("a")));
    let link = pool.open().unwrap();
    pool.idle.lock().push(link);
    let error = pool.call_raw(&Call::Ping, &[]).unwrap_err();
    assert_eq!(error.kind, ErrorKind::Network);
    std::thread::sleep(Duration::from_millis(100));
    assert_eq!(calls.load(std::sync::atomic::Ordering::SeqCst), 1);
}

#[test]
fn a_call_on_a_connection_that_the_server_closed_goes_on_a_new_one() {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap().to_string();
    std::thread::spawn(move || {
        // The first connection ends while it is idle.
        let (stream, _) = listener.accept().unwrap();
        drop(welcome(stream));
        // The next one answers.
        let (stream, _) = listener.accept().unwrap();
        let (mut read, mut write) = welcome(stream);
        let _ = read_frame::<Call>(&mut read).unwrap();
        write_frame(&mut write, &Reply::Ok(serde_json::Value::Null), &[]).unwrap();
        std::thread::sleep(Duration::from_secs(1));
    });
    let pool = Pool::new(Endpoint::Tcp(address), identity(), Some(fake::paired("a")));
    let link = pool.open().unwrap();
    std::thread::sleep(Duration::from_millis(100));
    pool.idle.lock().push(link);
    assert_eq!(pool.call_raw(&Call::Ping, &[]).unwrap().0.get(), "null");
}

#[test]
fn a_pool_keeps_at_most_its_limit_of_connections_open() {
    use std::sync::atomic::{AtomicUsize, Ordering};
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap().to_string();
    let open = std::sync::Arc::new(AtomicUsize::new(0));
    let most = std::sync::Arc::new(AtomicUsize::new(0));
    let (o, m) = (open.clone(), most.clone());
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(stream) = stream else { break };
            let (o, m) = (o.clone(), m.clone());
            std::thread::spawn(move || {
                let now = o.fetch_add(1, Ordering::SeqCst) + 1;
                m.fetch_max(now, Ordering::SeqCst);
                let (mut read, mut write) = welcome(stream);
                while read_frame::<Call>(&mut read).is_ok() {
                    std::thread::sleep(Duration::from_millis(50));
                    let _ = write_frame(&mut write, &Reply::Ok(serde_json::Value::Null), &[]);
                }
                o.fetch_sub(1, Ordering::SeqCst);
            });
        }
    });
    let pool = Pool::new(Endpoint::Tcp(address), identity(), Some(fake::paired("a")));
    std::thread::scope(|s| {
        let calls: Vec<_> = (0..40)
            .map(|_| s.spawn(|| pool.call_raw(&Call::Ping, &[])))
            .collect();
        for call in calls {
            call.join().unwrap().unwrap();
        }
    });
    let most = most.load(Ordering::SeqCst);
    assert!(most <= MAX_CONNECTIONS, "{most} connections at once");
}

#[test]
fn a_slow_call_waits_while_the_other_mac_answers() {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap().to_string();
    std::thread::spawn(move || {
        let (stream, _) = listener.accept().unwrap();
        let (mut read, mut write) = welcome(stream);
        let slow = std::thread::spawn(move || {
            let _ = read_frame::<Call>(&mut read).unwrap();
            // A chapter render or an upload that takes several stalls.
            std::thread::sleep(STALL * 4);
            write_frame(&mut write, &Reply::Ok(serde_json::Value::Null), &[]).unwrap();
            (read, write)
        });
        // The checks of the client: each opens TLS, gets the proof, and goes.
        for stream in listener.incoming() {
            let Ok(stream) = stream else { break };
            let _ = fake::tls(stream, "a");
            if slow.is_finished() {
                break;
            }
        }
    });
    let result = call_within(address, STALL * 20).expect("the call ends");
    assert_eq!(result.unwrap().0.get(), "null");
}

/// A server that runs TLS with `key`, sends the proof that `proof` makes for the
/// exporter of the connection, and notes if a frame comes after it. Gives the
/// address and the flag.
fn recording_server(
    key: HybridKey,
    proof: impl Fn(&tls::Exporter) -> ServerProof + Send + 'static,
) -> (String, std::sync::Arc<std::sync::atomic::AtomicBool>) {
    use std::sync::atomic::{AtomicBool, Ordering};
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap().to_string();
    let came = std::sync::Arc::new(AtomicBool::new(false));
    let noted = came.clone();
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(stream) = stream else { return };
            let _ = stream.set_read_timeout(Some(Duration::from_secs(2)));
            let config = tls::server_config(&key.ed25519_seed());
            let Ok(mut stream) = tls::accept(config, stream) else {
                continue;
            };
            let exporter = tls::server_exporter(&stream.conn).unwrap();
            let _ = write_frame(&mut stream, &proof(&exporter), &[]);
            if read_frame::<Hello>(&mut stream).is_ok() {
                noted.store(true, Ordering::SeqCst);
            }
        }
    });
    (address, came)
}

fn paired_with_fake() -> PairedKey {
    PairedKey {
        server_id: "a".into(),
        mac: HybridKey::generate(),
        pinned: fake::pinned("Mac A"),
    }
}

#[test]
fn a_server_with_another_key_at_the_address_of_a_paired_server_gets_no_hello() {
    let other = HybridKey::generate();
    let signer = other.clone();
    let (address, came) = recording_server(other, move |e| ServerProof::new(&signer, e, "a"));
    let failure = Link::open(
        &Endpoint::Tcp(address),
        &identity(),
        Some(&paired_with_fake()),
    )
    .err()
    .expect("the connection must fail");
    assert_eq!(
        failure,
        Failure::Refused {
            status: MacStatus::Denied,
            message: not_the_paired_server("Mac A"),
            server_id: "a".into(),
            server_name: "Mac A".into(),
            sent_nothing: true,
            refused_pin: Some("a".into()),
        }
    );
    std::thread::sleep(Duration::from_millis(200));
    assert!(
        !came.load(std::sync::atomic::Ordering::SeqCst),
        "this Mac sent Hello to a server with another key"
    );
}

#[test]
fn a_server_whose_mldsa65_signature_is_wrong_gets_no_hello() {
    // The Ed25519 key and its signature are right; the ML-DSA-65 signature is of
    // another key.
    let stranger = HybridKey::generate();
    let (address, came) = recording_server(fake::key().clone(), move |e| {
        let mut proof = ServerProof::new(fake::key(), e, "a");
        proof.signature.mldsa65 = ServerProof::new(&stranger, e, "a").signature.mldsa65;
        proof
    });
    let failure = Link::open(
        &Endpoint::Tcp(address),
        &identity(),
        Some(&paired_with_fake()),
    )
    .err()
    .expect("the connection must fail");
    assert_eq!(
        failure,
        Failure::Refused {
            status: MacStatus::Denied,
            message: not_the_paired_server("Mac A"),
            server_id: "a".into(),
            server_name: "Mac A".into(),
            sent_nothing: true,
            refused_pin: Some("a".into()),
        }
    );
    std::thread::sleep(Duration::from_millis(200));
    assert!(
        !came.load(std::sync::atomic::Ordering::SeqCst),
        "this Mac sent Hello after a wrong ML-DSA-65 signature"
    );
}

#[test]
fn a_server_with_another_server_id_and_the_pinned_key_gets_no_hello() {
    let (address, came) = recording_server(fake::key().clone(), |e| {
        ServerProof::new(fake::key(), e, "b")
    });
    let failure = Link::open(
        &Endpoint::Tcp(address),
        &identity(),
        Some(&paired_with_fake()),
    )
    .err()
    .expect("the connection must fail");
    assert!(
        matches!(
            &failure,
            Failure::Refused {
                status: MacStatus::Denied,
                sent_nothing: true,
                refused_pin: Some(pin),
                ..
            } if pin == "a"
        ),
        "{failure:?}"
    );
    std::thread::sleep(Duration::from_millis(200));
    assert!(!came.load(std::sync::atomic::Ordering::SeqCst));
}

#[test]
fn a_pairing_refuses_a_server_id_whose_pinned_key_differs_before_hello() {
    let other = HybridKey::generate();
    let signer = other.clone();
    let (address, came) = recording_server(other, move |e| ServerProof::new(&signer, e, "a"));
    let pins = |id: &str| (id == "a").then(|| fake::pinned("Mac A"));
    let failure = Link::pair_with_code(
        &Endpoint::Tcp(address),
        &identity(),
        &HybridKey::generate(),
        "123456",
        &pins,
    )
    .err()
    .expect("the pairing must fail");
    assert!(
        matches!(
            &failure,
            Failure::Refused {
                status: MacStatus::Denied,
                sent_nothing: true,
                refused_pin: Some(pin),
                ..
            } if pin == "a"
        ),
        "{failure:?}"
    );
    std::thread::sleep(Duration::from_millis(200));
    assert!(!came.load(std::sync::atomic::Ordering::SeqCst));
}

#[test]
fn an_address_that_does_not_answer_says_what_to_check() {
    // A port that nothing listens on.
    let port = std::net::TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .port();
    let address = format!("127.0.0.1:{port}");
    let failure =
        Link::status(&Endpoint::Tcp(address.clone()), &identity(), &|_, _| Ok(())).unwrap_err();
    assert_eq!(
        failure,
        Failure::Unreachable(format!(
            "Can’t reach {address}. Check that both devices are on the same network and that Readwyn server is on there."
        ))
    );
}

/// A server that answers each call with `error` and counts the calls. Each connection has
/// its own thread: the pool opens the new connection while it keeps the old one.
fn refusing_server(error: ApiError) -> (String, std::sync::Arc<std::sync::atomic::AtomicUsize>) {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap().to_string();
    let calls = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let counted = calls.clone();
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(stream) = stream else { break };
            let counted = counted.clone();
            let error = error.clone();
            std::thread::spawn(move || {
                let (mut read, mut write) = welcome(stream);
                while read_frame::<Call>(&mut read).is_ok() {
                    counted.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                    let _ = write_frame(&mut write, &Reply::Err(error.clone()), &[]);
                }
            });
        }
    });
    (address, calls)
}

/// On a connection that the pool kept, a call that the server refused before it ran goes
/// again on a new connection. A call that ran until the server gave up the libraries goes
/// no second time: it may have done a part of its work (`docs/engine/server.md`, "The
/// drain").
#[test]
fn only_a_call_that_did_not_run_goes_again_on_a_new_connection() {
    let marked = |mark| ApiError::new(ErrorKind::Network, "moving").marked(mark);
    for (mark, sent) in [
        (ryn_api::ErrorMark::NotRun, 2),
        (ryn_api::ErrorMark::LibrariesClosed, 1),
    ] {
        let (address, calls) = refusing_server(marked(mark));
        let pool = Pool::new(Endpoint::Tcp(address), identity(), Some(fake::paired("a")));
        let link = pool.open().unwrap();
        pool.idle.lock().push(link);
        let error = pool.call_raw(&Call::Ping, &[]).unwrap_err();
        assert_eq!(error.mark, Some(mark));
        assert_eq!(
            calls.load(std::sync::atomic::Ordering::SeqCst),
            sent,
            "{mark:?}"
        );
    }
}
