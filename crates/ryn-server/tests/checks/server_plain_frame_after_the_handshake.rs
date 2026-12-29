use std::io::{ErrorKind, Read};
use std::net::TcpStream;
use std::sync::Arc;
use std::time::Duration;

use ryn_api::{Level, ListenAddress};
use ryn_core::config::Paths;
use ryn_core::{Core, MemorySecrets, Services};
use ryn_protocol::keys::HybridKey;
use ryn_protocol::wire::{Admission, Call, Reply, read_frame, write_frame};
use ryn_server::client_side;
use ryn_server::{LibraryLock, Server, ServerConfig};
use ryn_store::StepClock;

#[test]
fn sec_plain_frame_injected_after_handshake_gets_no_pairing_code_in_clear() {
    let dir = tempfile::Builder::new()
        .prefix(&format!(
            "ryn-sec-s35-2-{}-injected-frame-",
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
    server.restart_tcp();
    let address = server.tcp_address().expect("the server listens");

    let code = server.new_pairing_code(Level::Admin).unwrap().code;
    let key = HybridKey::generate();
    let stream = TcpStream::connect(address).unwrap();
    stream
        .set_read_timeout(Some(Duration::from_secs(10)))
        .unwrap();
    let mac_id = "mac-b";
    let mut stream = client_side::open(stream).unwrap();
    let (_greeting, admission) = client_side::pair_with_code(
        &mut stream,
        &String::from(mac_id),
        &String::from("Mac B"),
        &key,
        &code,
    )
    .unwrap();
    assert_eq!(
        admission,
        Admission::Welcome {
            level: Level::Admin
        }
    );

    let open_code = server.new_pairing_code(Level::Guest).unwrap().code;
    let mut wire = stream.stream.sock.try_clone().unwrap();
    write_frame(
        &mut wire,
        &Call::NewPairingCode {
            level: Level::Admin,
        },
        &[],
    )
    .unwrap();

    let mut clear = Vec::new();
    let ended = wire.read_to_end(&mut clear);
    assert!(
        !matches!(&ended, Err(e) if matches!(e.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut)),
        "the connection stays open after a plain frame"
    );
    assert!(
        read_frame::<Reply>(&mut clear.as_slice()).is_err(),
        "the server answered a plain frame in clear"
    );

    let mut stream = client_side::open(TcpStream::connect(address).unwrap()).unwrap();
    let (_, admission) = client_side::pair_with_code(
        &mut stream,
        "mac-c",
        "Mac C",
        &HybridKey::generate(),
        &open_code,
    )
    .expect("the plain frame made no new code, which closes this one");
    assert_eq!(
        admission,
        Admission::Welcome {
            level: Level::Guest
        }
    );
}
