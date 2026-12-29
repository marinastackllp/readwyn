use std::sync::mpsc::{Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use ryn_api::ApiResult;
use ryn_client::{Agent, Client, Host, Identity};
use ryn_core::config::Paths;
use ryn_core::{Core, MemorySecrets, Services};
use ryn_http::FakeHttp;
use ryn_server::{LibraryLock, Server, ServerConfig};
use ryn_store::{Clock, StepClock};

/// A bounded wait for an event that comes. Only a fault reaches its end.
pub const WAIT: Duration = Duration::from_secs(30);

/// A bounded wait for an event that must not come. Only a fault ends it early.
pub const NOT_YET: Duration = Duration::from_millis(100);

pub fn services(
    clock: Arc<dyn Clock>,
    secrets: Arc<MemorySecrets>,
    http: Arc<FakeHttp>,
) -> Services {
    Services {
        clock,
        secrets,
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
    }
}

/// The files of a computer. The app and the background server each open them as their own process
/// does.
pub struct Home {
    _dir: tempfile::TempDir,
    pub paths: Paths,
    pub clock: Arc<StepClock>,
    pub secrets: Arc<MemorySecrets>,
}

impl Home {
    pub fn new(config: &ServerConfig) -> Arc<Home> {
        Home::with_clock(config, &StepClock::at(1_800_000_000_000, 1000))
    }

    pub fn with_clock(config: &ServerConfig, clock: &Arc<StepClock>) -> Arc<Home> {
        let dir = tempfile::tempdir().unwrap();
        let mut paths = Paths::for_home(&dir.path().join("home"));
        paths.mount_roots = vec![dir.path().join("Volumes")];
        std::fs::create_dir_all(&paths.mount_roots[0]).unwrap();
        config.save(&paths.app_support).unwrap();
        Arc::new(Home {
            _dir: dir,
            paths,
            clock: clock.clone(),
            secrets: Arc::default(),
        })
    }

    pub fn core(&self) -> Arc<Core> {
        let http = Arc::new(FakeHttp::new());
        let services = services(self.clock.clone(), self.secrets.clone(), http);
        Arc::new(Core::new(self.paths.clone(), services).unwrap())
    }

    pub fn server(&self) -> Arc<Server> {
        self.server_of(self.core())
    }

    pub fn server_of(&self, core: Arc<Core>) -> Arc<Server> {
        // Another test that starts a process at the same time can hold a copy of the lock for a
        // moment.
        let deadline = Instant::now() + Duration::from_secs(5);
        let lock = loop {
            match LibraryLock::try_take(&self.paths.app_support).unwrap() {
                Some(lock) => break lock,
                None => assert!(Instant::now() < deadline, "the lock stays taken"),
            }
            std::thread::sleep(Duration::from_millis(5));
        };
        let server = Server::with_lock(core, self.clock.clone(), lock, "Mac A".into()).unwrap();
        server.start().unwrap();
        server
    }

    pub fn identity(&self, core: &Core) -> Identity {
        Identity {
            mac_id: core.device_id().to_owned(),
            mac_name: "Mac A".into(),
        }
    }

    pub fn client(&self, server: Arc<Server>, agent: Arc<dyn Agent>) -> Client {
        let core = server.core().clone();
        let identity = self.identity(&core);
        let host = Host::InProcess(server);
        Client::new(core, host, identity, self.secrets.clone(), agent)
    }

    /// The app, which holds the libraries, and the background server that can take them.
    pub fn app(self: &Arc<Home>) -> (Arc<Client>, Arc<Background>) {
        let background = Background::of(self);
        let client = self.client(self.server(), background.clone());
        (Arc::new(client), background)
    }
}

type Gate<T> = Mutex<Option<(Sender<T>, Receiver<()>)>>;

/// It runs the background server in the process of the test. A test can hold each step of a switch
/// at its gate.
pub struct Background {
    home: Arc<Home>,
    pub server: Mutex<Option<Arc<Server>>>,
    pub started: Gate<Arc<Server>>,
    pub stopping: Gate<()>,
    pub stopped: Gate<()>,
}

pub fn hold<T>(gate: &Gate<T>) -> (Receiver<T>, Sender<()>) {
    let ((reached, reaches), (go, goes)) = (std::sync::mpsc::channel(), std::sync::mpsc::channel());
    *gate.lock().unwrap() = Some((reached, goes));
    (reaches, go)
}

fn pass<T>(gate: &Gate<T>, value: T) {
    let held = gate.lock().unwrap().take();
    if let Some((reached, goes)) = held {
        let _ = reached.send(value);
        let _ = goes.recv_timeout(2 * WAIT);
    }
}

impl Background {
    pub fn of(home: &Arc<Home>) -> Arc<Background> {
        Arc::new(Background {
            home: home.clone(),
            server: Mutex::default(),
            started: Mutex::default(),
            stopping: Mutex::default(),
            stopped: Mutex::default(),
        })
    }

    pub fn running(&self) -> Arc<Server> {
        let server = self.server.lock().unwrap().clone();
        server.expect("the background server runs")
    }
}

impl Agent for Background {
    fn register(&self) -> ApiResult<()> {
        let server = self.home.server();
        server.set_on_stop({
            let server = server.clone();
            move || server.release()
        });
        *self.server.lock().unwrap() = Some(server.clone());
        pass(&self.started, server);
        Ok(())
    }

    fn unregister(&self) -> ApiResult<()> {
        pass(&self.stopping, ());
        if let Some(server) = self.server.lock().unwrap().take() {
            server.release();
        }
        pass(&self.stopped, ());
        Ok(())
    }
}
