//! The server of the command host of `readwyn-cli` and the drain before a release
//! (`docs/engine/cli.md`, "The command host"; `docs/engine/server.md`, "The drain").

use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, mpsc};
use std::time::{Duration, Instant};

use ryn_api::{ErrorKind, Level, ListenAddress};
use ryn_core::config::Paths;
use ryn_core::{Core, MemorySecrets, Services};
use ryn_protocol::local::UnixStream;
use ryn_protocol::wire::{Admission, Call, Greeting, Hello, Opening, PROTOCOL, Reply};
use ryn_protocol::wire::{read_frame, write_frame};
use ryn_server::{LibraryLock, Server, ServerConfig};

fn core(paths: &Paths) -> Arc<Core> {
    Arc::new(
        Core::new(
            paths.clone(),
            Services {
                clock: Arc::new(ryn_store::SystemClock),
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

/// A home whose `server.json` turns Readwyn server on, on a free port.
fn home_with_server_on() -> (tempfile::TempDir, Paths) {
    let dir = tempfile::tempdir().unwrap();
    let paths = Paths::for_home(dir.path());
    ServerConfig {
        enabled: true,
        listen: ListenAddress::ThisMac,
        port: 0,
        opds: true,
        opds_port: 0,
        ..ServerConfig::default()
    }
    .save(&paths.app_support)
    .unwrap();
    (dir, paths)
}

fn command_host(paths: &Paths) -> Arc<Server> {
    let lock = LibraryLock::try_take(&paths.app_support).unwrap().unwrap();
    let server = Server::for_command_host(
        core(paths),
        Arc::new(ryn_store::SystemClock),
        lock,
        "Mac A".into(),
    )
    .unwrap();
    server.start().unwrap();
    server
}

/// A connection of the app of this user through the Unix socket.
struct Local(UnixStream);

impl Local {
    fn open(socket: &Path) -> Local {
        let mut stream = UnixStream::connect(socket).unwrap();
        let hello = Hello {
            protocol: PROTOCOL,
            mac_id: "app".into(),
            mac_name: "Mac A".into(),
            ..Default::default()
        };
        write_frame(&mut stream, &hello, &[]).unwrap();
        write_frame(&mut stream, &Opening::Local, &[]).unwrap();
        read_frame::<Greeting>(&mut stream).unwrap();
        let (admission, _) = read_frame::<Admission>(&mut stream).unwrap();
        assert!(
            matches!(admission, Admission::Welcome { .. }),
            "{admission:?}"
        );
        Local(stream)
    }

    fn call(&mut self, call: &Call) -> Reply {
        write_frame(&mut self.0, call, &[]).unwrap();
        read_frame::<Reply>(&mut self.0).unwrap().0
    }
}

/// The command host serves the Unix socket only: with Readwyn server on in `server.json`, it
/// opens no TCP port and no catalogue, makes no pairing code, and cannot turn Readwyn server
/// on (`docs/engine/cli.md`, "The defences of the command host").
#[test]
fn the_command_host_opens_no_network_port_also_with_readwyn_server_on() {
    let (_dir, paths) = home_with_server_on();
    let server = command_host(&paths);
    assert!(server.is_command_host());
    assert_eq!(server.tcp_address(), None);
    let status = server.status();
    assert_eq!(status.command_host, Some(std::process::id()));
    assert_eq!(status.listen_error, None);
    assert!(server.new_pairing_code(Level::Reading).is_err());
    let error = server.set_enabled(true).unwrap_err();
    assert_eq!(error.kind, ErrorKind::Invalid, "{error:?}");
    // A change of the address restarts no listener either.
    server
        .set_listen(ListenAddress::AllNetworks, 47313)
        .unwrap();
    assert_eq!(server.tcp_address(), None);
    assert!(ryn_server::socket_path(&paths.app_support).exists());
    server.release();
}

/// The server of the app is no command host: its status has no process of a command host.
#[test]
fn the_server_of_the_app_is_no_command_host() {
    let (_dir, paths) = home_with_server_on();
    let lock = LibraryLock::try_take(&paths.app_support).unwrap().unwrap();
    let server = Server::with_lock(
        core(&paths),
        Arc::new(ryn_store::SystemClock),
        lock,
        "Mac A".into(),
    )
    .unwrap();
    assert!(!server.is_command_host());
    assert_eq!(server.status().command_host, None);
    server.release();
}

/// A call that runs when the drain starts ends and gets its answer. A call that comes after
/// it is refused before it runs, with the network error of the release, so its client sends
/// it again to the next holder. No call gets `fault-network-lost`.
#[test]
fn a_call_during_the_drain_gets_its_answer_or_a_refusal() {
    let (_dir, paths) = home_with_server_on();
    let server = command_host(&paths);
    let socket = ryn_server::socket_path(&paths.app_support);
    let (entered_tx, entered) = mpsc::channel::<()>();
    let (go, go_rx) = mpsc::channel::<()>();
    let go_rx = std::sync::Mutex::new(go_rx);
    let hold = Arc::new(AtomicBool::new(true));
    server.watch_calls({
        let hold = hold.clone();
        move |_| {
            if hold.swap(false, Ordering::SeqCst) {
                let _ = entered_tx.send(());
                let _ = go_rx.lock().unwrap().recv();
            }
        }
    });
    let mut first = Local::open(&socket);
    let mut second = Local::open(&socket);
    let running = std::thread::spawn(move || first.call(&Call::ServerStatus));
    entered.recv().unwrap();
    // The release drains first: the socket takes no new connection.
    let releasing = std::thread::spawn({
        let server = server.clone();
        move || server.release()
    });
    let deadline = Instant::now() + Duration::from_secs(10);
    while socket.exists() {
        assert!(
            Instant::now() < deadline,
            "the drain did not close the socket"
        );
        std::thread::sleep(Duration::from_millis(10));
    }
    match second.call(&Call::ServerStatus) {
        Reply::Err(error) => {
            assert_eq!(error.kind, ErrorKind::Network, "{error:?}");
            assert_eq!(error.message, ryn_core::call_not_run().message);
            assert_ne!(
                error.message,
                ryn_api::fault::Fault::NetworkLost.message(),
                "{error:?}"
            );
        }
        Reply::Ok(value) => panic!("a call during the drain ran: {value}"),
    }
    // The release waits for the call that runs.
    std::thread::sleep(Duration::from_millis(200));
    assert!(
        !releasing.is_finished(),
        "the release did not wait for the call"
    );
    assert!(server.holds_libraries());
    go.send(()).unwrap();
    match running.join().unwrap() {
        Reply::Ok(_) => {}
        Reply::Err(error) => panic!("the call that ran got {error:?}"),
    }
    releasing.join().unwrap();
    assert!(!server.holds_libraries());
}

/// The activity tells the idle stop of the command host about the open connections.
#[test]
fn the_activity_counts_the_connections_of_the_socket() {
    let (_dir, paths) = home_with_server_on();
    let server = command_host(&paths);
    let socket = ryn_server::socket_path(&paths.app_support);
    assert_eq!(server.activity().connections, 0);
    let mut local = Local::open(&socket);
    assert!(matches!(local.call(&Call::ServerStatus), Reply::Ok(_)));
    assert_eq!(server.activity().connections, 1);
    drop(local);
    let deadline = Instant::now() + Duration::from_secs(10);
    while server.activity().connections > 0 {
        assert!(Instant::now() < deadline, "the connection did not end");
        std::thread::sleep(Duration::from_millis(10));
    }
    assert_eq!(server.activity().calls, 0);
    assert!(server.activity().quiet < Duration::from_secs(5));
    server.release();
}

/// Only the command host with the process ID of the call stops on `StopCommandHost`. The
/// server of the app or the background server refuses it: a stop that comes after the command
/// host left never turns off Readwyn server (`docs/engine/cli.md`, "The defences of the
/// command host").
#[test]
fn only_the_command_host_with_its_process_stops_on_its_call() {
    let stopped = |server: &Arc<Server>| {
        let flag = Arc::new(AtomicBool::new(false));
        let set = flag.clone();
        server.set_on_stop(move || set.store(true, Ordering::SeqCst));
        flag
    };
    let me = std::process::id();

    let (_dir, paths) = home_with_server_on();
    let lock = LibraryLock::try_take(&paths.app_support).unwrap().unwrap();
    let app = Server::with_lock(
        core(&paths),
        Arc::new(ryn_store::SystemClock),
        lock,
        "Mac A".into(),
    )
    .unwrap();
    app.start().unwrap();
    let flag = stopped(&app);
    let mut local = Local::open(&ryn_server::socket_path(&paths.app_support));
    match local.call(&Call::StopCommandHost { pid: me }) {
        Reply::Err(error) => assert_eq!(error.kind, ErrorKind::Invalid, "{error:?}"),
        other => panic!("the server of the app took the call: {other:?}"),
    }
    assert!(!flag.load(Ordering::SeqCst));
    drop(local);
    app.release();

    let (_dir, paths) = home_with_server_on();
    let host = command_host(&paths);
    let flag = stopped(&host);
    // The status of the command host names no address and no background server.
    let status = host.status();
    assert!(status.addresses.is_empty(), "{:?}", status.addresses);
    assert!(!status.background);
    let mut local = Local::open(&ryn_server::socket_path(&paths.app_support));
    assert!(matches!(
        local.call(&Call::StopCommandHost { pid: me + 1 }),
        Reply::Err(_)
    ));
    assert!(!flag.load(Ordering::SeqCst));
    assert!(matches!(
        local.call(&Call::StopCommandHost { pid: me }),
        Reply::Ok(_)
    ));
    assert!(flag.load(Ordering::SeqCst));
    drop(local);
    host.release();
}
