//! The switch "Readwyn server" with a background server in this process: a fake agent
//! that holds the libraries and listens on the Unix socket, as `readwyn --server` does.
//! These tests check which process holds the libraries.

use std::sync::atomic::{AtomicBool, Ordering};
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

/// The background server, in this process. Like `readwyn --server`, it gives up the
/// libraries when the app asks it to stop. macOS takes some time to unregister it.
struct FakeAgent {
    paths: Paths,
    server: Mutex<Option<Arc<Server>>>,
}

impl Agent for FakeAgent {
    fn register(&self) -> ApiResult<()> {
        // The real agent waits for the lock. Another test that starts a process at the
        // same time can hold a copy of the lock for a moment, until the process starts.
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
        *self.server.lock().unwrap() = Some(server);
        Ok(())
    }

    fn unregister(&self) -> ApiResult<()> {
        std::thread::sleep(Duration::from_millis(300));
        if let Some(server) = self.server.lock().unwrap().take() {
            server.release();
        }
        Ok(())
    }
}

#[test]
fn turning_readwyn_server_off_while_the_window_reads_leaves_it_off() {
    let dir = tempfile::tempdir().unwrap();
    let paths = Paths::for_home(&dir.path().join("home"));
    ServerConfig {
        port: 0,
        ..ServerConfig::default()
    }
    .save(&paths.app_support)
    .unwrap();
    let core = core(&paths);
    let lock = LibraryLock::try_take(&paths.app_support).unwrap().unwrap();
    let server = Server::with_lock(core.clone(), clock(), lock, "Mac A".into()).unwrap();
    server.start().unwrap();
    let client = Arc::new(Client::new(
        core.clone(),
        Host::InProcess(server),
        Identity {
            mac_id: core.device_id().to_owned(),
            mac_name: "Mac A".into(),
        },
        Arc::new(MemorySecrets::default()),
        Arc::new(FakeAgent {
            paths: paths.clone(),
            server: Mutex::new(None),
        }),
    ));
    client.set_server_enabled(true).unwrap();
    assert!(client.server_status().unwrap().enabled);

    // The window asks for the libraries all the time, as it does every 2 s.
    let done = Arc::new(AtomicBool::new(false));
    let window = std::thread::spawn({
        let client = client.clone();
        let done = done.clone();
        move || {
            while !done.load(Ordering::SeqCst) {
                let _ = client.libraries();
                std::thread::sleep(Duration::from_millis(5));
            }
        }
    });

    let started = Instant::now();
    let result = client.set_server_enabled(false);
    done.store(true, Ordering::SeqCst);
    window.join().unwrap();
    result.unwrap();
    assert!(
        started.elapsed() < Duration::from_secs(5),
        "{:?}",
        started.elapsed()
    );
    let status = client.server_status().unwrap();
    assert!(!status.enabled);
    assert!(status.addresses.is_empty(), "{:?}", status.addresses);
    assert!(client.libraries().is_ok());
}

#[test]
fn the_reader_apps_follow_the_libraries_to_the_background_server() {
    let dir = tempfile::tempdir().unwrap();
    let paths = Paths::for_home(&dir.path().join("home"));
    ServerConfig {
        port: 0,
        opds_port: 0,
        ..ServerConfig::default()
    }
    .save(&paths.app_support)
    .unwrap();
    let core = core(&paths);
    let lock = LibraryLock::try_take(&paths.app_support).unwrap().unwrap();
    let server = Server::with_lock(core.clone(), clock(), lock, "Mac A".into()).unwrap();
    server.start().unwrap();
    let client = Arc::new(Client::new(
        core.clone(),
        Host::InProcess(server),
        Identity {
            mac_id: core.device_id().to_owned(),
            mac_name: "Mac A".into(),
        },
        Arc::new(MemorySecrets::default()),
        Arc::new(FakeAgent {
            paths: paths.clone(),
            server: Mutex::new(None),
        }),
    ));
    // In the app: the setting is on, but Readwyn server is off, so nothing listens.
    let added = client
        .add_reader_app("Kindle Scribe KOReader", false)
        .unwrap();
    assert_eq!(added.app.user, "kindle-scribe-koreader");
    client.set_reader_app_sharing(true).unwrap();
    let apps = client.reader_apps().unwrap();
    assert!(apps.sharing && !apps.server_enabled);
    assert!(apps.addresses.is_empty());
    assert!(!apps.listening());

    // In the background server, over the socket.
    client.set_server_enabled(true).unwrap();
    let apps = client.reader_apps().unwrap();
    assert!(apps.listening(), "{apps:?}");
    assert_eq!(apps.addresses.len(), 1, "{apps:?}");
    assert!(apps.addresses[0].starts_with("http://127.0.0.1:"));
    assert_eq!(apps.apps.len(), 1);
    client
        .set_reader_app_currently_reading(&added.app.id, true)
        .unwrap();
    assert!(client.reader_apps().unwrap().apps[0].currently_reading);
    client.remove_reader_app(&added.app.id).unwrap();
    assert!(client.reader_apps().unwrap().apps.is_empty());
    client.set_server_enabled(false).unwrap();
}

