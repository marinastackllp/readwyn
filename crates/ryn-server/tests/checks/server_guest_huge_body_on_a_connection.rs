use std::io::{ErrorKind, Write};
use std::net::{SocketAddr, TcpStream};
use std::sync::Arc;
use std::time::Duration;

use ryn_api::{Level, ListenAddress};
use ryn_core::config::Paths;
use ryn_core::{Core, MemorySecrets, Services};
use ryn_protocol::keys::HybridKey;
use ryn_protocol::wire::{Admission, Call, Greeting, Reply, read_frame};
use ryn_server::client_side;
use ryn_server::{LibraryLock, Server, ServerConfig};
use ryn_store::StepClock;

const MAC_ID: &str = "mac-b-guest-s35";

type Channel = ryn_protocol::tls::ClientChannel<TcpStream>;

fn open(address: SocketAddr) -> Channel {
    let stream = TcpStream::connect(address).unwrap();
    stream
        .set_read_timeout(Some(Duration::from_secs(10)))
        .unwrap();
    stream
        .set_write_timeout(Some(Duration::from_secs(10)))
        .unwrap();
    client_side::open(stream).unwrap()
}

fn hello(stream: &mut Channel) -> Greeting {
    client_side::hello(stream, MAC_ID, "Mac B").unwrap()
}

#[test]
fn sec_guest_connections_refuse_a_huge_ping_body_before_it_arrives() {
    let dir = tempfile::Builder::new()
        .prefix(&format!(
            "ryn-sec-s35-1-{}-guest-connections-huge-body-",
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

    let code = server.new_pairing_code(Level::Guest).unwrap().code;
    let key = HybridKey::generate();
    let mut first = open(address);
    hello(&mut first);
    let admission = client_side::pair_after_hello(&mut first, MAC_ID, &key, &code).unwrap();
    assert_eq!(
        admission,
        Admission::Welcome {
            level: Level::Guest
        }
    );

    let mut second = open(address);
    hello(&mut second);
    let opening = client_side::prove(&second, MAC_ID, &key);
    let admission = client_side::step(&mut second, &opening).unwrap();
    assert_eq!(
        admission,
        Admission::Welcome {
            level: Level::Guest
        }
    );

    let header = serde_json::to_vec(&Call::Ping).unwrap();
    let mut head = Vec::new();
    head.extend_from_slice(&(header.len() as u32).to_be_bytes());
    head.extend_from_slice(&header);
    head.extend_from_slice(&0xFFFF_FFFFu64.to_be_bytes());
    for (name, stream) in [("paired", &mut first), ("signed-in", &mut second)] {
        let _ = stream.write_all(&head);
        let _ = stream.write_all(&vec![0u8; 64 << 10]);
        let _ = stream.flush();
        match read_frame::<Reply>(stream) {
            Ok((reply, _)) => assert!(matches!(reply, Reply::Err(_)), "{name}: {reply:?}"),
            Err(error) => assert!(
                !matches!(error.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut),
                "the server waits for a body of 4 GiB of a Ping on a {name} connection"
            ),
        }
    }
}
