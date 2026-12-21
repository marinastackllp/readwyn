//! A peer in the middle of a pairing (`docs/engine/server.md`, "Pair with a code" and "Ask to
//! pair"): a relay that takes the TCP connection of the Mac, runs TLS with the Mac under
//! its own key, and opens its own TLS channel to the real server. The two channels have
//! two exporters.
//!
//! - Pair with a code: a relay that passes the frames on unchanged pairs nothing, and a
//!   relay that runs CPace on each side tests one code per run. Only a right guess works.
//! - Ask to pair: the Mac and the server show the same pairing number without a relay,
//!   and different numbers with one.

use std::net::{SocketAddr, TcpListener, TcpStream};
use std::sync::Arc;
use std::time::Duration;

use ryn_api::{Level, ListenAddress};
use ryn_core::config::Paths;
use ryn_core::{Core, MemorySecrets, Services};
use ryn_protocol::cpace::Role;
use ryn_protocol::keys::HybridKey;
use ryn_protocol::tls::{self, ClientChannel, Half};
use ryn_protocol::wire::{
    Admission, Greeting, Hello, MacStatus, Opening, PROTOCOL, PairStep, read_frame, write_frame,
};
use ryn_server::{LibraryLock, Server, ServerConfig, client_side, pairing};
use ryn_store::StepClock;

fn server() -> (tempfile::TempDir, Arc<Server>, SocketAddr) {
    let dir = tempfile::tempdir().unwrap();
    let paths = Paths::for_home(&dir.path().join("home"));
    ServerConfig {
        enabled: true,
        listen: ListenAddress::ThisMac,
        port: 0,
        ..ServerConfig::default()
    }
    .save(&paths.app_support)
    .unwrap();
    let clock = StepClock::at(1_800_000_000_000, 1000);
    let core = Arc::new(
        Core::new(
            paths.clone(),
            Services {
                clock: clock.clone(),
                secrets: Arc::new(MemorySecrets::default()),
                http: Arc::new(ryn_http::FakeHttp::new()),
                metadata_sources: Vec::new(),
                sync_services: Vec::new(),
                dictionaries: ryn_dict::Dictionaries::default(),
                speaker: Arc::new(ryn_speech::Silent),
            },
        )
        .unwrap(),
    );
    let lock = LibraryLock::try_take(&paths.app_support).unwrap().unwrap();
    let server = Server::with_lock(core, clock, lock, "Mac A".into()).unwrap();
    server.restart_tcp();
    let address = server.tcp_address().expect("the server listens");
    (dir, server, address)
}

type MacSide = Half<rustls::ServerConnection, TcpStream>;

struct Relay {
    mac: (MacSide, MacSide),
    server: ClientChannel<TcpStream>,
}

/// A relay at a new address. `run` gets its two channels when the Mac connects. The relay
/// proves its own key for the server ID of the real server: the Mac has no pinned key of
/// that server yet. Gives the address of the relay.
fn relay<T: Send + 'static>(
    server: SocketAddr,
    run: impl FnOnce(Relay) -> T + Send + 'static,
) -> (String, std::thread::JoinHandle<Option<T>>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap().to_string();
    let handle = std::thread::spawn(move || {
        let (stream, _) = listener.accept().ok()?;
        stream
            .set_read_timeout(Some(Duration::from_secs(10)))
            .ok()?;
        let real = TcpStream::connect(server).ok()?;
        real.set_read_timeout(Some(Duration::from_secs(10))).ok()?;
        let real = client_side::open(real).ok()?;
        let key = HybridKey::generate();
        let config = tls::server_config(&key.ed25519_seed());
        let (mac, _) = tls::accept_with_proof(config, &key, &real.proof.server_id, stream).ok()?;
        Some(run(Relay { mac, server: real }))
    });
    (address, handle)
}

/// Passes frames on unchanged, in turn: one from the Mac to the server, one back.
fn pass_on(mut relay: Relay) {
    loop {
        let Ok((frame, _)) = read_frame::<serde_json::Value>(&mut relay.mac.0) else {
            return;
        };
        if write_frame(&mut relay.server, &frame, &[]).is_err() {
            return;
        }
        let Ok((frame, _)) = read_frame::<serde_json::Value>(&mut relay.server) else {
            return;
        };
        if write_frame(&mut relay.mac.1, &frame, &[]).is_err() {
            return;
        }
    }
}

