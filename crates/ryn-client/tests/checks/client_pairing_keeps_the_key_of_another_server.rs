use std::net::{TcpListener, TcpStream};
use std::sync::Arc;
use std::sync::mpsc;
use std::time::Duration;

use ryn_api::Level;
use ryn_api::calls::*;
use ryn_client::{Client, Host, Identity, NoAgent};
use ryn_core::config::Paths;
use ryn_core::{Core, MemorySecrets, SecretStore, Services};
use ryn_protocol::keys::HybridKey;
use ryn_protocol::wire::{
    Admission, Greeting, Hello, MacStatus, Opening, PROTOCOL, read_frame, write_frame,
};
use ryn_server::{LibraryLock, Server};
use ryn_store::StepClock;

const Y_SERVER_ID: &str = "server-y-device-id";

fn serve_one(stream: TcpStream) -> std::io::Result<bool> {
    stream.set_read_timeout(Some(Duration::from_secs(5)))?;
    let (mut read, mut write) = crate::fake::tls(stream, Y_SERVER_ID)?;
    let (_hello, _) = read_frame::<Hello>(&mut read)?;
    let greeting = Greeting {
        protocol: PROTOCOL,
        server_id: Y_SERVER_ID.into(),
        server_name: "Mac M".into(),
        status: MacStatus::Unknown,
        local: false,
        version: String::new(),
        platform: String::new(),
        headless: false,
        build: String::new(),
    };
    write_frame(&mut write, &greeting, &[])?;
    let (opening, _) = match read_frame::<Opening>(&mut read) {
        Ok(frame) => frame,
        Err(_) => return Ok(false),
    };
    if matches!(opening, Opening::PairWithCode { .. }) {
        write_frame(
            &mut write,
            &Admission::Welcome {
                level: Level::Reading,
            },
            &[],
        )?;
        return Ok(true);
    }
    Ok(false)
}

#[test]
fn sec_pairing_with_a_server_that_claims_another_id_keeps_the_key_of_that_server() {
    let dir = tempfile::Builder::new()
        .prefix(&format!("ryn-sec-s37-3-{}-pair-key-", std::process::id()))
        .tempdir_in(std::env::temp_dir())
        .unwrap();

    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let m_address = listener.local_addr().unwrap().to_string();
    std::thread::spawn(move || {
        for _ in 0..10 {
            let Ok((stream, _)) = listener.accept() else {
                return;
            };
            if serve_one(stream).unwrap_or(false) {
                return;
            }
        }
    });

    let secrets = Arc::new(MemorySecrets::default());
    let y_key = serde_json::json!({
        "mac": serde_json::from_str::<serde_json::Value>(&HybridKey::generate().secret()).unwrap(),
        "server": { "key": HybridKey::generate().public(), "name": "Mac Y" },
    })
    .to_string();
    secrets
        .set(&format!("server-key:{Y_SERVER_ID}"), &y_key)
        .unwrap();

    let home = dir.path().join("home");
    let client_secrets = secrets.clone();
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let paths = Paths::for_home(&home);
        let clock = StepClock::at(1_800_000_000_000, 1000);
        let core = Arc::new(
            Core::new(
                paths.clone(),
                Services {
                    clock: clock.clone(),
                    secrets: Arc::new(MemorySecrets::default()),
                    http: Arc::new(ryn_http::FakeHttp::new()),
                    metadata_sources: Vec::new(),
                    sync_services: Vec::new(),
                    dictionaries: ryn_dict::Dictionaries::default(),
                    speaker: Arc::new(ryn_speech::Silent),
                },
            )
            .unwrap(),
        );
        let lock = LibraryLock::try_take(&paths.app_support).unwrap().unwrap();
        let server = Server::with_lock(core.clone(), clock, lock, "This Mac".into()).unwrap();
        let client = Client::new(
            core.clone(),
            Host::InProcess(server),
            Identity {
                mac_id: core.device_id().to_owned(),
                mac_name: "This Mac".into(),
            },
            client_secrets,
            Arc::new(NoAgent),
        );
        let _ = client.connect_to(&m_address);
        let _ = client.pair_with_code("123456");
        let _ = tx.send(());
    });
    rx.recv_timeout(Duration::from_secs(20))
        .expect("the pairing with M ends");

    let stored = secrets
        .get(&format!("server-key:{Y_SERVER_ID}"))
        .unwrap()
        .expect("the key for Y stays in the Keychain");
    assert_eq!(
        stored, y_key,
        "pairing with M, which claims the server ID of Y, replaced the key for Y"
    );
}
