use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use ryn_api::{ApiError, ErrorKind, Level, ListenAddress};
use ryn_core::config::Paths;
use ryn_core::{Core, MemorySecrets, Services};
use ryn_protocol::local::UnixStream;
use ryn_protocol::wire::{
    Admission, Call, Greeting, Hello, Opening, PROTOCOL, Reply, read_frame, write_frame,
};
use ryn_server::{LibraryLock, Peer, Server, ServerConfig};
use ryn_store::StepClock;

fn server(enabled: bool) -> (tempfile::TempDir, Arc<Server>, PathBuf) {
    let dir = tempfile::Builder::new()
        .prefix("ryn-mut-m21-")
        .tempdir_in(std::env::temp_dir())
        .unwrap();
    let paths = Paths::for_home(&dir.path().join("home"));
    ServerConfig {
        enabled,
        listen: ListenAddress::ThisMac,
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
    let server = Server::with_lock(
        core,
        StepClock::at(1_800_000_000_000, 1000),
        lock,
        "Mac A".into(),
    )
    .unwrap();
    (dir, server, paths.app_support.clone())
}

fn local_handshake(stream: &mut UnixStream) -> (Greeting, Option<Admission>) {
    write_frame(
        stream,
        &Hello {
            protocol: PROTOCOL,
            mac_id: "mac-b".into(),
            mac_name: "Mac B".into(),
            ..Default::default()
        },
        &[],
    )
    .unwrap();
    let (greeting, _) = read_frame::<Greeting>(stream).unwrap();
    write_frame(stream, &Opening::Local, &[]).unwrap();
    let admission = read_frame::<Admission>(stream).ok().map(|(a, _)| a);
    (greeting, admission)
}

fn greeting_of(server: &Arc<Server>) -> Greeting {
    let (mut mine, theirs) = UnixStream::pair().unwrap();
    let served = server.clone();
    std::thread::spawn(move || {
        let read = theirs.try_clone().unwrap();
        served.serve(read, theirs, Peer::Local { same_user: true });
    });
    local_handshake(&mut mine).0
}

#[test]
fn mut_a_socket_path_of_exactly_100_bytes_moves_to_the_folder_of_the_user() {
    let user = Path::new("/run/user/501");
    // "/" and 87 letters: the socket path in the folder is 88 + 12 = 100 bytes.
    let app = PathBuf::from(format!("/{}", "a".repeat(87)));
    let inside = app.join("server.sock");
    assert_eq!(inside.as_os_str().len(), 100);
    let path = ryn_server::server::socket_path_in(&app, None, user);
    assert_ne!(path, inside);
    assert_eq!(path.parent(), Some(user), "{path:?}");
    let app = PathBuf::from(format!("/{}", "a".repeat(86)));
    assert_eq!(
        ryn_server::server::socket_path_in(&app, None, user),
        app.join("server.sock")
    );
}

#[test]
fn mut_the_app_of_the_same_user_is_an_admin_over_the_real_socket() {
    let (_dir, server, app_support) = server(false);
    server.start().unwrap();
    let socket = ryn_server::socket_path(&app_support);
    let mut stream = UnixStream::connect(&socket).unwrap();
    let (greeting, admission) = local_handshake(&mut stream);
    // The server checks the user of the other end of the socket: it is this process.
    assert!(greeting.local, "{greeting:?}");
    assert_eq!(
        admission,
        Some(Admission::Welcome {
            level: Level::Admin
        })
    );
    write_frame(&mut stream, &Call::Ping, &[]).unwrap();
    let (reply, _) = read_frame::<Reply>(&mut stream).unwrap();
    assert!(matches!(reply, Reply::Ok(_)), "{reply:?}");
    drop(stream);
    server.stop();
}

#[test]
fn mut_the_greeting_tells_the_device_id_of_the_server() {
    let (_dir, server, _) = server(false);
    let greeting = greeting_of(&server);
    assert!(!greeting.server_id.is_empty());
    assert_eq!(greeting.server_id, server.core().device_id());
    assert_eq!(server.id(), server.core().device_id());
}

#[test]
fn mut_the_greeting_tells_a_headless_server() {
    let (_dir, server, _) = server(false);
    assert!(!greeting_of(&server).headless);
    server.set_headless();
    assert!(greeting_of(&server).headless);
}

#[test]
fn mut_stop_server_runs_the_hook_of_the_background_server() {
    let (_dir, server, _) = server(false);
    let stopped = Arc::new(AtomicBool::new(false));
    server.set_on_stop({
        let stopped = stopped.clone();
        move || stopped.store(true, Ordering::SeqCst)
    });
    let (reply, _) = server.dispatch(Call::StopServer, Vec::new());
    assert!(matches!(reply, Reply::Ok(_)), "{reply:?}");
    assert!(stopped.load(Ordering::SeqCst));
}

#[test]
fn mut_set_enabled_asks_the_hook_of_the_app_first() {
    let (_dir, server, _) = server(false);
    let asked = Arc::new(Mutex::new(Vec::new()));
    server.set_on_enable({
        let asked = asked.clone();
        move |on| {
            asked.lock().unwrap().push(on);
            Err(ApiError::other("The background server did not start."))
        }
    });
    assert!(server.set_enabled(true).is_err());
    assert_eq!(*asked.lock().unwrap(), [true]);
    assert!(!server.config().enabled);
}

#[test]
fn mut_a_change_of_the_settings_calls_the_hook_of_the_menu_bar_icon() {
    let (_dir, server, _) = server(false);
    let changes = Arc::new(AtomicUsize::new(0));
    server.set_on_change({
        let changes = changes.clone();
        move || {
            changes.fetch_add(1, Ordering::SeqCst);
        }
    });
    server.set_menu_bar_icon(false).unwrap();
    assert_eq!(changes.load(Ordering::SeqCst), 1);
    assert!(!server.config().menu_bar_icon);
}

#[test]
fn mut_each_request_to_show_a_page_counts_up() {
    let (_dir, server, _) = server(false);
    assert_eq!(server.status().show, None);
    server.request_show("readwyn://server/pair");
    let first = server.status().show.expect("a request to show a page");
    assert_eq!(first.id, 1);
    assert_eq!(first.url, "readwyn://server/pair");
    server.request_show("readwyn://server/macs");
    let second = server.status().show.expect("a request to show a page");
    assert_eq!(second.id, 2);
    assert_eq!(second.url, "readwyn://server/macs");
    server.request_show("readwyn://server/pair");
    assert_eq!(server.status().show.unwrap().id, 3);
}

#[test]
fn mut_stop_closes_the_port_and_the_socket() {
    let (_dir, server, app_support) = server(true);
    server.start().unwrap();
    let socket = ryn_server::socket_path(&app_support);
    let address = server.tcp_address().expect("the server listens");
    assert!(Path::new(&socket).exists());
    server.stop();
    assert_eq!(server.tcp_address(), None);
    assert!(!Path::new(&socket).exists(), "{socket:?}");
    assert!(std::net::TcpStream::connect(address).is_err());
}

#[test]
fn mut_release_gives_up_the_lock_of_the_libraries() {
    let (_dir, server, app_support) = server(false);
    assert!(server.holds_libraries());
    assert!(LibraryLock::try_take(&app_support).unwrap().is_none());
    server.release();
    assert!(!server.holds_libraries());
    assert!(LibraryLock::try_take(&app_support).unwrap().is_some());
    let (mut mine, theirs) = UnixStream::pair().unwrap();
    let served = server.clone();
    std::thread::spawn(move || {
        let read = theirs.try_clone().unwrap();
        served.serve(read, theirs, Peer::Local { same_user: true });
    });
    let (_, admission) = local_handshake(&mut mine);
    assert!(matches!(admission, Some(Admission::Welcome { .. })));
    write_frame(&mut mine, &Call::Ping, &[]).unwrap();
    let (reply, _) = read_frame::<Reply>(&mut mine).unwrap();
    match reply {
        Reply::Err(error) => assert_eq!(error.kind, ErrorKind::Network, "{error:?}"),
        Reply::Ok(value) => panic!("a call after the release answered {value}"),
    }
}

#[test]
fn mut_set_listen_refuses_port_0_only() {
    let (_dir, server, _) = server(false);
    let error = server.set_listen(ListenAddress::ThisMac, 0).unwrap_err();
    assert_eq!(error.kind, ErrorKind::Invalid, "{error:?}");
    // Readwyn server is off: a real port is stored without a listener.
    server.set_listen(ListenAddress::ThisMac, 1).unwrap();
    assert_eq!(server.config().port, 1);
}