fn mac_pairs(address: &str, code: &str) -> std::io::Result<Admission> {
    let stream = TcpStream::connect(address)?;
    stream.set_read_timeout(Some(Duration::from_secs(10)))?;
    let mut channel = client_side::open(stream)?;
    let key = HybridKey::generate();
    client_side::pair_with_code(&mut channel, "mac-b", "Mac B", &key, code).map(|(_, a)| a)
}

/// A relay that runs CPace with `guess` on each side: as the responder toward the Mac,
/// and as the initiator toward the server. Gives whether the key confirmation of the Mac
/// matched its guess, and the answer of the server to its own confirmation.
fn guess_both_sides(mut relay: Relay, guess: &str) -> (bool, Admission) {
    let mac_exporter = relay.mac.0.with(|s| tls::server_exporter(&s.conn).unwrap());
    let (hello, _) = read_frame::<Hello>(&mut relay.mac.0).unwrap();
    let server_id = relay.server.proof.server_id.clone();
    let greeting = Greeting {
        protocol: PROTOCOL,
        server_id: server_id.clone(),
        server_name: "Mac A".into(),
        status: MacStatus::Unknown,
        local: false,
        version: String::new(),
        platform: String::new(),
        headless: false,
        build: String::new(),
    };
    write_frame(&mut relay.mac.1, &greeting, &[]).unwrap();
    let (Opening::PairWithCode { message }, _) = read_frame::<Opening>(&mut relay.mac.0).unwrap()
    else {
        panic!("the Mac did not pair with a code")
    };
    let (state, yb) = pairing::start(
        guess,
        &server_id,
        &hello.mac_id,
        &mac_exporter,
        Role::Responder,
    );
    let cpace = Admission::Cpace {
        message: hex::encode(yb),
    };
    write_frame(&mut relay.mac.1, &cpace, &[]).unwrap();
    let (PairStep::Confirm { confirmation }, _) = read_frame::<PairStep>(&mut relay.mac.0).unwrap()
    else {
        panic!("the Mac sent no confirmation")
    };
    let shared = pairing::finish(state, Role::Responder, &hex::decode(message).unwrap()).unwrap();
    let matched = shared.verify_confirmation(Role::Initiator, &hex::decode(confirmation).unwrap());
    let refused = Admission::Refused {
        status: MacStatus::Unknown,
        message: "The code is not right.".into(),
    };
    let _ = write_frame(&mut relay.mac.1, &refused, &[]);
    // The side of the server, with the key of the relay.
    let key = HybridKey::generate();
    client_side::hello(&mut relay.server, &hello.mac_id, "Mac B").unwrap();
    let answer = client_side::pair_after_hello(&mut relay.server, &hello.mac_id, &key, guess)
        .unwrap_or(Admission::Waiting);
    (matched, answer)
}

#[test]
fn a_relay_in_the_middle_of_a_pairing_with_a_code_tests_one_code_per_run() {
    let (_dir, server, address) = server();
    let code = server.new_pairing_code(Level::Admin).unwrap().code;
    let wrong = if code == "000000" { "000001" } else { "000000" };

    // A relay that passes the frames on: the two runs of CPace have two session
    // identifiers (the two exporters), so the confirmation of the Mac is wrong at the
    // server, although the Mac typed the right code.
    let (at, relayed) = relay(address, pass_on);
    let admission = mac_pairs(&at, &code).unwrap();
    assert!(
        matches!(&admission, Admission::Refused { message, .. } if message.starts_with("The code is not right")),
        "{admission:?}"
    );
    relayed.join().unwrap();
    assert!(server.connected_macs().macs.is_empty());

    // A relay that runs CPace with a wrong guess on each side learns that the guess is
    // wrong from the Mac, and gets a refusal from the server: one code for each run.
    let (at, run) = relay(address, move |r| guess_both_sides(r, wrong));
    let _ = mac_pairs(&at, &code);
    let (matched, answer) = run.join().unwrap().unwrap();
    assert!(
        !matched,
        "the confirmation of the Mac matched a wrong guess"
    );
    assert!(matches!(answer, Admission::Refused { .. }), "{answer:?}");
    assert!(server.connected_macs().macs.is_empty());

    let right = code.clone();
    let (at, run) = relay(address, move |r| guess_both_sides(r, &right));
    let _ = mac_pairs(&at, &code);
    let (matched, answer) = run.join().unwrap().unwrap();
    assert!(matched);
    assert_eq!(
        answer,
        Admission::Welcome {
            level: Level::Admin
        }
    );
}