/// The process that holds the libraries stops while the app talks to it through the socket
/// (a second copy of the app quit): a call of the reader apps takes the libraries back and
/// runs in this process, as a call of the libraries does. The user never reads the path of
/// the socket and the words of the system.
#[test]
fn a_call_of_the_reader_apps_takes_the_libraries_back_after_the_server_stopped() {
    let dir = tempfile::tempdir().unwrap();
    let paths = Paths::for_home(&dir.path().join("home"));
    ServerConfig {
        port: 0,
        opds_port: 0,
        ..ServerConfig::default()
    }
    .save(&paths.app_support)
    .unwrap();
    let core = core(&paths);
    let lock = LibraryLock::try_take(&paths.app_support).unwrap().unwrap();
    let server = Server::with_lock(core.clone(), clock(), lock, "Mac A".into()).unwrap();
    server.start().unwrap();
    let agent = Arc::new(FakeAgent {
        paths: paths.clone(),
        server: Mutex::new(None),
    });
    let client = Arc::new(Client::new(
        core.clone(),
        Host::InProcess(server),
        Identity {
            mac_id: core.device_id().to_owned(),
            mac_name: "Mac A".into(),
        },
        Arc::new(MemorySecrets::default()),
        agent.clone(),
    ));
    let added = client.add_reader_app("Phone", false).unwrap();
    client.set_server_enabled(true).unwrap();
    // The other process stops without a word to this app.
    agent.server.lock().unwrap().take().unwrap().release();
    client
        .set_reader_app_currently_reading(&added.app.id, true)
        .expect("the call runs in this process after the other one stopped");
    assert!(client.reader_apps().unwrap().apps[0].currently_reading);
}

/// The job `id` as the window lists it, once `ready` holds.
fn listed_job(
    client: &Client,
    id: ryn_api::JobId,
    ready: impl Fn(&ryn_api::Job) -> bool,
) -> ryn_api::Job {
    let deadline = Instant::now() + Duration::from_secs(60);
    loop {
        let job = client
            .jobs()
            .unwrap()
            .into_iter()
            .find(|j| j.id == id)
            .expect("the list of jobs shows the import");
        if ready(&job) {
            return job;
        }
        assert!(Instant::now() < deadline, "{job:?}");
        std::thread::sleep(Duration::from_millis(10));
    }
}

