use std::net::{SocketAddr, TcpListener, TcpStream};

use ryn_api::Level;
use ryn_api::calls::*;
use ryn_client::conn::{Endpoint, Link, PairedKey, Pinned};
use ryn_protocol::keys::HybridKey;
use ryn_protocol::tls;
use ryn_protocol::wire::{Admission, Greeting, Hello, Opening, read_frame, write_frame};
use ryn_server::client_side;

use crate::fake::identity;
use crate::two_computers::Computer;

#[derive(Debug, PartialEq)]
enum Relay {
    NoHello,
    NoOpening,
    LoggedIn(bool),
}

fn relay(listener: TcpListener, server: SocketAddr) -> std::io::Result<Relay> {
    let (victim, _) = listener.accept()?;
    let mut real = client_side::open(TcpStream::connect(server)?)?;
    let attacker = HybridKey::generate();
    let mut victim = tls::accept(tls::server_config(&attacker.ed25519_seed()), victim)?;
    write_frame(&mut victim, &real.proof, &[])?;
    let Ok((hello, _)) = read_frame::<Hello>(&mut victim) else {
        return Ok(Relay::NoHello);
    };
    write_frame(&mut real, &hello, &[])?;
    let (greeting, _) = read_frame::<Greeting>(&mut real)?;
    write_frame(&mut victim, &greeting, &[])?;
    let Ok((opening, _)) = read_frame::<Opening>(&mut victim) else {
        return Ok(Relay::NoOpening);
    };
    write_frame(&mut real, &opening, &[])?;
    let (admission, _) = read_frame::<Admission>(&mut real)?;
    Ok(Relay::LoggedIn(matches!(
        admission,
        Admission::Welcome { .. }
    )))
}

#[test]
fn sec_relay_host_cannot_log_in_as_the_paired_mac_with_its_signature() {
    let mac = Computer::new();
    let server = mac.server.tcp_address().unwrap();
    let code = mac.client.new_pairing_code(Level::Admin).unwrap().code;
    let (identity, key) = (identity(), HybridKey::generate());
    let mut stream = client_side::open(TcpStream::connect(server).unwrap()).unwrap();
    let (_, admission) =
        client_side::pair_with_code(&mut stream, &identity.mac_id, "Mac V", &key, &code).unwrap();
    assert!(matches!(admission, Admission::Welcome { .. }));
    let paired = PairedKey {
        server_id: mac.server.id().to_owned(),
        mac: key,
        pinned: Pinned {
            key: stream.proof.public_key.clone(),
            name: "Mac A".into(),
        },
    };
    let open = |address: SocketAddr| {
        let endpoint = Endpoint::Tcp(address.to_string());
        Link::open(&endpoint, &identity, Some(&paired)).is_ok()
    };
    assert!(open(server), "the pairing gives a login");

    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let on_the_way = listener.local_addr().unwrap();
    let relay = std::thread::spawn(move || relay(listener, server));
    assert!(!open(on_the_way));
    assert_eq!(relay.join().unwrap().unwrap(), Relay::NoHello);
}