fn mac_asks(address: &str, key: &HybridKey) -> std::io::Result<(Admission, Option<String>)> {
    let stream = TcpStream::connect(address)?;
    stream.set_read_timeout(Some(Duration::from_secs(10)))?;
    let mut channel = client_side::open(stream)?;
    client_side::ask_to_pair(&mut channel, "mac-b", "Mac B", key).map(|(_, a, n)| (a, n))
}

/// A relay that answers the Mac with its own commitment and value, and asks the server
/// with the public key and the value of the Mac.
fn own_values(mut relay: Relay) {
    let exporter = relay.mac.0.with(|s| tls::server_exporter(&s.conn).unwrap());
    let (hello, _) = read_frame::<Hello>(&mut relay.mac.0).unwrap();
    let greeting = Greeting {
        protocol: PROTOCOL,
        server_id: relay.server.proof.server_id.clone(),
        server_name: "Mac A".into(),
        status: MacStatus::Unknown,
        local: false,
        version: String::new(),
        platform: String::new(),
        headless: false,
        build: String::new(),
    };
    write_frame(&mut relay.mac.1, &greeting, &[]).unwrap();
    let (opening, _) = read_frame::<Opening>(&mut relay.mac.0).unwrap();
    let mine = [7u8; pairing::VALUE_LEN];
    let commitment = Admission::Commitment {
        commitment: hex::encode(pairing::commitment(&exporter, &mine)),
    };
    write_frame(&mut relay.mac.1, &commitment, &[]).unwrap();
    let (value, _) = read_frame::<PairStep>(&mut relay.mac.0).unwrap();
    client_side::hello(&mut relay.server, &hello.mac_id, &hello.mac_name).unwrap();
    let Admission::Commitment { .. } = client_side::step(&mut relay.server, &opening).unwrap()
    else {
        panic!("the server did not commit")
    };
    let Admission::Reveal { .. } = client_side::step(&mut relay.server, &value).unwrap() else {
        panic!("the server did not reveal")
    };
    let _ = read_frame::<Admission>(&mut relay.server);
    let reveal = Admission::Reveal {
        value: hex::encode(mine),
    };
    write_frame(&mut relay.mac.1, &reveal, &[]).unwrap();
    write_frame(&mut relay.mac.1, &Admission::Waiting, &[]).unwrap();
}

#[test]
fn the_pairing_number_matches_on_both_sides_and_differs_with_a_peer_in_the_middle() {
    let (_dir, server, address) = server();
    let key = HybridKey::generate();

    let (admission, number) = mac_asks(&address.to_string(), &key).unwrap();
    assert_eq!(admission, Admission::Waiting);
    let requests = server.connected_macs().requests;
    assert_eq!(requests.len(), 1);
    assert_eq!(number.as_deref(), Some(requests[0].number.as_str()));
    assert_eq!(requests[0].number.len(), 6);
    let at = requests[0].at;
    server
        .answer_request_shown("mac-b", at, false, Level::Reading)
        .unwrap();

    // A relay that passes the frames on: the commitment of the server is for the other
    // channel, and the Mac refuses it.
    let (at, relayed) = relay(address, pass_on);
    assert!(
        mac_asks(&at, &key).is_err(),
        "the Mac kept a commitment of another TLS channel"
    );
    relayed.join().unwrap();

    // A relay with its own values: both sides wait, with different numbers.
    let (at, relayed) = relay(address, own_values);
    let (admission, number) = mac_asks(&at, &key).unwrap();
    relayed.join().unwrap();
    assert_eq!(admission, Admission::Waiting);
    let requests = server.connected_macs().requests;
    assert_eq!(requests.len(), 1);
    let number = number.unwrap();
    assert_ne!(
        number, requests[0].number,
        "a peer in the middle made the numbers of its two channels match"
    );
}
