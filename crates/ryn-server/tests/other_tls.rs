//! The other users of `rustls` in the workspace keep their own provider.
//!
//! `ryn-protocol` and `ryn-server` give `rustls` the feature `aws_lc_rs`; the HTTP
//! clients (`ureq` of `ryn-http`, and `reqwest` of GPUI) give it `ring`. With both
//! features in one build, `rustls` cannot choose a provider for the process by itself,
//! and code that asks for the process provider without a fallback panics. `ureq` and
//! `reqwest` fall back to `ring`, so they must still connect while the protocol of
//! `ryn-protocol` uses `aws-lc-rs` (`docs/engine/server.md`, "Known traps of the AWS-LC build").
//! This test builds the TLS config of `ryn-http` in the same build as `ryn-server`.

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
        // The first byte of a ClientHello: a TLS handshake record.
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
