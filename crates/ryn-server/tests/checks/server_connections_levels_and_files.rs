use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};

use base64::Engine;
use ryn_api::calls::*;
use ryn_api::{BookId, ErrorKind, Level, LibraryId, ListenAddress, ReadingStatus};
use ryn_core::config::Paths;
use ryn_core::{Core, MemorySecrets, Services};
use ryn_fixtures::books::{self, BookSpec};
use ryn_protocol::keys::HybridKey;
use ryn_protocol::local::UnixStream;
use ryn_protocol::wire::{
    Admission, Call, Greeting, Hello, Opening, PROTOCOL, Reply, read_frame, write_frame,
};
use ryn_server::client_side;
use ryn_server::{LibraryLock, Peer, Server, ServerConfig};
use ryn_store::StepClock;
use serde::de::DeserializeOwned;

struct Env {
    dir: tempfile::TempDir,
    server: Arc<Server>,
    library: LibraryId,
}

impl Env {
    fn tcp_address(&self) -> SocketAddr {
        self.server.tcp_address().expect("the server listens")
    }

    fn add(&self, title: &str) -> BookId {
        let path = self
            .dir
            .path()
            .join("incoming")
            .join(format!("{title}.epub"));
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, books::epub(&BookSpec::new(title, "Susanna Clarke"))).unwrap();
        let report = self
            .server
            .core()
            .add_books(&self.library, &[path])
            .unwrap();
        assert!(report.failed.is_empty(), "{:?}", report.failed);
        report.added[0]
    }
}

fn env(opds: bool) -> Env {
    let dir = tempfile::tempdir().unwrap();
    let paths = Paths::for_home(&dir.path().join("home"));
    ServerConfig {
        enabled: true,
        listen: ListenAddress::ThisMac,
        port: 0,
        opds,
        opds_port: 0,
        ..ServerConfig::default()
    }
    .save(&paths.app_support)
    .unwrap();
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
    let server = Server::with_lock(core, clock, lock, "Mac A".into()).unwrap();
    server.restart_tcp();
    let library = server.core().libraries().unwrap()[0].id.clone();
    Env {
        dir,
        server,
        library,
    }
}

struct Mac {
    stream: ryn_protocol::tls::ClientChannel<TcpStream>,
}

impl Mac {
    fn call(&mut self, call: &Call, body: &[u8]) -> (Reply, Vec<u8>) {
        write_frame(&mut self.stream, call, body).unwrap();
        read_frame(&mut self.stream).unwrap()
    }

    fn ok<T: DeserializeOwned>(&mut self, call: Call) -> T {
        match self.call(&call, &[]).0 {
            Reply::Ok(value) => serde_json::from_value(value).unwrap(),
            Reply::Err(error) => panic!("{call:?}: {error:?}"),
        }
    }
}

fn pair(env: &Env, mac_id: &str, level: Level) -> Mac {
    let code = env.server.new_pairing_code(level).unwrap().code;
    let key = HybridKey::generate();
    let stream = TcpStream::connect(env.tcp_address()).unwrap();
    let mut stream = client_side::open(stream).unwrap();
    let name = format!("{mac_id} name");
    let (_, admission) =
        client_side::pair_with_code(&mut stream, mac_id, &name, &key, &code).unwrap();
    assert_eq!(admission, Admission::Welcome { level });
    Mac { stream }
}

fn ends_within(stream: &mut TcpStream, limit: Duration) -> bool {
    let started = Instant::now();
    // On macOS, a socket that the peer reset refuses its options (EINVAL).
    if stream.set_read_timeout(Some(limit)).is_err() {
        return true;
    }
    let mut buf = [0u8; 4096];
    loop {
        match stream.read(&mut buf) {
            Ok(0) => return true,
            Ok(_) => {}
            Err(e)
                if e.kind() == std::io::ErrorKind::WouldBlock
                    || e.kind() == std::io::ErrorKind::TimedOut =>
            {
                return false;
            }
            Err(_) => return true,
        }
        if started.elapsed() > limit {
            return false;
        }
    }
}

#[test]
fn mut_a_removed_mac_loses_its_connection() {
    let env = env(false);
    let mut mac = pair(&env, "mac-b", Level::Reading);
    let _: () = mac.ok(Call::Ping);
    env.server.remove_mac("mac-b").unwrap();
    assert!(
        ends_within(&mut mac.stream.stream.sock, Duration::from_secs(3)),
        "the server keeps the connection of a removed Mac open"
    );
}

