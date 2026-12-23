//! A listener that did not start tries again, and sharing pauses on a network that the
//! user did not share on.
//!
//! The container of the test has only the loopback interface. The address `127.0.0.2`
//! stands for the address of a network of the Mac, as in
//! `listen_change_ends_the_connections.rs`. The networks of the Mac come from the test
//! (`Server::set_attached_networks`): a network is a mark, for example the router of a
//! home or of a café.

#![cfg(target_os = "linux")]

use std::net::{TcpListener, TcpStream};
use std::sync::Arc;
use std::time::{Duration, Instant};

use parking_lot::Mutex;
use ryn_api::ListenAddress;
use ryn_core::config::Paths;
use ryn_core::{Core, MemorySecrets, Services};
use ryn_server::network_marks::Attached;
use ryn_server::{LibraryLock, Server, ServerConfig};
use ryn_store::StepClock;

fn server(config: ServerConfig) -> (tempfile::TempDir, Arc<Server>) {
    let dir = tempfile::tempdir().unwrap();
    let paths = Paths::for_home(&dir.path().join("home"));
    config.save(&paths.app_support).unwrap();
    let clock = StepClock::at(1_800_000_000_000, 1);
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
    let server = Server::with_lock(core, clock, lock, "Mac A".into()).unwrap();
    (dir, server)
}

fn wait_for(what: &str, mut done: impl FnMut() -> bool) {
    let end = Instant::now() + Duration::from_secs(20);
    while !done() {
        assert!(Instant::now() < end, "{what} after 20 s");
        std::thread::sleep(Duration::from_millis(100));
    }
}

/// The address of the Mac on its network was not up yet, or another program held the
/// port, when the server started. The server did not listen again until the user changed
/// a setting.
#[test]
fn a_port_in_use_listens_when_it_is_free_again() {
    let protocol = TcpListener::bind("127.0.0.1:0").unwrap();
    let catalogue = TcpListener::bind("127.0.0.1:0").unwrap();
    let (_dir, server) = server(ServerConfig {
        enabled: true,
        listen: ListenAddress::ThisMac,
        port: protocol.local_addr().unwrap().port(),
        opds: true,
        opds_port: catalogue.local_addr().unwrap().port(),
        ..ServerConfig::default()
    });
    server.start().unwrap();
    assert!(server.status().listen_error.is_some(), "the port is in use");
    assert_eq!(server.tcp_address(), None);
    assert_eq!(server.opds_address(), None);

    drop(protocol);
    drop(catalogue);
    wait_for("the server listens on the port", || {
        server.tcp_address().is_some()
    });
    wait_for("the catalogue listens on its port", || {
        server.opds_address().is_some()
    });
    assert_eq!(server.status().listen_error, None);
    assert_eq!(server.reader_apps().listen_error, None);
    server.stop();
}

#[test]
fn sharing_pauses_on_another_network_until_the_user_shares_there() {
    let network = ListenAddress::Network("127.0.0.2".into());
    let port = {
        let free = TcpListener::bind("127.0.0.2:0").unwrap();
        free.local_addr().unwrap().port()
    };
    // Settings that name no network that the user shares on.
    let (_dir, server) = server(ServerConfig {
        enabled: true,
        listen: network.clone(),
        port,
        ..ServerConfig::default()
    });
    let attached = Arc::new(Mutex::new(vec![Attached::new("127.0.0.2", "home")]));
    let now = attached.clone();
    server.set_attached_networks(move || now.lock().clone());
    server.restart_tcp();
    let address = server.tcp_address().expect("the server listens at home");

    // The first check takes the network of now as shared: an update does not pause.
    server.check_networks();
    assert_eq!(server.config().shared_networks, vec!["home".to_owned()]);
    assert!(!server.status().network_paused);
    assert_eq!(server.tcp_address(), Some(address));

    // The Mac joins a café network, and gets the same address there.
    *attached.lock() = vec![Attached::new("127.0.0.2", "café")];
    server.check_networks();
    let status = server.status();
    assert!(status.network_paused, "sharing pauses in the café");
    assert!(status.addresses.is_empty(), "{:?}", status.addresses);
    assert_eq!(status.listen_error, None);
    assert_eq!(server.tcp_address(), None);
    assert!(
        TcpStream::connect_timeout(&address, Duration::from_secs(2)).is_err(),
        "no device in the café reaches the server"
    );

    // Back at home, sharing goes on.
    *attached.lock() = vec![Attached::new("127.0.0.2", "home")];
    server.check_networks();
    assert!(!server.status().network_paused);
    assert_eq!(server.tcp_address(), Some(address));

    // In the café again, the user chooses "Share on this network": the same address again.
    *attached.lock() = vec![Attached::new("127.0.0.2", "café")];
    server.check_networks();
    assert!(server.status().network_paused);
    server.set_listen(network, port).unwrap();
    assert!(!server.status().network_paused);
    assert_eq!(server.tcp_address(), Some(address));
    assert_eq!(
        server.config().shared_networks,
        vec!["home".to_owned(), "café".to_owned()]
    );
    server.check_networks();
    assert!(!server.status().network_paused, "the café is shared now");
}

#[test]
fn a_start_on_a_network_that_is_not_shared_opens_no_port() {
    let (_dir, server) = server(ServerConfig {
        enabled: true,
        listen: ListenAddress::Network("127.0.0.2".into()),
        port: 0,
        opds: true,
        opds_port: 0,
        shared_networks: vec!["home".to_owned()],
        ..ServerConfig::default()
    });
    server.set_attached_networks(|| vec![Attached::new("127.0.0.2", "café")]);
    server.start().unwrap();
    assert_eq!(server.tcp_address(), None);
    assert_eq!(server.opds_address(), None);
    assert!(server.status().network_paused);
    server.stop();
}

/// "All networks" listens on each network of the Mac: a new network pauses it too, and
/// the user turns sharing on again on the networks of now.
#[test]
fn all_networks_pauses_on_a_new_network() {
    let (_dir, server) = server(ServerConfig {
        enabled: false,
        listen: ListenAddress::AllNetworks,
        port: 0,
        ..ServerConfig::default()
    });
    let attached = Arc::new(Mutex::new(vec![Attached::new("192.168.1.20", "home")]));
    let now = attached.clone();
    server.set_attached_networks(move || now.lock().clone());
    server.save_enabled(true).unwrap();
    assert_eq!(server.config().shared_networks, vec!["home".to_owned()]);

    attached
        .lock()
        .push(Attached::new("10.8.0.2", "the network of a hotel"));
    server.check_networks();
    assert!(server.status().network_paused);

    // Readwyn server off and on: the user shares on the networks of now.
    server.save_enabled(false).unwrap();
    server.save_enabled(true).unwrap();
    server.check_networks();
    assert!(!server.status().network_paused);
}
