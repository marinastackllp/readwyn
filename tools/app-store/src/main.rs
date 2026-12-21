//! Calls the App Store Connect API with the team key of the owner.
//!
//!   app-store get    <path>           for example /v1/apps
//!   app-store post   <path> <json>    the body: a file, or - for standard input
//!   app-store patch  <path> <json>
//!   app-store delete <path>
//!
//! The environment: READWYN_ASC_KEY_ID (the key ID), READWYN_ASC_ISSUER_ID (the issuer ID),
//! and READWYN_ASC_KEY (the `.p8` file; default
//! ~/.appstoreconnect/private_keys/AuthKey_<key ID>.p8, where `xcrun altool` also finds it).
//! The tool prints the body of the answer on standard output and the status on standard
//! error. It exits with status 1 for an answer outside 2xx.

use std::io::Read;
use std::time::{SystemTime, UNIX_EPOCH};

const BASE: &str = "https://api.appstoreconnect.apple.com";

fn main() {
    match run() {
        Ok(true) => {}
        Ok(false) => std::process::exit(1),
        Err(e) => {
            eprintln!("app-store: {e}");
            std::process::exit(2);
        }
    }
}

fn env(name: &str) -> Result<String, String> {
    std::env::var(name).map_err(|_| format!("set {name}"))
}

fn run() -> Result<bool, String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (method, path) = match args.as_slice() {
        [method, path, ..] => (method.as_str(), path.as_str()),
        _ => return Err("usage: app-store get|post|patch|delete <path> [<json>|-]".to_owned()),
    };
    let body = match (method, args.get(2)) {
        ("post" | "patch", Some(source)) if source == "-" => {
            let mut text = String::new();
            std::io::stdin()
                .read_to_string(&mut text)
                .map_err(|e| format!("standard input: {e}"))?;
            Some(text)
        }
        ("post" | "patch", Some(source)) => {
            Some(std::fs::read_to_string(source).map_err(|e| format!("{source}: {e}"))?)
        }
        ("post" | "patch", None) => return Err(format!("{method} needs a JSON body")),
        _ => None,
    };

    let key_id = env("READWYN_ASC_KEY_ID")?;
    let issuer = env("READWYN_ASC_ISSUER_ID")?;
    let key_path = match std::env::var("READWYN_ASC_KEY") {
        Ok(path) => path,
        Err(_) => format!(
            "{}/.appstoreconnect/private_keys/AuthKey_{key_id}.p8",
            env("HOME")?
        ),
    };
    let pem = std::fs::read_to_string(&key_path).map_err(|e| format!("{key_path}: {e}"))?;
    let der = app_store::pem_to_der(&pem)?;
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|e| format!("the clock: {e}"))?
        .as_secs();
    let token = app_store::token(&key_id, &issuer, &der, now)?;

    let url = if path.starts_with("https://") {
        path.to_owned()
    } else {
        format!("{BASE}{path}")
    };
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .http_status_as_error(false)
        .build()
        .into();
    let auth = format!("Bearer {token}");
    let answer = match (method, body) {
        ("get", _) => agent.get(&url).header("Authorization", &auth).call(),
        ("delete", _) => agent.delete(&url).header("Authorization", &auth).call(),
        ("post", Some(body)) => agent
            .post(&url)
            .header("Authorization", &auth)
            .header("Content-Type", "application/json")
            .send(body.as_bytes()),
        ("patch", Some(body)) => agent
            .patch(&url)
            .header("Authorization", &auth)
            .header("Content-Type", "application/json")
            .send(body.as_bytes()),
        _ => return Err(format!("unknown method {method}")),
    };
    let mut answer = answer.map_err(|e| format!("{url}: {e}"))?;
    let status = answer.status().as_u16();
    let text = answer
        .body_mut()
        .read_to_string()
        .map_err(|e| format!("{url}: {e}"))?;
    eprintln!("{status} {method} {path}");
    println!("{text}");
    Ok((200..300).contains(&status))
}