#[test]
fn an_import_goes_on_in_the_background_server_after_the_switch() {
    let dir = tempfile::tempdir().unwrap();
    let paths = Paths::for_home(&dir.path().join("home"));
    ServerConfig {
        port: 0,
        ..ServerConfig::default()
    }
    .save(&paths.app_support)
    .unwrap();
    let core = core(&paths);
    let lock = LibraryLock::try_take(&paths.app_support).unwrap().unwrap();
    let server = Server::with_lock(core.clone(), clock(), lock, "Mac A".into()).unwrap();
    server.start().unwrap();
    let client = Arc::new(Client::new(
        core.clone(),
        Host::InProcess(server),
        Identity {
            mac_id: core.device_id().to_owned(),
            mac_name: "Mac A".into(),
        },
        Arc::new(MemorySecrets::default()),
        Arc::new(FakeAgent {
            paths: paths.clone(),
            server: Mutex::new(None),
        }),
    ));
    let calibre = dir.path().join("Calibre Library");
    let books = ryn_fixtures::calibre::write_standard_library(&calibre);
    let library = client.libraries().unwrap()[0].clone();

    // The import in the app brings one book, then the user turns on Readwyn server.
    core.hold_jobs(true);
    core.let_jobs_take(1);
    let job = client
        .start_import(
            Some(calibre),
            &ryn_api::ImportInto::Library(library.id.clone()),
            &[],
        )
        .unwrap();
    listed_job(&client, job.id, |j| j.done == 1);
    client.set_server_enabled(true).unwrap();

    // The window lists the same job through the socket, and it goes on to the end.
    let ended = listed_job(&client, job.id, |j| j.state != ryn_api::JobState::Running);
    assert_eq!(ended.state, ryn_api::JobState::Done, "{ended:?}");
    assert_eq!(ended.done, books.len() as u32);
    let mut ids: Vec<ryn_api::BookId> = client
        .list_books(&library.id, &ryn_api::BookQuery::default())
        .unwrap()
        .into_iter()
        .map(|row| row.id)
        .collect();
    ids.sort();
    let expected: Vec<ryn_api::BookId> =
        books.iter().map(|b| ryn_api::BookId(b.id as u64)).collect();
    assert_eq!(ids, expected, "each book of the calibre library is in once");
    client.set_server_enabled(false).unwrap();
}

#[test]
fn an_import_of_the_background_server_goes_on_in_the_app_after_the_switch_back() {
    let dir = tempfile::tempdir().unwrap();
    let paths = Paths::for_home(&dir.path().join("home"));
    ServerConfig {
        port: 0,
        ..ServerConfig::default()
    }
    .save(&paths.app_support)
    .unwrap();
    let core = core(&paths);
    let lock = LibraryLock::try_take(&paths.app_support).unwrap().unwrap();
    let server = Server::with_lock(core.clone(), clock(), lock, "Mac A".into()).unwrap();
    server.start().unwrap();
    let agent = Arc::new(FakeAgent {
        paths: paths.clone(),
        server: Mutex::new(None),
    });
    let client = Arc::new(Client::new(
        core.clone(),
        Host::InProcess(server),
        Identity {
            mac_id: core.device_id().to_owned(),
            mac_name: "Mac A".into(),
        },
        Arc::new(MemorySecrets::default()),
        agent.clone(),
    ));
    let calibre = dir.path().join("Calibre Library");
    let books = ryn_fixtures::calibre::write_standard_library(&calibre);
    let library = client.libraries().unwrap()[0].clone();
    client.set_server_enabled(true).unwrap();

    // The import in the background server brings one book, then the user turns Readwyn
    // server off.
    let background = agent
        .server
        .lock()
        .unwrap()
        .as_ref()
        .expect("the background server runs")
        .core()
        .clone();
    background.hold_jobs(true);
    background.let_jobs_take(1);
    let job = client
        .start_import(
            Some(calibre),
            &ryn_api::ImportInto::Library(library.id.clone()),
            &[],
        )
        .unwrap();
    listed_job(&client, job.id, |j| j.done == 1);
    assert_eq!(
        client.app_jobs().unwrap(),
        [],
        "a quit of the app ends no import"
    );
    client.set_server_enabled(false).unwrap();

    // The window lists the same job in the app, and it goes on to the end.
    let ended = listed_job(&client, job.id, |j| j.state != ryn_api::JobState::Running);
    assert_eq!(ended.state, ryn_api::JobState::Done, "{ended:?}");
    assert_eq!(ended.done, books.len() as u32);
    let mut ids: Vec<ryn_api::BookId> = client
        .list_books(&library.id, &ryn_api::BookQuery::default())
        .unwrap()
        .into_iter()
        .map(|row| row.id)
        .collect();
    ids.sort();
    let expected: Vec<ryn_api::BookId> =
        books.iter().map(|b| ryn_api::BookId(b.id as u64)).collect();
    assert_eq!(ids, expected, "each book of the calibre library is in once");
}

