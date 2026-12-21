// A server M that the user connects to cannot relay the login of this Mac to its paired
// server Y (`docs/engine/server.md`, protocol version 3): the login signs the TLS exporter, and
// M cannot prove the pinned key of Y, so this Mac sends M no Hello.

use std::net::{SocketAddr, TcpListener, TcpStream};
use std::sync::Arc;
use std::sync::mpsc;
use std::time::{Duration, Instant};

use ryn_api::calls::*;
use ryn_api::{Level, LinkState, ListenAddress};
use ryn_client::{Client, Host, Identity, NoAgent};
use ryn_core::config::Paths;
use ryn_core::{Core, MemorySecrets, Services};
use ryn_protocol::wire::{
    Admission, Call, Greeting, Hello, Opening, PROTOCOL, Reply, read_frame, write_frame,
};
use ryn_server::{LibraryLock, Server, ServerConfig, client_side};
use ryn_store::StepClock;

fn s37_core(paths: &Paths, clock: &Arc<StepClock>) -> Arc<Core> {
    Arc::new(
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
    )
}

/// One connection of the victim to M: M reads the Hello of the victim, opens its own
/// connection to Y with the victim's Mac ID, and gives the greeting of Y to the victim.
/// If the victim then sends an opening, M passes it to Y. If Y admits M, M sends a call
/// of its own. `Some(true)` if Y answered that call, `Some(false)` if Y did not admit M,
/// `None` if the victim closed the connection after the greeting (the status check).
fn s37_relay_one(victim: TcpStream, server: SocketAddr) -> std::io::Result<Option<bool>> {
    victim.set_read_timeout(Some(Duration::from_secs(8)))?;
    let real = TcpStream::connect(server)?;
    real.set_read_timeout(Some(Duration::from_secs(8)))?;
    let mut real = client_side::open(real)?;
    // M has no key of Y: it proves its own key for the server ID of Y.
    let (mut victim, _) = crate::fake::tls(victim, &real.proof.server_id)?;
    let (hello, _) = read_frame::<Hello>(&mut victim)?;

    // M says that it is the victim: the Mac ID is not secret, the victim sent it.
    let forged = Hello {
        protocol: PROTOCOL,
        mac_id: hello.mac_id.clone(),
        mac_name: "Mac M".into(),
        ..Default::default()
    };
    write_frame(&mut real, &forged, &[])?;
    let (greeting, _) = read_frame::<Greeting>(&mut real)?;
    write_frame(&mut victim, &greeting, &[])?;
    let opening = match read_frame::<Opening>(&mut victim) {
        Ok((opening, _)) => opening,
        // The status check of `connect_to` closes the connection after the greeting.
        Err(_) => return Ok(None),
    };
    write_frame(&mut real, &opening, &[])?;
    let (admission, _) = read_frame::<Admission>(&mut real)?;
    if !matches!(admission, Admission::Welcome { .. }) {
        let _ = write_frame(&mut victim, &admission, &[]);
        return Ok(Some(false));
    }
    // M's own call on the session that Y opened for the victim.
    write_frame(&mut real, &Call::Libraries, &[])?;
    let (reply, _) = read_frame::<Reply>(&mut real)?;
    Ok(Some(matches!(reply, Reply::Ok(_))))
}

/// M: takes the connections of the victim until one carries an opening, or until the
/// deadline. True if M got a session on Y that answered its own call.
fn s37_relay(listener: TcpListener, server: SocketAddr) -> bool {
    let deadline = Instant::now() + Duration::from_secs(9);
    listener.set_nonblocking(true).unwrap();
    while Instant::now() < deadline {
        match listener.accept() {
            Ok((stream, _)) => {
                let _ = stream.set_nonblocking(false);
                match s37_relay_one(stream, server) {
                    Ok(Some(admitted)) => return admitted,
                    Ok(None) => continue,
                    Err(_) => return false,
                }
            }
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                std::thread::sleep(Duration::from_millis(10));
            }
            Err(_) => return false,
        }
    }
    false
}

#[test]
fn sec_connect_to_does_not_give_another_server_a_relayable_login_for_a_paired_server() {
    let base = std::env::temp_dir().join(format!(
        "ryn-sec-s37-0-{}-connect-to-relay",
        std::process::id()
    ));
    std::fs::create_dir_all(&base).unwrap();
    let clock = StepClock::at(1_800_000_000_000, 1000);

    // Y: the user's paired server, listening on 127.0.0.1.
    let y_paths = Paths::for_home(&base.join("y-home"));
    ServerConfig {
        enabled: true,
        listen: ListenAddress::ThisMac,
        port: 0,
        ..ServerConfig::default()
    }
    .save(&y_paths.app_support)
    .unwrap();
    let y_core = s37_core(&y_paths, &clock);
    let y_lock = LibraryLock::try_take(&y_paths.app_support)
        .unwrap()
        .unwrap();
    let y = Server::with_lock(y_core, clock.clone(), y_lock, "Mac Y".into()).unwrap();
    y.restart_tcp();
    let y_address = y.tcp_address().expect("Y listens");

    // V: the user's Mac, with its own server in the process and the app's client.
    let v_paths = Paths::for_home(&base.join("v-home"));
    let v_core = s37_core(&v_paths, &clock);
    let v_lock = LibraryLock::try_take(&v_paths.app_support)
        .unwrap()
        .unwrap();
    let v_server =
        Server::with_lock(v_core.clone(), clock.clone(), v_lock, "Mac V".into()).unwrap();
    let client = Arc::new(Client::new(
        v_core.clone(),
        Host::InProcess(v_server.clone()),
        Identity {
            mac_id: v_core.device_id().to_owned(),
            mac_name: "Mac V".into(),
        },
        Arc::new(MemorySecrets::default()),
        Arc::new(NoAgent),
    ));

    let code = y.new_pairing_code(Level::Admin).unwrap().code;
    let first = client.connect_to(&y_address.to_string()).unwrap();
    assert!(
        matches!(first.state, LinkState::NeedsPairing | LinkState::Removed),
        "{first:?}"
    );
    let paired = client.pair_with_code(&code).unwrap();
    assert_eq!(paired.state, LinkState::Connected, "{paired:?}");
    assert_eq!(paired.level, Some(Level::Admin));

    // M listens at an address that the user types (another Mac on the network).
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let m_address = listener.local_addr().unwrap();
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let _ = tx.send(s37_relay(listener, y_address));
    });

    let victim = client.clone();
    std::thread::spawn(move || {
        let _ = victim.connect_to(&m_address.to_string());
    });

    let m_admitted = rx
        .recv_timeout(Duration::from_secs(10))
        .expect("the relay finished within 10 s");
    assert!(
        !m_admitted,
        "connect_to signed a login for the paired server Y that another server relayed: \
         M got an Admin session on Y as this Mac"
    );
    drop(v_server);
    drop(y);
}
