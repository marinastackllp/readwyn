use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::sync::Arc;
use std::time::Duration;

use ryn_api::{Level, ListenAddress};
use ryn_core::config::Paths;
use ryn_core::{Core, MemorySecrets, Services};
use ryn_protocol::keys::HybridKey;
use ryn_protocol::local::UnixStream;
use ryn_protocol::wire::Admission;
use ryn_server::{LibraryLock, Peer, Server, ServerConfig, client_side};
use ryn_store::StepClock;

fn pair_from(server: &Arc<Server>, address: [u8; 4], mac_id: &str, code: &str) -> Admission {
    let (client, server_end) = UnixStream::pair().unwrap();
    client
        .set_read_timeout(Some(Duration::from_secs(10)))
        .unwrap();
    let peer = Peer::Network(SocketAddr::new(
        IpAddr::V4(Ipv4Addr::new(
            address[0], address[1], address[2], address[3],
        )),
        50_000,
    ));
    let serving = {
        let server = server.clone();
        std::thread::spawn(move || {
            let write = server_end.try_clone().unwrap();
            server.serve(server_end, write, peer);
        })
    };
    let mut client = client_side::open(client).unwrap();
    let key = HybridKey::generate();
    let (_, admission) =
        client_side::pair_with_code(&mut client, mac_id, &format!("Mac {mac_id}"), &key, code)
            .unwrap();
    drop(client);
    serving.join().unwrap();
    admission
}

#[test]
fn sec_wrong_codes_from_one_address_do_not_close_the_code_for_another_address() {
    let dir = tempfile::Builder::new()
        .prefix(&format!(
            "ryn-sec-s33-2-{}-wrong-codes-per-address-",
            std::process::id()
        ))
        .tempdir_in(std::env::temp_dir())
        .unwrap();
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

    let code = server.new_pairing_code(Level::Reading).unwrap().code;
    let wrong = if code == "000000" { "000001" } else { "000000" };

    // An unpaired device on the network sends 5 wrong proofs, each with a new Mac ID: a
    // run of CPace each.
    for i in 0..ryn_server::macs::MAX_WRONG_CODES_PER_ADDRESS {
        let admission = pair_from(&server, [192, 168, 1, 66], &format!("attacker-{i}"), wrong);
        assert!(
            matches!(admission, Admission::Refused { .. }),
            "a wrong proof must not pair: {admission:?}"
        );
    }

    // The new Mac of the owner, at another address, types the right code.
    let admission = pair_from(&server, [192, 168, 1, 31], "new-mac", &code);
    assert_eq!(
        admission,
        Admission::Welcome {
            level: Level::Reading
        },
        "wrong proofs from 192.168.1.66 closed the pairing code for the new Mac at \
         192.168.1.31"
    );
}

#[test]
fn sec_an_address_after_five_wrong_codes_cannot_pair_until_a_new_code() {
    let dir = tempfile::tempdir().unwrap();
    let paths = Paths::for_home(&dir.path().join("home"));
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
    server.save_enabled(true).unwrap();
    let code = server.new_pairing_code(Level::Reading).unwrap().code;
    let wrong = if code == "000000" { "000001" } else { "000000" };
    for i in 0..ryn_server::macs::MAX_WRONG_CODES_PER_ADDRESS {
        let admission = pair_from(&server, [192, 168, 1, 66], &format!("attacker-{i}"), wrong);
        assert!(
            matches!(admission, Admission::Refused { .. }),
            "{admission:?}"
        );
    }
    let admission = pair_from(&server, [192, 168, 1, 66], "attacker-x", &code);
    let Admission::Refused { message, .. } = admission else {
        panic!("a blocked address paired: {admission:?}")
    };
    assert!(message.starts_with("Too many wrong codes"), "{message}");
    assert!(server.connected_macs().macs.is_empty());
    let code = server.new_pairing_code(Level::Reading).unwrap().code;
    assert_eq!(
        pair_from(&server, [192, 168, 1, 66], "mac-c", &code),
        Admission::Welcome {
            level: Level::Reading
        }
    );
}

#[test]
fn sec_fifty_wrong_codes_close_the_code_and_settings_says_so() {
    let dir = tempfile::tempdir().unwrap();
    let paths = Paths::for_home(&dir.path().join("home"));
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
    server.save_enabled(true).unwrap();
    let code = server.new_pairing_code(Level::Reading).unwrap().code;
    let wrong = if code == "000000" { "000001" } else { "000000" };
    // 4 wrong codes from each of 13 addresses: 52, over the limit of 50 in all.
    for n in 0..ryn_server::macs::MAX_WRONG_CODES {
        let address = [10, 0, 0, (n / 4) as u8];
        let admission = pair_from(&server, address, &format!("attacker-{n}"), wrong);
        assert!(
            matches!(admission, Admission::Refused { .. }),
            "{admission:?}"
        );
    }
    let macs = server.connected_macs();
    assert!(macs.codes_closed);
    assert_eq!(
        macs.code_message(),
        Some("Too many wrong codes. Make a new code.")
    );
    assert!(matches!(
        pair_from(&server, [192, 168, 1, 31], "new-mac", &code),
        Admission::Refused { .. }
    ));
    let code = server.new_pairing_code(Level::Reading).unwrap().code;
    assert!(!server.connected_macs().codes_closed);
    assert_eq!(
        pair_from(&server, [192, 168, 1, 31], "new-mac", &code),
        Admission::Welcome {
            level: Level::Reading
        }
    );
}

