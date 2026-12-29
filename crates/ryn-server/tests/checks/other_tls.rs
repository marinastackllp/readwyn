//! `ryn-protocol` gives `rustls` the feature `aws_lc_rs`, and the HTTP clients (`ureq`, `reqwest`)
//! give it `ring`. With both in one build, `rustls` chooses no provider for the process, and code
//! that asks for it without a fallback panics.

use std::io::Read;
use std::net::TcpListener;

use ryn_http::{HttpClient, Request, UreqClient};

#[test]
fn the_http_client_still_opens_tls_in_a_build_with_the_protocol() {
    // The protocol builds its configs first, as the app does.
    let _ = ryn_protocol::tls::client_config();
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let peer = std::thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        let mut first = [0u8; 1];
        let got = stream.read(&mut first).unwrap_or(0);
        (got, first[0])
    });
    let request = std::panic::catch_unwind(|| {
        UreqClient::default().send(&Request::get(format!("https://127.0.0.1:{port}/")))
    });
    let result = request.expect("the HTTP client must not panic over its TLS provider");
    assert!(result.is_err(), "the peer is no HTTPS server");
    assert_eq!(
        peer.join().unwrap(),
        (1, 0x16),
        "the client sent a ClientHello"
    );
    assert!(rustls::crypto::CryptoProvider::get_default().is_none());
}
