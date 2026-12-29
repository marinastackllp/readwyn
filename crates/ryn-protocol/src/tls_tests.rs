use super::*;
use std::net::{TcpListener, TcpStream};

const SEED: [u8; 32] = [7; 32];

fn public_of(seed: &[u8; 32]) -> [u8; 32] {
    ed25519_dalek::SigningKey::from_bytes(seed)
        .verifying_key()
        .to_bytes()
}

#[test]
fn a_connection_uses_tls_1_3_with_x25519mlkem768_and_the_raw_key_of_the_server() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    let server = std::thread::spawn(move || {
        let (stream, _) = listener.accept().unwrap();
        let mut tls = accept(server_config(&SEED), stream).unwrap();
        let group = tls.conn.negotiated_key_exchange_group().unwrap().name();
        let version = tls.conn.protocol_version().unwrap();
        let exporter = server_exporter(&tls.conn).unwrap();
        let mut byte = [0u8; 1];
        tls.read_exact(&mut byte).unwrap();
        tls.write_all(&[byte[0] + 1]).unwrap();
        tls.flush().unwrap();
        (group, version, exporter)
    });
    let mut tls = connect(TcpStream::connect(address).unwrap()).unwrap();
    assert_eq!(
        tls.conn.negotiated_key_exchange_group().unwrap().name(),
        NamedGroup::X25519MLKEM768
    );
    assert_eq!(u16::from(GROUP), 0x11EC);
    assert_eq!(server_tls_key(&tls.conn), Some(public_of(&SEED)));
    let exporter = client_exporter(&tls.conn).unwrap();
    tls.write_all(&[41]).unwrap();
    tls.flush().unwrap();
    let mut byte = [0u8; 1];
    tls.read_exact(&mut byte).unwrap();
    assert_eq!(byte, [42]);
    assert_eq!(tls.conn.tls13_tickets_received(), 0);
    let (group, version, server_side) = server.join().unwrap();
    assert_eq!(group, NamedGroup::X25519MLKEM768);
    assert_eq!(version, rustls::ProtocolVersion::TLSv1_3);
    assert_eq!(server_side, exporter);
}

#[test]
fn a_client_that_offers_only_x25519_gets_no_connection() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    let server = std::thread::spawn(move || {
        let (stream, _) = listener.accept().unwrap();
        accept(server_config(&SEED), stream).is_err()
    });
    let classic = Arc::new(CryptoProvider {
        kx_groups: vec![aws_lc_rs::kx_group::X25519],
        ..(*provider()).clone()
    });
    let verifier = RawEd25519 {
        algorithms: classic.signature_verification_algorithms,
    };
    let config = ClientConfig::builder_with_provider(classic)
        .with_protocol_versions(&[&rustls::version::TLS13])
        .unwrap()
        .dangerous()
        .with_custom_certificate_verifier(Arc::new(verifier))
        .with_no_client_auth();
    let conn =
        ClientConnection::new(Arc::new(config), ServerName::try_from("readwyn").unwrap()).unwrap();
    let mut stream = rustls::StreamOwned::new(conn, TcpStream::connect(address).unwrap());
    let mut failed = false;
    while stream.conn.is_handshaking() {
        if stream.conn.complete_io(&mut stream.sock).is_err() {
            failed = true;
            break;
        }
    }
    assert!(failed, "a handshake without X25519MLKEM768 must fail");
    assert!(server.join().unwrap());
}

#[test]
fn the_process_has_no_default_provider() {
    let _ = client_config();
    let _ = server_config(&SEED);
    assert!(rustls::crypto::CryptoProvider::get_default().is_none());
}

#[test]
fn an_ed25519_key_survives_its_spki() {
    let public = public_of(&SEED);
    assert_eq!(ed25519_of_spki(&ed25519_spki(&public)), Some(public));
    assert_eq!(ed25519_of_spki(&[0; 44]), None);
}
