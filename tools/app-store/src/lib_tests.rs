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
    assert_eq!(claims["aud"], AUDIENCE);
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
