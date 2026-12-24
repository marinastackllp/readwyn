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
    let request = app_store::request(&args, &mut std::io::stdin())?;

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

    let (method, path) = (request.method.as_str(), request.path.as_str());
    let url = if path.starts_with("https://") {
        path.to_owned()
    } else {
        format!("{BASE}{path}")
    };
    let (status, text) = app_store::send(&url, &request, &token)?;
    eprintln!("{status} {method} {path}");
    println!("{text}");
    Ok((200..300).contains(&status))
}
