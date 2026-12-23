//! After the owner sets "Network" back to "This Mac only", a paired Mac that was
//! connected over the network loses its connection.
//!
//! The container of the test has only the loopback interface. The address `127.0.0.2`
//! stands for the address of a network of the Mac ("Wi-Fi · 192.168.1.20"): Linux answers
//! every address of `127.0.0.0/8` on the loopback interface, and "This Mac only" listens
//! on `127.0.0.1` alone.

#![cfg(target_os = "linux")]

use std::io::ErrorKind as IoErrorKind;
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::sync::Arc;
use std::time::Duration;

use ryn_api::calls::*;
use ryn_api::{BookQuery, Level, ListenAddress};
use ryn_core::config::Paths;
use ryn_core::{Core, MemorySecrets, Services};
use ryn_protocol::keys::HybridKey;
use ryn_protocol::tls::ClientChannel;
use ryn_protocol::wire::{Admission, Call, Reply, read_frame, write_frame};
use ryn_server::network_marks::Attached;
use ryn_server::{LibraryLock, Server, ServerConfig, client_side};
use ryn_store::StepClock;

/// A server that the owner shares on the network `127.0.0.2`, and its address there.
fn shared_on_the_network() -> (tempfile::TempDir, Arc<Server>, SocketAddr) {
    let dir = tempfile::tempdir().unwrap();
    let paths = Paths::for_home(&dir.path().join("home"));
    // The owner shares the libraries on a network of the Mac.
    ServerConfig {
        enabled: true,
        listen: ListenAddress::Network("127.0.0.2".into()),
        port: 0,
        ..ServerConfig::default()
    }
    .save(&paths.app_support)
    .unwrap();
    let clock = StepClock::at(1_800_000_000_000, 1);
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
    let network: SocketAddr = server
        .tcp_address()
        .expect("the server listens on the network address");
    assert_eq!(network.ip().to_string(), "127.0.0.2");
    (dir, server, network)
}

fn open(network: SocketAddr) -> ClientChannel<TcpStream> {
    let stream = TcpStream::connect(network).unwrap();
    stream
        .set_read_timeout(Some(Duration::from_secs(10)))
        .unwrap();
    client_side::open(stream).unwrap()
}

fn free_port(address: &str) -> u16 {
    let free = TcpListener::bind((address, 0)).unwrap();
    free.local_addr().unwrap().port()
}

/// Pairs a Mac, opens another connection of it, and signs in there only after `change`.
/// The connection must give no books.
fn assert_a_handshake_ends_with(server: &Arc<Server>, network: SocketAddr, change: impl FnOnce()) {
    let code = server.new_pairing_code(Level::Reading).unwrap().code;
    let key = HybridKey::generate();
    let mut paired = open(network);
    client_side::pair_with_code(&mut paired, "mac-wifi", "Wi-Fi Mac", &key, &code).unwrap();
    let mut late = open(network);

    change();

    let list = Call::ListBooks {
        library: server.core().libraries().unwrap()[0].id.clone(),
        query: BookQuery::default(),
    };
    let answer = client_side::sign_in(&mut late, "mac-wifi", "Wi-Fi Mac", &key)
        .and_then(|_| write_frame(&mut late, &list, &[]))
        .and_then(|()| read_frame::<Reply>(&mut late));
    server.stop();
    match answer {
        Ok((reply, _)) => panic!("the connection of the closed listener got {reply:?}"),
        Err(error) => assert_ne!(
            error.kind(),
            IoErrorKind::WouldBlock,
            "the server neither answered nor closed the connection within 10 s"
        ),
    }
}

#[test]
fn sec_this_mac_only_ends_a_connection_in_its_handshake() {
    let (_dir, server, network) = shared_on_the_network();
    assert_a_handshake_ends_with(&server, network, || {
        server
            .set_listen(ListenAddress::ThisMac, free_port("127.0.0.1"))
            .unwrap();
    });
}

#[test]
fn sec_a_pause_of_sharing_ends_a_connection_in_its_handshake() {
    let (_dir, server, network) = shared_on_the_network();
    server.set_attached_networks(|| vec![Attached::new("127.0.0.2", "home")]);
    server.check_networks();
    assert_a_handshake_ends_with(&server, network, || {
        server.set_attached_networks(|| vec![Attached::new("127.0.0.2", "café")]);
        server.check_networks();
        assert!(server.network_paused());
    });
}

#[test]
fn this_mac_only_ends_the_connections_from_the_network() {
    let (_dir, server, network) = shared_on_the_network();
    let library = server.core().libraries().unwrap()[0].id.clone();

    // A Mac on the network pairs at the Read level and reads the books.
    let code = server.new_pairing_code(Level::Reading).unwrap().code;
    let key = HybridKey::generate();
    let mut stream = open(network);
    let (_greeting, admission) =
        client_side::pair_with_code(&mut stream, "mac-wifi", "Wi-Fi Mac", &key, &code).unwrap();
    assert_eq!(
        admission,
        Admission::Welcome {
            level: Level::Reading
        }
    );
    let list = Call::ListBooks {
        library: library.clone(),
        query: BookQuery::default(),
    };
    write_frame(&mut stream, &list, &[]).unwrap();
    let (reply, _) = read_frame::<Reply>(&mut stream).unwrap();
    assert!(
        matches!(reply, Reply::Ok(_)),
        "the paired Mac reads the books over the network: {reply:?}"
    );

    // The owner leaves the shared network and sets "Network" to "This Mac only".
    server
        .set_listen(ListenAddress::ThisMac, free_port("127.0.0.1"))
        .unwrap();
    let here = server
        .tcp_address()
        .expect("the server listens on this Mac");
    assert_eq!(here.ip().to_string(), "127.0.0.1");
    // The network address is closed: no new connection reaches the server there.
    let refused = TcpStream::connect_timeout(&network, Duration::from_secs(2));
    assert!(
        refused.is_err(),
        "the server no longer listens on the network address"
    );

    // The connection that the network listener accepted must end, as the connections of
    // the catalogue of an older listener end.
    let still_answers = match write_frame(&mut stream, &list, &[]) {
        Err(_) => false,
        Ok(()) => match read_frame::<Reply>(&mut stream) {
            Ok((Reply::Ok(_), _)) => true,
            Ok((Reply::Err(_), _)) => false,
            Err(error) => {
                assert_ne!(
                    error.kind(),
                    IoErrorKind::WouldBlock,
                    "the server neither answered nor closed the connection within 10 s"
                );
                false
            }
        },
    };
    server.stop();
    assert!(
        !still_answers,
        "after \"Network\" became \"This Mac only\", the Mac that connected over the \
         network still reads the libraries over its open connection"
    );
}
