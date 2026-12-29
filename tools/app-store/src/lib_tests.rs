use super::*;
use aws_lc_rs::rand::SystemRandom;
use aws_lc_rs::signature::{
    ECDSA_P256_SHA256_FIXED, ECDSA_P256_SHA256_FIXED_SIGNING, EcdsaKeyPair, KeyPair,
    UnparsedPublicKey,
};
use base64::Engine;
use base64::engine::general_purpose::{STANDARD, URL_SAFE_NO_PAD};

fn key() -> (Vec<u8>, Vec<u8>) {
    let doc = EcdsaKeyPair::generate_pkcs8(&ECDSA_P256_SHA256_FIXED_SIGNING, &SystemRandom::new())
        .expect("a key");
    let der = doc.as_ref().to_vec();
    let pair = EcdsaKeyPair::from_pkcs8(&ECDSA_P256_SHA256_FIXED_SIGNING, &der).expect("a pair");
    let public = pair.public_key().as_ref().to_vec();
    (der, public)
}

fn json(part: &str) -> serde_json::Value {
    serde_json::from_slice(&URL_SAFE_NO_PAD.decode(part).expect("base64url")).expect("json")
}

#[test]
fn a_p8_file_gives_its_der_bytes() {
    let (der, _) = key();
    let body = STANDARD.encode(&der);
    let lines: Vec<&str> = body
        .as_bytes()
        .chunks(64)
        .map(|c| std::str::from_utf8(c).expect("ascii"))
        .collect();
    let pem = format!(
        "-----BEGIN PRIVATE KEY-----\n{}\n-----END PRIVATE KEY-----\n",
        lines.join("\n")
    );
    assert_eq!(pem_to_der(&pem).expect("der"), der);
    assert!(pem_to_der("no key here").is_err());
}

#[test]
fn the_token_has_the_header_and_the_claims_of_apple() {
    let (der, _) = key();
    let token = token("ABC123", "issuer-uuid", &der, 1_700_000_000).expect("a token");
    let parts: Vec<&str> = token.split('.').collect();
    assert_eq!(parts.len(), 3, "{token}");
    let header = json(parts[0]);
    assert_eq!(header["alg"], "ES256");
    assert_eq!(header["kid"], "ABC123");
    assert_eq!(header["typ"], "JWT");
    let claims = json(parts[1]);
    assert_eq!(claims["iss"], "issuer-uuid");
    assert_eq!(claims["aud"], "appstoreconnect-v1");
    assert_eq!(claims["iat"], 1_700_000_000u64);
    let exp = claims["exp"].as_u64().expect("exp");
    assert!(
        exp > 1_700_000_000 && exp <= 1_700_000_000 + 20 * 60,
        "{exp}"
    );
}

#[test]
fn the_signature_of_the_token_is_es256_over_its_first_two_parts() {
    let (der, public) = key();
    let token = token("ABC123", "issuer-uuid", &der, 1_700_000_000).expect("a token");
    let (signed, signature) = token.rsplit_once('.').expect("three parts");
    let signature = URL_SAFE_NO_PAD.decode(signature).expect("base64url");
    assert_eq!(
        signature.len(),
        64,
        "ES256 in a JWT is r and s, 32 bytes each"
    );
    UnparsedPublicKey::new(&ECDSA_P256_SHA256_FIXED, &public)
        .verify(signed.as_bytes(), &signature)
        .expect("a valid signature");
}

const BODY: &str = r#"{"data":[{"type":"betaTesters","id":"7"}]}"#;

fn words(args: &[&str]) -> Vec<String> {
    args.iter().map(|arg| (*arg).to_owned()).collect()
}

fn received(args: &[&str]) -> (String, String) {
    use std::io::{BufRead, BufReader, Write};
    let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("a stand-in of the API");
    let url = format!("http://{}/v1/x", listener.local_addr().expect("address"));
    let server = std::thread::spawn(move || {
        let (stream, _) = listener.accept().expect("a request");
        let mut reader = BufReader::new(stream);
        let mut head = String::new();
        while !head.ends_with("\r\n\r\n") {
            let read = reader.read_line(&mut head).expect("a line of the head");
            assert_ne!(read, 0, "the head has an end: {head}");
        }
        let head = head.to_lowercase();
        let length = head
            .lines()
            .find_map(|line| line.strip_prefix("content-length: "))
            .map_or(0, |n| n.parse().expect("a length"));
        let mut body = vec![0; length];
        reader.read_exact(&mut body).expect("the body");
        reader
            .get_mut()
            .write_all(b"HTTP/1.1 204 No Content\r\nConnection: close\r\n\r\n")
            .expect("the answer");
        (head, String::from_utf8(body).expect("UTF-8"))
    });
    let request = request(&words(args), &mut BODY.as_bytes()).expect("a request");
    let (status, _) = send(&url, &request, "the-token").expect("an answer");
    assert_eq!(status, 204);
    server.join().expect("the stand-in")
}

#[test]
fn a_request_sends_the_body_that_the_user_gives() {
    let dir = tempfile::tempdir().expect("dir");
    let file = dir.path().join("body.json");
    std::fs::write(&file, BODY).expect("body.json");
    let file = file.to_str().expect("UTF-8");
    for (method, source) in [
        ("delete", "-"),
        ("delete", file),
        ("patch", "-"),
        ("post", file),
    ] {
        let (head, body) = received(&[method, "/v1/x", source]);
        assert!(head.starts_with(&format!("{method} /v1/x ")), "{head}");
        assert!(head.contains("authorization: bearer the-token"), "{head}");
        assert_eq!(body, BODY, "{head}");
        assert!(head.contains("content-type: application/json"), "{head}");
    }
    let (head, body) = received(&["delete", "/v1/x"]);
    assert!(head.starts_with("delete /v1/x "), "{head}");
    assert_eq!(body, "");
    let gone = dir.path().join("gone.json");
    let gone = words(&["delete", "/v1/x", gone.to_str().expect("UTF-8")]);
    let error = request(&gone, &mut std::io::empty()).expect_err("no such file");
    assert!(error.contains("gone.json"), "{error}");
}

#[test]
fn an_argument_that_the_request_does_not_use_is_an_error() {
    for args in [
        &["get", "/v1/x", "body.json"][..],
        &["delete", "/v1/x", "-", "more"],
        &["put", "/v1/x"],
    ] {
        let error = request(&words(args), &mut BODY.as_bytes()).expect_err("an error");
        assert_eq!(error, USAGE, "{args:?}");
    }
}
