// Regression tests of the fixes of the sessions of paired Macs (`docs/security.md`): a
// connection follows the key that signed in on it, a new pairing of an ID starts with
// no state of an earlier key, one Mac keeps at most `MAX_CONNECTIONS_PER_MAC`
// connections, `GetFile` gives a paired Mac only the files that the answers name, and a
// paired Mac adds only the files that it sent, and a call that only the app of the server
// can send names the computer of the server.

use super::*;
use std::time::Duration;

use ryn_api::Timestamp;
use ryn_core::config::Paths;
use ryn_core::{MemorySecrets, Services};
use ryn_protocol::keys::HybridKey;
use ryn_store::StepClock;

const T: Timestamp = Timestamp(1_800_000_000_000);

fn server(home: &Path) -> Arc<Server> {
    let paths = Paths::for_home(home);
    ServerConfig {
        enabled: true,
        listen: ListenAddress::ThisMac,
        port: 0,
        ..ServerConfig::default()
    }
    .save(&paths.app_support)
    .unwrap();
    let clock = StepClock::at(T.0, 1000);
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

fn pair(server: &Server, id: &str, key: &HybridKey, level: Level) {
    let mut macs = server.macs.lock();
    let (code, _) = macs.new_code(level, T);
    macs.pair_with_code(id, "Mac B", &key.public(), "192.168.1.31", &code, T)
        .unwrap();
}

fn session(id: &str, key: &HybridKey) -> Session {
    Session {
        mac: Some(id.to_owned()),
        key: Some(key.public()),
    }
}

#[test]
fn a_connection_ends_when_its_mac_pairs_again_with_another_key() {
    let dir = tempfile::tempdir().unwrap();
    let server = server(&dir.path().join("home"));
    let old = HybridKey::generate();
    pair(&server, "b", &old, Level::Admin);
    let before = session("b", &old);
    assert_eq!(server.level_of(&before), Some(Level::Admin));
    assert_eq!(
        server.level_of(&Session {
            mac: None,
            key: None
        }),
        Some(Level::Admin),
        "the app of this Mac is an Admin"
    );

    // The old key left an upload; another key pairs the same ID through a request.
    let upload = server.uploads_of("b").join("d").join("KoboReader.sqlite");
    fs::create_dir_all(upload.parent().unwrap()).unwrap();
    fs::write(&upload, b"x").unwrap();
    let new = HybridKey::generate();
    assert_eq!(
        server
            .macs
            .lock()
            .ask("b", "Mac B", "192.168.1.66", &new.public(), "1", T),
        crate::macs::Asked::Waits
    );
    let shown = server.connected_macs().requests[0].at;
    server
        .answer_request_shown("b", shown, true, Level::Guest)
        .unwrap();

    assert_eq!(server.level_of(&before), None);
    match server
        .answer(&before, Call::Ping, &mut std::io::empty(), 0)
        .0
        .into_reply()
    {
        Reply::Err(error) => assert_eq!(error.kind, ErrorKind::NotConnected),
        other => panic!("the connection of the old key answered: {other:?}"),
    }
    assert_eq!(server.level_of(&session("b", &new)), Some(Level::Guest));
    assert!(
        !upload.exists(),
        "the new key took over the uploads of the old key"
    );
}

#[test]
fn a_mac_keeps_at_most_its_number_of_connections() {
    let dir = tempfile::tempdir().unwrap();
    let server = server(&dir.path().join("home"));
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    let mut clients = Vec::new();
    let mut places = Vec::new();
    for _ in 0..=MAX_CONNECTIONS_PER_MAC {
        let client = TcpStream::connect(address).unwrap();
        let (accepted, _) = listener.accept().unwrap();
        places.push(server.sign_in("b", accepted));
        clients.push(client);
    }
    // A connection of another Mac does not count for Mac B.
    let other = TcpStream::connect(address).unwrap();
    let (accepted, _) = listener.accept().unwrap();
    let other_place = server.sign_in("c", accepted);

    let mut buf = [0u8; 1];
    clients[0]
        .set_read_timeout(Some(Duration::from_secs(5)))
        .unwrap();
    assert_eq!(
        clients[0].read(&mut buf).unwrap(),
        0,
        "the oldest connection is closed"
    );
    for stream in [clients.last().unwrap(), &other] {
        stream
            .set_read_timeout(Some(Duration::from_millis(200)))
            .unwrap();
        let mut stream = stream;
        let error = stream.read(&mut buf).unwrap_err();
        assert!(
            matches!(
                error.kind(),
                std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut
            ),
            "the connection is open: {error}"
        );
    }

    for place in places {
        server.sign_out("b", place);
    }
    server.sign_out("c", other_place);
    assert!(server.signed_in.lock().macs.is_empty());
}

#[test]
fn a_paired_mac_gets_only_the_files_that_the_answers_name() {
    let dir = tempfile::tempdir().unwrap();
    let server = server(&dir.path().join("home"));
    let library = server.core().libraries().unwrap()[0].clone();
    let cache_root = server.core().paths().cache_root.clone();
    let cache = cache_root.join(&library.id.0);
    let write = |path: PathBuf| {
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, b"x").unwrap();
        path
    };
    let allowed = [
        write(library.data_folder.join("blobs").join("a.epub")),
        write(cache.join("covers").join("320x480").join("a.jpg")),
        write(cache.join("reader").join("h").join("i.png")),
        write(cache.join("comics").join("pages").join("h").join("0.jpg")),
        write(server.uploads_of("b").join("d").join("KoboReader.sqlite")),
    ];
    let refused = [
        // Beside the SQLite cache of the library.
        write(cache.join("other.db")),
        write(library.data_folder.join("log").join("999999.jsonl")),
        write(server.uploads_of("c").join("d").join("KoboReader.sqlite")),
        // Beside the cache of My Words.
        write(cache_root.join("My Words").join("other.db")),
    ];
    for path in &allowed {
        assert_eq!(
            server.read_file(path, Some("b")).unwrap(),
            b"x",
            "{}",
            path.display()
        );
    }
    for path in &refused {
        assert_eq!(
            server.read_file(path, Some("b")).unwrap_err().kind,
            ErrorKind::Forbidden,
            "{}",
            path.display()
        );
        assert_eq!(server.read_file(path, None).unwrap(), b"x");
    }
}