#[test]
fn mut_a_connection_of_an_earlier_key_ends_at_its_next_call() {
    let env = env(false);
    let mut old = pair(&env, "mac-b", Level::Reading);
    let _: () = old.ok(Call::Ping);
    let mut new = pair(&env, "mac-b", Level::Reading);
    let _: () = new.ok(Call::Ping);
    let (reply, _) = old.call(&Call::Ping, &[]);
    match reply {
        Reply::Err(error) => assert_eq!(error.kind, ErrorKind::NotConnected, "{error:?}"),
        Reply::Ok(value) => panic!("the connection of the earlier key got {value}"),
    }
    assert!(
        ends_within(&mut old.stream.stream.sock, Duration::from_secs(3)),
        "the server keeps the connection of the earlier key open"
    );
}

#[test]
fn mut_a_paired_mac_gets_no_answer_after_readwyn_server_turns_off() {
    let env = env(false);
    let mut mac = pair(&env, "mac-b", Level::Admin);
    let _: () = mac.ok(Call::Ping);
    env.server.save_enabled(false).unwrap();
    assert!(
        ends_within(&mut mac.stream.stream.sock, Duration::from_secs(3)),
        "a paired Mac keeps its connection while Readwyn server is off"
    );
}

#[test]
fn mut_the_3d_library_shows_reading_values_from_the_reading_level_up() {
    let env = env(false);
    let book = env.add("Piranesi");
    env.server
        .core()
        .set_status(&env.library, book, Some(ReadingStatus::CurrentlyReading))
        .unwrap();
    let call = Call::Library3dBooks {
        library: env.library.clone(),
    };
    let mut guest = pair(&env, "mac-guest", Level::Guest);
    let mut reading = pair(&env, "mac-reading", Level::Reading);
    let mut admin = pair(&env, "mac-admin", Level::Admin);
    let books: Vec<serde_json::Value> = guest.ok(call.clone());
    assert_eq!(books.len(), 1);
    assert!(
        books[0]["status"].is_null(),
        "a Guest Mac sees the status {}",
        books[0]["status"]
    );
    for (name, mac) in [("Reading", &mut reading), ("Admin", &mut admin)] {
        let books: Vec<serde_json::Value> = mac.ok(call.clone());
        assert_eq!(books.len(), 1);
        assert!(
            !books[0]["status"].is_null(),
            "a Mac with the {name} level sees no status"
        );
    }
}

fn local(server: &Arc<Server>) -> UnixStream {
    let (mut mine, theirs) = UnixStream::pair().unwrap();
    let server = server.clone();
    std::thread::spawn(move || {
        let read = theirs.try_clone().unwrap();
        server.serve(read, theirs, Peer::Local { same_user: true });
    });
    write_frame(
        &mut mine,
        &Hello {
            protocol: PROTOCOL,
            mac_id: "this-mac".into(),
            mac_name: "This Mac".into(),
            ..Default::default()
        },
        &[],
    )
    .unwrap();
    let _ = read_frame::<Greeting>(&mut mine).unwrap();
    write_frame(&mut mine, &Opening::Local, &[]).unwrap();
    let (admission, _) = read_frame::<Admission>(&mut mine).unwrap();
    assert_eq!(
        admission,
        Admission::Welcome {
            level: Level::Admin
        }
    );
    mine
}

fn local_call(server: &Arc<Server>, call: &Call, body: &[u8]) -> (Reply, Vec<u8>) {
    let mut stream = local(server);
    write_frame(&mut stream, call, body).unwrap();
    read_frame(&mut stream).unwrap()
}

fn put(server: &Arc<Server>, name: &str, dir: &str, bytes: &[u8]) -> PathBuf {
    let (reply, _) = local_call(
        server,
        &Call::PutFile {
            name: name.into(),
            dir: Some(dir.into()),
            modified: None,
            folder: false,
        },
        bytes,
    );
    let Reply::Ok(path) = reply else {
        panic!("{name}: {reply:?}")
    };
    serde_json::from_value(path).unwrap()
}

fn error_kind(reply: Reply) -> ErrorKind {
    match reply {
        Reply::Err(error) => error.kind,
        Reply::Ok(value) => panic!("the call answered {value}"),
    }
}

