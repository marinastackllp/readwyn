use super::*;

use ryn_protocol::local::UnixStream;

use ryn_core::config::Paths;
use ryn_core::{MemorySecrets, Services};
use ryn_protocol::wire::Admission;
use ryn_server::client_side;
use ryn_store::StepClock;

pub(super) fn test_server(root: &Path) -> Arc<Server> {
    let paths = Paths::for_home(&root.join("home"));
    ServerConfig {
        port: 0,
        ..ServerConfig::default()
    }
    .save(&paths.app_support)
    .unwrap();
    let core = Arc::new(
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
    );
    let lock = LibraryLock::try_take(&paths.app_support).unwrap().unwrap();
    Server::with_lock(
        core,
        StepClock::at(1_800_000_000_000, 1000),
        lock,
        "Mac A".into(),
    )
    .unwrap()
}

fn ask_to_pair(server: &Arc<Server>, mac_id: String) {
    let (mine, theirs) = UnixStream::pair().unwrap();
    let serving = {
        let server = server.clone();
        std::thread::spawn(move || {
            let read = theirs.try_clone().unwrap();
            server.serve(
                read,
                theirs,
                ryn_server::Peer::Network("192.168.1.31:50000".parse().unwrap()),
            );
        })
    };
    let mut channel = client_side::open(mine).unwrap();
    let key = ryn_protocol::keys::HybridKey::generate();
    let (_, admission, _) =
        client_side::ask_to_pair(&mut channel, &mac_id, "Attacker", &key).unwrap();
    // After `MAX_ASKS` requests without an answer of the owner, the server refuses.
    assert!(
        matches!(admission, Admission::Waiting | Admission::Refused { .. }),
        "{admission:?}"
    );
    serving.join().unwrap();
}

#[test]
fn sec_notified_requests_stay_bounded_under_a_flood_of_requests_to_pair() {
    let root =
        std::env::temp_dir().join(format!("ryn-app-sec_s51_3-{}-notified", std::process::id()));
    std::fs::create_dir_all(&root).unwrap();
    let server = test_server(&root);
    let _ = STATE.set(State {
        server: server.clone(),
        notified: Mutex::new(Notified::new()),
    });
    let state = STATE.get().unwrap();
    assert!(
        Arc::ptr_eq(&state.server, &server),
        "another test set the state of the agent"
    );

    // Each request has a new long Mac ID, as an attacker's Hello can give (up to the
    // handshake header limit). The server's list stays small; `notify_requests` runs
    // after each change, as `set_on_change` of `run` calls it.
    const FLOOD: usize = 200;
    const ID_LEN: usize = 4 << 10;
    for i in 0..FLOOD {
        let mac_id = format!("{i:06}-{}", "x".repeat(ID_LEN));
        ask_to_pair(&server, mac_id);
        notify_requests();
    }

    let open = server.connected_macs();
    let waiting = open.requests.len() + open.access_requests.len();
    assert!(waiting <= ryn_server::macs::MAX_REQUESTS, "{waiting}");
    let notified = state.notified.lock();
    let bytes: usize = notified
        .iter()
        .map(|((_, id), key)| id.len() + key.len())
        .sum();
    assert!(
        notified.len() <= waiting.max(ryn_server::macs::MAX_REQUESTS),
        "the agent keeps {} notified keys ({} bytes of attacker-chosen Mac IDs) for {} \
         waiting requests after {FLOOD} requests to pair",
        notified.len(),
        bytes,
        waiting
    );
}
