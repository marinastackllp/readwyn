use super::fake::{hello_server, identity, listen, pool_to, serve, welcome};
use super::*;
use ryn_protocol::wire::Reply;

fn call_within(address: String, wait: Duration) -> Option<ApiResult<(Box<RawValue>, Vec<u8>)>> {
    let (send, receive) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let _ = send.send(pool_to(address).call_raw(&Call::Ping, &[]));
    });
    receive.recv_timeout(wait).ok()
}

#[test]
fn a_call_fails_soon_when_the_other_mac_stops_answering() {
    let (listener, address) = listen();
    let (keep, kept) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let (stream, _) = listener.accept().unwrap();
        let (mut read, write) = welcome(stream).unwrap();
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
    let (listener, address) = listen();
    let (keep, kept) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        for _ in 0..2 {
            let (stream, _) = listener.accept().unwrap();
            let _ = keep.send(welcome(stream));
        }
        drop(listener);
    });
    let pool = pool_to(address);
    let links = [pool.open().unwrap(), pool.open().unwrap()];
    pool.idle.lock().extend(links);
    let first = pool.call_raw(&Call::Ping, &[]).unwrap_err();
    assert_eq!(first.kind, ErrorKind::Network);
    let start = std::time::Instant::now();
    let second = pool.call_raw(&Call::Ping, &[]).unwrap_err();
    assert_eq!(second.kind, ErrorKind::Network);
    // Windows tries a refused connection again for about 2 s. macOS and Linux fail at once.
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

/// A server that gives the first call to `first`, and answers each later call.
fn answering_server(
    first: impl FnOnce(&mut fake::Side, &mut std::net::TcpStream) + Send + 'static,
) -> Pool {
    let (listener, address) = listen();
    std::thread::spawn(move || {
        let mut first = Some(first);
        for stream in listener.incoming() {
            let Ok(stream) = stream else { break };
            let mut raw = stream.try_clone().unwrap();
            let (mut read, mut write) = welcome(stream).unwrap();
            while read_frame::<Call>(&mut read).is_ok() {
                match first.take() {
                    Some(first) => first(&mut write, &mut raw),
                    None => {
                        let _ = write_frame(&mut write, &Reply::Ok(serde_json::Value::Null), &[]);
                    }
                }
            }
        }
    });
    pool_to(address)
}

#[test]
fn a_call_whose_answer_is_lost_is_not_sent_again() {
    let pool = answering_server(|_, raw| raw.shutdown(std::net::Shutdown::Both).unwrap());
    let link = pool.open().unwrap();
    pool.idle.lock().push(link);
    // The server answers a second call.
    let error = pool.call_raw(&Call::Ping, &[]).unwrap_err();
    assert_eq!(error.kind, ErrorKind::Network);
}

#[test]
fn an_answer_that_is_no_json_is_no_lost_connection() {
    let pool = answering_server(|write, _| {
        let json = b"{\"ok\":";
        let _ = write.write_all(&(json.len() as u32).to_be_bytes());
        let _ = write.write_all(json);
        let _ = write.write_all(&0u64.to_be_bytes());
        let _ = write.flush();
    });
    let error = pool.call::<Vec<u8>>(Call::Ping).unwrap_err();
    assert_eq!(error.kind, ErrorKind::Other, "{error:?}");
    assert_eq!(error.message, text!("client-bad-answer", name = "Mac A"));
    pool.call::<()>(Call::Ping)
        .expect("the next call goes on a new connection");
}

#[test]
fn a_damaged_tls_record_is_a_lost_connection() {
    let pool = answering_server(|_, raw| {
        let _ = raw.write_all(&[0x17, 3, 3, 0, 32]);
        let _ = raw.write_all(&[7; 32]);
    });
    let error = pool.call::<()>(Call::Ping).unwrap_err();
    assert_eq!(error.kind, ErrorKind::Network, "{error:?}");
}

#[test]
fn a_call_on_a_connection_that_the_server_closed_goes_on_a_new_one() {
    let (listener, address) = listen();
    std::thread::spawn(move || {
        let (stream, _) = listener.accept().unwrap();
        drop(welcome(stream));
        let (stream, _) = listener.accept().unwrap();
        let (mut read, mut write) = welcome(stream).unwrap();
        while read_frame::<Call>(&mut read).is_ok() {
            write_frame(&mut write, &Reply::Ok(serde_json::Value::Null), &[]).unwrap();
        }
    });
    let pool = pool_to(address);
    let link = pool.open().unwrap();
    let end = std::time::Instant::now() + Duration::from_secs(20);
    while !link.closed() {
        assert!(std::time::Instant::now() < end, "the close never showed");
        std::thread::yield_now();
    }
    pool.idle.lock().push(link);
    assert_eq!(pool.call_raw(&Call::Ping, &[]).unwrap().0.get(), "null");
}

#[test]
fn a_call_over_the_limit_of_connections_waits_until_one_is_free() {
    // The server lets one address have 32 handshakes that wait.
    const { assert!(MAX_CONNECTIONS < 32) };
    let pool = serve(|_, _| (Reply::Ok(serde_json::Value::Null), Vec::new()));
    let held: Vec<Slot> = (0..MAX_CONNECTIONS).map(|_| pool.slot()).collect();
    std::thread::scope(|s| {
        let call = crate::waits::spawn_until_it_waits(s, || pool.call_raw(&Call::Ping, &[]));
        assert_eq!(*pool.busy.lock(), MAX_CONNECTIONS, "a call went over it");
        drop(held);
        call.join().unwrap().unwrap();
    });
}