#[test]
fn a_paired_mac_adds_only_the_files_that_it_sent() {
    let dir = tempfile::tempdir().unwrap();
    let server = server(&dir.path().join("home"));
    let inside = server.uploads_of("b").join("d").join("a.epub");
    assert!(server.check_sent("b", Some(&inside)).is_ok());
    for path in [
        server.uploads_of("b"),
        server.uploads_of("b").join("..").join("x.epub"),
        server.uploads_of("c").join("d").join("a.epub"),
        dir.path().join("home").join("Documents").join("a.pdf"),
    ] {
        assert_eq!(
            server.check_sent("b", Some(&path)).unwrap_err().kind,
            ErrorKind::Forbidden,
            "{}",
            path.display()
        );
    }
    // A calibre library that the server would choose itself.
    assert_eq!(
        server.check_sent("b", None).unwrap_err().kind,
        ErrorKind::Forbidden
    );
}

/// A call that only the app of the server can send (`Call::local_only`) gets an error that a
/// paired Mac shows. The paired Mac reads "this Mac" as itself, so the error names the
/// computer of the server.
#[test]
fn a_local_call_of_a_paired_mac_names_the_computer_of_the_server() {
    let dir = tempfile::tempdir().unwrap();
    let server = server(&dir.path().join("home"));
    let key = HybridKey::generate();
    pair(&server, "b", &key, Level::Admin);
    match server
        .answer(
            &session("b", &key),
            Call::StopServer,
            &mut std::io::empty(),
            0,
        )
        .0
        .into_reply()
    {
        Reply::Err(error) => {
            assert_eq!(error.kind, ErrorKind::Forbidden);
            assert_eq!(
                error.message,
                text!("server-only-the-app", name = "Mac A"),
                "{error:?}"
            );
            assert!(error.message.contains("Mac A"), "{error:?}");
        }
        other => panic!("a paired Mac stopped the server: {other:?}"),
    }
}
