// An impostor that claims the server ID of the paired Mac does not receive the offline
// queue (`docs/engine/server.md`, protocol version 3): without the pinned key it gets no Hello,
// so the queue never flushes to it.

use std::net::{TcpListener, TcpStream};
use std::sync::{Arc, Mutex, mpsc};
use std::time::Duration;

use ryn_api::Level;
use ryn_api::calls::*;
use ryn_client::{Client, Host, Identity, NoAgent};
use ryn_core::config::Paths;
use ryn_core::{Core, MemorySecrets, SecretStore, Services};
use ryn_protocol::keys::HybridKey;
use ryn_protocol::wire::{
    Admission, Call, Greeting, Hello, MacStatus, Opening, PROTOCOL, Reply, read_frame, write_frame,
};
use ryn_server::{LibraryLock, Server};
use ryn_store::StepClock;

/// The server ID of the real paired Mac, as its greeting gives it to any peer.
const REAL_SERVER_ID: &str = "real-paired-server-id";

/// The private word that waits in the queue of the real server.
const PRIVATE_TERM: &str = "s39-private-queued-word";

/// One connection to the impostor: it greets with the real server ID and the status
/// Paired, admits any opening, and answers every call with `null`. Each call that it
/// receives goes into `calls` as JSON.
fn s39_serve_one(stream: TcpStream, calls: Arc<Mutex<Vec<String>>>) -> std::io::Result<()> {
    stream.set_read_timeout(Some(Duration::from_secs(10)))?;
    // The impostor runs TLS with its own key, and proves it for the real server ID.
    let (mut read, mut write) = crate::fake::tls(stream, REAL_SERVER_ID)?;
    let (hello, _) = read_frame::<Hello>(&mut read)?;
    calls
        .lock()
        .unwrap()
        .push(format!("hello {}", hello.mac_id));
    let greeting = Greeting {
        protocol: PROTOCOL,
        server_id: REAL_SERVER_ID.into(),
        server_name: "Paired Mac".into(),
        status: MacStatus::Paired,
        local: false,
        version: String::new(),
        platform: String::new(),
        headless: false,
        build: String::new(),
    };
    write_frame(&mut write, &greeting, &[])?;
    // A status check closes the connection after the greeting.
    let (_opening, _) = read_frame::<Opening>(&mut read)?;
    write_frame(
        &mut write,
        &Admission::Welcome {
            level: Level::Admin,
        },
        &[],
    )?;
    loop {
        let (call, _) = read_frame::<Call>(&mut read)?;
        let json = serde_json::to_string(&call).unwrap_or_default();
        calls.lock().unwrap().push(json);
        write_frame(&mut write, &Reply::Ok(serde_json::Value::Null), &[])?;
    }
}

#[test]
fn sec_impostor_with_the_paired_server_id_does_not_get_the_offline_queue() {
    let dir = tempfile::Builder::new()
        .prefix(&format!(
            "ryn-sec-s39-0-{}-offline-queue-",
            std::process::id()
        ))
        .tempdir_in(std::env::temp_dir())
        .unwrap();

    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap().to_string();
    let calls = Arc::new(Mutex::new(Vec::<String>::new()));
    let server_calls = calls.clone();
    std::thread::spawn(move || {
        for _ in 0..20 {
            let Ok((stream, _)) = listener.accept() else {
                return;
            };
            let calls = server_calls.clone();
            std::thread::spawn(move || {
                let _ = s39_serve_one(stream, calls);
            });
        }
    });

    // This Mac paired with the real server: its key is in the Keychain.
    let secrets = Arc::new(MemorySecrets::default());
    secrets
        .set(
            &format!("server-key:{REAL_SERVER_ID}"),
            // The key of this Mac for the real server, and the pinned key of that server.
            &serde_json::json!({
                "mac": serde_json::from_str::<serde_json::Value>(&HybridKey::generate().secret())
                    .unwrap(),
                "server": { "key": HybridKey::generate().public(), "name": "Paired Mac" },
            })
            .to_string(),
        )
        .unwrap();

    // A change that the user made while the real server could not be reached.
    let home = dir.path().join("home");
    let paths = Paths::for_home(&home);
    let queue_dir = paths.app_support.join("Offline").join(REAL_SERVER_ID);
    std::fs::create_dir_all(&queue_dir).unwrap();
    let queue_file = queue_dir.join("queue.jsonl");
    let line = serde_json::json!({
        "kind": "word",
        "term": PRIVATE_TERM,
        "library": "s39-library",
        "book": 1,
        "n": "s39mark0001",
    });
    std::fs::write(&queue_file, format!("{line}\n")).unwrap();

    let client_secrets = secrets.clone();
    let client_address = address.clone();
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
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
        // The app connects to the saved address, where the impostor answers.
        let _ = client.connect_to(&client_address);
        let _ = tx.send(());
        // The client stays alive until the test ends.
        std::thread::sleep(Duration::from_secs(30));
        drop(client);
    });
    rx.recv_timeout(Duration::from_secs(20))
        .expect("the connection to the impostor ends");

    let leaked: Vec<String> = calls
        .lock()
        .unwrap()
        .iter()
        .filter(|c| c.contains(PRIVATE_TERM))
        .cloned()
        .collect();
    assert!(
        leaked.is_empty(),
        "a server that only claimed the ID of the paired Mac received the queued change: {leaked:?}"
    );
    assert!(
        calls.lock().unwrap().is_empty(),
        "a server with another key at the address of the paired server got frames: {:?}",
        calls.lock().unwrap()
    );
    let queue = std::fs::read_to_string(&queue_file).unwrap_or_default();
    assert!(
        queue.contains(PRIVATE_TERM),
        "the queued change left the queue of the real server after a flush to an impostor"
    );
}
