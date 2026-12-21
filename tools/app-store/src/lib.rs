//! Calls the App Store Connect API with the team key of the owner (`src/main.rs`).
//!
//! This library makes the token of the API: a JSON Web Token, signed with ES256 by the team
//! key (a `.p8` file, PKCS#8 in PEM), at most 20 minutes long.

use aws_lc_rs::rand::SystemRandom;
use aws_lc_rs::signature::{ECDSA_P256_SHA256_FIXED_SIGNING, EcdsaKeyPair};
use base64::Engine;
use base64::engine::general_purpose::{STANDARD, URL_SAFE_NO_PAD};

/// The audience of every token of the App Store Connect API.
pub const AUDIENCE: &str = "appstoreconnect-v1";
/// The life of a token. Apple accepts at most 20 minutes.
pub const LIFETIME_SECONDS: u64 = 15 * 60;

/// The DER bytes of the PEM text of a `.p8` file.
pub fn pem_to_der(pem: &str) -> Result<Vec<u8>, String> {
    let begin = "-----BEGIN PRIVATE KEY-----";
    let end = "-----END PRIVATE KEY-----";
    let start = pem.find(begin).ok_or("no BEGIN PRIVATE KEY line")? + begin.len();
    let stop = pem[start..].find(end).ok_or("no END PRIVATE KEY line")? + start;
    let body: String = pem[start..stop]
        .chars()
        .filter(|c| !c.is_whitespace())
        .collect();
    STANDARD
        .decode(body)
        .map_err(|e| format!("the key is not base64: {e}"))
}

/// A token for the key `key_id` of the issuer `issuer`, valid from `now` (Unix seconds).
pub fn token(key_id: &str, issuer: &str, pkcs8_der: &[u8], now: u64) -> Result<String, String> {
    let header = serde_json::json!({ "alg": "ES256", "kid": key_id, "typ": "JWT" });
    let claims = serde_json::json!({
        "iss": issuer,
        "iat": now,
        "exp": now + LIFETIME_SECONDS,
        "aud": AUDIENCE,
    });
    let signed = format!(
        "{}.{}",
        URL_SAFE_NO_PAD.encode(header.to_string()),
        URL_SAFE_NO_PAD.encode(claims.to_string())
    );
    let pair = EcdsaKeyPair::from_pkcs8(&ECDSA_P256_SHA256_FIXED_SIGNING, pkcs8_der)
        .map_err(|e| format!("the key is not a P-256 key in PKCS#8: {e}"))?;
    let signature = pair
        .sign(&SystemRandom::new(), signed.as_bytes())
        .map_err(|e| format!("the signature failed: {e}"))?;
    Ok(format!(
        "{signed}.{}",
        URL_SAFE_NO_PAD.encode(signature.as_ref())
    ))
}

#[cfg(test)]
#[path = "lib_tests.rs"]
mod tests;
