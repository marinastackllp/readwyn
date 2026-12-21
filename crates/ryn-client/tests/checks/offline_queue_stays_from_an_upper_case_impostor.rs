// A server ID is lower case. A server whose ID is the ID of the paired Mac in upper case
// has no pin on this Mac, but on a volume that ignores letter case (the default of APFS)
// its folders in `Offline/` and `Remote/` are those of the paired Mac. This Mac does not
// pair with it, so the offline queue of the paired Mac never flushes to it
// (`docs/security.md`).

use std::sync::Arc;
use std::time::Duration;

use ryn_api::calls::*;
use ryn_api::{Level, LinkState};
use ryn_client::{Client, Host, Identity, NoAgent};
use ryn_core::config::Paths;
use ryn_core::{Core, MemorySecrets, SecretStore, Services};
use ryn_protocol::keys::HybridKey;
use ryn_server::{LibraryLock, Server, ServerConfig};
use ryn_store::StepClock;

/// The server ID of the real paired Mac: a device ID, 32 lower-case hex digits.
const REAL_SERVER_ID: &str = "0123456789abcdef0123456789abcdef";

/// The private word that waits in the queue of the real server.
const PRIVATE_TERM: &str = "upper-case-private-queued-word";

fn core(paths: &Paths) -> Arc<Core> {
    Arc::new(
        Core::new(
            paths.clone(),
            Services {
                clock: StepClock::at(1_800_000_000_000, 1000),
                secrets: Arc::new(MemorySecrets::default()),
                http: Arc::new(ryn_http::FakeHttp::new()),
                metadata_sources: Vec::new(),
                sync_services: Vec::new(),
                dictionaries: ryn_dict::Dictionaries::default(),
                speaker: Arc::new(ryn_speech::Silent),
            },
        )
        .unwrap(),
    )
}

/// A Mac with Readwyn server and its app, whose device ID is `device_id` if given.
fn mac(home: &std::path::Path, device_id: Option<&str>, tcp: bool) -> (Arc<Server>, Client) {
    let paths = Paths::for_home(home);
    std::fs::create_dir_all(&paths.app_support).unwrap();
    if let Some(id) = device_id {
        std::fs::write(paths.device_id_file(), id).unwrap();
    }
    if tcp {
        ServerConfig {
            enabled: true,
            port: 0,
            ..ServerConfig::default()
        }
        .save(&paths.app_support)
        .unwrap();
    }
    let core = core(&paths);
    let lock = LibraryLock::try_take(&paths.app_support).unwrap().unwrap();
    let server = Server::with_lock(
        core.clone(),
        StepClock::at(1_800_000_000_000, 1000),
        lock,
        "A Mac".into(),
    )
    .unwrap();
    if tcp {
        server.start().unwrap();
    }
    let secrets = Arc::new(MemorySecrets::default());
    if device_id.is_none() {
        // This Mac paired with the real server: its key is in the Keychain.
        secrets
            .set(
                &format!("server-key:{REAL_SERVER_ID}"),
                &serde_json::json!({
                    "mac": serde_json::from_str::<serde_json::Value>(&HybridKey::generate().secret())
                        .unwrap(),
                    "server": { "key": HybridKey::generate().public(), "name": "Paired Mac" },
                })
                .to_string(),
            )
            .unwrap();
    }
    let client = Client::new(
        core.clone(),
        Host::InProcess(server.clone()),
        Identity {
            mac_id: core.device_id().to_owned(),
            mac_name: "A Mac".into(),
        },
        secrets,
        Arc::new(NoAgent),
    );
    (server, client)
}

#[test]
fn sec_a_server_with_the_paired_id_in_upper_case_does_not_pair() {
    let dir = tempfile::tempdir().unwrap();
    let upper = REAL_SERVER_ID.to_ascii_uppercase();
    let (impostor, impostor_app) = mac(&dir.path().join("impostor"), Some(&upper), true);
    let address = impostor.tcp_address().unwrap().to_string();

    // A change that the user made while the real server could not be reached.
    let home = dir.path().join("home");
    let paths = Paths::for_home(&home);
    let queue_dir = paths.app_support.join("Offline").join(REAL_SERVER_ID);
    std::fs::create_dir_all(&queue_dir).unwrap();
    let queue_file = queue_dir.join("queue.jsonl");
    let line = serde_json::json!({
        "kind": "word",
        "term": PRIVATE_TERM,
        "library": "queued-library",
        "book": 1,
        "n": "queuedmark01",
    });
    std::fs::write(&queue_file, format!("{line}\n")).unwrap();
    let (_server, client) = mac(&home, None, false);

    // The owner of the impostor makes a code, and the user types it.
    let code = impostor_app.new_pairing_code(Level::Admin).unwrap();
    let _ = client.connect_to(&address);
    let state = client
        .pair_with_code(&code.code)
        .map(|connection| connection.state);
    std::thread::sleep(Duration::from_millis(500));

    assert_ne!(
        state.as_ref().ok(),
        Some(&LinkState::Connected),
        "this Mac paired with a server whose ID is the ID of the paired Mac in upper case"
    );
    let queue = std::fs::read_to_string(&queue_file).unwrap_or_default();
    assert!(
        queue.contains(PRIVATE_TERM),
        "the queued change left the queue of the real server"
    );
}
