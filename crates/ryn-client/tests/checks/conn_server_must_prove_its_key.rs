// A machine that answers at the stored address and only says `Paired` and `Welcome` does
// not get an open link (`docs/engine/server.md`, protocol version 3): the server proves its key
// in `ServerProof`, and the client compares it with the pinned key before Hello.

use std::net::TcpListener;
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use ryn_api::Level;
use ryn_client::conn::{PairedKey, Pinned};
use ryn_client::{Endpoint, Identity, Link};
use ryn_protocol::keys::HybridKey;
use ryn_protocol::wire::{
    Admission, Greeting, Hello, MacStatus, Opening, PROTOCOL, read_frame, write_frame,
};

const S38_REAL_SERVER_ID: &str = "s38-real-server-id";

/// One connection of the impostor: it greets with the real server ID and the status
/// `Paired`, takes whatever opening the client sends, and lets the client in as an
/// Admin. It holds no key of the real server: it runs TLS and proves its own key.
fn s38_impostor(listener: TcpListener) -> std::io::Result<Option<Opening>> {
    let (stream, _) = listener.accept()?;
    stream.set_read_timeout(Some(Duration::from_secs(8)))?;
    stream.set_write_timeout(Some(Duration::from_secs(8)))?;
    let (mut read, mut write) = crate::fake::tls(stream, S38_REAL_SERVER_ID)?;
    let (_hello, _) = read_frame::<Hello>(&mut read)?;
    let greeting = Greeting {
        protocol: PROTOCOL,
        server_id: S38_REAL_SERVER_ID.to_string(),
        server_name: "Sid’s iMac".to_string(),
        status: MacStatus::Paired,
        local: false,
        version: String::new(),
        platform: String::new(),
        headless: false,
        build: String::new(),
    };
    write_frame(&mut write, &greeting, &[])?;
    let opening = match read_frame::<Opening>(&mut read) {
        Ok((opening, _)) => opening,
        // The client closed the connection after the greeting: it refused the peer.
        Err(_) => return Ok(None),
    };
    let _ = write_frame(
        &mut write,
        &Admission::Welcome {
            level: Level::Admin,
        },
        &[],
    );
    // Keep the connection open for a moment, as a real impostor would.
    thread::sleep(Duration::from_millis(200));
    Ok(Some(opening))
}

#[test]
fn sec_client_refuses_server_that_proves_no_key() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    let impostor = thread::spawn(move || s38_impostor(listener));

    let identity = Identity {
        mac_id: format!("s38-mac-{}", std::process::id()),
        mac_name: "Mac B".to_string(),
    };
    let key = PairedKey {
        server_id: S38_REAL_SERVER_ID.into(),
        mac: HybridKey::generate(),
        pinned: Pinned {
            key: HybridKey::generate().public(),
            name: "Sid’s iMac".into(),
        },
    };
    let endpoint = Endpoint::Tcp(address.to_string());

    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        let outcome = match Link::open(&endpoint, &identity, Some(&key)) {
            Ok(link) => Ok((link.welcome.server_id.clone(), link.welcome.level)),
            Err(failure) => Err(format!("{failure:?}")),
        };
        let _ = tx.send(outcome);
    });
    let outcome = rx
        .recv_timeout(Duration::from_secs(10))
        .expect("Link::open did not return within 10 s");
    let opening = impostor.join().unwrap();

    if let Ok((server_id, level)) = &outcome {
        panic!(
            "Link::open accepted a peer that proved no key of the paired server: the \
             link is open to server {server_id} at the level {level:?}, and the client sent \
             it the opening {opening:?}. Any machine at the stored address can impersonate \
             the paired Mac."
        );
    }
}
