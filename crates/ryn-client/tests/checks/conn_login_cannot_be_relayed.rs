// A relay host A cannot use the login of V at the server X (`docs/engine/server.md`, protocol
// version 3): A cannot prove the pinned key of X for its own TLS channel, so V sends it
// no Hello, and a login signs the exporter of its channel only.

use std::net::{TcpListener, TcpStream};
use std::sync::Arc;
use std::sync::mpsc;
use std::time::Duration;

use ryn_api::{Level, ListenAddress};
use ryn_client::conn::{Endpoint, Identity, Link, PairedKey, Pinned};
use ryn_core::config::Paths;
use ryn_core::{Core, MemorySecrets, Services};
use ryn_protocol::keys::HybridKey;
use ryn_protocol::tls;
use ryn_protocol::wire::{
    Admission, Call, Greeting, Hello, Opening, PROTOCOL, Reply, read_frame, write_frame,
};
use ryn_server::{LibraryLock, Server, ServerConfig, client_side};
use ryn_store::StepClock;

/// The relay host A: it takes the connection of V, opens its own TLS connection to X,
/// runs TLS with V under its own key, gives V the proof of X, and passes the handshake
/// through. Then it sends a call of its own to X. True if X admitted A and answered that
/// call.
fn relay(listener: TcpListener, server: std::net::SocketAddr) -> std::io::Result<bool> {
    let (victim, _) = listener.accept()?;
    victim.set_read_timeout(Some(Duration::from_secs(8)))?;
    let real = TcpStream::connect(server)?;
    real.set_read_timeout(Some(Duration::from_secs(8)))?;
    let mut real = client_side::open(real)?;
    // A has no key of X: TLS with V runs under the key of A.
    let attacker = HybridKey::generate();
    let mut victim = tls::accept(tls::server_config(&attacker.ed25519_seed()), victim)?;
    write_frame(&mut victim, &real.proof, &[])?;
    let (hello, _) = read_frame::<Hello>(&mut victim)?;

    // A says that it is V: the Mac ID is not secret.
    let forged = Hello {
        protocol: PROTOCOL,
        mac_id: hello.mac_id.clone(),
        mac_name: "Attacker".into(),
        ..Default::default()
    };
    write_frame(&mut real, &forged, &[])?;
    let (greeting, _) = read_frame::<Greeting>(&mut real)?;
    write_frame(&mut victim, &greeting, &[])?;
    let (opening, _) = read_frame::<Opening>(&mut victim)?;
    write_frame(&mut real, &opening, &[])?;
    let (admission, _) = read_frame::<Admission>(&mut real)?;
    let _ = write_frame(&mut victim, &admission, &[]);
    if !matches!(admission, Admission::Welcome { .. }) {
        return Ok(false);
    }
    // A's own call on the session that X opened for V.
    write_frame(&mut real, &Call::Libraries, &[])?;
    let (reply, _) = read_frame::<Reply>(&mut real)?;
    Ok(matches!(reply, Reply::Ok(_)))
}

#[test]
fn sec_relay_host_cannot_log_in_as_the_paired_mac_with_its_signature() {
    let dir = tempfile::Builder::new()
        .prefix(&format!(
            "ryn-sec-s24-0-{}-relay-login-",
            std::process::id()
        ))
        .tempdir_in(std::env::temp_dir())
        .unwrap();
    let paths = Paths::for_home(&dir.path().join("home"));
    ServerConfig {
        enabled: true,
        listen: ListenAddress::ThisMac,
        port: 0,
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
    let server = Server::with_lock(core, clock, lock, "Mac X".into()).unwrap();
    server.restart_tcp();
    let server_address = server.tcp_address().expect("the server listens");

    let mac_id = "mac-v".to_owned();
    let code = server.new_pairing_code(Level::Admin).unwrap().code;
    let key = HybridKey::generate();
    let pinned = {
        let stream = TcpStream::connect(server_address).unwrap();
        let mut stream = client_side::open(stream).unwrap();
        let (_, admission) =
            client_side::pair_with_code(&mut stream, &mac_id, "Mac V", &key, &code).unwrap();
        assert_eq!(
            admission,
            Admission::Welcome {
                level: Level::Admin
            }
        );
        Pinned {
            key: stream.proof.public_key.clone(),
            name: "Mac X".into(),
        }
    };
    let server_id = server.id().to_owned();

    // A listens at the address that V connects to (a typed address, or the saved
    // address after DHCP gave it to A).
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let relay_address = listener.local_addr().unwrap();
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let _ = tx.send(relay(listener, server_address).unwrap_or(false));
    });

    // V opens a connection to A with its key for X, as the app does.
    let identity = Identity {
        mac_id: mac_id.clone(),
        mac_name: "Mac V".into(),
    };
    std::thread::spawn(move || {
        let endpoint = Endpoint::Tcp(relay_address.to_string());
        let paired = PairedKey {
            server_id,
            mac: key,
            pinned,
        };
        let _ = Link::open(&endpoint, &identity, Some(&paired));
    });

    let attacker_admitted = rx
        .recv_timeout(Duration::from_secs(10))
        .expect("the relay finished within 10 s");
    assert!(
        !attacker_admitted,
        "the relay host got an Admin session on the server with the signature of the paired Mac"
    );
    drop(server);
}
