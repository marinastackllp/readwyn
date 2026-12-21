use std::io::{ErrorKind as IoErrorKind, Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::sync::Arc;
use std::time::Duration;

use ryn_api::{Level, ListenAddress};
use ryn_core::config::Paths;
use ryn_core::{Core, MemorySecrets, Services};
use ryn_protocol::keys::HybridKey;
use ryn_protocol::wire::{Admission, Call, Greeting};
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
    let mut streams = Vec::new();
    let mut first = open(address);
    hello(&mut first);
    let admission = client_side::pair_after_hello(&mut first, MAC_ID, &key, &code).unwrap();
    assert_eq!(
        admission,
        Admission::Welcome {
            level: Level::Guest
        }
    );
    streams.push(first);

    for _ in 0..3 {
        let mut stream = open(address);
        hello(&mut stream);
        let opening = client_side::prove(&stream, MAC_ID, &key);
        let admission = client_side::step(&mut stream, &opening).unwrap();
        assert_eq!(
            admission,
            Admission::Welcome {
                level: Level::Guest
            }
        );
        streams.push(stream);
    }

    // On each connection: a Ping whose frame announces a body of 4 GiB - 1, and the
    // first 64 KiB of that body. A hostile Mac would go on to stream all of it.
    let header = serde_json::to_vec(&Call::Ping).unwrap();
    let mut head = Vec::new();
    head.extend_from_slice(&(header.len() as u32).to_be_bytes());
    head.extend_from_slice(&header);
    head.extend_from_slice(&0xFFFF_FFFFu64.to_be_bytes());
    for stream in &mut streams {
        // A server that refuses at once can close the connection while this writes: a
        // write error is a refusal too.
        let _ = stream.write_all(&head);
        let _ = stream.write_all(&vec![0u8; 64 << 10]);
        let _ = stream.flush();
    }

    for (n, stream) in streams.iter_mut().enumerate() {
        let mut buf = [0u8; 256];
        match stream.read(&mut buf) {
            Ok(_) => {}
            Err(error)
                if matches!(
                    error.kind(),
                    IoErrorKind::ConnectionReset
                        | IoErrorKind::ConnectionAborted
                        | IoErrorKind::BrokenPipe
                        | IoErrorKind::UnexpectedEof
                ) => {}
            Err(error) => panic!(
                "connection {n} of a Guest Mac announced a body of 4 GiB for a Ping (a call \
                 without a body), and the server neither answered nor closed the connection \
                 within 10 s ({error}): it waits to buffer the whole body on every signed-in \
                 connection before it checks the call and its level"
            ),
        }
    }
}