/// One run of CPace from `address` that stops after the server's answer to the opening:
/// the client channel, the thread of the server, and that answer.
fn open_run(
    server: &Arc<Server>,
    address: [u8; 4],
    mac_id: &str,
    code: &str,
) -> (
    ryn_protocol::tls::ClientChannel<UnixStream>,
    std::thread::JoinHandle<()>,
    Admission,
) {
    let (client, server_end) = UnixStream::pair().unwrap();
    client
        .set_read_timeout(Some(Duration::from_secs(10)))
        .unwrap();
    let peer = Peer::Network(SocketAddr::new(IpAddr::V4(Ipv4Addr::from(address)), 50_000));
    let serving = {
        let server = server.clone();
        std::thread::spawn(move || {
            let write = server_end.try_clone().unwrap();
            server.serve(server_end, write, peer);
        })
    };
    let mut channel = client_side::open(client).unwrap();
    client_side::hello(&mut channel, mac_id, "Mac").unwrap();
    let exporter = channel.exporter;
    let server_id = channel.proof.server_id.clone();
    let (_, ya) = ryn_server::pairing::start(
        code,
        &server_id,
        mac_id,
        &exporter,
        ryn_protocol::cpace::Role::Initiator,
    );
    let opening = ryn_protocol::wire::Opening::PairWithCode {
        message: hex::encode(ya),
    };
    let admission = client_side::step(&mut channel, &opening).unwrap();
    (channel, serving, admission)
}

#[test]
fn sec_runs_at_once_from_one_address_send_at_most_five_wrong_codes() {
    let dir = tempfile::tempdir().unwrap();
    let paths = Paths::for_home(&dir.path().join("home"));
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
    server.save_enabled(true).unwrap();
    let code = server.new_pairing_code(Level::Reading).unwrap().code;
    let wrong = if code == "000000" { "000001" } else { "000000" };
    let address = [192, 168, 1, 66];
    let limit = ryn_server::macs::MAX_WRONG_CODES_PER_ADDRESS as usize;

    // One address opens twice as many runs at once as it may send wrong codes.
    let runs: Vec<_> = (0..2 * limit)
        .map(|i| open_run(&server, address, &format!("attacker-{i}"), wrong))
        .collect();
    let started = runs
        .iter()
        .filter(|(_, _, admission)| matches!(admission, Admission::Cpace { .. }))
        .count();
    assert_eq!(
        started, limit,
        "{started} runs of one address reached the Cpace step at once"
    );
    for (_, _, admission) in &runs {
        if let Admission::Refused { message, .. } = admission {
            assert!(message.starts_with("Too many wrong codes"), "{message}");
        }
    }
    // The runs that started send wrong confirmations.
    let mut threads = Vec::new();
    for (mut channel, serving, admission) in runs {
        if matches!(admission, Admission::Cpace { .. }) {
            let confirm = ryn_protocol::wire::PairStep::Confirm {
                confirmation: hex::encode([0u8; 32]),
            };
            let answer = client_side::step(&mut channel, &confirm).unwrap();
            assert!(matches!(answer, Admission::Refused { .. }), "{answer:?}");
        }
        drop(channel);
        threads.push(serving);
    }
    for serving in threads {
        serving.join().unwrap();
    }
    // The address is blocked; the code still pairs the Mac of the owner elsewhere.
    let (channel, serving, admission) = open_run(&server, address, "attacker-x", &code);
    let Admission::Refused { message, .. } = admission else {
        panic!("a blocked address started a run: {admission:?}")
    };
    assert!(message.starts_with("Too many wrong codes"), "{message}");
    drop(channel);
    serving.join().unwrap();
    assert_eq!(
        pair_from(&server, [192, 168, 1, 31], "new-mac", &code),
        Admission::Welcome {
            level: Level::Reading
        }
    );
}

#[test]
fn sec_a_run_that_ends_without_a_confirmation_gives_its_place_back() {
    let dir = tempfile::tempdir().unwrap();
    let paths = Paths::for_home(&dir.path().join("home"));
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
    server.save_enabled(true).unwrap();
    let code = server.new_pairing_code(Level::Reading).unwrap().code;
    let address = [192, 168, 1, 31];
    // More runs than the limit, one after the other, each dropped after the Cpace step:
    // none is a wrong code.
    for i in 0..2 * ryn_server::macs::MAX_WRONG_CODES_PER_ADDRESS {
        let (channel, serving, admission) = open_run(&server, address, &format!("m{i}"), &code);
        assert!(
            matches!(admission, Admission::Cpace { .. }),
            "{admission:?}"
        );
        drop(channel);
        serving.join().unwrap();
    }
    assert_eq!(
        pair_from(&server, address, "new-mac", &code),
        Admission::Welcome {
            level: Level::Reading
        }
    );
}