#[test]
fn mut_get_file_gives_only_the_files_of_the_libraries_caches_and_uploads() {
    let env = env(false);
    let inside = put(&env.server, "x.txt", "files", b"inside");
    let (reply, body) = local_call(
        &env.server,
        &Call::GetFile {
            path: inside.clone(),
        },
        &[],
    );
    assert!(matches!(reply, Reply::Ok(_)), "{reply:?}");
    assert_eq!(body, b"inside");
    let outside = env.dir.path().join("outside.txt");
    std::fs::write(&outside, b"secret").unwrap();
    let (reply, body) = local_call(&env.server, &Call::GetFile { path: outside }, &[]);
    assert_eq!(error_kind(reply), ErrorKind::Forbidden);
    assert!(body.is_empty());
    let folder = inside.parent().unwrap().to_owned();
    let (reply, _) = local_call(&env.server, &Call::GetFile { path: folder }, &[]);
    assert_eq!(error_kind(reply), ErrorKind::Forbidden);
}

#[test]
fn mut_put_file_refuses_an_upload_folder_that_is_not_a_plain_name() {
    let env = env(false);
    let good = put(&env.server, "x.txt", "files", b"x");
    let uploads = good.parent().unwrap().parent().unwrap().to_owned();
    for dir in ["../escape", "", "a/b"] {
        let (reply, _) = local_call(
            &env.server,
            &Call::PutFile {
                name: "evil.txt".into(),
                dir: Some(dir.into()),
                modified: None,
                folder: false,
            },
            b"evil",
        );
        assert_eq!(error_kind(reply), ErrorKind::Invalid, "dir {dir:?}");
    }
    assert!(
        !uploads
            .parent()
            .unwrap()
            .join("escape")
            .join("evil.txt")
            .exists()
    );
    assert!(!uploads.join("evil.txt").exists());
}

fn read_status(stream: &mut TcpStream, ask: &str) -> Option<u16> {
    stream.write_all(ask.as_bytes()).ok()?;
    stream.set_read_timeout(Some(Duration::from_secs(5))).ok()?;
    let mut bytes = Vec::new();
    let mut buf = [0u8; 65536];
    loop {
        let n = stream.read(&mut buf).ok()?;
        if n > 0 {
            bytes.extend_from_slice(&buf[..n]);
        }
        let end = bytes.windows(4).position(|w| w == b"\r\n\r\n");
        if let Some(end) = end {
            let head = std::str::from_utf8(&bytes[..end]).ok()?;
            let status: u16 = head.split(' ').nth(1)?.parse().ok()?;
            let length = head.split("\r\n").find_map(|line| {
                let (name, value) = line.split_once(':')?;
                name.trim()
                    .eq_ignore_ascii_case("content-length")
                    .then(|| value.trim().parse::<usize>().ok())
                    .flatten()
            });
            match length {
                Some(length) if bytes.len() >= end + 4 + length => return Some(status),
                None if n == 0 => return Some(status),
                _ => {}
            }
        }
        if n == 0 {
            return None;
        }
    }
}

#[test]
fn mut_an_open_catalogue_connection_gets_503_after_readwyn_server_turns_off() {
    let env = env(true);
    let new = env.server.add_reader_app("Boox", false).unwrap();
    let address = env.server.opds_address().expect("the catalogue listens");
    let token = base64::engine::general_purpose::STANDARD
        .encode(format!("{}:{}", new.app.user, new.password));
    let ask = format!("GET /opds HTTP/1.1\r\nHost: x\r\nAuthorization: Basic {token}\r\n\r\n");
    let mut stream = TcpStream::connect(address).unwrap();
    assert_eq!(read_status(&mut stream, &ask), Some(200));
    env.server.save_enabled(false).unwrap();
    assert_eq!(env.server.opds_address(), Some(address));
    assert_eq!(read_status(&mut stream, &ask), Some(503));
}

#[test]
fn a_build_that_does_not_know_what_a_guest_sees_is_refused() {
    let env = env(false);
    let (mut mine, theirs) = UnixStream::pair().unwrap();
    let server = env.server.clone();
    std::thread::spawn(move || {
        let read = theirs.try_clone().unwrap();
        server.serve(read, theirs, Peer::Local { same_user: true });
    });
    // The last protocol whose details of a book do not name the values that a guest does not get.
    let hello = Hello {
        protocol: 5,
        ..Default::default()
    };
    write_frame(&mut mine, &hello, &[]).unwrap();
    let _ = read_frame::<Greeting>(&mut mine).unwrap();
    let _ = write_frame(&mut mine, &Opening::Local, &[]);
    let (admission, _) = read_frame::<Admission>(&mut mine).unwrap();
    assert!(
        matches!(admission, Admission::Refused { .. }),
        "{admission:?}"
    );
}
