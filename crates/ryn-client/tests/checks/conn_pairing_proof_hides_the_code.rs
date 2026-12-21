// Protocol version 3 pairs with CPace (`docs/engine/server.md`, "Pairing"). The fake server
// below answers at the address that the user typed. It never knew the code. It runs
// CPace as the responder with one guessed code, takes the key confirmation of the Mac,
// and checks it. The key of its run does not depend on any code other than its guess,
// so the run tests that one code: a wrong guess learns nothing, and only a right guess
// (a chance of 1 in 10^6) confirms.

use std::net::TcpListener;
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use ryn_client::conn::{Endpoint, Identity, Link};
use ryn_protocol::cpace::Role;
use ryn_protocol::keys::HybridKey;
use ryn_protocol::wire::{
    Admission, Greeting, Hello, MacStatus, Opening, PROTOCOL, PairStep, read_frame, write_frame,
};
use ryn_server::pairing;

/// The code that the owner of the real server shows, and that the user types on the
/// wrong address. The fake server does not know it.
const CODE: &str = "271828";

/// One pairing of the Mac with the code [`CODE`] at a fake server that guesses `guess`.
/// Gives the code that the fake server confirmed, if any.
fn fake_run(guess: &'static str) -> Option<String> {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind 127.0.0.1");
    let address = listener.local_addr().expect("local address").to_string();
    let (found_tx, found_rx) = mpsc::channel::<Option<String>>();
    thread::spawn(move || {
        let found = (|| -> Option<String> {
            let (stream, _) = listener.accept().ok()?;
            let config = ryn_protocol::tls::server_config(&crate::fake::key().ed25519_seed());
            let mut stream = ryn_protocol::tls::accept(config, stream).ok()?;
            let exporter = ryn_protocol::tls::server_exporter(&stream.conn).ok()?;
            let proof =
                ryn_protocol::wire::ServerProof::new(crate::fake::key(), &exporter, "server-x");
            write_frame(&mut stream, &proof, &[]).ok()?;
            let (hello, _) = read_frame::<Hello>(&mut stream).ok()?;
            let greeting = Greeting {
                protocol: PROTOCOL,
                server_id: "server-x".into(),
                server_name: "Server X".into(),
                status: MacStatus::Unknown,
                local: false,
                version: String::new(),
                platform: String::new(),
                headless: false,
                build: String::new(),
            };
            write_frame(&mut stream, &greeting, &[]).ok()?;
            let Ok((Opening::PairWithCode { message }, _)) = read_frame::<Opening>(&mut stream)
            else {
                return None;
            };
            let ya = hex::decode(message).ok()?;
            let (state, yb) =
                pairing::start(guess, "server-x", &hello.mac_id, &exporter, Role::Responder);
            let cpace = Admission::Cpace {
                message: hex::encode(yb),
            };
            write_frame(&mut stream, &cpace, &[]).ok()?;
            let Ok((PairStep::Confirm { confirmation }, _)) = read_frame::<PairStep>(&mut stream)
            else {
                return None;
            };
            let refused = Admission::Refused {
                status: MacStatus::Unknown,
                message: "The code is not right.".into(),
            };
            let _ = write_frame(&mut stream, &refused, &[]);
            let key = pairing::finish(state, Role::Responder, &ya).ok()?;
            let tag = hex::decode(confirmation).ok()?;
            key.verify_confirmation(Role::Initiator, &tag)
                .then(|| guess.to_owned())
        })();
        let _ = found_tx.send(found);
    });

    // The Mac of the user pairs with the code at the wrong address.
    let (done_tx, done_rx) = mpsc::channel::<bool>();
    thread::spawn(move || {
        let identity = Identity {
            mac_id: "mac-v".into(),
            mac_name: "Mac V".into(),
        };
        let key = HybridKey::generate();
        let result =
            Link::pair_with_code(&Endpoint::Tcp(address), &identity, &key, CODE, &|_| None);
        let _ = done_tx.send(result.is_err());
    });

    let refused = done_rx
        .recv_timeout(Duration::from_secs(10))
        .expect("the pairing call returns");
    assert!(refused, "the fake server refused the pairing");
    found_rx
        .recv_timeout(Duration::from_secs(10))
        .expect("the fake server ends its check")
}

#[test]
fn sec_pairing_proof_does_not_reveal_the_code_offline() {
    assert_eq!(
        fake_run("000000"),
        None,
        "a server at the wrong address that guessed another code confirmed the code of the Mac"
    );
    // The one code that a run tests: only the guess itself.
    assert_eq!(fake_run(CODE).as_deref(), Some(CODE));
}
