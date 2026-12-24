//! Calls the App Store Connect API with the team key of the owner (`src/main.rs`).

use std::io::Read;

use aws_lc_rs::rand::SystemRandom;
use aws_lc_rs::signature::{ECDSA_P256_SHA256_FIXED_SIGNING, EcdsaKeyPair};
use base64::Engine;
use base64::engine::general_purpose::{STANDARD, URL_SAFE_NO_PAD};

pub const AUDIENCE: &str = "appstoreconnect-v1";
/// Apple accepts at most 20 minutes.
pub const LIFETIME_SECONDS: u64 = 15 * 60;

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

pub const USAGE: &str = "usage: app-store get <path>
       app-store post|patch <path> <json>|-
       app-store delete <path> [<json>|-]";

#[derive(Debug)]
pub struct Request {
    pub method: String,
    pub path: String,
    pub body: Option<String>,
}

pub fn request(args: &[String], stdin: &mut dyn Read) -> Result<Request, String> {
    let (method, path, source) = match args {
        [method, path] => (method.as_str(), path, None),
        [method, path, source] => (method.as_str(), path, Some(source.as_str())),
        _ => return Err(USAGE.to_owned()),
    };
    let body = match (method, source) {
        ("get" | "delete", None) => None,
        ("post" | "patch", None) => return Err(format!("{method} needs a JSON body")),
        ("post" | "patch" | "delete", Some("-")) => {
            let mut text = String::new();
            stdin
                .read_to_string(&mut text)
                .map_err(|e| format!("standard input: {e}"))?;
            Some(text)
        }
        ("post" | "patch" | "delete", Some(source)) => {
            Some(std::fs::read_to_string(source).map_err(|e| format!("{source}: {e}"))?)
        }
        _ => return Err(USAGE.to_owned()),
    };
    Ok(Request {
        method: method.to_owned(),
        path: path.clone(),
        body,
    })
}

pub fn send(url: &str, request: &Request, token: &str) -> Result<(u16, String), String> {
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .http_status_as_error(false)
        .build()
        .into();
    let auth = format!("Bearer {token}");
    let answer = match (request.method.as_str(), &request.body) {
        ("get", _) => agent.get(url).header("Authorization", &auth).call(),
        ("delete", None) => agent.delete(url).header("Authorization", &auth).call(),
        ("delete", Some(body)) => agent
            .delete(url)
            .header("Authorization", &auth)
            .header("Content-Type", "application/json")
            .force_send_body()
            .send(body.as_bytes()),
        ("post", Some(body)) => agent
            .post(url)
            .header("Authorization", &auth)
            .header("Content-Type", "application/json")
            .send(body.as_bytes()),
        ("patch", Some(body)) => agent
            .patch(url)
            .header("Authorization", &auth)
            .header("Content-Type", "application/json")
            .send(body.as_bytes()),
        (method, _) => return Err(format!("unknown method {method}")),
    };
    let mut answer = answer.map_err(|e| format!("{url}: {e}"))?;
    let status = answer.status().as_u16();
    let text = answer
        .body_mut()
        .read_to_string()
        .map_err(|e| format!("{url}: {e}"))?;
    Ok((status, text))
}

#[cfg(test)]
#[path = "lib_tests.rs"]
mod tests;
