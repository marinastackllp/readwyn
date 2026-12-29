use std::io::{Cursor, Read, Write};
use std::net::{Shutdown, TcpListener, TcpStream};
use std::sync::{Arc, Mutex};

use ryn_api::Level;
use ryn_api::calls::*;
use ryn_client::conn::{Endpoint, Link};
use ryn_protocol::keys::HybridKey;
use ryn_protocol::wire::{Hello, ServerProof, read_frame};

use crate::fake::identity;
use crate::two_computers::Computer;

type Log = Arc<Mutex<Vec<u8>>>;

fn pass(mut from: TcpStream, mut to: TcpStream, log: Log) {
    std::thread::spawn(move || {
        let mut bytes = [0; 8192];
        while let Ok(read @ 1..) = from.read(&mut bytes) {
            log.lock().unwrap().extend_from_slice(&bytes[..read]);
            if to.write_all(&bytes[..read]).is_err() {
                break;
            }
        }
        let _ = to.shutdown(Shutdown::Write);
    });
}

fn holds(bytes: &[u8], needle: &[u8]) -> bool {
    bytes.windows(needle.len()).any(|w| w == needle)
}

/// The extension `key_share` (0x0033) with the group 0x11EC.
fn chose_x25519mlkem768(down: &[u8]) -> bool {
    down.windows(6)
        .any(|w| w[0] == 0x00 && w[1] == 0x33 && w[4] == 0x11 && w[5] == 0xEC)
}

#[test]
fn sec_pairing_code_cannot_be_recovered_from_the_bytes_on_the_wire() {
    let mac = Computer::new();
    let server = mac.server.tcp_address().unwrap();
    let code = mac.client.new_pairing_code(Level::Admin).unwrap().code;

    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let endpoint = Endpoint::Tcp(listener.local_addr().unwrap().to_string());
    let (up, down) = (Log::default(), Log::default());
    let logs = (up.clone(), down.clone());
    std::thread::spawn(move || {
        let (near, _) = listener.accept().unwrap();
        let far = TcpStream::connect(server).unwrap();
        pass(near.try_clone().unwrap(), far.try_clone().unwrap(), logs.0);
        pass(far, near, logs.1);
    });
    let key = HybridKey::generate();
    let link = Link::pair_with_code(&endpoint, &identity(), &key, &code, &|_| None);
    assert!(link.is_ok(), "the pairing goes through the observer");

    let (up, down) = (up.lock().unwrap(), down.lock().unwrap());
    assert!(up.starts_with(&[0x16, 0x03]), "no start of TLS");
    assert!(chose_x25519mlkem768(&down), "not the group X25519MLKEM768");
    assert!(read_frame::<Hello>(&mut Cursor::new(&up[..])).is_err());
    assert!(read_frame::<ServerProof>(&mut Cursor::new(&down[..])).is_err());
    assert!(!holds(&up, code.as_bytes()) && !holds(&down, code.as_bytes()));
}
