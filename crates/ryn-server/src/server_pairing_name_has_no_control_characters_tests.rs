//! A device that has not paired cannot put line feeds, tabs, or terminal codes into its
//! name when it asks to pair. `ryn-server devices` of the headless server prints the name
//! before the pairing number, so such a name could print a pairing number of its choice
//! on the line of its request.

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

/// A device on the network that has not paired asks to pair with `name`.
fn ask_to_pair(server: &Arc<Server>, mac_id: &str, name: &str) -> Admission {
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
    let key = HybridKey::generate();
    let (_, admission, _) = client_side::ask_to_pair(&mut channel, mac_id, name, &key).unwrap();
    serving.join().unwrap();
    admission
}

#[test]
fn sec_a_name_with_line_feeds_cannot_ask_to_pair() {
    let home = tempfile::tempdir().unwrap();
    let server = server(home.path());

    // A peer in the middle holds up the request of "Sid’s Laptop", which shows 123 456 on
    // its screen, and asks to pair in its place with this name.
    let name =
        "Sid’s Laptop\tpairing number 123 456\nmac-7f3e\tasks to connect\tKitchen iPad\u{1b}[0m";
    let _ = ask_to_pair(&server, "mac-sids-laptop", name);

    let requests = server.connected_macs().requests;
    // What `ryn-server devices` prints for the requests (`crates/ryn-headless/src/main.rs`).
    let printed: String = requests
        .iter()
        .map(|r| {
            format!(
                "{}\tasks to connect\t{}\tpairing number {}\n",
                r.id,
                r.name,
                r.grouped_number()
            )
        })
        .collect();
    assert!(
        requests
            .iter()
            .all(|r| !r.name.chars().any(char::is_control)),
        "a device that has not paired put control characters into the name of its request; \
         `ryn-server devices` prints:\n{printed}"
    );
}
