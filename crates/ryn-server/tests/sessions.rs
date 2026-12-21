//! The handshake of the server: who may connect, and at which level.

use std::sync::Arc;

use ryn_api::Level;
use ryn_core::config::Paths;
use ryn_core::{Core, MemorySecrets, Services};
use ryn_protocol::local::UnixStream;
use ryn_protocol::wire::{
    Admission, Call, Greeting, Hello, MacStatus, Opening, PROTOCOL, Reply, read_frame, write_frame,
};
use ryn_server::{LibraryLock, Peer, Server, ServerConfig, client_side};
use ryn_store::StepClock;

fn server() -> (tempfile::TempDir, Arc<Server>) {
    let dir = tempfile::tempdir().unwrap();
    let paths = Paths::for_home(&dir.path().join("home"));
    ServerConfig {
        port: 0,
        ..ServerConfig::default()
    }
    .save(&paths.app_support)
    .unwrap();
    let http = Arc::new(ryn_http::FakeHttp::new());
    let core = Arc::new(
        Core::new(
            paths.clone(),
            Services {
                clock: StepClock::at(1_800_000_000_000, 1000),
                secrets: Arc::new(MemorySecrets::default()),
                http: http.clone(),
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
    (dir, server)
}

enum Stream {
    Plain(UnixStream),
    Tls(Box<ryn_protocol::tls::ClientChannel<UnixStream>>),
}

impl std::io::Read for Stream {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        match self {
            Stream::Plain(s) => s.read(buf),
            Stream::Tls(s) => s.read(buf),
        }
    }
}

impl std::io::Write for Stream {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        match self {
            Stream::Plain(s) => s.write(buf),
            Stream::Tls(s) => s.write(buf),
        }
    }

    fn flush(&mut self) -> std::io::Result<()> {
        match self {
            Stream::Plain(s) => s.flush(),
            Stream::Tls(s) => s.flush(),
        }
    }
}

/// Runs the handshake with `opening` over a socket pair served as `peer`. A network
/// peer runs TLS and reads the `ServerProof` first.
fn handshake(
    server: &Arc<Server>,
    peer: Peer,
    opening: Opening,
) -> (Greeting, Option<Admission>, Stream) {
    let (mine, theirs) = UnixStream::pair().unwrap();
    let network = matches!(peer, Peer::Network(_));
    let server = server.clone();
    std::thread::spawn(move || {
        let read = theirs.try_clone().unwrap();
        server.serve(read, theirs, peer);
    });
    let mut mine = if network {
        Stream::Tls(Box::new(client_side::open(mine).unwrap()))
    } else {
        Stream::Plain(mine)
    };
    write_frame(
        &mut mine,
        &Hello {
            protocol: PROTOCOL,
            mac_id: "mac-b".into(),
            mac_name: "Mac B".into(),
            ..Default::default()
        },
        &[],
    )
    .unwrap();
    let (greeting, _) = read_frame::<Greeting>(&mut mine).unwrap();
    write_frame(&mut mine, &opening, &[]).unwrap();
    let admission = read_frame::<Admission>(&mut mine).ok().map(|(a, _)| a);
    (greeting, admission, mine)
}

#[test]
fn the_greeting_tells_the_version_and_the_system_of_the_server() {
    let (_dir, server) = server();
    let (greeting, _, _) = handshake(&server, Peer::Local { same_user: true }, Opening::Local);
    assert_eq!(greeting.version, env!("CARGO_PKG_VERSION"));
    assert_eq!(greeting.platform, std::env::consts::OS);
}

#[test]
fn the_app_of_the_same_user_is_an_admin_without_pairing() {
    let (_dir, server) = server();
    let (greeting, admission, mut stream) =
        handshake(&server, Peer::Local { same_user: true }, Opening::Local);
    assert!(greeting.local);
    assert_eq!(
        admission,
        Some(Admission::Welcome {
            level: Level::Admin
        })
    );
    write_frame(&mut stream, &Call::Libraries, &[]).unwrap();
    let (reply, _) = read_frame::<Reply>(&mut stream).unwrap();
    let Reply::Ok(libraries) = reply else {
        panic!("{reply:?}")
    };
    assert_eq!(libraries[0]["name"], "My library");
    assert_eq!(libraries.as_array().unwrap().len(), 1);
}

#[test]
fn another_macos_user_cannot_use_the_socket() {
    let (_dir, server) = server();
    let (greeting, admission, _) =
        handshake(&server, Peer::Local { same_user: false }, Opening::Local);
    assert!(!greeting.local);
    // The greeting tells another user nothing about the server.
    assert_eq!(greeting.server_id, "");
    assert_eq!(greeting.server_name, "");
    assert_eq!(greeting.version, "");
    assert_eq!(greeting.platform, "");
    assert!(
        matches!(admission, Some(Admission::Refused { .. })),
        "{admission:?}"
    );
}

#[test]
fn a_network_connection_must_pair_also_from_this_mac() {
    let (_dir, server) = server();
    let peer = Peer::Network("127.0.0.1:50000".parse().unwrap());
    let (greeting, admission, _) = handshake(&server, peer.clone(), Opening::Local);
    assert_eq!(greeting.status, MacStatus::Unknown);
    assert!(!greeting.local);
    assert!(
        matches!(admission, Some(Admission::Refused { .. })),
        "{admission:?}"
    );
    let (_, admission, _) = handshake(
        &server,
        peer,
        Opening::Prove {
            signature: ryn_protocol::keys::Signature {
                ed25519: "00".repeat(64),
                mldsa65: "00".repeat(ryn_protocol::keys::MLDSA65_SIGNATURE_LEN),
            },
        },
    );
    assert!(
        matches!(admission, Some(Admission::Refused { .. })),
        "{admission:?}"
    );
}

#[test]
fn a_request_to_pair_waits_and_shows_on_the_server() {
    let (_dir, server) = server();
    let key = ryn_protocol::keys::HybridKey::generate();
    let peer = Peer::Network("192.168.1.31:50000".parse().unwrap());
    let (mine, theirs) = UnixStream::pair().unwrap();
    let serving = server.clone();
    std::thread::spawn(move || {
        let read = theirs.try_clone().unwrap();
        serving.serve(read, theirs, peer);
    });
    let mut channel = client_side::open(mine).unwrap();
    let (_, admission, number) =
        client_side::ask_to_pair(&mut channel, "mac-b", "Mac B", &key).unwrap();
    assert_eq!(admission, Admission::Waiting);
    let macs = server.connected_macs();
    assert_eq!(macs.requests.len(), 1);
    assert_eq!(macs.requests[0].address, "192.168.1.31");
    assert_eq!(Some(macs.requests[0].number.clone()), number);
    assert_eq!(server.status().requests, 1);
}

#[test]
fn a_server_that_is_off_accepts_no_other_mac() {
    let (_dir, server) = server();
    server.start().unwrap();
    assert!(server.tcp_address().is_none());
    let status = server.status();
    assert!(!status.enabled);
    assert!(status.addresses.is_empty());
    assert_eq!(
        server.new_pairing_code(Level::Reading).unwrap_err().kind,
        ryn_api::ErrorKind::Invalid
    );
    server.save_enabled(true).unwrap();
    assert!(server.tcp_address().is_some());
    assert!(server.new_pairing_code(Level::Reading).is_ok());
    server.save_enabled(false).unwrap();
    assert!(server.tcp_address().is_none());
    server.stop();
}

#[test]
fn the_server_listens_on_this_mac_only_by_default() {
    let (_dir, server) = server();
    server.save_enabled(true).unwrap();
    server.start().unwrap();
    let address = server.tcp_address().unwrap();
    assert!(address.ip().is_loopback(), "{address}");
    let status = server.status();
    assert!(!status.listen.is_open());
    assert!(status.addresses.is_empty());
    server.stop();
}

/// The status tells whether the server keeps running after the app quits: only the
/// background server and the headless server set what `StopServer` does.
#[test]
fn the_status_tells_a_server_of_the_app_from_a_background_server() {
    let (_dir, server) = server();
    assert!(!server.status().background);
    server.set_on_stop(|| {});
    assert!(server.status().background);
}

/// One call frame with the header `json` and the body `body`.
fn raw_call(stream: &mut Stream, json: &str, body: &[u8]) {
    use std::io::Write;
    stream
        .write_all(&(json.len() as u32).to_be_bytes())
        .unwrap();
    stream.write_all(json.as_bytes()).unwrap();
    stream
        .write_all(&(body.len() as u64).to_be_bytes())
        .unwrap();
    stream.write_all(body).unwrap();
    stream.flush().unwrap();
}

/// A call of a newer app that this server does not know gets a typed error, and the
/// connection goes on: the next call on the same connection works
/// (`docs/engine/server.md`, "Versions").
#[test]
fn an_unknown_call_gets_an_error_and_the_connection_goes_on() {
    let (_dir, server) = server();
    let (_, admission, mut stream) =
        handshake(&server, Peer::Local { same_user: true }, Opening::Local);
    assert!(
        matches!(admission, Some(Admission::Welcome { .. })),
        "{admission:?}"
    );
    // A call that does not exist, a known call with a value of a newer version, a header
    // that is no call, and a call of a newer version with a body.
    let unknown = [
        (r#"{"call":"fly_to_the_moon","speed":3}"#, &b""[..]),
        (
            r#"{"call":"set_status","library":"l","book":1,"status":"on-the-moon"}"#,
            &b""[..],
        ),
        (r#"[1,2,3]"#, &b""[..]),
        (
            r#"{"call":"put_file_on_the_moon","name":"a.epub"}"#,
            &b"PK\x03\x04"[..],
        ),
    ];
    for (json, body) in unknown {
        raw_call(&mut stream, json, body);
        let (reply, _) = read_frame::<Reply>(&mut stream).unwrap();
        let Reply::Err(error) = reply else {
            panic!("{json}: {reply:?}")
        };
        assert_eq!(error.kind, ryn_api::ErrorKind::Invalid, "{json}");
        assert_eq!(error.mark, Some(ryn_api::ErrorMark::UnknownCall), "{json}");
        assert!(error.message.contains("Mac A"), "{json}: {}", error.message);
        write_frame(&mut stream, &Call::Libraries, &[]).unwrap();
        let (reply, _) = read_frame::<Reply>(&mut stream).unwrap();
        let Reply::Ok(libraries) = reply else {
            panic!("{json}: {reply:?}")
        };
        assert_eq!(libraries[0]["name"], "My library", "{json}");
    }
}

/// `Hello` gives the version and the build of the app, and the greeting gives the build of
/// the server: the app of this Mac starts a background server of another build again
/// (`docs/engine/server.md`, "Versions").
#[test]
fn the_greeting_gives_the_build_of_the_server() {
    let (_dir, server) = server();
    let (greeting, _, _) = handshake(&server, Peer::Local { same_user: true }, Opening::Local);
    assert_eq!(greeting.build, ryn_core::updates::build());
    assert!(!greeting.build.is_empty());
    server.set_build("another build");
    let (greeting, _, _) = handshake(&server, Peer::Local { same_user: true }, Opening::Local);
    assert_eq!(greeting.build, "another build");
    // Another user of the computer learns nothing.
    let (greeting, _, _) = handshake(&server, Peer::Local { same_user: false }, Opening::Local);
    assert_eq!(greeting.build, "");
}

/// A `Hello` and a greeting of an older version, without the new fields, still read. An
/// older server ignores the fields of a new `Hello` that it does not know.
#[test]
fn a_hello_and_a_greeting_without_a_build_still_read() {
    let hello: Hello =
        serde_json::from_str(r#"{"protocol":3,"mac_id":"mac-b","mac_name":"Mac B"}"#).unwrap();
    assert_eq!(hello.version, "");
    assert_eq!(hello.build, "");
    let greeting: Greeting = serde_json::from_str(
        r#"{"protocol":3,"server_id":"s","server_name":"Mac A","status":"paired","local":true,
            "version":"0.1.0","platform":"macos","headless":false}"#,
    )
    .unwrap();
    assert_eq!(greeting.build, "");
}
