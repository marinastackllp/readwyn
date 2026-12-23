//! Reading time on the server of another Mac while that Mac goes away and comes back:
//! `docs/reading/time.md`. Mac A's clock moves only when a test moves it.

use std::sync::Arc;
use std::time::{Duration, Instant};

use ryn_api::calls::*;
use ryn_api::{BookId, BookQuery, Level, LibraryId, LinkState, ReadingPosition};
use ryn_client::{Client, Host, Identity, NoAgent};
use ryn_core::config::Paths;
use ryn_core::{Core, MemorySecrets, Services};
use ryn_server::{LibraryLock, Server, ServerConfig};
use ryn_store::Clock;
use ryn_store::StepClock;

const T0: i64 = 1_800_000_000_000;

struct Mac {
    _dir: tempfile::TempDir,
    paths: Paths,
    server: Arc<Server>,
    client: Client,
}

fn core(paths: &Paths, clock: Arc<dyn Clock>) -> Arc<Core> {
    let http = Arc::new(ryn_http::FakeHttp::new());
    Arc::new(
        Core::new(
            paths.clone(),
            Services {
                clock,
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

impl Mac {
    fn new(name: &str, clock: Arc<dyn Clock>) -> Mac {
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
        let core = core(&paths, clock);
        let lock = LibraryLock::try_take(&paths.app_support).unwrap().unwrap();
        let server =
            Server::with_lock(core.clone(), StepClock::at(T0, 1000), lock, name.to_owned())
                .unwrap();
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

    fn library_with_books(&self) -> (LibraryId, BookId) {
        let root = self.paths.home.join("Calibre Library");
        ryn_fixtures::calibre::write_standard_library(&root);
        let library = self.client.import_calibre(None).unwrap().library.id;
        let book = self
            .client
            .list_books(&library, &BookQuery::default())
            .unwrap()
            .into_iter()
            .find(|r| r.readable)
            .unwrap()
            .id;
        (library, book)
    }

    fn pair_with(&self, other: &Mac, level: Level) {
        let code = other.client.new_pairing_code(level).unwrap();
        self.client.connect_to(&other.address()).unwrap();
        let connection = self.client.pair_with_code(&code.code).unwrap();
        assert_eq!(connection.state, LinkState::Connected);
    }
}

fn restart(a: &Mac, address: &str) -> Arc<Server> {
    let lock = LibraryLock::try_take(&a.paths.app_support)
        .unwrap()
        .unwrap();
    let port = address.rsplit_once(':').unwrap().1.parse().unwrap();
    ServerConfig {
        enabled: true,
        port,
        ..ServerConfig::default()
    }
    .save(&a.paths.app_support)
    .unwrap();
    let again = Server::with_lock(
        a.server.core().clone(),
        StepClock::at(T0 + 100_000_000, 1000),
        lock,
        "Mac A".into(),
    )
    .unwrap();
    again.start().unwrap();
    again
}

fn time_read(core: &Core, library: &LibraryId, book: BookId) -> u64 {
    core.book(library, book)
        .unwrap()
        .time_spent_seconds
        .unwrap_or(0)
}

/// The time read of `book` as the log of Mac A holds it, while Mac A holds no libraries:
/// its core gave them up and opens none (`Core::release_libraries`).
fn time_read_on_disk(a: &Mac, library: &LibraryId, book: BookId) -> u64 {
    time_read(&core(&a.paths, StepClock::at(T0, 1000)), library, book)
}

fn queued_kinds(b: &Mac) -> Vec<String> {
    let offline = b.paths.app_support.join("Offline");
    let Ok(dir) = std::fs::read_dir(&offline) else {
        return Vec::new();
    };
    let Some(server) = dir.flatten().find(|e| e.path().is_dir()) else {
        return Vec::new();
    };
    std::fs::read_to_string(server.path().join("queue.jsonl"))
        .unwrap_or_default()
        .lines()
        .map(|line| {
            let value: serde_json::Value = serde_json::from_str(line).unwrap();
            value["kind"].as_str().unwrap().to_owned()
        })
        .collect()
}

/// B reads 60 s online; one page waits while A is away; A is back 30 s later, and B
/// reads on in the same open reader: 6 pages of 30 s and a close 10 s later. The
/// 190 s after the reconnect count; the gap does not.
#[test]
fn reading_on_in_the_same_reader_after_a_blip_counts() {
    let clock = StepClock::at(T0, 1);
    let a = Mac::new("Mac A", clock.clone());
    let b = Mac::new("Mac B", StepClock::at(T0, 1000));
    let (library, book) = a.library_with_books();
    b.pair_with(&a, Level::Reading);
    let core = a.server.core().clone();
    let before = time_read(&core, &library, book);
    let reader = b.client.open_reader(&library, book).unwrap();
    let at = |offset| ReadingPosition {
        chapter: reader.chapters[0].clone(),
        offset,
    };
    b.client
        .set_reading_position(&library, book, &at(1))
        .unwrap();
    clock.advance(60);
    b.client
        .set_reading_position(&library, book, &at(5))
        .unwrap();
    let address = a.address();
    a.server.release();
    b.client
        .set_reading_position(&library, book, &at(7))
        .unwrap();
    // The drop writes the 60 s on A.
    let start = Instant::now();
    while time_read_on_disk(&a, &library, book) != before + 60
        && start.elapsed() < Duration::from_secs(10)
    {
        let _ = b.client.book(&library, book);
        std::thread::sleep(Duration::from_millis(50));
    }
    assert_eq!(time_read_on_disk(&a, &library, book), before + 60);
    clock.advance(30);
    let _again = restart(&a, &address);
    assert_eq!(
        b.client.check_connection().unwrap().state,
        LinkState::Connected
    );
    for offset in 8..14 {
        clock.advance(30);
        b.client
            .set_reading_position(&library, book, &at(offset))
            .unwrap();
    }
    clock.advance(10);
    b.client.close_reader(&library, book).unwrap();
    assert_eq!(time_read(&core, &library, book) - before, 60 + 190);
}

#[test]
fn closing_a_book_read_from_its_copy_sends_the_queue() {
    let clock = StepClock::at(T0, 1);
    let a = Mac::new("Mac A", clock.clone());
    let b = Mac::new("Mac B", StepClock::at(T0, 1000));
    let (library, book) = a.library_with_books();
    b.pair_with(&a, Level::Reading);
    b.client
        .set_available_offline(&library, book, true)
        .unwrap();
    let address = a.address();
    a.server.release();
    let reader = b.client.open_reader(&library, book).unwrap();
    b.client
        .set_reading_position(
            &library,
            book,
            &ReadingPosition {
                chapter: reader.chapters[0].clone(),
                offset: 3,
            },
        )
        .unwrap();
    assert!(!queued_kinds(&b).is_empty());
    let _again = restart(&a, &address);
    b.client.close_reader(&library, book).unwrap();
    assert!(queued_kinds(&b).is_empty(), "{:?}", queued_kinds(&b));
}

/// As above, but a chapter loads during the drop, so the reader reads on from the copy.
/// After the reconnect the reader goes back to the server: its pages go online, and the
/// 190 s after the reconnect count.
#[test]
fn a_reader_that_read_from_its_copy_in_a_blip_goes_back_to_the_server() {
    let clock = StepClock::at(T0, 1);
    let a = Mac::new("Mac A", clock.clone());
    let b = Mac::new("Mac B", StepClock::at(T0, 1000));
    let (library, book) = a.library_with_books();
    b.pair_with(&a, Level::Reading);
    b.client
        .set_available_offline(&library, book, true)
        .unwrap();
    let core = a.server.core().clone();
    let before = time_read(&core, &library, book);
    let reader = b.client.open_reader(&library, book).unwrap();
    b.client.reader_chapter(&library, book, 0).unwrap();
    let at = |chapter: usize, offset| ReadingPosition {
        chapter: reader.chapters[chapter].clone(),
        offset,
    };
    b.client
        .set_reading_position(&library, book, &at(0, 1))
        .unwrap();
    clock.advance(60);
    b.client
        .set_reading_position(&library, book, &at(0, 5))
        .unwrap();
    let address = a.address();
    a.server.release();
    // The next chapter loads during the drop: it comes from the copy.
    b.client.reader_chapter(&library, book, 1).unwrap();
    b.client
        .set_reading_position(&library, book, &at(1, 0))
        .unwrap();
    let start = Instant::now();
    while time_read_on_disk(&a, &library, book) != before + 60
        && start.elapsed() < Duration::from_secs(10)
    {
        let _ = b.client.book(&library, book);
        std::thread::sleep(Duration::from_millis(50));
    }
    assert_eq!(time_read_on_disk(&a, &library, book), before + 60);
    clock.advance(30);
    let _again = restart(&a, &address);
    assert_eq!(
        b.client.check_connection().unwrap().state,
        LinkState::Connected
    );
    b.client.reader_chapter(&library, book, 1).unwrap();
    for offset in 1..7 {
        clock.advance(30);
        b.client
            .set_reading_position(&library, book, &at(1, offset))
            .unwrap();
    }
    assert!(queued_kinds(&b).is_empty(), "{:?}", queued_kinds(&b));
    clock.advance(10);
    b.client.close_reader(&library, book).unwrap();
    assert_eq!(time_read(&core, &library, book) - before, 60 + 190);
}

/// A program of Mac B (`readwyn-cli book text`) reads the text of the book that the reader of
/// Mac B has open: the session on Mac A goes on. While A is away, the program reads the copy,
/// and no close of the session waits for A.
#[test]
fn a_program_that_reads_the_text_beside_the_reader_ends_no_reading() {
    let clock = StepClock::at(T0, 1);
    let a = Mac::new("Mac A", clock.clone());
    let b = Mac::new("Mac B", StepClock::at(T0, 1000));
    let (library, book) = a.library_with_books();
    b.pair_with(&a, Level::Reading);
    b.client
        .set_available_offline(&library, book, true)
        .unwrap();
    let core = a.server.core().clone();
    let before = time_read(&core, &library, book);
    let reader = b.client.open_reader(&library, book).unwrap();
    let turn = |offset| {
        clock.advance(60);
        let position = ReadingPosition {
            chapter: reader.chapters[0].clone(),
            offset,
        };
        b.client
            .set_reading_position(&library, book, &position)
            .unwrap();
    };
    turn(1);
    let read = b.client.reader_book(&library, book).unwrap();
    assert_eq!(read.chapters, reader.chapters);
    turn(5);
    turn(7);
    clock.advance(60);
    b.client.close_reader(&library, book).unwrap();
    assert_eq!(time_read(&core, &library, book) - before, 4 * 60);

    a.server.release();
    let copy = b.client.reader_book(&library, book).unwrap();
    assert_eq!(copy.chapters, reader.chapters);
    let text = b.client.reader_chapter(&library, book, 0).unwrap();
    assert_eq!(text.path, reader.chapters[0]);
    assert!(queued_kinds(&b).is_empty(), "{:?}", queued_kinds(&b));
}
