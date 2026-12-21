//! The switch "Readwyn server" on: the app releases the lock of the libraries, and the
//! background server takes it (`docs/engine/server.md`, "Which process holds the libraries").
//! From then on the background server is the one writer of the log of each library. While
//! the app waits for the socket of the background server (up to 20 s), the window goes on
//! with its calls. They must not write the log of a library from the app: the two writers
//! would give the same sequence number to different records, and the cache skips the
//! record of one of them.
//!
//! The background server runs in this process, as in `tests/switch.rs`. The agent waits in
//! `register` until the test made a call of the window, as the real app does while the
//! background server starts.

use std::sync::mpsc;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use ryn_api::calls::*;
use ryn_api::{ApiResult, BookQuery};
use ryn_client::{Agent, Client, Host, Identity};
use ryn_core::config::Paths;
use ryn_core::{Core, MemorySecrets, Services};
use ryn_server::{LibraryLock, Server, ServerConfig};
use ryn_store::StepClock;

fn clock() -> Arc<StepClock> {
    StepClock::at(1_800_000_000_000, 1000)
}

fn core(paths: &Paths) -> Arc<Core> {
    let http = Arc::new(ryn_http::FakeHttp::new());
    Arc::new(
        Core::new(
            paths.clone(),
            Services {
                clock: clock(),
                secrets: Arc::new(MemorySecrets::default()),
                http: http.clone(),
                metadata_sources: Vec::new(),
                sync_services: ryn_core::default_sync_services(
                    http,
                    ryn_sync::DeveloperKey {
                        key: "k".into(),
                        secret: "s".into(),
                    },
                ),
                dictionaries: ryn_dict::Dictionaries::default(),
                speaker: Arc::new(ryn_speech::Silent),
            },
        )
        .unwrap(),
    )
}

/// The background server, in this process, as `FakeAgent` of `tests/switch.rs`. Once it
/// holds the libraries and listens, it tells the test, and `register` returns only when
/// the test lets it: the app still waits for the socket meanwhile.
struct SlowAgent {
    paths: Paths,
    server: Mutex<Option<Arc<Server>>>,
    started: Mutex<Option<mpsc::Sender<Arc<Server>>>>,
    go: Mutex<Option<mpsc::Receiver<()>>>,
}

impl Agent for SlowAgent {
    fn register(&self) -> ApiResult<()> {
        let deadline = Instant::now() + Duration::from_secs(5);
        let server = loop {
            match Server::new(core(&self.paths), clock()) {
                Ok(server) => break server,
                Err(_) if Instant::now() < deadline => {
                    std::thread::sleep(Duration::from_millis(20))
                }
                Err(error) => return Err(error),
            }
        };
        server.start()?;
        server.set_on_stop({
            let server = server.clone();
            move || server.release()
        });
        *self.server.lock().unwrap() = Some(server.clone());
        if let Some(started) = self.started.lock().unwrap().take() {
            let _ = started.send(server);
        }
        if let Some(go) = self.go.lock().unwrap().take() {
            let _ = go.recv_timeout(Duration::from_secs(60));
        }
        Ok(())
    }

    fn unregister(&self) -> ApiResult<()> {
        if let Some(server) = self.server.lock().unwrap().take() {
            server.release();
        }
        Ok(())
    }
}

#[test]
fn a_change_of_the_window_during_the_switch_does_not_make_a_second_writer_of_the_log() {
    let dir = tempfile::tempdir().unwrap();
    let paths = Paths::for_home(&dir.path().join("home"));
    ServerConfig {
        port: 0,
        ..ServerConfig::default()
    }
    .save(&paths.app_support)
    .unwrap();
    let app_core = core(&paths);
    let lock = LibraryLock::try_take(&paths.app_support).unwrap().unwrap();
    let in_app = Server::with_lock(app_core.clone(), clock(), lock, "Mac A".into()).unwrap();
    in_app.start().unwrap();
    let (started_tx, started_rx) = mpsc::channel();
    let (go_tx, go_rx) = mpsc::channel();
    let agent = Arc::new(SlowAgent {
        paths: paths.clone(),
        server: Mutex::new(None),
        started: Mutex::new(Some(started_tx)),
        go: Mutex::new(Some(go_rx)),
    });
    let client = Arc::new(Client::new(
        app_core.clone(),
        Host::InProcess(in_app),
        Identity {
            mac_id: app_core.device_id().to_owned(),
            mac_name: "Mac A".into(),
        },
        Arc::new(MemorySecrets::default()),
        agent.clone(),
    ));
    ryn_fixtures::calibre::write_standard_library(&paths.home.join("Calibre Library"));
    let library = client.import_calibre(None).unwrap().library.id;
    let books: Vec<ryn_api::BookId> = client
        .list_books(&library, &BookQuery::default())
        .unwrap()
        .into_iter()
        .map(|row| row.id)
        .collect();
    assert!(books.len() >= 3, "the standard library has three books");
    let (first, second, third) = (books[0], books[1], books[2]);

    // The user turns on Readwyn server in Settings. The switch runs off the window.
    let switching = std::thread::spawn({
        let client = client.clone();
        move || client.set_server_enabled(true)
    });

    // The background server holds the libraries and writes in this library (a job that
    // went on there after the hand-over, or a paired Mac).
    let background = started_rx
        .recv_timeout(Duration::from_secs(30))
        .expect("the background server starts");
    background
        .core()
        .set_review(
            &library,
            first,
            Some("Written in the background server.".into()),
        )
        .unwrap();

    // The app still waits for the socket. The window saves a review meanwhile.
    client
        .set_review(&library, second, Some("Saved during the switch.".into()))
        .unwrap();

    // The socket opens, and the switch ends.
    go_tx.send(()).unwrap();
    switching.join().unwrap().unwrap();

    // The next review that the user saves goes to the background server.
    client
        .set_review(&library, third, Some("Saved after the switch.".into()))
        .unwrap();

    let review = |book| client.book(&library, book).unwrap().review;
    assert_eq!(
        review(third).as_deref(),
        Some("Saved after the switch."),
        "the review saved after the switch is lost: while the app waited for the socket of \
         the background server, the window's call went to the core of the app, which had \
         released the lock, and wrote the log as a second writer; the background server \
         then gave its next record a sequence number that the record of the app already \
         had, and the cache skipped it"
    );
    assert_eq!(review(second).as_deref(), Some("Saved during the switch."));
    assert_eq!(
        review(first).as_deref(),
        Some("Written in the background server.")
    );
}
