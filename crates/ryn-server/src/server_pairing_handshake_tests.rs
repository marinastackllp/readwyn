// Regression tests of the handshake of a device that pairs (`docs/security.md`): a peer
// that has not signed in cannot put a name over `MAX_MAC_NAME` into the notification of
// the owner, the list of devices, or `macs.json`; and an answer that a notification
// gives is bound to the request that the notification showed.

use super::*;

use ryn_core::config::Paths;
use ryn_core::{MemorySecrets, Services};
use ryn_protocol::keys::HybridKey;

use crate::client_side;
use ryn_store::StepClock;

fn server(home: &Path) -> Arc<Server> {
    let paths = Paths::for_home(home);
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
    Server::with_lock(core, clock, lock, "Mac A".into()).unwrap()
}

fn ask_to_pair(server: &Arc<Server>, mac_id: &str, name: String) -> Admission {
    ask_to_pair_with(server, mac_id, name, &HybridKey::generate())
}

fn ask_to_pair_with(
    server: &Arc<Server>,
    mac_id: &str,
    name: String,
    key: &HybridKey,
) -> Admission {
    let (mine, theirs) = UnixStream::pair().unwrap();
    let serving = {
        let server = server.clone();
        thread::spawn(move || {
            let read = theirs.try_clone().unwrap();
            server.serve(
                read,
                theirs,
                Peer::Network("192.168.1.31:50000".parse().unwrap()),
            );
        })
    };
    let mut channel = client_side::open(mine).unwrap();
    let (_, admission, _) = client_side::ask_to_pair(&mut channel, mac_id, &name, key).unwrap();
    serving.join().unwrap();
    admission
}

#[test]
fn a_request_to_pair_with_a_name_over_the_limit_is_refused() {
    let home = tempfile::tempdir().unwrap();
    let server = server(home.path());

    let long = "x".repeat(MAX_MAC_NAME + 1);
    let admission = ask_to_pair(&server, "mac-long", long);
    assert!(
        matches!(admission, Admission::Refused { .. }),
        "{admission:?}"
    );
    assert!(server.connected_macs().requests.is_empty());

    let name = "é".repeat(MAX_MAC_NAME / 2);
    assert_eq!(name.len(), MAX_MAC_NAME);
    assert_eq!(
        ask_to_pair(&server, "mac-b", name.clone()),
        Admission::Waiting
    );
    let requests = server.connected_macs().requests;
    assert_eq!(requests.len(), 1);
    assert_eq!(requests[0].name, name);
}

#[test]
fn allow_of_a_shown_request_does_not_pair_its_replacement() {
    let home = tempfile::tempdir().unwrap();
    let server = server(home.path());

    let key = HybridKey::generate();
    assert_eq!(
        ask_to_pair_with(&server, "mac-b", "Mac B".into(), &key),
        Admission::Waiting
    );
    let shown = server.connected_macs().requests[0].at;
    assert_eq!(
        ask_to_pair_with(&server, "mac-b", "Mac B".into(), &key),
        Admission::Waiting
    );
    let pending = server.connected_macs().requests[0].at;
    assert_ne!(pending, shown);

    let error = server
        .answer_request_shown("mac-b", shown, true, Level::Reading)
        .unwrap_err();
    assert_eq!(error.kind, ErrorKind::Invalid);
    assert!(server.connected_macs().macs.is_empty());

    server
        .answer_request_shown("mac-b", pending, true, Level::Reading)
        .unwrap();
    let macs = server.connected_macs().macs;
    assert_eq!(macs.len(), 1);
    assert_eq!(macs[0].level, Level::Reading);
}
