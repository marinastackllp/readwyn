use super::server_upload_space_and_cleanup_tests::server;
use super::*;

use ryn_protocol::keys::HybridKey;

use crate::client_side;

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
    let (_, admission, _) =
        client_side::ask_to_pair(&mut channel, mac_id, name, &HybridKey::generate()).unwrap();
    serving.join().unwrap();
    admission
}

#[test]
fn a_request_to_pair_with_a_name_over_the_limit_is_refused() {
    let home = tempfile::tempdir().unwrap();
    let server = server(home.path());

    let long = "x".repeat(MAX_MAC_NAME + 1);
    let admission = ask_to_pair(&server, "mac-long", &long);
    assert!(
        matches!(admission, Admission::Refused { .. }),
        "{admission:?}"
    );
    assert!(server.connected_macs().requests.is_empty());

    let name = "é".repeat(MAX_MAC_NAME / 2);
    assert_eq!(name.len(), MAX_MAC_NAME);
    assert_eq!(ask_to_pair(&server, "mac-b", &name), Admission::Waiting);
    let requests = server.connected_macs().requests;
    assert_eq!(requests.len(), 1);
    assert_eq!(requests[0].name, name);
}
