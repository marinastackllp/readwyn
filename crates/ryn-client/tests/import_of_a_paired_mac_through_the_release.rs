//! An import that a paired Mac started on the server reads the calibre library that the
//! Mac uploaded (`docs/engine/server.md`, "Files of another server"). When the server releases
//! the libraries (the user turns Readwyn server off), the import must go on in the process
//! that takes them next, as every job that the user did not stop does (`docs/engine/server.md`,
//! "Which process holds the libraries").
//!
//! Two Macs in one process, as in `tests/offline_copy_follows_another_mac.rs`: Mac A holds
//! the library, and Mac B pairs with it over TCP on 127.0.0.1.

use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};

use ryn_api::calls::*;
use ryn_api::{BookId, BookQuery, ImportInto, Job, JobId, JobState, Level, LinkState};
use ryn_client::{Client, Host, Identity, NoAgent};
use ryn_core::config::Paths;
use ryn_core::{Core, MemorySecrets, Services};
use ryn_server::{LibraryLock, Server, ServerConfig};
use ryn_store::StepClock;

fn clock() -> Arc<StepClock> {
    StepClock::at(1_800_000_000_000, 1000)
}

struct Mac {
    _dir: tempfile::TempDir,
    paths: Paths,
    server: Arc<Server>,
    client: Client,
}

fn core(paths: &Paths) -> Arc<Core> {
    Arc::new(
        Core::new(
            paths.clone(),
            Services {
                clock: clock(),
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

impl Mac {
    fn new(name: &str) -> Mac {
        let dir = tempfile::tempdir().unwrap();
        let mut paths = Paths::for_home(&dir.path().join("home"));
        paths.mount_roots = vec![dir.path().join("Volumes")];
        std::fs::create_dir_all(&paths.mount_roots[0]).unwrap();
        ServerConfig {
            enabled: true,
            port: 0,
            ..ServerConfig::default()
        }
        .save(&paths.app_support)
        .unwrap();
        let core = core(&paths);
        let lock = LibraryLock::try_take(&paths.app_support).unwrap().unwrap();
        let server = Server::with_lock(core.clone(), clock(), lock, name.to_owned()).unwrap();
        server.start().unwrap();
        let client = Client::new(
            core.clone(),
            Host::InProcess(server.clone()),
            Identity {
                mac_id: core.device_id().to_owned(),
                mac_name: name.to_owned(),
            },
            Arc::new(MemorySecrets::default()),
            Arc::new(NoAgent),
        );
        Mac {
            _dir: dir,
            paths,
            server,
            client,
        }
    }

    fn address(&self) -> String {
        self.server.tcp_address().unwrap().to_string()
    }

    fn pair_with(&self, other: &Mac, level: Level) {
        let code = other.client.new_pairing_code(level).unwrap();
        self.client.connect_to(&other.address()).unwrap();
        let connection = self.client.pair_with_code(&code.code).unwrap();
        assert_eq!(connection.state, LinkState::Connected, "{connection:?}");
    }
}

fn wait_for(core: &Core, id: JobId, what: &str, ready: impl Fn(&Job) -> bool) -> Job {
    let deadline = Instant::now() + Duration::from_secs(60);
    loop {
        let job = core
            .jobs()
            .unwrap()
            .into_iter()
            .find(|j| j.id == id)
            .unwrap_or_else(|| panic!("the job {id:?} is not in the list"));
        if ready(&job) {
            return job;
        }
        assert!(Instant::now() < deadline, "{what}: {job:?}");
        std::thread::sleep(Duration::from_millis(10));
    }
}

#[test]
fn an_import_of_a_paired_mac_goes_on_after_the_release() {
    let a = Mac::new("Sid's iMac");
    let b = Mac::new("Sid's MacBook");
    let library = a.client.libraries().unwrap()[0].id.clone();
    b.pair_with(&a, Level::Admin);

    // On the MacBook, the user imports the calibre library of the MacBook into the library
    // of the iMac. The MacBook uploads the folder, and the server of the iMac imports it.
    let source: PathBuf = b.paths.home.join("Calibre Library");
    let books = ryn_fixtures::calibre::write_standard_library(&source);
    let mut expected: Vec<BookId> = books.iter().map(|b| BookId(b.id as u64)).collect();
    expected.sort();
    a.server.core().hold_jobs(true);
    a.server.core().let_jobs_take(1);
    let job = b
        .client
        .start_import(Some(source), &ImportInto::Library(library.clone()), &[])
        .unwrap();
    wait_for(
        a.server.core(),
        job.id,
        "the first book did not arrive",
        |j| j.done == 1,
    );

    // On the iMac, the user turns Readwyn server off: the server releases the libraries,
    // and the app takes them (a new process with its own core).
    a.server.release();
    let lock = LibraryLock::try_take(&a.paths.app_support)
        .unwrap()
        .expect("no other process holds the libraries");
    let app = Server::with_lock(core(&a.paths), clock(), lock, "Sid's iMac".into()).unwrap();

    let ended = wait_for(app.core(), job.id, "the import did not end", |j| {
        j.state != JobState::Running
    });
    assert_eq!(
        ended.state,
        JobState::Done,
        "the import of the MacBook did not go on in the app: the process that took the \
         libraries removed the upload folders of the paired Macs before it started the \
         handed job, and the job could not read the calibre library again: {ended:?}"
    );
    let mut ids: Vec<BookId> = app
        .core()
        .list_books(&library, &BookQuery::default())
        .unwrap()
        .into_iter()
        .map(|row| row.id)
        .collect();
    ids.sort();
    assert_eq!(ids, expected, "each book of the calibre library is in once");
}
