use std::path::PathBuf;
use std::sync::Arc;

use ryn_api::calls::*;
use ryn_api::{BookId, Level, LibraryId, LinkState};
use ryn_client::offline::{Offline, Queued};
use ryn_client::{Client, Host, NoAgent};
use ryn_core::config::Paths;
use ryn_core::{Core, SecretStore, Services};
use ryn_fixtures::BookSpec;
use ryn_http::FakeHttp;
use ryn_protocol::keys::HybridKey;
use ryn_server::{Server, ServerConfig};
use ryn_store::StepClock;
use ryn_test_rules::ports::port_to_use_again;

use crate::one_computer::{self, Home};

/// Before the real time of each run: a change that waits here has the real time of its save, and
/// the other computer takes it only if it is later than its own change.
pub const NOW: i64 = 1_700_000_000_000;

/// No cover: a cover costs more than the rest of an import.
pub fn small_book(title: &str) -> BookSpec {
    let mut spec = BookSpec::new(title, "Ann Author");
    let chapter = |name: &str| {
        let text = |n: u32| format!("Paragraph {n} of the {name} chapter, long enough to read.");
        (1..=4).map(text).collect::<Vec<String>>()
    };
    spec.chapters = vec![chapter("first"), chapter("second")];
    spec
}

type Change = Arc<dyn Fn(&mut Services) + Send + Sync>;

pub struct Computer {
    home: Arc<Home>,
    pub server: Arc<Server>,
    pub client: Arc<Client>,
    change: Change,
}

impl Computer {
    pub fn new() -> Computer {
        Computer::with_clock(&StepClock::at(NOW, 1000))
    }

    pub fn with_clock(clock: &Arc<StepClock>) -> Computer {
        Computer::in_dir(tempfile::tempdir().unwrap(), clock)
    }

    pub fn in_dir(dir: tempfile::TempDir, clock: &Arc<StepClock>) -> Computer {
        Computer::of(home(dir, clock), Arc::new(|_| {}))
    }

    pub fn with_id(id: &str) -> Computer {
        let home = home(tempfile::tempdir().unwrap(), &StepClock::at(NOW, 1000));
        std::fs::write(home.paths.device_id_file(), id).unwrap();
        let computer = Computer::of(home, Arc::new(|_| {}));
        assert_eq!(computer.server.core().device_id(), id);
        computer
    }

    pub fn with_services(change: impl Fn(&mut Services) + Send + Sync + 'static) -> Computer {
        let home = home(tempfile::tempdir().unwrap(), &StepClock::at(NOW, 1000));
        Computer::of(home, Arc::new(change))
    }

    fn of(home: Arc<Home>, change: Change) -> Computer {
        let server = home.server_of(core(&home, &change));
        let client = Arc::new(home.client(server.clone(), Arc::new(NoAgent)));
        Computer {
            home,
            server,
            client,
            change,
        }
    }

    pub fn start_again(&mut self) {
        self.start_with(|| ());
    }

    /// `change` runs while the app is closed.
    pub fn start_with(&mut self, change: impl FnOnce()) {
        self.server.release();
        change();
        self.server = self.home.server_of(self.another_core());
        self.client = Arc::new(self.another_client());
    }

    pub fn quit(self) -> impl FnOnce() -> Computer {
        let Computer {
            home,
            server,
            client,
            change,
        } = self;
        server.release();
        drop((client, server));
        || Computer::of(home, change)
    }

    pub fn paths(&self) -> &Paths {
        &self.home.paths
    }

    pub fn another_client(&self) -> Client {
        self.home.client(self.server.clone(), Arc::new(NoAgent))
    }

    #[cfg(target_os = "linux")]
    pub fn app_beside_the_server(&self) -> Arc<ryn_client::Wired> {
        let core = self.another_core();
        let identity = self.home.identity(&core);
        ryn_client::running_server(&core, &identity).expect("the server runs")
    }

