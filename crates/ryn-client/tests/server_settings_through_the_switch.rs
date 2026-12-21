//! A change of the settings of the server during the switch "Readwyn server" (`docs/engine/server.md`,
//! "Which process holds the libraries"): the process that takes the libraries reads
//! `reader-apps.json`, `macs.json`, and the settings once, when it takes them, and keeps
//! them in memory. A change that the window makes while the switch runs must reach that
//! process: a reader app that the owner removes must lose its access to the catalogue.
//!
//! The background server runs in this process, as in `tests/switch_calls_of_the_window.rs`.
//! The agent waits in `register` (switch on) or in `unregister` (switch off) until the
//! test made the call of the window, as the real switch does while the other process
//! starts or stops.

use std::sync::mpsc;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use ryn_api::ApiResult;
use ryn_api::calls::*;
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

/// A point of the switch where the agent waits: it tells the test that it got there, and
/// goes on when the test lets it.
type Gate<T> = Mutex<Option<(mpsc::Sender<T>, mpsc::Receiver<()>)>>;

/// The background server, in this process. `register` returns once the server holds the
/// libraries and listens; `unregister` returns after the server gave them up. Each can
/// wait at its gate.
struct SlowAgent {
    paths: Paths,
    server: Mutex<Option<Arc<Server>>>,
    started: Gate<Arc<Server>>,
    stopping: Gate<()>,
}

impl SlowAgent {
    fn new(paths: &Paths) -> SlowAgent {
        SlowAgent {
            paths: paths.clone(),
            server: Mutex::new(None),
            started: Mutex::new(None),
            stopping: Mutex::new(None),
        }
    }
}

fn wait_at<T>(gate: &Gate<T>, value: T) {
    if let Some((reached, go)) = gate.lock().unwrap().take() {
        let _ = reached.send(value);
        let _ = go.recv_timeout(Duration::from_secs(60));
    }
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
        wait_at(&self.started, server);
        Ok(())
    }

    fn unregister(&self) -> ApiResult<()> {
        wait_at(&self.stopping, ());
        if let Some(server) = self.server.lock().unwrap().take() {
            server.release();
        }
        Ok(())
    }
}

/// A client whose app holds the libraries, with the setting "Readwyn server" off.
fn client_in_the_app(paths: &Paths, agent: Arc<SlowAgent>) -> Arc<Client> {
    ServerConfig {
        port: 0,
        ..ServerConfig::default()
    }
    .save(&paths.app_support)
    .unwrap();
    let app_core = core(paths);
    let lock = LibraryLock::try_take(&paths.app_support).unwrap().unwrap();
    let in_app = Server::with_lock(app_core.clone(), clock(), lock, "Mac A".into()).unwrap();
    in_app.start().unwrap();
    Arc::new(Client::new(
        app_core.clone(),
        Host::InProcess(in_app),
        Identity {
            mac_id: app_core.device_id().to_owned(),
            mac_name: "Mac A".into(),
        },
        Arc::new(MemorySecrets::default()),
        agent,
    ))
}

/// Removes reader app `id` from the window while the switch waits at its gate, then lets
/// the switch go on and end. The call can return during the switch, or wait for its end.
fn remove_during_the_switch(
    client: &Arc<Client>,
    id: &str,
    go: mpsc::Sender<()>,
    switching: std::thread::JoinHandle<ApiResult<()>>,
) -> ApiResult<()> {
    let (removed_tx, removed_rx) = mpsc::channel();
    let removing = std::thread::spawn({
        let client = client.clone();
        let id = id.to_owned();
        move || {
            let result = client.remove_reader_app(&id);
            let _ = removed_tx.send(());
            result
        }
    });
    let _ = removed_rx.recv_timeout(Duration::from_secs(5));
    go.send(()).unwrap();
    switching.join().unwrap().unwrap();
    removing.join().unwrap()
}

#[test]
fn a_reader_app_removed_during_the_switch_loses_its_access_to_the_background_server() {
    let dir = tempfile::tempdir().unwrap();
    let paths = Paths::for_home(&dir.path().join("home"));
    let agent = Arc::new(SlowAgent::new(&paths));
    let client = client_in_the_app(&paths, agent.clone());

    // The owner added a reader app earlier, in Settings › Reader apps.
    let added = client.add_reader_app("KOReader", false).unwrap();
    let (app, password) = (added.app, added.password);

    // The owner turns on Readwyn server. The switch runs off the window.
    let (started_tx, started_rx) = mpsc::channel();
    let (go_tx, go_rx) = mpsc::channel();
    *agent.started.lock().unwrap() = Some((started_tx, go_rx));
    let switching = std::thread::spawn({
        let client = client.clone();
        move || client.set_server_enabled(true)
    });

    // The background server holds the libraries; the app still waits for its socket.
    let background = started_rx
        .recv_timeout(Duration::from_secs(30))
        .expect("the background server starts");
    assert!(
        background.reader_apps().apps.iter().any(|a| a.id == app.id),
        "the background server read the reader app when it took the libraries"
    );

    // Meanwhile the owner presses Remove… on the reader app.
    remove_during_the_switch(&client, &app.id, go_tx, switching)
        .expect("the window says that the reader app is removed");

    // Settings › Reader apps, now through the background server.
    let listed = client.reader_apps().unwrap();
    assert!(
        !listed.apps.iter().any(|a| a.id == app.id),
        "the reader app that I removed during the switch to Readwyn server is still in the \
         list of the background server"
    );
    assert!(
        background
            .sign_in_reader_app(&app.user, &password)
            .is_none(),
        "the reader app that I removed during the switch to Readwyn server still signs in \
         to the catalogue of the background server with its old password"
    );
}

#[test]
fn a_reader_app_removed_during_the_switch_back_loses_its_access_to_the_app() {
    let dir = tempfile::tempdir().unwrap();
    let paths = Paths::for_home(&dir.path().join("home"));
    let agent = Arc::new(SlowAgent::new(&paths));
    let client = client_in_the_app(&paths, agent.clone());
    client.set_server_enabled(true).unwrap();

    // The owner added a reader app while the background server held the libraries.
    let added = client.add_reader_app("KOReader", false).unwrap();
    let (app, password) = (added.app, added.password);

    // The owner turns off Readwyn server. The background server gave up the libraries;
    // the app does not hold them yet.
    let (stopping_tx, stopping_rx) = mpsc::channel();
    let (go_tx, go_rx) = mpsc::channel();
    *agent.stopping.lock().unwrap() = Some((stopping_tx, go_rx));
    let switching = std::thread::spawn({
        let client = client.clone();
        move || client.set_server_enabled(false)
    });
    stopping_rx
        .recv_timeout(Duration::from_secs(30))
        .expect("the background server stops");

    // Meanwhile the owner presses Remove… on the reader app.
    remove_during_the_switch(&client, &app.id, go_tx, switching)
        .expect("the reader app is removed in the process that holds the libraries");

    // Settings › Reader apps, now in the app.
    let in_app = client
        .in_process()
        .expect("the app holds the libraries again");
    assert!(
        !client
            .reader_apps()
            .unwrap()
            .apps
            .iter()
            .any(|a| a.id == app.id),
        "the reader app that I removed during the switch back is still in the list of the app"
    );
    assert!(
        in_app.sign_in_reader_app(&app.user, &password).is_none(),
        "the reader app that I removed during the switch back still signs in to the \
         catalogue of the app"
    );
}