#[test]
fn a_second_call_goes_on_the_connection_of_the_first() {
    let (listener, address) = listen();
    std::thread::spawn(move || {
        let (stream, _) = listener.accept().unwrap();
        drop(listener);
        let (mut read, mut write) = welcome(stream).unwrap();
        while read_frame::<Call>(&mut read).is_ok() {
            write_frame(&mut write, &Reply::Ok(serde_json::Value::Null), &[]).unwrap();
        }
    });
    let pool = pool_to(address);
    for call in ["the first", "the second"] {
        let answer = pool.call_raw(&Call::Ping, &[]);
        assert_eq!(answer.expect(call).0.get(), "null");
    }
}

#[test]
fn a_slow_call_waits_while_the_other_mac_answers() {
    let (listener, address) = listen();
    std::thread::spawn(move || {
        let (stream, _) = listener.accept().unwrap();
        let (mut read, mut write) = welcome(stream).unwrap();
        let _ = read_frame::<Call>(&mut read).unwrap();
        let checks = [(); 2].map(|()| fake::tls(listener.accept().unwrap().0, "a"));
        write_frame(&mut write, &Reply::Ok(serde_json::Value::Null), &[]).unwrap();
        let _ = read_frame::<Call>(&mut read);
        drop(checks);
    });
    let result = call_within(address, STALL * 20).expect("the call ends");
    assert_eq!(result.unwrap().0.get(), "null");
}

fn paired_with_fake() -> PairedKey {
    PairedKey {
        server_id: "a".into(),
        mac: HybridKey::generate(),
        pinned: fake::pinned("Mac A"),
    }
}

fn not_the_pinned_server() -> Failure {
    Failure::Refused {
        status: MacStatus::Denied,
        message: not_the_paired_server("Mac A"),
        server_id: "a".into(),
        server_name: "Mac A".into(),
        headless: false,
        sent_nothing: true,
        refused_pin: Some("a".into()),
    }
}

#[test]
fn a_server_with_another_key_at_the_address_of_a_paired_server_gets_no_hello() {
    let other = HybridKey::generate();
    let signer = other.clone();
    let (address, came) = hello_server(other, move |e| ServerProof::new(&signer, e, "a"));
    let failure = Link::open(
        &Endpoint::Tcp(address),
        &identity(),
        Some(&paired_with_fake()),
    )
    .err()
    .expect("the connection must fail");
    assert_eq!(failure, not_the_pinned_server());
    assert!(
        !came.recv().unwrap(),
        "this Mac sent Hello to a server with another key"
    );
}

#[test]
fn a_server_whose_mldsa65_signature_is_wrong_gets_no_hello() {
    let stranger = HybridKey::generate();
    let (address, came) = hello_server(fake::key().clone(), move |e| {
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
    assert_eq!(failure, not_the_pinned_server());
    assert!(
        !came.recv().unwrap(),
        "this Mac sent Hello after a wrong ML-DSA-65 signature"
    );
}

#[test]
fn a_server_with_another_server_id_and_the_pinned_key_gets_no_hello() {
    let (address, came) = hello_server(fake::key().clone(), |e| {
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
    assert!(!came.recv().unwrap(), "this Mac sent Hello");
}

#[test]
fn a_pairing_refuses_a_server_id_whose_pinned_key_differs_before_hello() {
    let other = HybridKey::generate();
    let signer = other.clone();
    let (address, came) = hello_server(other, move |e| ServerProof::new(&signer, e, "a"));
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
    assert!(!came.recv().unwrap(), "this Mac sent Hello");
}

#[test]
fn only_a_call_that_did_not_run_goes_again_on_a_new_connection() {
    use std::sync::atomic::{AtomicUsize, Ordering};
    let marked = |mark| ApiError::new(ErrorKind::Network, "moving").marked(mark);
    for (mark, sent) in [
        (ryn_api::ErrorMark::NotRun, 2),
        (ryn_api::ErrorMark::LibrariesClosed, 1),
    ] {
        let calls = Arc::new(AtomicUsize::new(0));
        let (counted, refused) = (calls.clone(), marked(mark));
        let pool = serve(move |_, _| {
            counted.fetch_add(1, Ordering::SeqCst);
            (Reply::Err(refused.clone()), Vec::new())
        });
        let link = pool.open().unwrap();
        pool.idle.lock().push(link);
        let error = pool.call_raw(&Call::Ping, &[]).unwrap_err();
        assert_eq!(error.mark, Some(mark));
        assert_eq!(calls.load(Ordering::SeqCst), sent, "{mark:?}");
    }
}

#[test]
fn an_address_that_cannot_be_reached_says_what_to_check() {
    let nobody_listens = listen().1;
    for address in [
        nobody_listens.as_str(),
        "192.168.1.20:73133",
        "http://192.168.1.20:7313/",
    ] {
        let endpoint = Endpoint::tcp(address).unwrap();
        let address = endpoint.address();
        assert_eq!(
            Link::status(&endpoint, &identity(), &|_, _| Ok(())).unwrap_err(),
            Failure::Unreachable(format!(
                "Can’t reach {address}. Check that both devices are on the same network and that Readwyn server is on there."
            ))
        );
    }
}
