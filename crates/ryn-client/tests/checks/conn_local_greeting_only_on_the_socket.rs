// A greeting with `local: true` lets the Mac in without a key: the server of this Mac
// sends it only on its Unix socket, to the same user (`docs/engine/server.md`). A device at an
// address that the user typed that greets with `local: true` over TCP does not get
// `Opening::Local`, and no call goes to it: it must pair first.

use std::net::{TcpListener, TcpStream};
use std::sync::{Arc, Mutex, mpsc};
use std::time::Duration;

use ryn_api::Level;
use ryn_api::calls::*;
use ryn_api::server::LinkState;
use ryn_client::{Client, Endpoint, Host, Identity, Link, NoAgent};
use ryn_core::config::Paths;
use ryn_core::{Core, MemorySecrets, Services};
use ryn_protocol::wire::{
    Admission, Call, Greeting, Hello, MacStatus, Opening, PROTOCOL, Reply, read_frame, write_frame,
};
use ryn_server::{LibraryLock, Server};
use ryn_store::StepClock;

/// A server ID that this Mac never paired with: it has no pinned key here.
const NEW_SERVER_ID: &str = "local-greeting-new-server";

/// One connection of the device: it proves its own key, greets with `local: true`,
/// admits any opening as Admin, and answers every call with `null`. Each opening and each
/// call that it gets goes into `frames`.
fn serve_local_greeting(stream: TcpStream, frames: Arc<Mutex<Vec<String>>>) -> std::io::Result<()> {
    stream.set_read_timeout(Some(Duration::from_secs(10)))?;
    let (mut read, mut write) = crate::fake::tls(stream, NEW_SERVER_ID)?;
    let _ = read_frame::<Hello>(&mut read)?;
    let greeting = Greeting {
        protocol: PROTOCOL,
        server_id: NEW_SERVER_ID.into(),
        server_name: "Typed Address".into(),
        status: MacStatus::Paired,
        local: true,
        version: String::new(),
        platform: String::new(),
        headless: false,
        build: String::new(),
    };
    write_frame(&mut write, &greeting, &[])?;
    let (opening, _) = read_frame::<Opening>(&mut read)?;
    frames.lock().unwrap().push(format!("opening {opening:?}"));
    write_frame(
        &mut write,
        &Admission::Welcome {
            level: Level::Admin,
        },
        &[],
    )?;
    loop {
        let (call, _) = read_frame::<Call>(&mut read)?;
        frames
            .lock()
            .unwrap()
            .push(serde_json::to_string(&call).unwrap_or_default());
        write_frame(&mut write, &Reply::Ok(serde_json::Value::Null), &[])?;
    }
}

/// Starts the device on 127.0.0.1. Gives its address and the frames that it gets.
fn device() -> (String, Arc<Mutex<Vec<String>>>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap().to_string();
    let frames = Arc::new(Mutex::new(Vec::<String>::new()));
    let got = frames.clone();
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(stream) = stream else { return };
            let frames = got.clone();
            std::thread::spawn(move || {
                let _ = serve_local_greeting(stream, frames);
            });
        }
    });
    (address, frames)
}

#[test]
fn sec_a_local_greeting_over_tcp_opens_no_link() {
    let (address, frames) = device();
    let identity = Identity {
        mac_id: "local-greeting-mac".into(),
        mac_name: "Mac B".into(),
    };
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let outcome = Link::open(&Endpoint::Tcp(address), &identity, None)
            .map(|link| link.welcome.level)
            .map_err(|failure| format!("{failure:?}"));
        let _ = tx.send(outcome);
    });
    let outcome = rx
        .recv_timeout(Duration::from_secs(10))
        .expect("Link::open returns within 10 s");
    std::thread::sleep(Duration::from_millis(200));
    assert!(
        outcome.is_err(),
        "a device at a typed address that greeted with `local: true` got a link at the \
         level {outcome:?} without a pairing"
    );
    let frames = frames.lock().unwrap().clone();
    assert!(
        frames.is_empty(),
        "a device that greeted with `local: true` over TCP got frames: {frames:?}"
    );
}

#[test]
fn sec_a_local_greeting_over_tcp_does_not_connect_the_app() {
    let dir = tempfile::Builder::new()
        .prefix(&format!("ryn-sec-local-greeting-{}-", std::process::id()))
        .tempdir_in(std::env::temp_dir())
        .unwrap();
    let (address, frames) = device();
    let paths = Paths::for_home(&dir.path().join("home"));
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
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
        let server = Server::with_lock(core.clone(), clock, lock, "This Mac".into()).unwrap();
        let client = Client::new(
            core.clone(),
            Host::InProcess(server),
            Identity {
                mac_id: core.device_id().to_owned(),
                mac_name: "This Mac".into(),
            },
            Arc::new(MemorySecrets::default()),
            Arc::new(NoAgent),
        );
        let state = client
            .connect_to(&address)
            .map(|connection| connection.state);
        let _ = tx.send(state);
        // The client stays alive until the test ends.
        std::thread::sleep(Duration::from_secs(30));
        drop(client);
    });
    let state = rx
        .recv_timeout(Duration::from_secs(20))
        .expect("connect_to returns within 20 s");
    std::thread::sleep(Duration::from_millis(200));
    assert_ne!(
        state.as_ref().ok(),
        Some(&LinkState::Connected),
        "the app connected to a device at a typed address that greeted with `local: true`"
    );
    let frames = frames.lock().unwrap().clone();
    assert!(
        frames.is_empty(),
        "a device that greeted with `local: true` over TCP got frames: {frames:?}"
    );
}
