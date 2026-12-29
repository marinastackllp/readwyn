use std::sync::Arc;
use std::time::{Duration, Instant};

use ryn_client::{Agent, Client, Host, Identity};
use ryn_core::config::Paths;
use ryn_core::{Core, MemorySecrets, Services};
use ryn_http::FakeHttp;
use ryn_server::{LibraryLock, Server, ServerConfig};
use ryn_store::{Clock, StepClock};

/// A bounded wait for an event that comes. Only a fault reaches its end.
pub const WAIT: Duration = Duration::from_secs(30);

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

pub struct Home {
    _dir: tempfile::TempDir,
    pub paths: Paths,
    pub clock: Arc<StepClock>,
    pub secrets: Arc<MemorySecrets>,
}

impl Home {
    pub fn in_dir(
        dir: tempfile::TempDir,
        config: &ServerConfig,
        clock: &Arc<StepClock>,
    ) -> Arc<Home> {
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
}
