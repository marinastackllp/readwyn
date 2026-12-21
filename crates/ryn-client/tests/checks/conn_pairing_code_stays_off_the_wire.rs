use std::io::{Cursor, Read, Write};
use std::net::{Shutdown, TcpListener, TcpStream};
use std::sync::mpsc;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use ryn_api::{Level, ListenAddress};
use ryn_client::conn::{Endpoint, Identity, Link};
use ryn_core::config::Paths;
use ryn_core::{Core, MemorySecrets, Services};
use ryn_protocol::keys::HybridKey;
use ryn_protocol::wire::{Hello, ServerProof, read_frame};
use ryn_server::{LibraryLock, Server, ServerConfig};
use ryn_store::StepClock;

/// Copies the bytes of `from` to `to` and records them in `log`, as a device on the path
/// (a router, or a host that spoofs ARP) sees them.
fn pump(mut from: TcpStream, mut to: TcpStream, log: Arc<Mutex<Vec<u8>>>) {
    let mut buf = [0u8; 8192];
    loop {
        match from.read(&mut buf) {
            Ok(0) | Err(_) => break,
            Ok(n) => {
                log.lock().unwrap().extend_from_slice(&buf[..n]);
                if to.write_all(&buf[..n]).is_err() {
                    break;
                }
            }
        }
    }
    let _ = to.shutdown(Shutdown::Write);
}

fn holds(bytes: &[u8], needle: &[u8]) -> bool {
    bytes.windows(needle.len()).any(|w| w == needle)
}

/// What a passive observer learns from the recorded bytes: the frames, if they are
/// readable, or the code, if its six digits pass in clear. Protocol version 3 runs the
/// pairing inside TLS 1.3, and CPace sends no value that an offline search can test.
fn recover_code(up: &[u8], down: &[u8], code: &str) -> Option<String> {
    if read_frame::<Hello>(&mut Cursor::new(up)).is_ok()
        || read_frame::<ServerProof>(&mut Cursor::new(down)).is_ok()
    {
        return Some("the frames are readable".into());
    }
    if holds(up, code.as_bytes()) || holds(down, code.as_bytes()) {
        return Some(code.to_owned());
    }
    None
}

/// True if the ServerHello in `down` chose the group `X25519MLKEM768` (0x11EC): the
/// extension `key_share` (0x0033) with that group.
fn chose_x25519mlkem768(down: &[u8]) -> bool {
    down.windows(6)
        .any(|w| w[0] == 0x00 && w[1] == 0x33 && w[4] == 0x11 && w[5] == 0xEC)
}

#[test]
fn sec_pairing_code_cannot_be_recovered_from_the_bytes_on_the_wire() {
    let dir = std::env::temp_dir().join(format!(
        "ryn-sec-s33-1-{}-pairing-sniff",
        std::process::id()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    let paths = Paths::for_home(&dir.join("home"));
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
    let server_address = server.tcp_address().expect("the server listens");

    let code = server.new_pairing_code(Level::Admin).unwrap().code;

    // A device on the path between Mac B and Mac A: it passes every byte on unchanged and
    // records it.
    let up = Arc::new(Mutex::new(Vec::new()));
    let down = Arc::new(Mutex::new(Vec::new()));
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let path_address = listener.local_addr().unwrap();
    {
        let (up, down) = (up.clone(), down.clone());
        std::thread::spawn(move || {
            let Ok((client, _)) = listener.accept() else {
                return;
            };
            let Ok(real) = TcpStream::connect(server_address) else {
                return;
            };
            let (client2, real2) = (client.try_clone().unwrap(), real.try_clone().unwrap());
            std::thread::spawn(move || pump(client, real, up));
            std::thread::spawn(move || pump(real2, client2, down));
        });
    }

    let (tx, rx) = mpsc::channel();
    {
        let code = code.clone();
        std::thread::spawn(move || {
            let identity = Identity {
                mac_id: "mac-b".into(),
                mac_name: "Mac B".into(),
            };
            let key = HybridKey::generate();
            let endpoint = Endpoint::Tcp(path_address.to_string());
            let link = Link::pair_with_code(&endpoint, &identity, &key, &code, &|_| None);
            let _ = tx.send(link.is_ok());
            drop(link);
        });
    }
    let paired = rx
        .recv_timeout(Duration::from_secs(10))
        .expect("the pairing finished within 10 s");
    assert!(
        paired,
        "Mac B paired through a device that passes the bytes on"
    );

    let up = up.lock().unwrap().clone();
    let down = down.lock().unwrap().clone();
    // TLS 1.3 from the first byte, with the group X25519MLKEM768.
    assert_eq!(
        up.get(..2),
        Some(&[0x16, 0x03][..]),
        "the Mac did not start TLS"
    );
    assert!(
        chose_x25519mlkem768(&down),
        "the server did not choose X25519MLKEM768"
    );
    let recovered = recover_code(&up, &down, &code);
    assert_eq!(
        recovered, None,
        "a passive observer of the pairing recovered the code {code} offline from the bytes on the wire"
    );
    drop(server);
}
