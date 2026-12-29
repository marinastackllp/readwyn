use super::fake::{listen, pool_to, welcome};
use super::*;

#[test]
fn sec_a_check_answered_with_another_key_ends_a_stalled_call() {
    let (listener, address) = listen();
    std::thread::spawn(move || {
        let (stream, _) = listener.accept().unwrap();
        let _silent = welcome(stream).unwrap();
        let other = HybridKey::generate();
        let mut kept = Vec::new();
        for stream in listener.incoming().flatten() {
            let config = tls::server_config(&other.ed25519_seed());
            kept.push(tls::accept_with_proof(config, &other, "a", stream));
        }
    });
    let (send, receive) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let _ = send.send(pool_to(address).call_raw(&Call::Ping, &[]));
    });
    let result = receive
        .recv_timeout(STALL + PROBE_TIMEOUT * 4)
        .expect("the call fails within its stall time, not never");
    assert_eq!(result.unwrap_err().kind, ErrorKind::Network);
}
