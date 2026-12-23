//! A book stays open in the reader while the libraries move to another process, and its
//! reading time goes on there (`docs/reading/time.md`, "Where the time comes from"): the
//! switch "Readwyn server" on and off, and the server of a paired Mac that starts again.
//!
//! Each process has a core of its own on the same folders, as in the app. All cores read one
//! clock, which moves only when a test moves it.

use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use ryn_api::calls::*;
use ryn_api::{ApiResult, BookId, BookQuery, Level, LibraryId, LinkState, ReadingPosition};
use ryn_client::{Agent, Client, Host, Identity, NoAgent};
use ryn_core::config::Paths;
use ryn_core::{Core, MemorySecrets, Services};
use ryn_server::{LibraryLock, Server, ServerConfig};
use ryn_store::StepClock;

const T0: i64 = 1_800_000_000_000;

fn core(paths: &Paths, clock: &Arc<StepClock>, secrets: &Arc<MemorySecrets>) -> Arc<Core> {
    let http = Arc::new(ryn_http::FakeHttp::new());
    Arc::new(
        Core::new(
            paths.clone(),
            Services {
                clock: clock.clone(),
                secrets: secrets.clone(),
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

/// One computer: its folders, and its secrets, which every process of it reads.
struct Mac {
    _dir: tempfile::TempDir,
    paths: Paths,
    secrets: Arc<MemorySecrets>,
    clock: Arc<StepClock>,
}

impl Mac {
    fn new(clock: &Arc<StepClock>, config: ServerConfig) -> Mac {
        let dir = tempfile::tempdir().unwrap();
        let mut paths = Paths::for_home(&dir.path().join("home"));
        paths.mount_roots = vec![dir.path().join("Volumes")];
        std::fs::create_dir_all(&paths.mount_roots[0]).unwrap();
        config.save(&paths.app_support).unwrap();
        Mac {
            _dir: dir,
            paths,
            secrets: Arc::new(MemorySecrets::default()),
            clock: clock.clone(),
        }
    }

    fn core(&self) -> Arc<Core> {
        core(&self.paths, &self.clock, &self.secrets)
    }

    /// A process of this Mac that takes the libraries. Another test that starts a process at
    /// the same time can hold a copy of the lock for a moment.
    fn server(&self) -> Arc<Server> {
        let deadline = Instant::now() + Duration::from_secs(5);
        let lock = loop {
            match LibraryLock::try_take(&self.paths.app_support).unwrap() {
                Some(lock) => break lock,
                None => assert!(Instant::now() < deadline, "the lock stays taken"),
            }
            std::thread::sleep(Duration::from_millis(20));
        };
        let server =
            Server::with_lock(self.core(), self.clock.clone(), lock, "Mac".into()).unwrap();
        server.start().unwrap();
        server
    }

    fn client(&self, server: Arc<Server>, agent: Arc<dyn Agent>) -> Client {
        let core = server.core().clone();
        Client::new(
            core.clone(),
            Host::InProcess(server),
            Identity {
                mac_id: core.device_id().to_owned(),
                mac_name: "Mac".into(),
            },
            self.secrets.clone(),
            agent,
        )
    }
}

/// The background server, in this process: a core of its own that takes the libraries.
struct FakeAgent {
    mac: Arc<Mac>,
    server: Mutex<Option<Arc<Server>>>,
}

impl Agent for FakeAgent {
    fn register(&self) -> ApiResult<()> {
        let server = self.mac.server();
        server.set_on_stop({
            let server = server.clone();
            move || server.release()
        });
        *self.server.lock().unwrap() = Some(server);
        Ok(())
    }

    fn unregister(&self) -> ApiResult<()> {
        if let Some(server) = self.server.lock().unwrap().take() {
            server.release();
        }
        Ok(())
    }
}

fn library_with_a_book(mac: &Mac, client: &Client) -> (LibraryId, BookId) {
    ryn_fixtures::calibre::write_standard_library(&mac.paths.home.join("Calibre Library"));
    let library = client.import_calibre(None).unwrap().library.id;
    let book = client
        .list_books(&library, &BookQuery::default())
        .unwrap()
        .into_iter()
        .find(|row| row.readable)
        .unwrap()
        .id;
    (library, book)
}

fn time_read(client: &Client, library: &LibraryId, book: BookId) -> u64 {
    let detail = client.book(library, book).unwrap();
    detail.time_spent_seconds.unwrap_or(0)
}

/// The user reads on in the same reader after the switch on, and after the switch off: each
/// minute counts once. Before the fix, the time stopped at the first switch, until the book
/// closed and opened again.
#[test]
fn a_book_that_stays_open_through_the_switch_counts_each_minute_once() {
    let clock = StepClock::at(T0, 1);
    let mac = Arc::new(Mac::new(
        &clock,
        ServerConfig {
            port: 0,
            ..ServerConfig::default()
        },
    ));
    let agent = Arc::new(FakeAgent {
        mac: mac.clone(),
        server: Mutex::new(None),
    });
    let client = mac.client(mac.server(), agent);
    let (library, book) = library_with_a_book(&mac, &client);
    let before = time_read(&client, &library, book);

    let reader = client.open_reader(&library, book).unwrap();
    let mut offset = 0;
    let mut read_a_minute = |client: &Client| {
        clock.advance(60);
        offset += 1;
        let position = ReadingPosition {
            chapter: reader.chapters[0].clone(),
            offset,
        };
        client
            .set_reading_position(&library, book, &position)
            .unwrap();
    };
    read_a_minute(&client);
    read_a_minute(&client);
    client.set_server_enabled(true).unwrap();
    assert!(client.in_process().is_none(), "the background server runs");
    for _ in 0..3 {
        read_a_minute(&client);
    }
    client.set_server_enabled(false).unwrap();
    assert!(client.in_process().is_some(), "the app holds the libraries");
    assert_eq!(
        time_read(&client, &library, book) - before,
        5 * 60,
        "the time read in the app and then in the background server"
    );
    for _ in 0..4 {
        read_a_minute(&client);
    }
    clock.advance(30);
    client.close_reader(&library, book).unwrap();
    assert_eq!(
        time_read(&client, &library, book) - before,
        9 * 60 + 30,
        "the time read through both switches"
    );
}

/// A paired Mac reads a book of this Mac, and the server of this Mac starts again between two
/// pages, for example after an update. The reader of the paired Mac never sees the drop, and
/// its next page goes to the new process.
#[test]
fn a_book_that_a_paired_mac_reads_counts_after_the_server_starts_again() {
    let clock = StepClock::at(T0, 1);
    let on = |port| ServerConfig {
        enabled: true,
        port,
        ..ServerConfig::default()
    };
    let a = Mac::new(&clock, on(0));
    let server = a.server();
    let address = server.tcp_address().unwrap();
    let owner = a.client(server.clone(), Arc::new(NoAgent));
    let (library, book) = library_with_a_book(&a, &owner);
    let b = Mac::new(&clock, on(0));
    let paired = b.client(b.server(), Arc::new(NoAgent));
    let code = owner.new_pairing_code(Level::Reading).unwrap();
    paired.connect_to(&address.to_string()).unwrap();
    let connection = paired.pair_with_code(&code.code).unwrap();
    assert_eq!(connection.state, LinkState::Connected);
    let before = time_read(&paired, &library, book);

    let reader = paired.open_reader(&library, book).unwrap();
    let page = |offset| {
        clock.advance(60);
        let position = ReadingPosition {
            chapter: reader.chapters[0].clone(),
            offset,
        };
        paired
            .set_reading_position(&library, book, &position)
            .unwrap();
    };
    page(1);
    page(2);
    server.release();
    on(address.port()).save(&a.paths.app_support).unwrap();
    let _again = a.server();
    page(3);
    page(4);
    paired.close_reader(&library, book).unwrap();
    assert_eq!(time_read(&paired, &library, book) - before, 4 * 60);
}

/// The user opens a book at its stored place and turns the switch before the first page turn:
/// the reader sent no position yet. Each minute counts, from the open of the book.
#[test]
fn a_book_without_a_page_turn_before_the_switch_counts_each_minute() {
    let clock = StepClock::at(T0, 1);
    let mac = Arc::new(Mac::new(
        &clock,
        ServerConfig {
            port: 0,
            ..ServerConfig::default()
        },
    ));
    let agent = Arc::new(FakeAgent {
        mac: mac.clone(),
        server: Mutex::new(None),
    });
    let client = mac.client(mac.server(), agent);
    let (library, book) = library_with_a_book(&mac, &client);
    let chapter = client.open_reader(&library, book).unwrap().chapters[0].clone();
    let page = |offset| {
        let position = ReadingPosition {
            chapter: chapter.clone(),
            offset,
        };
        client
            .set_reading_position(&library, book, &position)
            .unwrap();
    };
    page(1);
    client.close_reader(&library, book).unwrap();
    let mut before = time_read(&client, &library, book);

    for on in [true, false] {
        let reader = client.open_reader(&library, book).unwrap();
        assert!(reader.position.is_some(), "the book has a stored place");
        clock.advance(60);
        client.set_server_enabled(on).unwrap();
        for offset in 2..5 {
            clock.advance(60);
            page(offset);
        }
        clock.advance(60);
        client.close_reader(&library, book).unwrap();
        let after = time_read(&client, &library, book);
        assert_eq!(after - before, 5 * 60, "the switch: {on}");
        before = after;
    }
}

/// The server of this Mac starts again before the first page turn of a paired Mac. Its
/// normal reading goes on. A private reading, and each reading of a Guest Mac, leaves no trace
/// on the disk of the server.
#[test]
fn a_paired_mac_reads_on_without_a_page_turn_and_a_private_reading_leaves_no_trace() {
    let clock = StepClock::at(T0, 1);
    let on = |port| ServerConfig {
        enabled: true,
        port,
        ..ServerConfig::default()
    };
    let a = Mac::new(&clock, on(0));
    let mut server = a.server();
    let address = server.tcp_address().unwrap();
    let owner = a.client(server.clone(), Arc::new(NoAgent));
    let (library, book) = library_with_a_book(&a, &owner);
    let macs: Vec<(Mac, Client)> = [Level::Reading, Level::Guest]
        .into_iter()
        .map(|level| {
            let mac = Mac::new(&clock, on(0));
            let client = mac.client(mac.server(), Arc::new(NoAgent));
            let code = owner.new_pairing_code(level).unwrap();
            client.connect_to(&address.to_string()).unwrap();
            let connection = client.pair_with_code(&code.code).unwrap();
            assert_eq!(connection.state, LinkState::Connected);
            (mac, client)
        })
        .collect();
    let [(_, paired), (_, guest)] = &macs[..] else {
        panic!("two paired Macs");
    };
    let before = time_read(paired, &library, book);
    let handed = a.paths.sessions_to_continue_file();

    paired.open_reader_privately(&library, book).unwrap();
    guest.open_reader(&library, book).unwrap();
    server.release();
    assert!(!handed.exists(), "a private reading leaves no trace");
    on(address.port()).save(&a.paths.app_support).unwrap();
    server = a.server();

    let reader = paired.open_reader(&library, book).unwrap();
    clock.advance(60);
    server.release();
    assert!(handed.is_file());
    on(address.port()).save(&a.paths.app_support).unwrap();
    let _again = a.server();
    clock.advance(60);
    let position = ReadingPosition {
        chapter: reader.chapters[0].clone(),
        offset: 1,
    };
    paired
        .set_reading_position(&library, book, &position)
        .unwrap();
    paired.close_reader(&library, book).unwrap();
    assert_eq!(time_read(paired, &library, book) - before, 2 * 60);
}