/// After an update of the app, the background server of the build before still runs. The
/// app starts it again: the agent runs the binary of the new build, and Readwyn server
/// stays on.
#[test]
fn the_app_starts_a_background_server_of_another_build_again() {
    let dir = tempfile::tempdir().unwrap();
    let paths = Paths::for_home(&dir.path().join("home"));
    ServerConfig {
        enabled: true,
        port: 0,
        ..ServerConfig::default()
    }
    .save(&paths.app_support)
    .unwrap();
    let agent = Arc::new(FakeAgent {
        paths: paths.clone(),
        server: Mutex::new(None),
    });
    agent.register().unwrap();
    let old = agent.server.lock().unwrap().clone().unwrap();
    old.set_build("0.0.9+older");
    let core = core(&paths);
    let identity = Identity {
        mac_id: core.device_id().to_owned(),
        mac_name: "Mac A".into(),
    };
    let wired = ryn_client::running_server(&core, &identity).expect("the background server runs");
    let client = Client::new(
        core,
        Host::Socket(wired),
        identity,
        Arc::new(MemorySecrets::default()),
        agent.clone(),
    );
    assert!(client.restart_server_of_another_build().unwrap());
    let new = agent.server.lock().unwrap().clone().unwrap();
    assert!(!Arc::ptr_eq(&old, &new), "a new background server runs");
    assert!(!old.holds_libraries());
    assert!(client.in_process().is_none());
    assert!(client.server_status().unwrap().enabled);
    assert!(!client.libraries().unwrap().is_empty());
    // The new background server has the build of the app: it stays.
    assert!(!client.restart_server_of_another_build().unwrap());
    assert!(Arc::ptr_eq(
        &new,
        agent.server.lock().unwrap().as_ref().unwrap()
    ));
}

/// Sharing pauses on a network that the user did not share on. The start of a background
/// server of another build again is no choice of the user: sharing stays paused there.
#[test]
fn a_restart_of_the_background_server_shares_on_no_new_network() {
    if ryn_server::network_marks::attached().is_empty() {
        ryn_test_rules::skip("this computer is on no network: the test does not run");
        return;
    }
    let dir = tempfile::tempdir().unwrap();
    let paths = Paths::for_home(&dir.path().join("home"));
    let home = vec!["the network at home".to_owned()];
    ServerConfig {
        enabled: true,
        listen: ryn_api::ListenAddress::AllNetworks,
        port: 0,
        shared_networks: home.clone(),
        ..ServerConfig::default()
    }
    .save(&paths.app_support)
    .unwrap();
    let agent = Arc::new(FakeAgent {
        paths: paths.clone(),
        server: Mutex::new(None),
    });
    agent.register().unwrap();
    let old = agent.server.lock().unwrap().clone().unwrap();
    old.set_build("0.0.9+older");
    old.check_networks();
    assert!(old.network_paused(), "this network is not the one at home");
    let core = core(&paths);
    let identity = Identity {
        mac_id: core.device_id().to_owned(),
        mac_name: "Mac A".into(),
    };
    let wired = ryn_client::running_server(&core, &identity).expect("the background server runs");
    let client = Client::new(
        core,
        Host::Socket(wired),
        identity,
        Arc::new(MemorySecrets::default()),
        agent.clone(),
    );
    assert!(client.restart_server_of_another_build().unwrap());
    assert_eq!(
        ServerConfig::load(&paths.app_support).shared_networks,
        home,
        "the user shared on no other network"
    );
    let status = client.server_status().unwrap();
    assert!(status.enabled);
    assert!(status.network_paused, "sharing stays paused");
    assert!(status.addresses.is_empty(), "{:?}", status.addresses);
    let new = agent.server.lock().unwrap().clone().unwrap();
    assert_eq!(new.tcp_address(), None, "no other device can connect");
}