    pub fn client_beside_the_server(&self) -> Client {
        let core = self.another_core();
        let identity = self.home.identity(&core);
        let wired = ryn_client::running_server(&core, &identity).expect("the server runs");
        let secrets = self.home.secrets.clone();
        Client::new(
            core,
            Host::Socket(wired),
            identity,
            secrets,
            Arc::new(NoAgent),
        )
    }

    pub fn another_core(&self) -> Arc<Core> {
        core(&self.home, &self.change)
    }

    pub fn library_with(&self, spec: &BookSpec) -> (LibraryId, BookId) {
        let library = self.client.create_library("Books").unwrap().id;
        let book = self.add(&library, spec);
        (library, book)
    }

    pub fn add(&self, library: &LibraryId, spec: &BookSpec) -> BookId {
        let file = self.paths().home.join(format!("{}.epub", spec.title));
        std::fs::write(&file, ryn_fixtures::books::epub(spec)).unwrap();
        let report = self.client.add_books(library, &[file]).unwrap();
        assert_eq!(report.added.len(), 1, "{report:?}");
        report.added[0]
    }

    pub fn pair_with(&self, other: &Computer, level: Level) {
        let address = other.server.tcp_address().unwrap().to_string();
        self.pair_at(&address, other, level);
    }

    pub fn pair_at(&self, address: &str, other: &Computer, level: Level) {
        let code = other.client.new_pairing_code(level).unwrap();
        let connection = self.client.connect_to(address).unwrap();
        assert_eq!(connection.state, LinkState::NeedsPairing, "{connection:?}");
        let connection = self.client.pair_with_code(&code.code).unwrap();
        assert_eq!(connection.state, LinkState::Connected, "{connection:?}");
    }

    pub fn pairing_key(&self, id: &str) -> Option<String> {
        self.home.secrets.get(&format!("server-key:{id}")).unwrap()
    }

    pub fn store_pairing_with(&self, id: &str) -> String {
        let of_this_mac: serde_json::Value =
            serde_json::from_str(&HybridKey::generate().secret()).unwrap();
        let of_the_server = HybridKey::generate().public();
        let key = serde_json::json!({
            "mac": of_this_mac,
            "server": { "key": of_the_server, "name": "Paired Mac" },
        });
        let name = format!("server-key:{id}");
        self.home.secrets.set(&name, &key.to_string()).unwrap();
        key.to_string()
    }

    pub fn queue_for(&self, other: &Computer) -> Vec<Queued> {
        self.offline_of(other.server.core().device_id()).queued()
    }

    pub fn offline_of(&self, server_id: &str) -> Offline {
        let offline = Offline::new(self.paths().app_support.join("Offline"));
        offline.set_server(Some(server_id));
        offline
    }

    pub fn go_away(&self) -> Away<'_> {
        let port = self.server.tcp_address().unwrap().port();
        self.server.release();
        Away {
            computer: self,
            port,
        }
    }

    pub fn mount(&self, name: &str) -> PathBuf {
        self.paths().mount_roots[0].join(name)
    }
}

pub struct Away<'a> {
    computer: &'a Computer,
    port: u16,
}

impl Away<'_> {
    pub fn come_back(self) -> Arc<Server> {
        let home = &self.computer.home;
        on_port(self.port).save(&home.paths.app_support).unwrap();
        home.server_of(self.computer.server.core().clone())
    }
}

fn home(dir: tempfile::TempDir, clock: &Arc<StepClock>) -> Arc<Home> {
    Home::in_dir(dir, &on_port(port_to_use_again()), clock)
}

fn core(home: &Home, change: &Change) -> Arc<Core> {
    let http = Arc::new(FakeHttp::new());
    let mut services = one_computer::services(home.clock.clone(), home.secrets.clone(), http);
    change(&mut services);
    Arc::new(Core::new(home.paths.clone(), services).unwrap())
}

fn on_port(port: u16) -> ServerConfig {
    ServerConfig {
        enabled: true,
        port,
        ..ServerConfig::default()
    }
}

pub fn is_connected(client: &Client) -> bool {
    client.check_connection().unwrap().state == LinkState::Connected
}
