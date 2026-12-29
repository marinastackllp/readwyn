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

pub(super) fn ask_to_pair(server: &Arc<Server>, mac_id: String) {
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
    assert!(matches!(admission, Admission::Waiting), "{admission:?}");
    serving.join().unwrap();
}

#[test]
fn sec_notified_requests_stay_bounded_under_a_flood_of_requests_to_pair() {
    let root = tempfile::tempdir().unwrap();
    let state = State {
        server: test_server(root.path()),
        notified: Mutex::new(Notified::new()),
    };
    let mut posted = Vec::new();
    let flood: Vec<String> = (0..8).map(|i| format!("attacker-{i}")).collect();
    for mac_id in &flood {
        ask_to_pair(&state.server, mac_id.clone());
        post_new_requests(&state, |posting| posted.push(posting.id));
    }
    assert_eq!(posted, flood, "each request shows one notification");

    let mut waiting: Vec<String> = state
        .server
        .connected_macs()
        .requests
        .into_iter()
        .map(|request| request.id)
        .collect();
    waiting.sort();
    assert_eq!(waiting, flood[5..], "the server keeps 3 of one address");
    let mut notified: Vec<String> = state
        .notified
        .lock()
        .keys()
        .map(|(_, id)| id.clone())
        .collect();
    notified.sort();
    assert_eq!(notified, waiting, "the agent forgets a request that left");
}
