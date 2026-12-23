//! `127.0.0.2` stands for the network address: Linux answers every address of `127.0.0.0/8` on the
//! loopback interface.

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
use ryn_protocol::wire::{Admission, Call, Reply, read_frame, write_frame};
use ryn_server::{LibraryLock, Server, ServerConfig, client_side};
use ryn_store::StepClock;

#[test]
fn this_mac_only_ends_the_connections_from_the_network() {
    let dir = tempfile::tempdir().unwrap();
    let paths = Paths::for_home(&dir.path().join("home"));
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
    let library = server.core().libraries().unwrap()[0].id.clone();
    let network: SocketAddr = server
        .tcp_address()
        .expect("the server listens on the network address");
    assert_eq!(network.ip().to_string(), "127.0.0.2");

    let code = server.new_pairing_code(Level::Reading).unwrap().code;
    let key = HybridKey::generate();
    let stream = TcpStream::connect(network).unwrap();
    stream
        .set_read_timeout(Some(Duration::from_secs(10)))
        .unwrap();
    let mut stream = client_side::open(stream).unwrap();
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

    let port = {
        let free = TcpListener::bind("127.0.0.1:0").unwrap();
        free.local_addr().unwrap().port()
    };
    server.set_listen(ListenAddress::ThisMac, port).unwrap();
    let here = server
        .tcp_address()
        .expect("the server listens on this Mac");
    assert_eq!(here.ip().to_string(), "127.0.0.1");
    let refused = TcpStream::connect_timeout(&network, Duration::from_secs(2));
    assert!(
        refused.is_err(),
        "the server no longer listens on the network address"
    );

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
