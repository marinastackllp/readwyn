use std::io::{Read, Write};
use std::net::{Shutdown, TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use ryn_api::calls::*;
use ryn_api::{
    Annotation, AppliedFound, AudiobookState, Backend, BookEdit, BookId, BookQuery, Connection,
    CoverSource, ErrorKind, FacetKind, FileContent, FileHash, FileOpening, Filter, HighlightChange,
    HighlightColor, ImportInto, Job, JobId, JobState, Level, LibraryId, LinkState, NewHighlight,
    PendingChanges, ReaderSettings, ReadingPosition, ReadingStatus, SortKey, SpineSource,
    StatusFilter, Target, UpdateKind,
};
use ryn_client::{Client, Host, Identity, NoAgent};
use ryn_core::config::Paths;
use ryn_core::{Core, MemorySecrets, SecretStore};
use ryn_fixtures::books::BookSpec;
use ryn_http::FakeHttp;
use ryn_protocol::wire::Call;
use ryn_server::{LibraryLock, Server, ServerConfig};
use ryn_store::StepClock;
use ryn_test_rules::ports::port_to_use_again;
use ryn_test_rules::waits::until_the_other_threads_wait;
use ryn_view::book::BookField;
use ryn_view::book::state::BookTarget;
use ryn_view::open_stores::{OpenStore, OpenStores, Touched};
use ryn_view::opened::place::PlaceOfAdd;
use ryn_view::reader::model::ReaderModel;
use ryn_view::reader::source::Source;
use ryn_view::reader::unsaved::{ReviewOutcome, UnsavedNotes};

use crate::one_computer::{WAIT, services};

struct Mac {
    _dir: tempfile::TempDir,
    paths: Paths,
    server: Arc<Server>,
    server_clock: Arc<StepClock>,
    client: Client,
    secrets: Arc<MemorySecrets>,
    name: String,
    http: Arc<FakeHttp>,
}

fn core(paths: &Paths, http: &Arc<FakeHttp>) -> Arc<Core> {
    core_with_clock(paths, http, StepClock::at(1_800_000_000_000, 1000))
}

fn core_with_clock(
    paths: &Paths,
    http: &Arc<FakeHttp>,
    clock: Arc<dyn ryn_store::Clock>,
) -> Arc<Core> {
    let services = services(clock, Arc::default(), http.clone());
    Arc::new(Core::new(paths.clone(), services).unwrap())
}

impl Mac {
    fn new(name: &str) -> Mac {
        Mac::with_mount_root(name, None)
    }

    fn with_mount_root(name: &str, mount_root: Option<PathBuf>) -> Mac {
        Mac::with_core(name, mount_root, core)
    }

    fn with_core(
        name: &str,
        mount_root: Option<PathBuf>,
        core: impl FnOnce(&Paths, &Arc<FakeHttp>) -> Arc<Core>,
    ) -> Mac {
        let dir = tempfile::tempdir().unwrap();
        let mut paths = Paths::for_home(&dir.path().join("home"));
        paths.mount_roots = vec![mount_root.unwrap_or_else(|| dir.path().join("Volumes"))];
        std::fs::create_dir_all(&paths.mount_roots[0]).unwrap();
        ServerConfig {
            enabled: true,
            port: port_to_use_again(),
            ..ServerConfig::default()
        }
        .save(&paths.app_support)
        .unwrap();
        let http = Arc::new(FakeHttp::new());
        let core = core(&paths, &http);
        let lock = LibraryLock::try_take(&paths.app_support).unwrap().unwrap();
        let server_clock = StepClock::at(1_800_000_000_000, 1000);
        let server =
            Server::with_lock(core.clone(), server_clock.clone(), lock, name.to_owned()).unwrap();
        server.start().unwrap();
        let secrets = Arc::new(MemorySecrets::default());
        let client = Client::new(
            core.clone(),
            Host::InProcess(server.clone()),
            Identity {
                mac_id: core.device_id().to_owned(),
                mac_name: name.to_owned(),
            },
            secrets.clone(),
            Arc::new(NoAgent),
        );
        Mac {
            _dir: dir,
            paths,
            server,
            server_clock,
            client,
            secrets,
            name: name.to_owned(),
            http,
        }
    }

    fn reopen_app(&mut self) {
        let core = self.server.core().clone();
        self.client = Client::new(
            core.clone(),
            Host::InProcess(self.server.clone()),
            Identity {
                mac_id: core.device_id().to_owned(),
                mac_name: self.name.clone(),
            },
            self.secrets.clone(),
            Arc::new(NoAgent),
        );
    }

    fn address(&self) -> String {
        self.server.tcp_address().unwrap().to_string()
    }

    /// Dune, which opens in the reader. The import keeps the numbers of the books.
    fn library_with_a_book(&self) -> (LibraryId, BookId) {
        (self.library_with(&[1]), BookId(1))
    }

    fn library_with(&self, books: &[u64]) -> LibraryId {
        let root = self.paths.home.join("Calibre Library");
        ryn_fixtures::calibre::write_standard_books(&root, books);
        self.client.import_calibre(None).unwrap().library.id
    }

    fn library_with_each_standard_book(&self) -> LibraryId {
        let books = ryn_fixtures::calibre::standard_books();
        let books: Vec<u64> = books.iter().map(|book| book.id as u64).collect();
        self.library_with(&books)
    }

    fn library_of(&self, spec: &BookSpec) -> (LibraryId, BookId) {
        let library = self.client.create_library("Here").unwrap().id;
        let book = self.add(&library, spec);
        (library, book)
    }

    fn add(&self, library: &LibraryId, spec: &BookSpec) -> BookId {
        let file = self.paths.home.join("Added.epub");
        std::fs::create_dir_all(&self.paths.home).unwrap();
        std::fs::write(&file, ryn_fixtures::books::epub(spec)).unwrap();
        self.client.add_books(library, &[file]).unwrap().added[0]
    }

    fn add_comic(&self, library: &LibraryId) -> BookId {
        let file = self.paths.home.join("Panels.cbz");
        std::fs::write(&file, ryn_fixtures::books::cbz("Panels", "Ann Author", 4)).unwrap();
        self.client.add_books(library, &[file]).unwrap().added[0]
    }

    fn pair_with(&self, other: &Mac, level: Level) {
        self.pair_at(&other.address(), other, level);
    }

    fn pair_at(&self, address: &str, other: &Mac, level: Level) {
        let code = other.client.new_pairing_code(level).unwrap();
        let connection = self.client.connect_to(address).unwrap();
        assert!(
            matches!(
                connection.state,
                LinkState::NeedsPairing | LinkState::Removed
            ),
            "{connection:?}"
        );
        let connection = self.client.pair_with_code(&code.code).unwrap();
        assert_eq!(connection.state, LinkState::Connected, "{connection:?}");
        assert_eq!(connection.level, Some(level));
    }
}

fn status_of(mac: &Mac, library: &LibraryId, book: BookId) -> Option<ReadingStatus> {
    mac.client.book(library, book).unwrap().row.status
}

fn small_book(title: &str) -> BookSpec {
    let mut spec = BookSpec::new(title, "Ann Author");
    spec.chapters = vec![vec!["The first paragraph of the book.".into()]];
    spec
}

fn epub(dir: &Path, title: &str) -> PathBuf {
    let path = dir.join(format!("{title}.epub"));
    std::fs::write(&path, ryn_fixtures::books::epub(&small_book(title))).unwrap();
    path
}

enum Road {
    Open,
    Cut,
    Held(std::sync::mpsc::Sender<()>),
    AnswersLost,
}

struct Relay {
    address: String,
    to: String,
    road: Arc<std::sync::Mutex<Road>>,
    held: Arc<std::sync::Mutex<Vec<TcpStream>>>,
    passed: Arc<std::sync::Mutex<Vec<TcpStream>>>,
    late: Late,
}

/// The next answer waits for it. The answers of the other connections pass.
type Late = Arc<std::sync::Mutex<Option<std::sync::mpsc::Receiver<()>>>>;

impl Relay {
    fn before(mac: &Mac) -> Relay {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let relay = Relay {
            address: listener.local_addr().unwrap().to_string(),
            to: mac.address(),
            road: Arc::new(std::sync::Mutex::new(Road::Open)),
            held: Arc::default(),
            passed: Arc::default(),
            late: Late::default(),
        };
        let (to, road, held) = (relay.to.clone(), relay.road.clone(), relay.held.clone());
        let passes = road.clone();
        let passed = relay.passed.clone();
        let late = relay.late.clone();
        std::thread::spawn(move || {
            for stream in listener.incoming().map_while(Result::ok) {
                match &*road.lock().unwrap() {
                    Road::Open | Road::AnswersLost => {
                        passed.lock().unwrap().push(stream.try_clone().unwrap());
                        forward(stream, &to, &passes, &late)
                    }
                    Road::Cut => drop(stream),
                    Road::Held(came) => {
                        held.lock().unwrap().push(stream);
                        let _ = came.send(());
                    }
                }
            }
        });
        relay
    }

    fn hold(&self) -> std::sync::mpsc::Receiver<()> {
        let (came, comes) = std::sync::mpsc::channel();
        *self.road.lock().unwrap() = Road::Held(came);
        comes
    }

    fn lose_answers(&self) {
        *self.road.lock().unwrap() = Road::AnswersLost;
    }

    fn cut(&self) {
        *self.road.lock().unwrap() = Road::Cut;
        self.held.lock().unwrap().clear();
    }

    fn cut_open_connections(&self) {
        self.cut();
        for stream in self.passed.lock().unwrap().drain(..) {
            let _ = stream.shutdown(Shutdown::Both);
        }
    }

    fn open(&self) {
        *self.road.lock().unwrap() = Road::Open;
        self.release();
    }

    fn release(&self) {
        for stream in self.held.lock().unwrap().drain(..) {
            forward(stream, &self.to, &self.road, &self.late);
        }
    }
}

fn forward(near: TcpStream, to: &str, road: &Arc<std::sync::Mutex<Road>>, late: &Late) {
    let Ok(far) = TcpStream::connect(to) else {
        return;
    };
    let (near_read, far_read) = (near.try_clone().unwrap(), far.try_clone().unwrap());
    for (mut from, mut into, answers) in [(near_read, far, false), (far_read, near, true)] {
        let (road, late) = (road.clone(), late.clone());
        std::thread::spawn(move || {
            let mut bytes = [0; 8192];
            while let Ok(read @ 1..) = from.read(&mut bytes) {
                let waits = answers.then(|| late.lock().unwrap().take()).flatten();
                if let Some(end) = waits {
                    let _ = end.recv();
                }
                let lost = answers && matches!(*road.lock().unwrap(), Road::AnswersLost);
                if lost || into.write_all(&bytes[..read]).is_err() {
                    break;
                }
            }
            let _ = into.shutdown(Shutdown::Both);
            let _ = from.shutdown(Shutdown::Both);
        });
    }
}

fn allow_the_request(a: &Mac) {
    let request = a.client.connected_macs().unwrap().requests[0].clone();
    a.client
        .answer_request(&request.id, request.at, true, Level::Reading)
        .unwrap();
}

#[test]
fn a_mac_pairs_with_a_code_and_reads_the_other_macs_libraries() {
    let a = Mac::new("Mac A");
    let b = Mac::new("Mac B");
    let library = a.library_with(&[1, 3]);
    b.pair_with(&a, Level::Reading);
    let connection = b.client.connection().unwrap();
    assert_eq!(connection.name, "Mac A");
    assert!(matches!(connection.target, Target::AnotherMac { .. }));
    let libraries = b.client.libraries().unwrap();
    assert_eq!(libraries.len(), 2);
    assert!(libraries.iter().any(|l| l.id == library));
    let rows = b
        .client
        .list_books(&library, &BookQuery::default())
        .unwrap();
    assert_eq!(rows.len(), 2);
    for row in rows {
        let thumbnail = row.thumb_path.expect("each of the two books has a cover");
        assert!(thumbnail.starts_with(&b.paths.cache_root));
        assert!(thumbnail.is_file(), "{}", thumbnail.display());
    }
    let listed = a.client.connected_macs().unwrap();
    assert_eq!(listed.macs.len(), 1);
    assert_eq!(listed.macs[0].name, "Mac B");
    assert_eq!(listed.macs[0].level, Level::Reading);
}

#[test]
fn the_app_says_when_a_new_version_of_a_linux_server_is_out() {
    let a = Mac::new("Mac A");
    let b = Mac::new("Mac B");
    b.http.on(
        ryn_http::Method::Get,
        ryn_core::updates::LATEST_URL,
        ryn_http::Response::ok(
            r#"{"app": {"version": "999.0.0", "download": "https://readwyn.com/download"},
                "server": {"version": "999.0.0", "download": "https://readwyn.com/download/server"}}"#,
        ),
    );
    let kinds = |mac: &Mac| -> Vec<UpdateKind> {
        mac.client
            .update_notices()
            .unwrap()
            .iter()
            .map(|n| n.kind)
            .collect()
    };
    let linux = cfg!(target_os = "linux");
    let app_only: &[UpdateKind] = if linux { &[UpdateKind::App] } else { &[] };
    assert_eq!(kinds(&b), app_only);
    let desktop = Mac::new("Mac C");
    b.pair_with(&desktop, Level::Reading);
    assert_eq!(kinds(&b), app_only, "the app of a desktop computer");
    a.server.set_headless();
    b.pair_with(&a, Level::Reading);
    let notices = b.client.update_notices().unwrap();
    if linux {
        assert_eq!(
            notices.iter().map(|n| n.kind).collect::<Vec<_>>(),
            [UpdateKind::App, UpdateKind::Server]
        );
        assert_eq!(notices[1].server_name.as_deref(), Some("Mac A"));
        assert_eq!(notices[1].current, env!("CARGO_PKG_VERSION"));
        assert_eq!(notices[1].download, "https://readwyn.com/download/server");
        b.client
            .dismiss_update(UpdateKind::Server, "999.0.0")
            .unwrap();
        assert_eq!(kinds(&b), [UpdateKind::App]);
    } else {
        assert!(notices.is_empty());
        assert!(b.http.requests().is_empty());
    }
    assert!(a.http.requests().is_empty());
}

#[test]
fn a_wrong_code_does_not_pair() {
    let a = Mac::new("Mac A");
    let b = Mac::new("Mac B");
    let code = a.client.new_pairing_code(Level::Reading).unwrap();
    b.client.connect_to(&a.address()).unwrap();
    let wrong = if code.code == "000000" {
        "111111"
    } else {
        "000000"
    };
    let connection = b.client.pair_with_code(wrong).unwrap();
    assert_eq!(connection.state, LinkState::NeedsPairing);
    assert!(connection.message.unwrap().contains("not right"));
    assert!(a.client.connected_macs().unwrap().macs.is_empty());
}

#[test]
fn a_headless_server_tells_the_app_where_its_code_is() {
    let a = Mac::new("home-nas");
    let b = Mac::new("Mac B");
    let connection = b.client.connect_to(&a.address()).unwrap();
    assert_eq!(connection.state, LinkState::NeedsPairing);
    assert!(!connection.headless);
    a.server.set_headless();
    let connection = b.client.connect_to(&a.address()).unwrap();
    assert_eq!(connection.state, LinkState::NeedsPairing);
    assert!(connection.headless, "{connection:?}");
    let connection = b.client.pair_with_code("000000").unwrap();
    assert_eq!(
        connection.message.as_deref(),
        Some("home-nas has no pairing code. Run ryn-server code there first.")
    );
    assert_code_of_a_headless_server(&connection);
    let code = a.client.new_pairing_code(Level::Reading).unwrap();
    let wrong = if code.code == "000000" {
        "111111"
    } else {
        "000000"
    };
    b.client.connect_to(&a.address()).unwrap();
    let connection = b.client.pair_with_code(wrong).unwrap();
    assert_eq!(
        connection.message.as_deref(),
        Some("The code is not right. Run ryn-server code on home-nas again.")
    );
    assert_code_of_a_headless_server(&connection);
}

fn assert_code_of_a_headless_server(connection: &Connection) {
    assert!(connection.must_pair(), "{connection:?}");
    assert_eq!(connection.pair_title(), "Type the code that home-nas gives");
    assert_eq!(
        connection.pair_hint(),
        ("On home-nas, run".to_owned(), Some("ryn-server code"))
    );
}

#[test]
fn a_headless_server_that_removed_this_mac_tells_the_app_where_its_code_is() {
    let a = Mac::new("home-nas");
    let b = Mac::new("Mac B");
    a.server.set_headless();
    b.pair_with(&a, Level::Reading);
    let id = a.client.connected_macs().unwrap().macs[0].id.clone();
    a.client.remove_mac(&id).unwrap();

    let connection = b.client.check_connection().unwrap();
    assert_eq!(connection.state, LinkState::Removed, "{connection:?}");
    assert_code_of_a_headless_server(&connection);
    let connection = b.client.connect_to(&a.address()).unwrap();
    assert_eq!(connection.state, LinkState::Removed, "{connection:?}");
    assert_code_of_a_headless_server(&connection);
}

#[test]
fn a_forgotten_headless_server_tells_the_app_where_its_code_is() {
    let a = Mac::new("home-nas");
    let mut b = Mac::new("Mac B");
    a.server.set_headless();
    b.pair_with(&a, Level::Reading);
    pin_another_key(&mut b, &a);
    let connection = b.client.check_connection().unwrap();
    assert_eq!(connection.state, LinkState::Denied, "{connection:?}");

    let connection = b.client.forget_server(a.server.id()).unwrap();
    assert_code_of_a_headless_server(&connection);
}

fn each_is_forbidden<const N: usize>(calls: [(&str, ryn_api::ApiResult<()>); N]) {
    for (call, result) in calls {
        let result = result.map_err(|error| error.kind);
        assert_eq!(result, Err(ErrorKind::Forbidden), "{call}");
    }
}

#[test]
fn a_reading_mac_changes_reading_data_but_not_books() {
    let a = Mac::new("Mac A");
    let b = Mac::new("Mac B");
    let (library, book) = a.library_with_a_book();
    b.pair_with(&a, Level::Reading);
    b.client
        .set_status(&library, book, Some(ReadingStatus::Read))
        .unwrap();
    assert_eq!(status_of(&a, &library, book), Some(ReadingStatus::Read));
    let reader = b.client.open_reader(&library, book).unwrap();
    let position = ReadingPosition::new(reader.chapters.last().unwrap().clone(), 1);
    b.client
        .set_reading_position(&library, book, &position)
        .unwrap();
    b.client.close_reader(&library, book).unwrap();
    let progress = a.client.book(&library, book).unwrap().row.percent_read;
    assert!(progress.is_some_and(|p| p > 0.0), "{progress:?}");
    let of_library_health = b.client.library_health(&library).unwrap();
    let on_a = a.client.library_health(&library).unwrap();
    assert_eq!(of_library_health.checks, on_a.checks);

    let new = epub(b.paths.home.parent().unwrap(), "New");
    let other = a.add(&library, &small_book("Other"));
    let merge = ryn_api::MergeRequest {
        books: vec![book, other],
        title: "Two Books".into(),
        authors: vec!["Ann Author".into()],
        series: None,
        cover: None,
        cover_pages: false,
        remove_books: false,
    };
    let split = ryn_api::SplitRequest {
        book,
        parts: Vec::new(),
        remove_book: true,
    };
    let missing = ryn_api::health::Check::MissingDetails;
    let client = &b.client;
    each_is_forbidden([
        ("add_books", client.add_books(&library, &[new]).map(drop)),
        ("remove_book", client.remove_book(&library, book)),
        (
            "merge_books",
            client.merge_books(&library, &merge).map(drop),
        ),
        ("split_book", client.split_book(&library, &split).map(drop)),
        (
            "ignore_finding",
            client.ignore_finding(&library, book, missing, true),
        ),
        (
            "set_not_duplicates",
            client.set_not_duplicates(&library, &[book, other]),
        ),
        (
            "fetch_taller_cover",
            client.fetch_taller_cover(&library, book).map(drop),
        ),
        (
            "start_health_fetch",
            client.start_health_fetch(&library, missing).map(drop),
        ),
        (
            "books_with_files",
            client.books_with_files(&library, &[]).map(drop),
        ),
    ]);
}

#[test]
fn a_reading_mac_sets_the_status_of_many_books_but_does_not_edit_them() {
    let a = Mac::new("Mac A");
    let b = Mac::new("Mac B");
    let library = a.library_with(&[1, 2]);
    b.pair_with(&a, Level::Reading);
    let books = [BookId(1), BookId(2)];
    b.client
        .set_books_status(&library, &books, Some(ReadingStatus::ToRead))
        .unwrap();
    b.client
        .set_books_shelf(&library, &books, "To sort", true)
        .unwrap();
    for &book in &books {
        assert_eq!(status_of(&a, &library, book), Some(ReadingStatus::ToRead));
    }
    let shared = b.client.books_details(&library, &books).unwrap();
    assert_eq!(shared.books, 2);
    let edit = ryn_api::BooksEdit {
        tags: Some(ryn_api::NamesChange::Add(vec!["To sort".into()])),
        ..ryn_api::BooksEdit::default()
    };
    each_is_forbidden([
        (
            "edit_books",
            b.client.edit_books(&library, &books, &edit).map(drop),
        ),
        (
            "remove_books",
            b.client.remove_books(&library, &books).map(drop),
        ),
    ]);
    let report = a.client.edit_books(&library, &books, &edit).unwrap();
    assert_eq!(report.books_changed, 2);
}

#[test]
fn the_spoiler_flag_the_notebook_search_and_the_time_left_reach_another_mac() {
    let a = Mac::new("Mac A");
    let b = Mac::new("Mac B");
    let (library, book) = a.library_with_a_book();
    b.pair_with(&a, Level::Reading);
    b.client.set_review_spoilers(&library, book, true).unwrap();
    assert!(a.client.book(&library, book).unwrap().review_spoilers);
    let highlight = a
        .client
        .create_highlight(
            &library,
            book,
            &ryn_api::NewHighlight {
                chapter: 0,
                start: 0,
                end: 40,
                color: ryn_api::HighlightColor::Yellow,
                note: None,
            },
        )
        .unwrap();
    let word = highlight
        .text
        .split_whitespace()
        .max_by_key(|w| w.len())
        .unwrap()
        .to_owned();
    let here = a.client.search_highlights(&library, &word).unwrap();
    let there = b.client.search_highlights(&library, &word).unwrap();
    assert!(!there.is_empty());
    assert_eq!(here, there);
    let reader = b.client.open_reader(&library, book).unwrap();
    let start = ReadingPosition::new(reader.chapters[0].clone(), 0);
    let left = b.client.reading_time_left(&library, book, &start).unwrap();
    assert_eq!(left.words_per_minute, 250);
    assert!(left.book_seconds.is_some_and(|s| s > 0));
    b.client.close_reader(&library, book).unwrap();
}

#[test]
fn a_reading_mac_deletes_a_highlight_and_brings_it_back() {
    let a = Mac::new("Mac A");
    let b = Mac::new("Mac B");
    let (library, book) = a.library_with_a_book();
    b.pair_with(&a, Level::Reading);
    let made = a
        .client
        .create_highlight(
            &library,
            book,
            &ryn_api::NewHighlight {
                chapter: 0,
                start: 0,
                end: 40,
                color: ryn_api::HighlightColor::Pink,
                note: Some("Keep.".into()),
            },
        )
        .unwrap();
    let before = a.client.book(&library, book).unwrap().annotations;
    b.client.delete_highlight(&library, book, &made.id).unwrap();
    assert!(
        a.client
            .book(&library, book)
            .unwrap()
            .annotations
            .is_empty()
    );
    b.client
        .restore_highlight(&library, book, &before[0])
        .unwrap();
    assert_eq!(a.client.book(&library, book).unwrap().annotations, before);
}

#[test]
fn an_undo_in_a_kept_book_while_the_other_mac_is_away_gives_a_complete_message() {
    let a = Mac::new("Mac A");
    let b = Mac::new("Mac B");
    let (library, book) = a.library_with_a_book();
    b.pair_with(&a, Level::Reading);
    let highlight = highlighted(&b, &library, book);
    b.client
        .set_available_offline(&library, book, true)
        .unwrap();
    a.server.release();
    b.client.open_reader(&library, book).unwrap();
    let error = b
        .client
        .restore_highlight(&library, book, &highlight)
        .unwrap_err();
    assert_eq!(
        error.message,
        ryn_text::text!("client-highlight-cannot-come-back")
    );
    assert_eq!(error.mark, Some(ryn_api::ErrorMark::SaysWhatFailed));
}

#[test]
fn a_reading_mac_sets_and_removes_a_bookmark() {
    let a = Mac::new("Mac A");
    let b = Mac::new("Mac B");
    let (library, book) = a.library_with_a_book();
    let comic = a.add_comic(&library);
    b.pair_with(&a, Level::Reading);
    let reader = b.client.open_reader(&library, book).unwrap();
    let position = ReadingPosition::new(reader.chapters[0].clone(), 0);
    let made = b.client.add_bookmark(&library, book, &position).unwrap();
    assert_eq!(
        a.client.book(&library, book).unwrap().bookmarks,
        std::slice::from_ref(&made)
    );
    assert_eq!(
        b.client.open_reader(&library, book).unwrap().bookmarks,
        std::slice::from_ref(&made)
    );
    b.client.remove_bookmark(&library, book, &made.id).unwrap();
    assert!(a.client.book(&library, book).unwrap().bookmarks.is_empty());

    let opened = b.client.open_comic(&library, comic).unwrap();
    let made = b
        .client
        .add_bookmark(&library, comic, &opened.position_of(2))
        .unwrap();
    assert_eq!(made.text, "");
    assert_eq!(
        a.client.book(&library, comic).unwrap().bookmarks,
        std::slice::from_ref(&made)
    );
    assert_eq!(
        b.client.open_comic(&library, comic).unwrap().bookmarks,
        std::slice::from_ref(&made)
    );
    b.client.remove_bookmark(&library, comic, &made.id).unwrap();
    assert!(a.client.book(&library, comic).unwrap().bookmarks.is_empty());
}

#[test]
fn a_guest_mac_sees_the_bookmarks_of_a_comic_and_makes_none() {
    let a = Mac::new("Mac A");
    let b = Mac::new("Mac B");
    let library = a.client.create_library("Comics").unwrap().id;
    let book = a.add_comic(&library);
    let comic = a.client.open_comic(&library, book).unwrap();
    let made = a
        .client
        .add_bookmark(&library, book, &comic.position_of(2))
        .unwrap();
    a.client.close_reader(&library, book).unwrap();
    b.pair_with(&a, Level::Guest);
    let seen = b.client.open_comic(&library, book).unwrap();
    assert_eq!(seen.bookmarks, []);
    let sees = ryn_api::GuestSees {
        progress: true,
        ..Default::default()
    };
    a.client.set_guest_sees(sees).unwrap();
    let seen = b.client.open_comic(&library, book).unwrap();
    assert_eq!(seen.bookmarks, std::slice::from_ref(&made));
    let page = seen.position_of(3);
    each_is_forbidden([
        (
            "add_bookmark",
            b.client.add_bookmark(&library, book, &page).map(drop),
        ),
        (
            "remove_bookmark",
            b.client.remove_bookmark(&library, book, &made.id),
        ),
    ]);
    assert_eq!(a.client.book(&library, book).unwrap().bookmarks, [made]);
}

#[test]
fn a_page_of_a_comic_marked_while_the_other_mac_is_away_waits_in_the_queue() {
    let a = Mac::new("Mac A");
    let b = Mac::new("Mac B");
    let library = a.client.create_library("Comics").unwrap().id;
    let book = a.add_comic(&library);
    b.pair_with(&a, Level::Reading);
    let comic = b.client.open_comic(&library, book).unwrap();
    let kept = b
        .client
        .add_bookmark(&library, book, &comic.position_of(1))
        .unwrap();
    let address = a.address();
    a.server.release();
    let made = b
        .client
        .add_bookmark(&library, book, &comic.position_of(2))
        .unwrap();
    b.client.remove_bookmark(&library, book, &kept.id).unwrap();
    assert_eq!(b.client.pending_changes().unwrap().bookmarks, 2);
    let again = restart(&a, &address);
    b.client.check_connection().unwrap();
    assert_eq!(b.client.pending_changes().unwrap().bookmarks, 0);
    assert_eq!(again.core().book(&library, book).unwrap().bookmarks, [made]);
}

#[test]
fn a_mark_in_an_open_book_waits_in_the_queue_when_the_other_mac_goes_away() {
    let a = Mac::new("Mac A");
    let b = Mac::new("Mac B");
    let (library, book) = a.library_with_a_book();
    b.pair_with(&a, Level::Reading);
    b.client
        .set_available_offline(&library, book, true)
        .unwrap();
    let new = NewHighlight {
        chapter: 0,
        start: 0,
        end: 5,
        color: HighlightColor::Yellow,
        note: None,
    };
    let mut address = a.address();
    a.server.release();
    for highlight_first in [false, true] {
        let running = restart(&a, &address);
        address = running.tcp_address().unwrap().to_string();
        b.client.check_connection().unwrap();
        let before = running.core().book(&library, book).unwrap();
        let reader = b.client.open_reader(&library, book).unwrap();
        b.client.reader_chapter(&library, book, 0).unwrap();
        running.release();

        let place = ReadingPosition::new(reader.chapters[0].clone(), 1);
        let bookmark = || b.client.add_bookmark(&library, book, &place).unwrap();
        let highlight = || b.client.create_highlight(&library, book, &new).unwrap();
        let (bookmark, highlight) = if highlight_first {
            let highlight = highlight();
            (bookmark(), highlight)
        } else {
            (bookmark(), highlight())
        };
        let pending = b.client.pending_changes().unwrap();
        assert_eq!((pending.bookmarks, pending.highlights), (1, 1));

        let again = restart(&a, &address);
        b.client.check_connection().unwrap();
        assert_eq!(
            b.client.pending_changes().unwrap(),
            PendingChanges::default()
        );
        let after = again.core().book(&library, book).unwrap();
        assert_eq!(after.bookmarks.len(), before.bookmarks.len() + 1);
        assert!(after.bookmarks.iter().any(|b| b.id == bookmark.id));
        assert_eq!(after.annotations.len(), before.annotations.len() + 1);
        assert!(after.annotations.iter().any(|a| a.id == highlight.id));
        b.client.close_reader(&library, book).unwrap();
        again.release();
    }
}

#[test]
fn a_mark_in_an_open_book_is_stored_once_after_the_answer_of_the_other_mac_was_lost() {
    for highlight in [false, true] {
        let a = Mac::new("Mac A");
        let b = Mac::new("Mac B");
        let (library, book) = a.library_with_a_book();
        let relay = Relay::before(&a);
        b.pair_at(&relay.address, &a, Level::Reading);
        b.client
            .set_available_offline(&library, book, true)
            .unwrap();
        let reader = b.client.open_reader(&library, book).unwrap();
        // The next call finds a free connection, and only its answer is lost.
        copies_are_written(&b);
        b.client.reader_chapter(&library, book, 0).unwrap();
        let marks = || {
            let detail = a.client.book(&library, book).unwrap();
            let highlights = detail.annotations.into_iter().map(|a| a.id);
            let bookmarks = detail.bookmarks.into_iter().map(|b| b.id);
            highlights.chain(bookmarks).collect::<Vec<String>>()
        };
        let before = marks();

        relay.lose_answers();
        let made = if highlight {
            let new = NewHighlight {
                chapter: 0,
                start: 0,
                end: 5,
                color: HighlightColor::Yellow,
                note: None,
            };
            let made = b.client.create_highlight(&library, book, &new).unwrap();
            assert!(made.page.is_some(), "{made:?}");
            made.id
        } else {
            let place = ReadingPosition::new(reader.chapters[0].clone(), 1);
            b.client.add_bookmark(&library, book, &place).unwrap().id
        };
        assert!(marks().contains(&made), "Mac A stored the mark");

        relay.open();
        b.client.check_connection().unwrap();
        assert_eq!(
            b.client.pending_changes().unwrap(),
            PendingChanges::default()
        );
        let after = marks();
        assert_eq!(after.len(), before.len() + 1, "{before:?} {after:?}");
    }
}

#[test]
fn an_admin_mac_adds_a_book_that_the_other_mac_shows() {
    let a = Mac::new("Mac A");
    let b = Mac::new("Mac B");
    let (library, _) = a.library_with_a_book();
    b.pair_with(&a, Level::Admin);
    let before = a
        .client
        .list_books(&library, &BookQuery::default())
        .unwrap()
        .len();
    let version = a.client.version(Some(&library)).unwrap();
    assert_eq!(a.client.version(Some(&library)).unwrap(), version);
    let file = epub(b.paths.home.parent().unwrap(), "Uploaded Book");
    let report = b.client.add_books(&library, &[file]).unwrap();
    assert_eq!(report.added.len(), 1, "{report:?}");
    assert_ne!(a.client.version(Some(&library)).unwrap(), version);
    assert_eq!(
        b.client.version(Some(&library)).unwrap(),
        a.client.version(Some(&library)).unwrap(),
        "both Macs see the version of the server"
    );
    let libraries = a.client.version(None).unwrap();
    b.client.create_library("Second").unwrap();
    assert_ne!(a.client.version(None).unwrap(), libraries);
    let rows = a
        .client
        .list_books(&library, &BookQuery::default())
        .unwrap();
    assert_eq!(rows.len(), before + 1);
    assert!(rows.iter().any(|r| r.title == "Uploaded Book"));
}

#[test]
fn a_guest_mac_reads_and_changes_nothing() {
    let a = Mac::new("Mac A");
    let b = Mac::new("Mac B");
    let (library, book) = a.library_with_a_book();
    b.pair_with(&a, Level::Guest);
    let before = a.client.book(&library, book).unwrap();
    let reader = b.client.open_reader(&library, book).unwrap();
    b.client.reader_chapter(&library, book, 0).unwrap();
    let position = ReadingPosition::new(reader.chapters.last().unwrap().clone(), 1);
    let into = ImportInto::NewLibrary("X".into());
    let calibre = Some(a.paths.home.join("Calibre Library"));
    let client = &b.client;
    assert_eq!(client.library_stats(&library).unwrap().books, 1);
    client.facets_for(&library, &Filter::default()).unwrap();
    client.notebook_counts(&library).unwrap();
    client.jobs().unwrap();
    each_is_forbidden([
        (
            "set_reading_position",
            client.set_reading_position(&library, book, &position),
        ),
        (
            "set_status",
            client.set_status(&library, book, Some(ReadingStatus::Read)),
        ),
        (
            "set_review_spoilers",
            client.set_review_spoilers(&library, book, true),
        ),
        (
            "set_available_offline",
            client.set_available_offline(&library, book, true),
        ),
        (
            "add_bookmark",
            client.add_bookmark(&library, book, &position).map(drop),
        ),
        (
            "rename_library",
            client.rename_library(&library, "Mine").map(drop),
        ),
        ("start_compact", client.start_compact(&library).map(drop)),
        (
            "start_import",
            client.start_import(calibre, &into, &[]).map(drop),
        ),
        ("stop_job", client.stop_job(JobId(1))),
    ]);
    b.client.close_reader(&library, book).unwrap();
    let after = a.client.book(&library, book).unwrap();
    assert_eq!(after.row.percent_read, before.row.percent_read);
    assert_eq!(after.row.status, before.row.status);
    assert_eq!(after.reads, before.reads);
    assert_eq!(after.bookmarks, before.bookmarks);
}

#[test]
fn a_guest_mac_gets_the_3d_library_without_reading_values() {
    let a = Mac::new("Mac A");
    let b = Mac::new("Mac B");
    let library = a.library_with(&[1, 2]);
    let own = a.client.library_3d_books(&library).unwrap();
    let reading = |books: &[ryn_api::Library3dBook]| {
        books
            .iter()
            .find(|book| book.title == "Children of Dune")
            .map(|book| (book.status, book.percent_read))
            .unwrap()
    };
    assert_eq!(
        reading(&own),
        (Some(ReadingStatus::CurrentlyReading), Some(45.0))
    );
    b.pair_with(&a, Level::Guest);
    let guest = b.client.library_3d_books(&library).unwrap();
    assert_eq!(guest.len(), own.len());
    assert!(
        guest
            .iter()
            .all(|book| book.status.is_none() && book.percent_read.is_none())
    );
    let same = |books: &[ryn_api::Library3dBook]| -> Vec<_> {
        books
            .iter()
            .map(|book| (book.id, book.genre, book.cover_color, book.surname.clone()))
            .collect()
    };
    assert_eq!(same(&guest), same(&own));
    a.client
        .set_mac_level(
            &a.client.connected_macs().unwrap().macs[0].id,
            Level::Reading,
        )
        .unwrap();
    b.client.check_connection().unwrap();
    let read = b.client.library_3d_books(&library).unwrap();
    assert_eq!(
        reading(&read),
        (Some(ReadingStatus::CurrentlyReading), Some(45.0))
    );
}

#[test]
fn a_guest_mac_sees_a_value_after_the_host_turns_it_on() {
    let a = Mac::new("Mac A");
    let b = Mac::new("Mac B");
    let (library, _) = a.library_with_a_book();
    b.pair_with(&a, Level::Guest);
    let statuses = || {
        let rows = b
            .client
            .list_books(&library, &BookQuery::default())
            .unwrap();
        rows.iter().filter(|row| row.status.is_some()).count()
    };
    assert_eq!(statuses(), 0);
    assert!(!b.client.connection().unwrap().sees().status);
    let sees = ryn_api::GuestSees {
        status: true,
        ..Default::default()
    };
    a.client.set_guest_sees(sees).unwrap();
    assert_eq!(a.client.server_status().unwrap().guest_sees, sees);
    b.client.check_connection().unwrap();
    assert_eq!(b.client.connection().unwrap().sees(), sees);
    assert_eq!(statuses(), 1);
    b.client.set_guest_sees(ryn_api::GuestSees::ALL).unwrap();
    assert_eq!(a.client.server_status().unwrap().guest_sees, sees);
    b.client.check_connection().unwrap();
    assert_eq!(b.client.connection().unwrap().sees(), sees);
}

fn png(width: u32, height: u32) -> Vec<u8> {
    let mut bytes = Vec::new();
    let mut encoder = png::Encoder::new(&mut bytes, width, height);
    encoder.set_color(png::ColorType::Rgb);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder.write_header().unwrap();
    writer
        .write_image_data(&[200u8, 40, 40].repeat((width * height) as usize))
        .unwrap();
    writer.finish().unwrap();
    bytes
}

/// The reader finds the picture of the spine by its name.
fn book_with_a_spine() -> BookSpec {
    let mut spec = small_book("Middlemarch");
    spec.images = vec![("spine.png".into(), png(60, 480))];
    spec
}

#[test]
fn a_guest_mac_gets_the_cover_and_the_spines_and_cannot_choose_a_spine() {
    let a = Mac::new("Mac A");
    let b = Mac::new("Mac B");
    let (library, dune) = a.library_with_a_book();
    let printed = a.add(&library, &book_with_a_spine());
    b.pair_with(&a, Level::Guest);
    let cover = a.client.library_3d_cover(&library, dune).unwrap();
    assert!(cover.is_some());
    assert_eq!(b.client.library_3d_cover(&library, dune).unwrap(), cover);
    let books = [printed, dune, BookId(999)];
    let own = a.client.library_3d_spines(&library, &books).unwrap();
    assert_eq!(own[0].as_ref().unwrap().kind, ryn_api::SpineKind::Printed);
    assert_eq!(own[1].as_ref().unwrap().kind, ryn_api::SpineKind::Ground);
    assert_eq!(own[2], None);
    assert_eq!(b.client.library_3d_spines(&library, &books).unwrap(), own);
    let batch: Vec<BookId> = std::iter::repeat_n(dune, 31)
        .chain(std::iter::once(printed))
        .collect();
    assert_eq!(
        b.client.library_3d_spines(&library, &batch).unwrap().len(),
        32
    );
    let shelf = b.client.library_3d_books(&library).unwrap();
    assert_eq!(
        shelf
            .iter()
            .find(|book| book.id == printed)
            .unwrap()
            .spine_ratio,
        Some(60.0 / 480.0)
    );
    let pasted = BookEdit {
        spine: Some(Some(SpineSource::Pasted(png(20, 200)))),
        ..BookEdit::default()
    };
    let removed = BookEdit {
        spine: Some(None),
        ..BookEdit::default()
    };
    let of_the_file = b
        .client
        .spine_image(&library, printed, &SpineSource::BookFile);
    each_is_forbidden([
        (
            "a pasted spine",
            b.client.edit_details(&library, printed, &pasted).map(drop),
        ),
        (
            "no spine",
            b.client.edit_details(&library, printed, &removed).map(drop),
        ),
        ("the spine of the file", of_the_file.map(drop)),
    ]);
    assert_eq!(
        a.client
            .book(&library, printed)
            .unwrap()
            .spine
            .unwrap()
            .origin,
        ryn_api::SpineOrigin::BookFile
    );
}

#[test]
fn an_admin_mac_chooses_a_spine_file_over_the_wire() {
    let a = Mac::new("Mac A");
    let b = Mac::new("Mac B");
    let (library, book) = a.library_of(&book_with_a_spine());
    b.pair_with(&a, Level::Admin);
    let file = b.paths.home.join("my spine.png");
    std::fs::create_dir_all(&b.paths.home).unwrap();
    let bytes = png(30, 300);
    std::fs::write(&file, &bytes).unwrap();
    let source = ryn_api::SpineSource::File(file.clone());
    let preview = b.client.spine_image(&library, book, &source).unwrap();
    assert_eq!(
        (preview.bytes.as_slice(), preview.width, preview.height),
        (bytes.as_slice(), 30, 300)
    );
    let file_spine = b
        .client
        .spine_image(&library, book, &ryn_api::SpineSource::BookFile)
        .unwrap();
    assert_eq!((file_spine.width, file_spine.height), (60, 480));
    let edit = ryn_api::BookEdit {
        spine: Some(Some(source)),
        ..ryn_api::BookEdit::default()
    };
    let report = b.client.edit_details(&library, book, &edit).unwrap();
    assert_eq!(report.changed_fields, ["spine"]);
    let on_a = a.client.book(&library, book).unwrap().spine.unwrap();
    assert_eq!(
        (on_a.origin, on_a.width, on_a.height),
        (ryn_api::SpineOrigin::Chosen, 30, 300)
    );
    let detail = b.client.book(&library, book).unwrap();
    let on_b = detail.spine.unwrap();
    assert!(on_b.thumb_path.starts_with(&b.paths.cache_root), "{on_b:?}");
    assert_eq!(std::fs::read(&on_b.thumb_path).unwrap(), bytes);
    assert!(detail.file_spine);
    let removed = ryn_api::BookEdit {
        spine: Some(None),
        ..ryn_api::BookEdit::default()
    };
    b.client.edit_details(&library, book, &removed).unwrap();
    assert_eq!(a.client.book(&library, book).unwrap().spine, None);
}

#[test]
fn a_mac_pairs_with_approval_on_the_other_mac() {
    let a = Mac::new("Mac A");
    let b = Mac::new("Mac B");
    a.client.create_library("A’s books").unwrap();
    let connection = b.client.connect_to(&a.address()).unwrap();
    assert_eq!(connection.state, LinkState::NeedsPairing);
    let connection = b.client.ask_to_pair().unwrap();
    assert_eq!(connection.state, LinkState::Waiting);
    let requests = a.client.connected_macs().unwrap().requests;
    assert_eq!(requests.len(), 1);
    assert_eq!(requests[0].name, "Mac B");
    assert_eq!(
        b.client.check_connection().unwrap().state,
        LinkState::Waiting
    );
    a.client
        .answer_request(&requests[0].id, requests[0].at, true, Level::Reading)
        .unwrap();
    let connection = b.client.check_connection().unwrap();
    assert_eq!(connection.state, LinkState::Connected, "{connection:?}");
    assert_eq!(connection.level, Some(Level::Reading));
    assert_eq!(b.client.libraries().unwrap().len(), 2);
}

#[test]
fn a_request_still_waits_after_the_app_opens_again() {
    let a = Mac::new("Mac A");
    let mut b = Mac::new("Mac B");
    a.client.create_library("A’s books").unwrap();
    b.client.connect_to(&a.address()).unwrap();
    b.client.ask_to_pair().unwrap();
    b.reopen_app();
    assert_eq!(b.client.connection().unwrap().state, LinkState::Waiting);
    let request = a.client.connected_macs().unwrap().requests[0].clone();
    a.client
        .answer_request(&request.id, request.at, true, Level::Reading)
        .unwrap();
    let connection = b.client.check_connection().unwrap();
    assert_eq!(connection.state, LinkState::Connected, "{connection:?}");
    assert_eq!(b.client.libraries().unwrap().len(), 2);
}

#[test]
fn a_request_still_waits_after_a_check_without_an_answer() {
    let a = Mac::new("Mac A");
    let b = Mac::new("Mac B");
    let relay = Relay::before(&a);
    b.client.connect_to(&relay.address).unwrap();
    let asked = b.client.ask_to_pair().unwrap();
    assert_eq!(asked.state, LinkState::Waiting);
    relay.cut();
    assert_eq!(b.client.check_connection().unwrap(), asked);
    relay.open();
    allow_the_request(&a);
    let connection = b.client.check_connection().unwrap();
    assert_eq!(connection.state, LinkState::Connected, "{connection:?}");
}

#[test]
fn a_second_ask_keeps_the_request_that_waits() {
    for at_once in [false, true] {
        let a = Mac::new("Mac A");
        let b = Mac::new("Mac B");
        b.client.connect_to(&a.address()).unwrap();
        if at_once {
            std::thread::scope(|scope| {
                for _ in 0..2 {
                    scope.spawn(|| b.client.ask_to_pair().unwrap());
                }
            });
        } else {
            b.client.ask_to_pair().unwrap();
            b.client.ask_to_pair().unwrap();
        }
        let waiting = b.client.connection().unwrap();
        assert_eq!(waiting.state, LinkState::Waiting, "{waiting:?}");
        let requests = a.client.connected_macs().unwrap().requests;
        assert_eq!(requests.len(), 1);
        assert_eq!(waiting.pairing_number.as_ref(), Some(&requests[0].number));
        allow_the_request(&a);
        let connection = b.client.check_connection().unwrap();
        assert_eq!(connection.state, LinkState::Connected, "{connection:?}");
    }
}

#[test]
fn a_request_that_the_other_mac_no_longer_holds_does_not_wait() {
    for (removed_before, state) in [(false, LinkState::NeedsPairing), (true, LinkState::Removed)] {
        let a = Mac::new("Mac A");
        let mut b = Mac::new("Mac B");
        if removed_before {
            b.pair_with(&a, Level::Reading);
            let id = a.client.connected_macs().unwrap().macs[0].id.clone();
            a.client.remove_mac(&id).unwrap();
        }
        b.client.connect_to(&a.address()).unwrap();
        let asked = b.client.ask_to_pair().unwrap();
        assert_eq!(asked.state, LinkState::Waiting, "{asked:?}");
        a.server_clock.advance(24 * 60 * 60);

        let connection = b.client.check_connection().unwrap();

        assert_eq!(connection.state, state, "{connection:?}");
        assert_eq!(connection.name, "Mac A");
        assert_eq!(connection.pairing_number, None);
        assert_eq!(b.client.connection().unwrap(), connection);
        b.reopen_app();
        assert_ne!(b.client.connection().unwrap().state, LinkState::Waiting);

        b.client.connect_to(&a.address()).unwrap();
        let asked = b.client.ask_to_pair().unwrap();
        assert_eq!(asked.state, LinkState::Waiting, "{asked:?}");
        allow_the_request(&a);
        let connection = b.client.check_connection().unwrap();
        assert_eq!(connection.state, LinkState::Connected, "{connection:?}");
    }
}

#[test]
fn a_new_connect_uses_the_request_that_the_owner_allowed() {
    for removed_before in [false, true] {
        let a = Mac::new("Mac A");
        let b = Mac::new("Mac B");
        if removed_before {
            b.pair_with(&a, Level::Reading);
            let id = a.client.connected_macs().unwrap().macs[0].id.clone();
            a.client.remove_mac(&id).unwrap();
        }
        b.client.connect_to(&a.address()).unwrap();
        let asked = b.client.ask_to_pair().unwrap();
        assert_eq!(asked.state, LinkState::Waiting, "{asked:?}");
        b.client.use_this_mac().unwrap();
        allow_the_request(&a);
        for _ in 0..2 {
            let connection = b.client.connect_to(&a.address()).unwrap();
            assert_eq!(connection.state, LinkState::Connected, "{connection:?}");
            assert_eq!(connection.level, Some(Level::Reading));
        }
    }
}

#[test]
fn a_new_connect_shows_the_number_of_the_request_that_waits() {
    let a = Mac::new("Mac A");
    let b = Mac::new("Mac B");
    b.client.connect_to(&a.address()).unwrap();
    let number = b.client.ask_to_pair().unwrap().pairing_number;
    assert!(number.is_some());
    b.client.use_this_mac().unwrap();
    let connection = b.client.connect_to(&a.address()).unwrap();
    assert_eq!(connection.state, LinkState::Waiting);
    assert_eq!(connection.pairing_number, number);
    let requests = a.client.connected_macs().unwrap().requests;
    assert_eq!(Some(&requests[0].number), number.as_ref());
    assert_eq!(b.client.check_connection().unwrap(), connection);
}

#[test]
fn a_call_that_fails_after_the_user_left_the_other_mac_changes_no_state() {
    let a = Mac::new("Mac A");
    let mut b = Mac::new("Mac B");
    let relay = Relay::before(&a);
    b.pair_at(&relay.address, &a, Level::Reading);
    let calls: [fn(&Client); 2] = [
        |client| drop(client.libraries()),
        |client| drop(client.check_connection()),
    ];
    for call in calls {
        relay.open();
        let connection = b.client.connect_to(&relay.address).unwrap();
        assert_eq!(connection.state, LinkState::Connected, "{connection:?}");
        // The first call after a reopen makes a new connection.
        b.reopen_app();
        let comes = relay.hold();
        std::thread::scope(|scope| {
            let running = scope.spawn(|| call(&b.client));
            comes.recv().unwrap();
            b.client.use_this_mac().unwrap();
            relay.cut();
            running.join().unwrap();
        });
        assert_eq!(
            b.client.connection().unwrap(),
            Connection::this_mac("Mac B")
        );
    }
}

/// `change` waits for an older one, `switch` passes it, and `then` runs before `change` goes on.
fn change_passed_by_a_switch(
    client: &Client,
    change: impl FnOnce(&dyn Backend) -> ryn_api::ApiResult<()> + Send + 'static,
    switch: impl FnOnce(&dyn Backend) -> ryn_api::ApiResult<Connection> + Send + 'static,
    then: impl FnOnce(),
) {
    let stores = OpenStores::default();
    let (ends, end) = std::sync::mpsc::channel::<()>();
    let older = stores.begin_change(Touched::library_names(), move |_| end.recv());
    let waits = stores.begin_change(Touched::library_names(), change);
    let switch = stores.begin_switch(switch);
    std::thread::scope(|scope| {
        scope.spawn(|| older.run(client));
        let changed = scope.spawn(|| waits.run(client));
        let switched = switch.run(client).unwrap();
        switched.show(|connection| connection.unwrap());
        then();
        drop(ends);
        changed.join().unwrap().unwrap().unwrap();
    });
}

fn new_libraries(client: &Client) -> Vec<String> {
    let libraries = client.libraries().unwrap().into_iter();
    let names = libraries.map(|library| library.name);
    names.filter(|name| name != "My library").collect()
}

#[test]
fn a_change_that_a_switch_passes_goes_to_the_mac_that_the_user_saw() {
    let new_library = |name| move |backend: &dyn Backend| backend.create_library(name).map(drop);
    let a = Mac::new("Mac A");
    let b = Mac::new("Mac B");
    b.pair_with(&a, Level::Admin);
    let this_mac = |backend: &dyn Backend| backend.use_this_mac();
    change_passed_by_a_switch(&b.client, new_library("Of A"), this_mac, || ());
    assert_eq!(new_libraries(&a.client), ["Of A"]);
    assert_eq!(new_libraries(&b.client), [""; 0]);

    let address = a.address();
    let other_mac = move |backend: &dyn Backend| backend.connect_to(&address);
    change_passed_by_a_switch(&b.client, new_library("Of B"), other_mac, || ());
    assert_eq!(new_libraries(&b.client), ["Of A"], "Mac B shows Mac A");
    b.client.use_this_mac().unwrap();
    assert_eq!(new_libraries(&b.client), ["Of B"]);
}

#[test]
fn a_change_that_a_switch_passes_waits_in_the_queue_of_the_mac_that_is_away() {
    let a = Mac::new("Mac A");
    let (library, book) = a.library_with_a_book();
    let b = Mac::new("Mac B");
    let relay = Relay::before(&a);
    b.pair_at(&relay.address, &a, Level::Reading);
    let before = status_of(&a, &library, book);
    let stopped = Some(ReadingStatus::DidNotFinish);
    assert_ne!(before, stopped);
    let of = library.clone();
    change_passed_by_a_switch(
        &b.client,
        move |backend| backend.set_status(&of, book, stopped),
        |backend| backend.use_this_mac(),
        || relay.cut_open_connections(),
    );
    assert_eq!(status_of(&a, &library, book), before);
    assert_eq!(
        b.client.pending_changes().unwrap(),
        PendingChanges::default()
    );
    assert_eq!(
        b.client.connection().unwrap(),
        Connection::this_mac("Mac B")
    );
    relay.open();
    b.client.connect_to(&relay.address).unwrap();
    assert_eq!(status_of(&a, &library, book), stopped);
}

#[test]
fn a_change_that_a_switch_passes_keeps_the_open_book_of_the_mac_of_now() {
    let a = Mac::new("Mac A");
    let (library_of_a, book_of_a) = a.library_with_a_book();
    let clock = StepClock::at(1_800_000_000_000, 1);
    let c = Mac::with_core("Mac C", None, |paths, http| {
        core_with_clock(paths, http, clock.clone())
    });
    let (library, book) = c.library_with_a_book();
    let archive = c.client.create_library("Archive").unwrap().id;
    let file = epub(&c.paths.home, "Old");
    let old = c.client.add_books(&archive, &[file]).unwrap().added[0];
    let folder = data_folder(&c, &archive);
    let away = folder.with_extension("away");
    let time_read = || {
        let detail = c.client.book(&library, book).unwrap();
        detail.time_spent_seconds.unwrap_or(0)
    };

    let b = Mac::new("Mac B");
    let relay = Relay::before(&c);
    b.pair_at(&relay.address, &c, Level::Reading);
    let reader = b.client.open_reader(&library, book).unwrap();
    b.client.close_reader(&library, book).unwrap();
    let turn_page = |offset| {
        clock.advance(60);
        let chapter = reader.chapters[0].clone();
        let position = ReadingPosition::new(chapter, offset);
        b.client.set_reading_position(&library, book, &position)
    };
    b.pair_with(&a, Level::Reading);

    let stopped = Some(ReadingStatus::DidNotFinish);
    let address = relay.address.clone();
    change_passed_by_a_switch(
        &b.client,
        move |backend| backend.set_status(&library_of_a, book_of_a, stopped),
        move |backend| backend.connect_to(&address),
        || {
            b.client.open_reader(&library, book).unwrap();
            relay.cut_open_connections();
            turn_page(1).unwrap();
            let read = Some(ReadingStatus::Read);
            b.client.set_status(&archive, old, read).unwrap();
            c.server.core().close_all();
            std::fs::rename(&folder, &away).unwrap();
            relay.open();
            // The queue stops at the change of the missing library, after the end of the reading.
            let rated = b.client.set_rating(&library, book, Some(4));
            assert_eq!(rated.unwrap_err().kind, ErrorKind::Io);
        },
    );

    std::fs::rename(&away, &folder).unwrap();
    turn_page(2).unwrap();
    let before = time_read();
    turn_page(3).unwrap();
    turn_page(4).unwrap();
    b.client.close_reader(&library, book).unwrap();
    assert_eq!(time_read() - before, 120);
}

#[test]
fn a_server_that_waits_to_turn_on_stays_off_after_a_switch_to_another_mac() {
    let a = Mac::new("Mac A");
    let b = Mac::new("Mac B");
    b.pair_with(&a, Level::Reading);
    b.client.use_this_mac().unwrap();
    let address = a.address();
    let (tells, told) = std::sync::mpsc::channel();
    change_passed_by_a_switch(
        &b.client,
        move |backend| {
            let turned_on = backend.set_server_enabled(true);
            tells
                .send(turned_on.map_err(|error| error.message))
                .unwrap();
            Ok(())
        },
        move |backend| backend.connect_to(&address),
        || (),
    );
    let refused = ryn_text::text!("client-choose-this-mac-for-server");
    assert_eq!(told.recv().unwrap(), Err(refused.to_owned()));
}

#[test]
fn a_check_that_ends_after_cancel_does_not_connect() {
    for connections_before_cancel in [0, 1] {
        let a = Mac::new("Mac A");
        let b = Mac::new("Mac B");
        let relay = Relay::before(&a);
        b.client.connect_to(&relay.address).unwrap();
        b.client.ask_to_pair().unwrap();
        allow_the_request(&a);
        let comes = relay.hold();
        std::thread::scope(|scope| {
            let running = scope.spawn(|| b.client.check_connection());
            for _ in 0..connections_before_cancel {
                comes.recv().unwrap();
                relay.release();
            }
            comes.recv().unwrap();
            b.client.use_this_mac().unwrap();
            relay.open();
            assert_eq!(
                running.join().unwrap().unwrap(),
                Connection::this_mac("Mac B")
            );
        });
        assert_eq!(
            b.client.connection().unwrap(),
            Connection::this_mac("Mac B")
        );
    }
}

#[test]
fn a_connect_that_ends_after_a_newer_one_keeps_the_newer_connection() {
    let ends: [fn(&Relay); 2] = [Relay::cut, Relay::open];
    for end in ends {
        let a = Mac::new("Mac A");
        let b = Mac::new("Mac B");
        b.pair_with(&a, Level::Reading);
        b.client.use_this_mac().unwrap();
        let relay = Relay::before(&a);
        let comes = relay.hold();
        std::thread::scope(|scope| {
            let older = scope.spawn(|| b.client.connect_to(&relay.address));
            comes.recv().unwrap();
            let newer = b.client.connect_to(&a.address()).unwrap();
            assert_eq!(newer.state, LinkState::Connected, "{newer:?}");
            end(&relay);
            assert_eq!(older.join().unwrap().unwrap(), newer);
            assert_eq!(b.client.connection().unwrap(), newer);
        });
        b.client.libraries().unwrap();
    }
}

#[test]
fn a_connect_or_a_pairing_that_ends_after_the_choice_of_this_mac_changes_nothing() {
    type Call = fn(&Client, &str, &str) -> ryn_api::ApiResult<Connection>;
    let calls: [Call; 3] = [
        |client, address, _| client.connect_to(address),
        |client, _, code| client.pair_with_code(code),
        |client, _, _| client.ask_to_pair(),
    ];
    for call in calls {
        let a = Mac::new("Mac A");
        let mut b = Mac::new("Mac B");
        let relay = Relay::before(&a);
        let code = a.client.new_pairing_code(Level::Reading).unwrap().code;
        let connection = b.client.connect_to(&relay.address).unwrap();
        assert_eq!(connection.state, LinkState::NeedsPairing);
        let comes = relay.hold();
        std::thread::scope(|scope| {
            let running = scope.spawn(|| call(&b.client, &relay.address, &code));
            comes.recv().unwrap();
            b.client.use_this_mac().unwrap();
            relay.open();
            assert_eq!(
                running.join().unwrap().unwrap(),
                Connection::this_mac("Mac B")
            );
        });
        b.reopen_app();
        assert_eq!(
            b.client.connection().unwrap(),
            Connection::this_mac("Mac B")
        );
    }
}

#[test]
fn a_mac_whose_readwyn_server_is_off_accepts_no_other_mac() {
    let a = Mac::new("Mac A");
    let b = Mac::new("Mac B");
    a.client.create_library("A’s books").unwrap();
    let address = a.address();
    let c = Mac::new("Mac C");
    c.pair_with(&a, Level::Reading);
    assert_eq!(
        c.client.check_connection().unwrap().state,
        LinkState::Connected
    );
    a.server.save_enabled(false).unwrap();
    assert_eq!(
        c.client.check_connection().unwrap().state,
        LinkState::Unreachable
    );
    assert!(a.server.tcp_address().is_none());
    let connection = b.client.connect_to(&address).unwrap();
    assert_eq!(connection.state, LinkState::NoAnswer, "{connection:?}");
    assert!(!connection.shows_another_mac());
    assert!(connection.message.unwrap().starts_with("Can’t reach"));
    assert_eq!(b.client.libraries().unwrap().len(), 1);
    assert_eq!(
        a.client.new_pairing_code(Level::Reading).unwrap_err().kind,
        ErrorKind::Invalid
    );
    assert_eq!(a.client.libraries().unwrap().len(), 2);
}

#[test]
fn a_denied_mac_is_told_so() {
    let a = Mac::new("Mac A");
    let b = Mac::new("Mac B");
    b.client.connect_to(&a.address()).unwrap();
    b.client.ask_to_pair().unwrap();
    let request = a.client.connected_macs().unwrap().requests[0].clone();
    a.client
        .answer_request(&request.id, request.at, false, Level::Reading)
        .unwrap();
    let connection = b.client.check_connection().unwrap();
    assert_eq!(connection.state, LinkState::Denied);
    assert!(!connection.sent_nothing);
    assert_eq!(connection.message_note(), None);
}

#[test]
fn a_denied_mac_can_ask_again_or_pair_with_a_code() {
    let a = Mac::new("Mac A");
    let b = Mac::new("Mac B");
    b.client.connect_to(&a.address()).unwrap();
    for _ in 0..2 {
        let asked = b.client.ask_to_pair().unwrap();
        assert_eq!(asked.state, LinkState::Waiting, "{asked:?}");
        let request = a.client.connected_macs().unwrap().requests[0].clone();
        a.client
            .answer_request(&request.id, request.at, false, Level::Reading)
            .unwrap();
        let denied = b.client.connect_to(&a.address()).unwrap();
        assert_eq!(denied.state, LinkState::Denied, "{denied:?}");
        assert!(denied.must_pair(), "{denied:?}");
    }
    let code = a.client.new_pairing_code(Level::Reading).unwrap();
    let paired = b.client.pair_with_code(&code.code).unwrap();
    assert_eq!(paired.state, LinkState::Connected, "{paired:?}");
}

fn mac_that_lost_its_key(a: &Mac) -> Mac {
    let mut b = Mac::new("Mac B");
    b.pair_with(a, Level::Reading);
    b.secrets
        .delete(&format!("server-key:{}", a.server.id()))
        .unwrap();
    b.reopen_app();
    let connection = b.client.connect_to(&a.address()).unwrap();
    assert_eq!(connection.state, LinkState::NeedsPairing, "{connection:?}");
    b
}

fn mac_that_forgot(a: &Mac) -> Mac {
    let mut b = Mac::new("Mac B");
    b.pair_with(a, Level::Reading);
    pin_another_key(&mut b, a);
    b.client.check_connection().unwrap();
    let connection = b.client.forget_server(a.server.id()).unwrap();
    assert_eq!(connection.state, LinkState::NeedsPairing, "{connection:?}");
    b
}

/// As the store of Windows after a reset of the password: only a new value reads again.
struct LostSecrets {
    inner: Arc<MemorySecrets>,
    lost: std::sync::Mutex<String>,
}

impl SecretStore for LostSecrets {
    fn get(&self, key: &str) -> Result<Option<String>, String> {
        if *self.lost.lock().unwrap() == key {
            return Err(ryn_text::text!("core-secret-not-decrypted").to_owned());
        }
        self.inner.get(key)
    }

    fn set(&self, key: &str, value: &str) -> Result<(), String> {
        let mut lost = self.lost.lock().unwrap();
        if *lost == key {
            lost.clear();
        }
        self.inner.set(key, value)
    }

    fn delete(&self, key: &str) -> Result<(), String> {
        self.inner.delete(key)
    }
}

fn open_app_that_lost(mac: &mut Mac, key: String) {
    let core = mac.server.core().clone();
    mac.client = Client::new(
        core.clone(),
        Host::InProcess(mac.server.clone()),
        Identity {
            mac_id: core.device_id().to_owned(),
            mac_name: mac.name.clone(),
        },
        Arc::new(LostSecrets {
            inner: mac.secrets.clone(),
            lost: std::sync::Mutex::new(key),
        }),
        Arc::new(NoAgent),
    );
}

#[test]
fn a_key_that_can_never_be_decrypted_again_lets_the_user_pair_again() {
    let a = Mac::new("Mac A");
    let mut b = Mac::new("Mac B");
    b.pair_with(&a, Level::Reading);
    b.client.use_this_mac().unwrap();
    open_app_that_lost(&mut b, format!("server-key:{}", a.server.id()));

    let connection = b
        .client
        .connect_to(&a.address())
        .expect("the app asks to pair");
    assert_eq!(connection.state, LinkState::NeedsPairing, "{connection:?}");
    let code = a.client.new_pairing_code(Level::Reading).unwrap();
    let connection = b.client.pair_with_code(&code.code).unwrap();
    assert_eq!(connection.state, LinkState::Connected, "{connection:?}");
}

#[test]
fn a_request_whose_key_can_never_be_decrypted_again_can_be_sent_again() {
    let a = Mac::new("Mac A");
    let mut b = Mac::new("Mac B");
    b.client.connect_to(&a.address()).unwrap();
    b.client.ask_to_pair().unwrap();
    open_app_that_lost(&mut b, format!("pending-key:{}", a.address()));

    let connection = b.client.connection().unwrap();
    assert_eq!(connection.state, LinkState::NeedsPairing, "{connection:?}");
    assert!(matches!(connection.target, Target::AnotherMac { .. }));
    let connection = b.client.connect_to(&a.address()).unwrap();
    assert_ne!(connection.state, LinkState::Connected, "{connection:?}");
    let code = a.client.new_pairing_code(Level::Reading).unwrap();
    let connection = b.client.pair_with_code(&code.code).unwrap();
    assert_eq!(connection.state, LinkState::Connected, "{connection:?}");
}

#[test]
fn a_mac_that_the_other_mac_still_lists_waits_with_a_new_key_until_the_owner_allows_it() {
    for start in [mac_that_lost_its_key, mac_that_forgot] {
        let a = Mac::new("Mac A");
        let mut b = start(&a);
        let asked = b.client.ask_to_pair().unwrap();
        assert_eq!(asked.state, LinkState::Waiting, "{asked:?}");
        assert!(asked.pairing_number.is_some());

        assert_eq!(b.client.check_connection().unwrap(), asked);
        b.reopen_app();
        assert_eq!(b.client.check_connection().unwrap(), asked);
        b.client.use_this_mac().unwrap();
        let again = b.client.connect_to(&a.address()).unwrap();
        assert_eq!(again.state, LinkState::Waiting, "{again:?}");
        assert_eq!(again.pairing_number, asked.pairing_number);
        assert_eq!(b.client.check_connection().unwrap(), again);

        allow_the_request(&a);
        let connection = b.client.check_connection().unwrap();
        assert_eq!(connection.state, LinkState::Connected, "{connection:?}");
    }
}

#[test]
fn a_mac_that_the_other_mac_still_lists_is_told_that_its_new_key_is_denied() {
    let a = Mac::new("Mac A");
    let b = mac_that_lost_its_key(&a);
    b.client.ask_to_pair().unwrap();
    let request = a.client.connected_macs().unwrap().requests[0].clone();
    a.client
        .answer_request(&request.id, request.at, false, Level::Reading)
        .unwrap();
    for connection in [
        b.client.check_connection().unwrap(),
        b.client.connect_to(&a.address()).unwrap(),
    ] {
        assert_eq!(connection.state, LinkState::Denied, "{connection:?}");
        assert_eq!(
            connection.message,
            Some(ryn_text::text!(
                "client-did-not-allow-this-mac",
                name = "Mac A"
            ))
        );
    }
    let asked = b.client.ask_to_pair().unwrap();
    assert_eq!(asked.state, LinkState::Waiting, "{asked:?}");
    allow_the_request(&a);
    let connection = b.client.check_connection().unwrap();
    assert_eq!(connection.state, LinkState::Connected, "{connection:?}");
}

#[test]
fn a_foreign_request_with_the_id_of_a_paired_mac_changes_nothing_for_that_mac() {
    let a = Mac::new("Mac A");
    let mut b = Mac::new("Mac B");
    b.pair_with(&a, Level::Reading);
    let stranger = Client::new(
        b.server.core().clone(),
        Host::InProcess(b.server.clone()),
        Identity {
            mac_id: b.server.core().device_id().to_owned(),
            mac_name: "Stranger".into(),
        },
        Arc::new(MemorySecrets::default()),
        Arc::new(NoAgent),
    );
    stranger.use_this_mac().unwrap();
    stranger.connect_to(&a.address()).unwrap();
    let asked = stranger.ask_to_pair().unwrap();
    assert_eq!(asked.state, LinkState::Waiting, "{asked:?}");
    for allow in [None, Some(false)] {
        if allow.is_some() {
            let request = a.client.connected_macs().unwrap().requests[0].clone();
            a.client
                .answer_request(&request.id, request.at, false, Level::Reading)
                .unwrap();
        }
        b.reopen_app();
        let connection = b.client.connect_to(&a.address()).unwrap();
        assert_eq!(connection.state, LinkState::Connected, "{connection:?}");
        assert_eq!(b.client.libraries().unwrap().len(), 1);
    }
}

#[test]
fn a_server_with_another_key_is_refused_before_this_mac_sends_anything() {
    let a = Mac::new("Mac A");
    let mut b = Mac::new("Mac B");
    b.pair_with(&a, Level::Reading);
    pin_another_key(&mut b, &a);
    let connection = b.client.check_connection().unwrap();
    assert_eq!(connection.state, LinkState::Denied, "{connection:?}");
    assert_eq!(
        connection.message,
        Some(format!(
            "This is not the Mac A that {} paired with.",
            ryn_api::system::words("this Mac")
        ))
    );
    assert!(connection.sent_nothing);
    assert_eq!(
        connection.message_note(),
        Some("Readwyn closed the connection and sent nothing to it.")
    );
    assert!(!connection.shows_another_mac());
}

fn pin_another_key(mac: &mut Mac, server: &Mac) -> serde_json::Value {
    let before = pin_another_key_in(mac, &format!("server-key:{}", server.server.id()));
    mac.reopen_app();
    before
}

fn pin_another_key_in(mac: &Mac, name: &str) -> serde_json::Value {
    let mut item: serde_json::Value =
        serde_json::from_str(&mac.secrets.get(name).unwrap().unwrap()).unwrap();
    let before = item["server"]["key"].clone();
    item["server"]["key"] =
        serde_json::to_value(ryn_protocol::keys::HybridKey::generate().public()).unwrap();
    mac.secrets.set(name, &item.to_string()).unwrap();
    before
}

#[test]
fn forget_also_drops_the_key_of_an_old_request_to_pair() {
    let a = Mac::new("Mac A");
    let mut b = Mac::new("Mac B");
    b.client.connect_to(&a.address()).unwrap();
    b.client.ask_to_pair().unwrap();
    b.client.use_this_mac().unwrap();
    b.client.connect_to(&a.address()).unwrap();
    let code = a.client.new_pairing_code(Level::Reading).unwrap();
    let connection = b.client.pair_with_code(&code.code).unwrap();
    assert_eq!(connection.state, LinkState::Connected, "{connection:?}");
    pin_another_key_in(&b, &format!("pending-key:{}", a.address()));
    pin_another_key(&mut b, &a);
    let connection = b.client.check_connection().unwrap();
    assert_eq!(connection.state, LinkState::Denied, "{connection:?}");

    let connection = b.client.forget_server(a.server.id()).unwrap();
    assert_eq!(connection.state, LinkState::NeedsPairing, "{connection:?}");
    let code = a.client.new_pairing_code(Level::Reading).unwrap();
    let connection = b.client.pair_with_code(&code.code).unwrap();
    assert_eq!(connection.state, LinkState::Connected, "{connection:?}");
}

#[test]
fn forget_deletes_the_pin_of_a_server_with_another_key_and_a_new_pairing_pins_its_key() {
    let a = Mac::new("Mac A");
    let mut b = Mac::new("Mac B");
    let c = Mac::new("Mac C");
    b.pair_with(&c, Level::Reading);
    b.pair_with(&a, Level::Reading);
    let name_a = format!("server-key:{}", a.server.id());
    let name_c = format!("server-key:{}", c.server.id());
    let key_of_a = pin_another_key(&mut b, &a);
    let connection = b.client.check_connection().unwrap();
    assert_eq!(connection.state, LinkState::Denied, "{connection:?}");
    assert!(connection.sent_nothing);
    assert_eq!(connection.refused_pin.as_deref(), Some(a.server.id()));

    let connection = b.client.forget_server(a.server.id()).unwrap();
    assert!(b.secrets.get(&name_a).unwrap().is_none());
    assert!(b.secrets.get(&name_c).unwrap().is_some());
    assert_eq!(connection.state, LinkState::NeedsPairing, "{connection:?}");
    assert_eq!(connection.name, "Mac A");
    assert_eq!(connection.message, None);
    assert!(!connection.sent_nothing);
    assert_eq!(connection.refused_pin, None);
    assert!(!connection.shows_another_mac());
    assert_eq!(b.client.connection().unwrap(), connection);

    let code = a.client.new_pairing_code(Level::Admin).unwrap();
    let connection = b.client.pair_with_code(&code.code).unwrap();
    assert_eq!(connection.state, LinkState::Connected, "{connection:?}");
    assert_eq!(connection.level, Some(Level::Admin));
    let item: serde_json::Value =
        serde_json::from_str(&b.secrets.get(&name_a).unwrap().unwrap()).unwrap();
    assert_eq!(item["server"]["key"], key_of_a);
    b.reopen_app();
    let connection = b.client.check_connection().unwrap();
    assert_eq!(connection.state, LinkState::Connected, "{connection:?}");
}

#[test]
fn forget_refuses_another_server_and_a_connection_that_no_pin_refused() {
    let a = Mac::new("Mac A");
    let mut b = Mac::new("Mac B");
    let c = Mac::new("Mac C");
    b.pair_with(&c, Level::Reading);
    b.pair_with(&a, Level::Reading);
    let name_a = format!("server-key:{}", a.server.id());
    let name_c = format!("server-key:{}", c.server.id());
    let error = b.client.forget_server(a.server.id()).unwrap_err();
    assert_eq!(error.kind, ErrorKind::Invalid, "{error:?}");
    assert!(b.secrets.get(&name_a).unwrap().is_some());

    pin_another_key(&mut b, &a);
    let connection = b.client.check_connection().unwrap();
    assert_eq!(connection.state, LinkState::Denied, "{connection:?}");
    let error = b.client.forget_server(c.server.id()).unwrap_err();
    assert_eq!(error.kind, ErrorKind::Invalid, "{error:?}");
    assert!(b.secrets.get(&name_c).unwrap().is_some());
    assert!(b.secrets.get(&name_a).unwrap().is_some());
    assert_eq!(b.client.connection().unwrap(), connection);

    let d = Mac::new("Mac D");
    let e = Mac::new("Mac E");
    d.client.connect_to(&e.address()).unwrap();
    d.client.ask_to_pair().unwrap();
    let request = e.client.connected_macs().unwrap().requests[0].clone();
    e.client
        .answer_request(&request.id, request.at, false, Level::Reading)
        .unwrap();
    let connection = d.client.check_connection().unwrap();
    assert_eq!(connection.state, LinkState::Denied);
    assert_eq!(connection.refused_pin, None);
    let error = d.client.forget_server(e.server.id()).unwrap_err();
    assert_eq!(error.kind, ErrorKind::Invalid, "{error:?}");
}

#[test]
fn a_removed_mac_cannot_connect_until_it_pairs_again() {
    let a = Mac::new("Mac A");
    let b = Mac::new("Mac B");
    a.client.create_library("A’s books").unwrap();
    b.pair_with(&a, Level::Reading);
    let id = a.client.connected_macs().unwrap().macs[0].id.clone();
    a.client.remove_mac(&id).unwrap();
    let error = b.client.libraries().unwrap_err();
    assert_eq!(error.kind, ErrorKind::NotConnected, "{error:?}");
    let connection = b.client.connection().unwrap();
    assert_eq!(connection.state, LinkState::Removed);
    assert!(!connection.shows_another_mac());
    assert_eq!(connection.effective_level(), Level::Admin);
    assert_eq!(b.client.libraries().unwrap().len(), 1);
    let connection = b.client.connect_to(&a.address()).unwrap();
    assert_eq!(connection.state, LinkState::Removed);
    b.pair_with(&a, Level::Guest);
}

#[test]
fn an_empty_file_in_the_cache_of_the_other_mac_downloads_again() {
    let a = Mac::new("Mac A");
    let b = Mac::new("Mac B");
    let (library, book) = a.library_with_a_book();
    b.pair_with(&a, Level::Reading);
    let row = || {
        let rows = b
            .client
            .list_books(&library, &BookQuery::default())
            .unwrap();
        rows.into_iter().find(|row| row.id == book).unwrap()
    };
    let empty = |file: &Path| std::fs::write(file, b"").unwrap();
    let is_whole = |file: Option<PathBuf>| std::fs::metadata(file.unwrap()).unwrap().len() > 0;

    let file = b.client.book_file(&library, book).unwrap();
    let whole = std::fs::read(&file).unwrap();
    empty(&file);
    assert_eq!(b.client.book_file(&library, book).unwrap(), file);
    assert!(std::fs::read(&file).unwrap() == whole);

    empty(&row().thumb_path.unwrap());
    assert!(is_whole(row().thumb_path));

    empty(
        &b.client
            .book(&library, book)
            .unwrap()
            .row
            .cover_path
            .unwrap(),
    );
    assert!(is_whole(
        b.client.book(&library, book).unwrap().row.cover_path
    ));
}

#[test]
fn a_mac_that_needs_pairing_shows_its_own_libraries_and_no_error() {
    let a = Mac::new("Mac A");
    let b = Mac::new("Mac B");
    a.client.create_library("A’s books").unwrap();
    let connection = b.client.connect_to(&a.address()).unwrap();
    assert_eq!(connection.state, LinkState::NeedsPairing);
    assert_eq!(connection.name, "Mac A");
    assert_eq!(connection.message, None);
    assert!(!connection.shows_another_mac());
    assert_eq!(connection.effective_level(), Level::Admin);
    assert_eq!(b.client.libraries().unwrap().len(), 1);
}

#[test]
fn an_app_without_the_key_of_the_other_mac_must_pair_again() {
    let a = Mac::new("Mac A");
    let mut b = Mac::new("Mac B");
    a.client.create_library("A’s books").unwrap();
    b.pair_with(&a, Level::Admin);
    b.secrets
        .delete(&format!("server-key:{}", a.server.id()))
        .unwrap();
    b.reopen_app();
    let connection = b.client.connection().unwrap();
    assert_eq!(connection.state, LinkState::NeedsPairing, "{connection:?}");
    assert_eq!(connection.name, "Mac A");
    assert!(matches!(connection.target, Target::AnotherMac { .. }));
    assert!(!connection.shows_another_mac());
    assert_eq!(connection.level, None);
    assert_eq!(connection.effective_level(), Level::Admin);
    assert_eq!(b.client.libraries().unwrap().len(), 1);
    let code = a.client.new_pairing_code(Level::Guest).unwrap();
    let connection = b.client.pair_with_code(&code.code).unwrap();
    assert_eq!(connection.state, LinkState::Connected, "{connection:?}");
    assert_eq!(connection.level, Some(Level::Guest));
    assert_eq!(b.client.libraries().unwrap().len(), 2);
}

#[test]
fn an_app_that_mac_a_forgot_while_it_was_closed_must_pair_again() {
    let a = Mac::new("Mac A");
    let mut b = Mac::new("Mac B");
    a.client.create_library("A’s books").unwrap();
    b.pair_with(&a, Level::Reading);
    let id = a.client.connected_macs().unwrap().macs[0].id.clone();
    a.client.remove_mac(&id).unwrap();
    b.reopen_app();
    let _ = b.client.libraries();
    let connection = b.client.connection().unwrap();
    assert_eq!(connection.state, LinkState::Removed, "{connection:?}");
    assert!(!connection.shows_another_mac());
    assert_eq!(b.client.libraries().unwrap().len(), 1);
    b.pair_with(&a, Level::Reading);
}

#[test]
fn a_paired_mac_whose_name_no_longer_resolves_shows_as_unreachable() {
    let a = Mac::new("Mac A");
    let mut b = Mac::new("Mac B");
    b.pair_with(&a, Level::Reading);
    let file = b.paths.app_support.join("connection.json");
    let text = std::fs::read_to_string(&file).unwrap();
    std::fs::write(
        &file,
        text.replace(&a.address(), "readwyn-test.invalid:7313"),
    )
    .unwrap();
    b.reopen_app();
    b.client
        .list_books(&LibraryId("x".into()), &BookQuery::default())
        .unwrap_err();
    let connection = b.client.connection().unwrap();
    assert_eq!(connection.state, LinkState::Unreachable, "{connection:?}");
    assert_eq!(
        connection.message,
        Some(ryn_text::text!("client-cant-reach", name = "Mac A"))
    );
}

#[test]
fn switching_back_shows_this_macs_libraries_unchanged() {
    let a = Mac::new("Mac A");
    let b = Mac::new("Mac B");
    a.client.create_library("A’s books").unwrap();
    let own = b.client.create_library("B’s books").unwrap();
    b.pair_with(&a, Level::Reading);
    assert!(b.client.libraries().unwrap().iter().all(|l| l.id != own.id));
    let connection = b.client.use_this_mac().unwrap();
    assert_eq!(connection.target, Target::ThisMac);
    let libraries = b.client.libraries().unwrap();
    assert_eq!(libraries.len(), 2);
    assert!(libraries.iter().any(|l| l.id == own.id));
}

#[test]
fn a_book_available_offline_keeps_the_region_of_its_chinese() {
    let a = Mac::new("Mac A");
    let b = Mac::new("Mac B");
    let mut spec = ryn_fixtures::books::BookSpec::new("Harbour Sketches", "A. Writer");
    spec.language = "zh-TW".into();
    let (library, book) = a.library_of(&spec);
    b.pair_with(&a, Level::Reading);
    b.client
        .set_available_offline(&library, book, true)
        .unwrap();
    let connected = b.client.open_reader(&library, book).unwrap().language;
    a.server.release();
    let away = b.client.open_reader(&library, book).unwrap().language;
    assert_eq!(connected.as_deref(), Some("zh-TW"));
    assert_eq!(away, connected);
}

#[test]
fn a_book_available_offline_reads_while_the_other_mac_is_away() {
    let a = Mac::new("Mac A");
    let b = Mac::new("Mac B");
    let (library, book) = a.library_with_a_book();
    b.pair_with(&a, Level::Reading);
    b.client
        .list_books(&library, &BookQuery::default())
        .unwrap();
    b.client
        .set_available_offline(&library, book, true)
        .unwrap();
    assert_eq!(b.client.offline_books(&library).unwrap(), [book]);
    let address = a.address();
    a.server.release();

    let rows = b
        .client
        .list_books(&library, &BookQuery::default())
        .unwrap();
    assert!(!rows.is_empty());
    assert_eq!(b.client.connection().unwrap().state, LinkState::Unreachable);
    let reader = b.client.open_reader(&library, book).unwrap();
    b.client.reader_chapter(&library, book, 0).unwrap();
    let position = ReadingPosition::new(reader.chapters.last().unwrap().clone(), 1);
    b.client
        .set_reading_position(&library, book, &position)
        .unwrap();
    b.client.close_reader(&library, book).unwrap();

    let again = restart(&a, &address);
    assert_eq!(
        b.client.check_connection().unwrap().state,
        LinkState::Connected
    );
    let progress = again.core().book(&library, book).unwrap().row.percent_read;
    assert!(progress.is_some_and(|p| p > 0.0), "{progress:?}");
}

#[test]
fn find_in_a_kept_copy_gives_the_same_matches_as_the_other_mac() {
    let a = Mac::new("Mac A");
    let b = Mac::new("Mac B");
    let mut spec = ryn_fixtures::books::BookSpec::new("Harbour", "Ann Author");
    spec.chapters = vec![
        vec!["The harbour was quiet.".into()],
        vec!["No ship came to the harbour.".into()],
    ];
    let (library, book) = a.library_of(&spec);
    b.pair_with(&a, Level::Reading);
    b.client
        .set_available_offline(&library, book, true)
        .unwrap();
    a.client.open_reader(&library, book).unwrap();
    let there = a.client.search_book(&library, book, "harbour").unwrap();
    assert_eq!(there.matches.len(), 2);
    let contexts = a
        .client
        .match_contexts(&library, book, &there.matches)
        .unwrap();
    a.server.release();

    b.client.open_reader(&library, book).unwrap();
    let here = b.client.search_book(&library, book, "harbour").unwrap();
    assert_eq!(here, there);
    assert_eq!(
        b.client
            .match_contexts(&library, book, &here.matches)
            .unwrap(),
        contexts
    );
    let none = b.client.search_book(&library, book, "lighthouse").unwrap();
    assert!(none.matches.is_empty());
}

#[test]
fn a_note_and_a_bookmark_made_online_show_in_the_kept_copy() {
    let a = Mac::new("Mac A");
    let b = Mac::new("Mac B");
    let (library, book) = a.library_with_a_book();
    b.pair_with(&a, Level::Reading);
    b.client
        .set_available_offline(&library, book, true)
        .unwrap();

    let (made, chapter) = (0..64)
        .find_map(|chapter| {
            b.client
                .create_highlight(
                    &library,
                    book,
                    &NewHighlight {
                        chapter,
                        start: 0,
                        end: 20,
                        color: HighlightColor::Yellow,
                        note: Some("First thoughts.".into()),
                    },
                )
                .ok()
                .map(|made| (made, chapter))
        })
        .expect("a chapter with text");
    b.client
        .update_highlight(
            &library,
            book,
            &made.id,
            &HighlightChange::note(Some("Second thoughts.".into())).over(made.note.as_deref()),
        )
        .unwrap();
    // From Mac A: an online open on Mac B would keep the details of the book again.
    let chapters = a
        .server
        .core()
        .open_reader(&library, book)
        .unwrap()
        .chapters;
    a.server.core().close_reader(&library, book).unwrap();
    let bookmark = b
        .client
        .add_bookmark(
            &library,
            book,
            &ReadingPosition::new(chapters[chapter as usize].clone(), 0),
        )
        .unwrap();
    assert!(b.client.pending_changes().unwrap().is_empty());

    a.server.release();
    let reader = b.client.open_reader(&library, book).unwrap();
    assert!(
        reader.bookmarks.iter().any(|m| m.id == bookmark.id),
        "the bookmark made online is not in the kept copy: {:?}",
        reader.bookmarks
    );
    let note = b
        .client
        .reader_chapter(&library, book, chapter)
        .unwrap()
        .highlights
        .into_iter()
        .find(|h| h.id == made.id)
        .expect("the highlight made online shows in the kept copy")
        .note;
    assert_eq!(
        note.as_deref(),
        Some("Second thoughts."),
        "the kept copy shows the note of the moment when the book was kept: the next edit \
         of the note in the copy starts from it and writes it over the newer note"
    );
    b.client.close_reader(&library, book).unwrap();
}

fn finished(client: &dyn ryn_api::Backend, id: JobId) -> Job {
    let mut ended = None;
    wait_until("the end of the job", || {
        let jobs = client.jobs().unwrap();
        let job = jobs.into_iter().find(|job| job.id == id);
        let job = job.expect("the job is listed");
        ended = (job.state != JobState::Running).then_some(job);
        ended.is_some()
    });
    ended.unwrap()
}

#[test]
fn an_admin_mac_counts_renames_and_compacts_on_the_other_mac() {
    let a = Mac::new("Mac A");
    let b = Mac::new("Mac B");
    let library = a.library_with(&[1, 2, 3]);
    b.pair_with(&a, Level::Admin);
    let filter = Filter {
        status: Some(StatusFilter::Is(ReadingStatus::Read)),
        ..Filter::default()
    };
    assert_eq!(
        b.client.facets_for(&library, &filter).unwrap(),
        a.client.facets_for(&library, &filter).unwrap()
    );
    assert_eq!(
        b.client.notebook_counts(&library).unwrap(),
        a.client.notebook_counts(&library).unwrap()
    );
    assert_eq!(b.client.library_stats(&library).unwrap().books, 3);
    let renamed = b.client.rename_library(&library, "Shared").unwrap();
    assert_eq!(renamed.name, "Shared");
    assert!(
        a.client
            .libraries()
            .unwrap()
            .iter()
            .any(|l| l.id == library && l.name == "Shared")
    );
    b.client.remove_book(&library, BookId(1)).unwrap();
    assert_eq!(a.client.library_stats(&library).unwrap().removed_books, 1);
    let job = b.client.start_compact(&library).unwrap();
    assert_eq!(finished(&b.client, job.id).state, JobState::Done);
    assert_eq!(a.client.library_stats(&library).unwrap().removed_books, 0);
}

const OVER_THE_LIMIT_OF_THE_WIRE: u64 = (4 << 30) + 1;

fn lengthen(file: &Path, length: u64) {
    let file = std::fs::OpenOptions::new()
        .create(true)
        .write(true)
        .truncate(false)
        .open(file)
        .unwrap();
    file.set_len(length).unwrap();
}

#[test]
fn an_import_on_the_other_mac_sends_only_the_files_of_the_calibre_library() {
    let a = Mac::new("Mac A");
    let b = Mac::new("Mac B");
    b.pair_with(&a, Level::Admin);
    let root = b.paths.home.join("Calibre Library");
    // Several formats, a title that is not in Latin letters, and a book without a cover.
    ryn_fixtures::calibre::write_standard_books(&root, &[2, 9, 12]);
    lengthen(
        &root.join("full-text-search.db"),
        OVER_THE_LIMIT_OF_THE_WIRE,
    );

    assert_eq!(b.client.scan_calibre(None).unwrap().books, 3);
    let into = ImportInto::NewLibrary("From Mac B".into());
    let job = b.client.start_import(None, &into, &[]).unwrap();
    let done = finished(&b.client, job.id);

    assert_eq!(done.state, JobState::Done, "{done:?}");
    let libraries = a.client.libraries().unwrap();
    let made = libraries.iter().find(|one| one.id == job.library);
    assert_eq!(made.map(|one| one.name.as_str()), Some("From Mac B"));
    let own = b.client.local().import_calibre(None).unwrap().library.id;
    let books = |mac: &dyn ryn_api::Backend, library: &LibraryId| {
        let mut books: Vec<_> = mac
            .list_books(library, &BookQuery::default())
            .unwrap()
            .into_iter()
            .map(|row| (row.title, row.formats, row.cover_path.is_some()))
            .collect();
        books.sort_by(|a, b| a.0.cmp(&b.0));
        books
    };
    assert_eq!(books(&a.client, &job.library).len(), 3);
    assert_eq!(
        books(&a.client, &job.library),
        books(&**b.client.local(), &own)
    );
}

#[cfg(unix)]
#[test]
fn an_import_on_the_other_mac_passes_over_a_folder_that_does_not_open() {
    use std::os::unix::fs::PermissionsExt as _;
    let a = Mac::new("Mac A");
    let b = Mac::new("Mac B");
    b.pair_with(&a, Level::Admin);
    let root = b.paths.home.join("Calibre Library");
    ryn_fixtures::calibre::write_standard_books(&root, &[3]);
    let closed = root.join("lost+found");
    std::fs::create_dir(&closed).unwrap();
    std::fs::set_permissions(&closed, std::fs::Permissions::from_mode(0o000)).unwrap();
    if std::fs::read_dir(&closed).is_ok() {
        ryn_test_rules::skip("the test runs as the superuser, who opens each folder");
        return;
    }

    let into = ImportInto::NewLibrary("From Mac B".into());
    let started = b.client.start_import(None, &into, &[]);

    std::fs::set_permissions(&closed, std::fs::Permissions::from_mode(0o700)).unwrap();
    let done = finished(&b.client, started.unwrap().id);
    assert_eq!(done.state, JobState::Done, "{done:?}");
    assert_eq!(a.client.library_stats(&done.library).unwrap().books, 1);
}

#[cfg(unix)]
#[test]
fn an_import_on_the_other_mac_stops_at_a_book_folder_that_does_not_open() {
    use std::os::unix::fs::PermissionsExt as _;
    let a = Mac::new("Mac A");
    let b = Mac::new("Mac B");
    b.pair_with(&a, Level::Admin);
    let root = b.paths.home.join("Calibre Library");
    ryn_fixtures::calibre::write_standard_books(&root, &[1, 3]);
    let closed = root.join("Jane Austen/Emma (3)");
    std::fs::set_permissions(&closed, std::fs::Permissions::from_mode(0o000)).unwrap();
    if std::fs::read_dir(&closed).is_ok() {
        ryn_test_rules::skip("the test runs as the superuser, who opens each folder");
        return;
    }

    let into = ImportInto::NewLibrary("From Mac B".into());
    let started = b.client.start_import(None, &into, &[]);
    let without_the_book = b.client.start_import(None, &into, &[BookId(3)]);

    std::fs::set_permissions(&closed, std::fs::Permissions::from_mode(0o700)).unwrap();
    assert_eq!(
        started.map(|_| ()).map_err(|error| error.message),
        Err(ryn_api::fault::Fault::NoAccess.message())
    );
    let done = finished(&b.client, without_the_book.unwrap().id);
    assert_eq!(done.state, JobState::Done, "{done:?}");
    assert_eq!(a.client.library_stats(&done.library).unwrap().books, 1);
}

#[test]
fn a_book_over_the_limit_of_the_wire_is_refused_by_its_name() {
    let a = Mac::new("Mac A");
    let b = Mac::new("Mac B");
    b.pair_with(&a, Level::Admin);
    let root = b.paths.home.join("Calibre Library");
    ryn_fixtures::calibre::write_standard_books(&root, &[1, 3]);
    let dune = root.join("Frank Herbert/Dune (1)/Dune - Frank Herbert.epub");
    lengthen(&dune, OVER_THE_LIMIT_OF_THE_WIRE);
    let library = b.client.libraries().unwrap()[0].id.clone();

    let into = ImportInto::NewLibrary("From Mac B".into());
    let error = b.client.start_import(None, &into, &[]).unwrap_err();
    assert_eq!(error.kind, ErrorKind::Invalid, "{error:?}");
    assert!(
        error.message.contains("Dune - Frank Herbert.epub"),
        "{error:?}"
    );

    let report = b
        .client
        .add_books(&library, std::slice::from_ref(&dune))
        .unwrap();
    assert_eq!(report.failed, [(dune, error)]);

    let job = b.client.start_import(None, &into, &[BookId(1)]).unwrap();
    let done = finished(&b.client, job.id);
    assert_eq!(done.state, JobState::Done, "{done:?}");
    assert_eq!(a.client.library_stats(&job.library).unwrap().books, 1);
}

#[test]
fn a_kobo_on_a_reading_mac_syncs_through_the_other_mac() {
    use ryn_api::{SyncChoices, SyncDirection, SyncItem};
    let a = Mac::new("Mac A");
    let b = Mac::new("Mac B");
    let (library, dune) = a.library_with_a_book();
    for shelf in a.client.book(&library, dune).unwrap().row.shelves {
        a.client.set_shelf(&library, dune, &shelf, false).unwrap();
    }
    a.client
        .set_shelf(&library, dune, "Favourites", true)
        .unwrap();
    b.pair_with(&a, Level::Reading);
    let mount = b.paths.mount_roots[0].join("KOBOeReader");
    ryn_fixtures::kobo::write_device(&mount, &[]);
    let report = b.client.send_to_device(&library, &[dune]).unwrap();
    assert_eq!(report.copied, [dune]);
    let files = b.client.device_files(&library, dune).unwrap();
    assert_eq!(files.len(), 1, "{files:?}");
    assert_eq!(files[0].mount, mount);
    let path = files[0].path.clone();
    std::fs::remove_dir_all(mount.join(".kobo")).unwrap();
    let mut on_kobo = ryn_fixtures::kobo::KoboBook::new(&path, "Dune", "Frank Herbert");
    on_kobo.file = Some(std::fs::read(mount.join(&path)).unwrap());
    ryn_fixtures::kobo::write_device(&mount, &[on_kobo]);

    let counts = b.client.sync_counts(&library, &mount).unwrap();
    assert!(counts.to_device.changes >= 1, "{counts:?}");
    let preview = b
        .client
        .preview_device_sync(&library, &mount, SyncDirection::ToDevice)
        .unwrap();
    assert!(preview.rows.iter().any(|r| r.item
        == SyncItem::AddShelf {
            shelf: "Favourites".into()
        }));
    let report = b
        .client
        .apply_device_sync(
            &library,
            preview.id,
            &SyncChoices {
                merge: true,
                unchecked: Vec::new(),
            },
        )
        .unwrap();
    assert_eq!(report.shelves_added, 1);
    let device = ryn_kobo::detect(&b.paths.mount_roots[0]).remove(0);
    let collections = device.read_collections().unwrap().unwrap();
    assert_eq!(collections.len(), 1);
    assert_eq!(collections[0].collection, "Favourites");
    let recent = b.client.recent_syncs(&library, 5).unwrap();
    assert_eq!(recent[0].direction, Some(SyncDirection::ToDevice));
    let known = b.client.known_devices().unwrap();
    assert_eq!(known.len(), 1);
    assert_eq!(known[0].connected.as_deref(), Some(mount.as_path()));
    b.client
        .rename_device(&known[0].key, Some("Travel Kobo"))
        .unwrap();
    assert_eq!(a.client.known_devices().unwrap()[0].name, "Travel Kobo");
    assert_eq!(
        b.client.forget_device(&known[0].key).unwrap_err().kind,
        ErrorKind::Forbidden
    );
    b.client.remove_from_device(&library, dune, &mount).unwrap();
    assert!(!mount.join(&path).exists());
    assert_eq!(b.client.device_files(&library, dune).unwrap(), []);
    assert!(!b.client.detect_devices().unwrap()[0].writing);
}

#[test]
fn a_book_stays_on_the_e_reader_of_a_mac_whose_level_does_not_allow_its_removal() {
    use ryn_api::{SyncChoices, SyncDirection};
    use ryn_fixtures::mtp::{self as fixtures, Band};
    use ryn_mtp::testing::{VirtualBus, VirtualDevice};
    let a = Mac::new("Mac A");
    let b = Mac::new("Mac B");
    let (library, dune) = a.library_with_a_book();
    b.pair_with(&a, Level::Reading);

    let kobo = b.paths.mount_roots[0].join("KOBOeReader");
    ryn_fixtures::kobo::write_device(&kobo, &[]);
    b.client.send_to_device(&library, &[dune]).unwrap();
    let on_kobo = kobo.join(&b.client.device_files(&library, dune).unwrap()[0].path);

    let kindle = b.paths.home.join("kindle");
    fixtures::write_device(Band::Kindle5_17_1, &kindle).unwrap();
    let on_kindle = kindle.join(fixtures::DUNE_PATH);
    let bus = VirtualBus::new();
    b.client.local().use_mtp_bus(Arc::new(bus.clone()));
    bus.plug(VirtualDevice::new(ryn_mtp::KINDLE, 1, "Kindle", kindle));
    let over_mtp = b
        .client
        .detect_devices()
        .unwrap()
        .into_iter()
        .map(|device| device.mount_point)
        .find(|mount| *mount != kobo)
        .unwrap();
    let preview = b
        .client
        .preview_device_sync(&library, &over_mtp, SyncDirection::FromDevice)
        .unwrap();
    let choices = SyncChoices {
        merge: true,
        unchecked: Vec::new(),
    };
    b.client
        .apply_device_sync(&library, preview.id, &choices)
        .unwrap();
    assert_eq!(b.client.device_files(&library, dune).unwrap().len(), 2);

    let id = a.client.connected_macs().unwrap().macs[0].id.clone();
    a.client.set_mac_level(&id, Level::Guest).unwrap();
    for (mount, file) in [(&kobo, &on_kobo), (&over_mtp, &on_kindle)] {
        assert!(file.is_file(), "control: {}", file.display());
        let refused = b.client.remove_from_device(&library, dune, mount);
        assert!(file.is_file(), "{} is gone", file.display());
        assert_eq!(refused.unwrap_err().kind, ErrorKind::Forbidden);
    }
    assert_eq!(b.client.device_files(&library, dune).unwrap().len(), 2);

    a.client.set_mac_level(&id, Level::Reading).unwrap();
    for (mount, file) in [(&kobo, &on_kobo), (&over_mtp, &on_kindle)] {
        b.client.remove_from_device(&library, dune, mount).unwrap();
        assert!(!file.exists(), "{}", file.display());
    }
    assert_eq!(b.client.device_files(&library, dune).unwrap(), []);
}

#[test]
fn a_kindle_on_a_reading_mac_syncs_through_the_other_mac() {
    use ryn_api::{SyncChoices, SyncDirection, SyncField, SyncItem};
    use ryn_fixtures::kindle::{KindleBook, MbpEntry, kindle_mbp, write_kindle};
    let a = Mac::new("Mac A");
    let b = Mac::new("Mac B");
    let library = a.library_with(&[1, 3]);
    let dune = BookId(1);
    b.pair_with(&a, Level::Reading);
    let mount = b.paths.mount_roots[0].join("Kindle");
    let spec = ryn_fixtures::calibre::standard_books()
        .into_iter()
        .find(|book| book.id == 1)
        .unwrap()
        .spec;
    let mut book = KindleBook::new("documents/Dune - Frank Herbert.mobi", spec, 0xD0E);
    let html = book.html();
    let paragraph = book.spec.chapters[1][1].clone();
    let start = html.find(paragraph.as_str()).unwrap() as u32;
    book.mbp = Some(kindle_mbp(
        "Dune",
        book.uid,
        html.len() as u32 / 4,
        1_790_000_000,
        &[MbpEntry::Highlight {
            start,
            end: start + 14,
            text: "sand sand sand".into(),
        }],
    ));
    let mut other = ryn_fixtures::books::BookSpec::new("Not Here", "Nobody");
    other.chapters = vec![vec!["Only on the Kindle.".into()]];
    write_kindle(
        &mount,
        &[book, KindleBook::new("documents/Not Here.mobi", other, 9)],
    );
    std::fs::write(
        mount.join("documents/Emma_B0EMMA0001.kfx"),
        b"\xe0\x01\x00\xea not a MOBI book",
    )
    .unwrap();
    std::fs::write(
        mount.join("documents/My Clippings.txt"),
        "\u{feff}Emma (Austen, Jane)\r\n- Your Highlight on Location 1-1 | Added on Monday, September 28, 2026 1:03:31 AM\r\n\r\nthe text of Emma.\r\n==========\r\n",
    )
    .unwrap();

    let preview = b
        .client
        .preview_device_sync(&library, &mount, SyncDirection::FromDevice)
        .unwrap();
    assert!(
        preview.rows.iter().any(
            |r| matches!(&r.item, SyncItem::AddHighlight { text, .. } if text == "sand sand sand")
        ),
        "{:?}",
        preview.rows
    );
    b.client
        .apply_device_sync(
            &library,
            preview.id,
            &SyncChoices {
                merge: true,
                unchecked: Vec::new(),
            },
        )
        .unwrap();
    let detail = a.client.book(&library, dune).unwrap();
    let highlight = detail
        .annotations
        .iter()
        .find(|h| h.text == "sand sand sand")
        .unwrap();
    assert_eq!(highlight.source, "kindle");
    assert!(highlight.anchor.is_some());
    let clipped = a.client.book(&library, BookId(3)).unwrap().annotations;
    assert_eq!(clipped.len(), 1, "{clipped:?}");
    assert_eq!(clipped[0].text, "the text of Emma.");
    assert!(clipped[0].anchor.is_some());
    assert!(mount.join(".readwyn/device-id").is_file());
    let known = b.client.known_devices().unwrap();
    assert_eq!(known.len(), 1);
    assert!(known[0].key.starts_with("kindle:"));
    assert_eq!(known[0].connected.as_deref(), Some(mount.as_path()));
    let contents = b.client.device_books(&library).unwrap();
    assert_eq!(contents.not_in_library.len(), 1);
    assert_eq!(contents.not_in_library[0].title, "Not Here");

    a.client.record_progress(&library, dune, 75.0).unwrap();
    for old in a.client.book(&library, dune).unwrap().row.shelves {
        a.client.set_shelf(&library, dune, &old, false).unwrap();
    }
    a.client
        .set_shelf(&library, dune, "Favourites", true)
        .unwrap();
    let preview = b
        .client
        .preview_device_sync(&library, &mount, SyncDirection::ToDevice)
        .unwrap();
    assert!(preview.rows.iter().all(|r| matches!(
        &r.item,
        SyncItem::Field {
            field: SyncField::Progress,
            ..
        } | SyncItem::AddShelf { .. }
    )));
    assert!(
        preview
            .rows
            .iter()
            .any(|r| matches!(&r.item, SyncItem::AddShelf { shelf } if shelf == "Favourites"))
    );
    assert!(preview.notice.as_ref().is_some_and(|n| n.experimental));
    let mbp = mount.join("documents/Dune - Frank Herbert.mbp");
    let before = std::fs::read(&mbp).unwrap();
    let report = b
        .client
        .apply_device_sync(
            &library,
            preview.id,
            &SyncChoices {
                merge: true,
                unchecked: Vec::new(),
            },
        )
        .unwrap();
    assert_ne!(std::fs::read(&mbp).unwrap(), before);
    assert_eq!(report.shelves_added, 1);
    assert!(report.notice.is_some());
    let collections: serde_json::Value =
        serde_json::from_slice(&std::fs::read(mount.join("system/collections.json")).unwrap())
            .unwrap();
    assert_eq!(
        collections["Favourites@en-US"]["items"],
        serde_json::json!([ryn_kindle::collections::path_item(
            "documents/Dune - Frank Herbert.mobi"
        )])
    );
    let device = ryn_kindle::KindleDevice::at(&mount).unwrap();
    let on_kindle = device
        .list_books()
        .into_iter()
        .find(|b| b.title == "Dune")
        .unwrap();
    assert_eq!(on_kindle.percent_read.map(|p| p.round()), Some(75.0));
    let mobi = std::fs::read(mount.join("documents/Dune - Frank Herbert.mobi")).unwrap();
    assert!(ryn_convert::mobi_text(&mobi).is_ok());

    b.client.remove_from_device(&library, dune, &mount).unwrap();
    assert!(!mount.join("documents/Dune - Frank Herbert.mobi").exists());
    assert!(!mbp.exists());
    assert!(!b.client.detect_devices().unwrap()[0].writing);
}

/// It writes to the Kindle. Run it in the test VM on a clone (`tools/readwyn-vm kindle
/// ~/kindle/kindle.img`), with `RYN_IMAGE_MOUNT_ROOT=/Volumes`.
#[test]
#[ignore = "on request, the images of the owner: needs a clone of the Kindle image of the owner"]
fn the_kindle_image_syncs_through_the_other_mac() {
    use ryn_api::{SyncChoices, SyncDirection, SyncField, SyncItem};
    let root = std::env::var_os("RYN_IMAGE_MOUNT_ROOT")
        .map(PathBuf::from)
        .expect("set RYN_IMAGE_MOUNT_ROOT");
    let a = Mac::new("Mac A");
    let b = Mac::with_mount_root("Mac B", Some(root));
    let device = b
        .client
        .detect_devices()
        .unwrap()
        .into_iter()
        .find(|d| d.kind == ryn_api::DeviceKind::Kindle)
        .expect("the Kindle on Mac B");
    let mount = device.mount_point.clone();
    let mut books = Vec::new();
    let mut guide = Vec::new();
    let mut stack = vec![mount.join("documents")];
    while let Some(dir) = stack.pop() {
        for entry in std::fs::read_dir(&dir).unwrap().flatten() {
            let path = entry.path();
            let name = entry.file_name().to_string_lossy().into_owned();
            if name.starts_with('.') {
                continue;
            }
            if path.is_dir() {
                stack.push(path);
            } else if name.ends_with(".mobi") || name.ends_with(".azw") {
                let copy = a.paths.home.join("incoming").join(&name);
                std::fs::create_dir_all(copy.parent().unwrap()).unwrap();
                std::fs::copy(&path, &copy).unwrap();
                if name.contains("Kindle_Users_Guide") {
                    guide.push(copy);
                } else {
                    books.push(copy);
                }
            }
        }
    }
    let library = a.client.create_library("Kindle books").unwrap().id;
    a.client.add_books(&library, &books).unwrap();
    a.client.add_books(&library, &guide).unwrap();
    b.pair_with(&a, Level::Reading);

    let preview = b
        .client
        .preview_device_sync(&library, &mount, SyncDirection::FromDevice)
        .unwrap();
    for row in &preview.rows {
        println!("  {} · {:?}", row.book_title, row.item);
    }
    let progress = preview
        .rows
        .iter()
        .filter(|r| {
            matches!(
                r.item,
                SyncItem::Field {
                    field: SyncField::Progress,
                    ..
                }
            )
        })
        .count();
    assert_eq!(progress, 5);
    assert!(preview.rows.iter().any(|r| matches!(&r.item,
        SyncItem::AddHighlight { version, .. } if version.note.is_some())));
    b.client
        .apply_device_sync(
            &library,
            preview.id,
            &SyncChoices {
                merge: true,
                unchecked: Vec::new(),
            },
        )
        .unwrap();
    let id = std::fs::read_to_string(mount.join(".readwyn/device-id")).unwrap();
    let known = a.client.known_devices().unwrap();
    assert_eq!(known[0].key, format!("kindle:{}", id.trim()));
    let rows = a
        .client
        .list_books(&library, &BookQuery::default())
        .unwrap();
    let guide_id = rows.iter().find(|r| r.title.contains("User")).unwrap().id;
    let note = a
        .client
        .book(&library, guide_id)
        .unwrap()
        .annotations
        .into_iter()
        .find(|h| h.note.is_some())
        .unwrap();
    println!(
        "note on Mac A: “{}” · anchor {:?}",
        note.text,
        note.anchor.as_ref().map(|x| (&x.chapter, x.start))
    );
    assert_eq!(note.source, "kindle");
    assert!(note.anchor.is_some());

    let book = rows.iter().find(|r| r.title == "நகரம்").unwrap().id;
    a.client.record_progress(&library, book, 60.0).unwrap();
    let preview = b
        .client
        .preview_device_sync(&library, &mount, SyncDirection::ToDevice)
        .unwrap();
    assert!(!preview.rows.is_empty());
    assert!(preview.rows.iter().all(|r| matches!(
        r.item,
        SyncItem::Field {
            field: SyncField::Progress,
            ..
        }
    )));
    let report = b
        .client
        .apply_device_sync(
            &library,
            preview.id,
            &SyncChoices {
                merge: true,
                unchecked: Vec::new(),
            },
        )
        .unwrap();
    println!("Readwyn → Device through Mac A: {report:?}");
    let kindle = ryn_kindle::KindleDevice::at(&mount).unwrap();
    let on_kindle = kindle
        .list_books()
        .into_iter()
        .find(|x| x.title == "நகரம்")
        .unwrap();
    println!("நகரம் on the Kindle: {:?}%", on_kindle.percent_read);
    assert_eq!(on_kindle.percent_read.map(|p| p.round()), Some(60.0));
    let backups = b.paths.app_support.join("kobo-backups");
    let backup = std::fs::read_dir(&backups)
        .unwrap()
        .flatten()
        .find(|e| e.file_name().to_string_lossy().ends_with("-kindle"))
        .expect("a backup of the Kindle files on Mac B");
    println!("backup on Mac B: {}", backup.path().display());
    for entry in [
        "documents/cujaataa/nkrm - cujaataa.mobi",
        "documents/Kindle_Users_Guide.azw",
    ] {
        let bytes = std::fs::read(mount.join(entry)).unwrap();
        assert!(ryn_convert::mobi_text(&bytes).is_ok(), "{entry}");
    }
    let aram = rows.iter().find(|r| r.title == "அறம்").unwrap().id;
    assert_eq!(b.client.device_files(&library, aram).unwrap().len(), 1);
    let mut spec = ryn_fixtures::books::BookSpec::new("A Sent Book", "Readwyn Test");
    spec.chapters = vec![vec!["Sent through the other Mac.".into()]];
    let epub = a.paths.home.join("incoming/sent.epub");
    std::fs::write(&epub, ryn_fixtures::books::epub(&spec)).unwrap();
    let sent = a.client.add_books(&library, &[epub]).unwrap().added[0];
    let report = b.client.send_to_device(&library, &[sent]).unwrap();
    assert_eq!(report.copied, [sent], "{report:?}");
    let files = b.client.device_files(&library, sent).unwrap();
    println!("sent through Mac A: {files:?}");
    assert_eq!(files[0].device_name, "Kindle");
    let bytes = std::fs::read(mount.join(&files[0].path)).unwrap();
    assert!(
        String::from_utf8_lossy(&ryn_convert::mobi_text(&bytes).unwrap().text)
            .contains("other Mac")
    );
    b.client.remove_from_device(&library, sent, &mount).unwrap();
    assert!(!mount.join(&files[0].path).exists());
    assert!(!b.client.detect_devices().unwrap()[0].writing);
    println!("every check through the other Mac passed");
}

#[test]
fn a_guest_mac_asks_for_read_access_and_the_owner_allows_it() {
    let a = Mac::new("Mac A");
    let b = Mac::new("Mac B");
    let (library, book) = a.library_with_a_book();
    b.pair_with(&a, Level::Guest);
    let connection = b.client.ask_for_level(Level::Reading).unwrap();
    assert_eq!(connection.asked_for, Some(Level::Reading));
    assert_eq!(connection.level, Some(Level::Guest));

    let requests = a.client.connected_macs().unwrap().access_requests;
    assert_eq!(requests.len(), 1);
    assert_eq!(requests[0].name, "Mac B");
    assert_eq!(requests[0].current, Level::Guest);
    assert_eq!(requests[0].level, Level::Reading);
    let status = a.client.server_status().unwrap();
    assert_eq!(status.access_requests, 1);
    assert_eq!(status.waiting_requests(), 1);

    let connection = b.client.check_connection().unwrap();
    assert_eq!(connection.asked_for, Some(Level::Reading));
    assert_eq!(connection.level, Some(Level::Guest));

    a.client
        .answer_access_request(&requests[0].id, true, requests[0].level, requests[0].at)
        .unwrap();
    assert_eq!(a.client.server_status().unwrap().access_requests, 0);
    let connection = b.client.check_connection().unwrap();
    assert_eq!(connection.level, Some(Level::Reading), "{connection:?}");
    assert_eq!(connection.asked_for, None);
    assert_eq!(connection.message, None);
    b.client
        .set_status(&library, book, Some(ReadingStatus::Read))
        .unwrap();
    assert_eq!(status_of(&a, &library, book), Some(ReadingStatus::Read));
}

#[test]
fn a_denied_access_request_is_told_so() {
    let a = Mac::new("Mac A");
    let b = Mac::new("Mac B");
    b.pair_with(&a, Level::Guest);
    b.client.ask_for_level(Level::Reading).unwrap();
    let request = a.client.connected_macs().unwrap().access_requests[0].clone();
    a.client
        .answer_access_request(&request.id, false, request.level, request.at)
        .unwrap();
    let connection = b.client.check_connection().unwrap();
    assert_eq!(connection.state, LinkState::Connected);
    assert_eq!(connection.level, Some(Level::Guest));
    assert_eq!(connection.asked_for, None);
    assert_eq!(
        connection.message.as_deref(),
        Some("Mac A did not allow Read access.")
    );
    let connection = b.client.ask_for_level(Level::Reading).unwrap();
    assert_eq!(connection.asked_for, Some(Level::Reading));
    assert_eq!(connection.message, None);
}

#[test]
fn only_a_higher_level_on_another_mac_can_be_asked_for() {
    let a = Mac::new("Mac A");
    let b = Mac::new("Mac B");
    assert_eq!(
        b.client.ask_for_level(Level::Reading).unwrap_err().kind,
        ErrorKind::Invalid,
        "the libraries of this Mac"
    );
    b.pair_with(&a, Level::Reading);
    assert_eq!(
        b.client.ask_for_level(Level::Reading).unwrap_err().kind,
        ErrorKind::Invalid
    );
    assert!(
        a.client
            .connected_macs()
            .unwrap()
            .access_requests
            .is_empty()
    );
}

#[test]
fn a_new_level_reaches_the_other_mac_at_its_next_check() {
    let a = Mac::new("Mac A");
    let b = Mac::new("Mac B");
    b.pair_with(&a, Level::Reading);
    b.client.libraries().unwrap();
    let id = a.client.connected_macs().unwrap().macs[0].id.clone();
    a.client.set_mac_level(&id, Level::Admin).unwrap();
    assert_eq!(
        b.client.check_connection().unwrap().level,
        Some(Level::Admin)
    );
}

#[test]
fn the_changes_that_wait_for_the_other_mac_are_counted() {
    let a = Mac::new("Mac A");
    let b = Mac::new("Mac B");
    let (library, book) = a.library_with_a_book();
    b.pair_with(&a, Level::Reading);
    b.client
        .set_available_offline(&library, book, true)
        .unwrap();
    assert_eq!(
        b.client.pending_changes().unwrap(),
        PendingChanges::default()
    );
    a.server.release();

    let reader = b.client.open_reader(&library, book).unwrap();
    b.client.reader_chapter(&library, book, 0).unwrap();
    for offset in [1, 2] {
        let position = ReadingPosition::new(reader.chapters[0].clone(), offset);
        b.client
            .set_reading_position(&library, book, &position)
            .unwrap();
    }
    let highlight = |start| NewHighlight {
        chapter: 0,
        start,
        end: start + 5,
        color: HighlightColor::Yellow,
        note: None,
    };
    let first = b
        .client
        .create_highlight(&library, book, &highlight(0))
        .unwrap();
    b.client
        .update_highlight(
            &library,
            book,
            &first.id,
            &ryn_api::HighlightChange::both(Some("A note".into()), HighlightColor::Yellow),
        )
        .unwrap();
    b.client
        .create_highlight(&library, book, &highlight(10))
        .unwrap();
    let gone = b
        .client
        .create_highlight(&library, book, &highlight(20))
        .unwrap();
    b.client.delete_highlight(&library, book, &gone.id).unwrap();
    let place = ReadingPosition::new(reader.chapters[0].clone(), 7);
    let mark = b.client.add_bookmark(&library, book, &place).unwrap();
    b.client.remove_bookmark(&library, book, &mark.id).unwrap();
    b.client.close_reader(&library, book).unwrap();

    let pending = b.client.pending_changes().unwrap();
    assert_eq!(
        pending,
        PendingChanges {
            books: 1,
            highlights: 2,
            bookmarks: 0,
            words: 0,
        }
    );
    assert_eq!(
        pending.sentence("Mac A").as_deref(),
        Some("Progress in 1 book and 2 highlights go to Mac A when it is back.")
    );
}

#[test]
fn a_word_saved_while_the_other_mac_is_away_looks_up_as_saved() {
    let a = Mac::new("Mac A");
    let b = Mac::new("Mac B");
    let (library, book) = a.library_with_a_book();
    b.pair_with(&a, Level::Reading);
    let saved = |paragraph: &str| {
        let lookup = b.client.look_up(paragraph, 4).unwrap().expect("a word");
        lookup.readings[0].saved
    };
    assert!(!saved("the forlornness of it"));
    let address = a.address();
    a.server.release();

    b.client.save_word("forlornness", &library, book).unwrap();
    assert_eq!(b.client.pending_changes().unwrap().words, 1);
    assert!(saved("the forlornness of it"));
    assert!(saved("The Forlornness of it"));
    assert!(!saved("the solitude of it"));

    let _again = restart(&a, &address);
    assert_eq!(
        b.client.check_connection().unwrap().state,
        LinkState::Connected
    );
    assert_eq!(b.client.pending_changes().unwrap().words, 0);
    assert!(saved("the forlornness of it"));
    b.client.remove_words(&["forlornness".to_owned()]).unwrap();
    assert!(!saved("the forlornness of it"));
}

fn highlighted(mac: &Mac, library: &LibraryId, book: BookId) -> Annotation {
    let new = NewHighlight {
        chapter: 0,
        start: 0,
        end: 5,
        color: HighlightColor::Yellow,
        note: None,
    };
    let made = mac.client.create_highlight(library, book, &new).unwrap();
    mac.client.book(library, book).unwrap();
    made
}

fn noted(
    mac: &Mac,
    library: &LibraryId,
    book: BookId,
    id: &str,
    (over, note): (Option<&str>, &str),
) {
    let change = HighlightChange::note(Some(note.to_owned())).over(over);
    mac.client
        .update_highlight(library, book, id, &change)
        .unwrap();
}

fn page_of(mac: &Mac, library: &LibraryId, book: BookId, id: &str) -> Annotation {
    let detail = mac.client.book(library, book).unwrap();
    detail.into_highlight(id).expect("the highlight")
}

fn read_for_undo(mac: &Mac, library: &LibraryId, book: BookId, shown: &Annotation) -> Annotation {
    let read = mac.client.highlight_to_delete(library, book, shown);
    read.unwrap().unwrap_or_else(|| shown.clone())
}

fn delete(mac: &Mac, library: &LibraryId, book: BookId, id: &str) {
    mac.client.delete_highlight(library, book, id).unwrap();
}

fn undo(mac: &Mac, library: &LibraryId, book: BookId, deleted: &Annotation) {
    mac.client
        .restore_highlight(library, book, deleted)
        .unwrap();
}

fn behind_a_relay() -> (Mac, Mac, Relay, LibraryId, BookId, String) {
    behind_a_relay_of(Mac::new("Mac A"))
}

fn behind_a_relay_of(a: Mac) -> (Mac, Mac, Relay, LibraryId, BookId, String) {
    let b = Mac::new("Mac B");
    let (library, book) = a.library_with_a_book();
    let relay = Relay::before(&a);
    b.pair_at(&relay.address, &a, Level::Reading);
    let id = highlighted(&b, &library, book).id;
    (a, b, relay, library, book, id)
}

const OLDER: &str = "Written on the train.";
const NEWER: &str = "Finished on the iMac.";

#[test]
fn a_delete_after_the_reconnect_gives_the_waiting_note_to_its_undo() {
    const TYPED: &str = "Typed while Mac A was away";
    let a = Mac::new("Mac A");
    let b = Mac::new("Mac B");
    let (library, book) = a.library_with_a_book();
    b.pair_with(&a, Level::Reading);
    let id = highlighted(&b, &library, book).id;
    let address = a.address();
    a.server.release();
    noted(&b, &library, book, &id, (None, TYPED));
    let shown = page_of(&b, &library, book, &id);

    let again = restart(&a, &address);
    let waiting = || b.client.pending_changes().unwrap().highlights;
    assert_eq!(waiting(), 1);
    let deleted = read_for_undo(&b, &library, book, &shown);
    assert_eq!(waiting(), 0, "the read sends the queue");
    delete(&b, &library, book, &id);
    undo(&b, &library, book, &deleted);
    let stored = again.core().book(&library, book).unwrap();
    let stored = stored.into_highlight(&id).unwrap();
    assert_eq!(stored.note.as_deref(), Some(TYPED));
}

#[test]
fn a_waiting_note_that_the_other_mac_has_never_hides_a_newer_note_from_an_undo() {
    let (a, b, relay, library, book, id) = behind_a_relay();
    relay.lose_answers();
    noted(&b, &library, book, &id, (None, OLDER));
    let on_a = || page_of(&a, &library, book, &id).note;
    assert_eq!(on_a().as_deref(), Some(OLDER));
    relay.cut();
    noted(&a, &library, book, &id, (Some(OLDER), NEWER));
    let shown = page_of(&b, &library, book, &id);
    assert_eq!(shown.note.as_deref(), Some(OLDER));

    relay.open();
    assert_eq!(b.client.pending_changes().unwrap().highlights, 1);
    let deleted = read_for_undo(&b, &library, book, &shown);
    delete(&b, &library, book, &id);
    undo(&b, &library, book, &deleted);
    assert_eq!(on_a().as_deref(), Some(NEWER));
}

fn newer_after_a_lost_answer(
    a: &Mac,
    b: &Mac,
    relay: &Relay,
    library: &LibraryId,
    book: BookId,
    id: &str,
) -> Annotation {
    relay.lose_answers();
    noted(b, library, book, id, (None, OLDER));
    relay.cut();
    noted(a, library, book, id, (Some(OLDER), NEWER));
    relay.open();
    let shown = page_of(b, library, book, id);
    assert_eq!(shown.note.as_deref(), Some(NEWER));
    assert_eq!(b.client.pending_changes().unwrap().highlights, 1);
    shown
}

#[test]
fn a_delete_in_the_reader_that_loses_the_connection_after_its_first_call_keeps_the_newer_note() {
    let (a, b, relay, library, book, id) = behind_a_relay();
    newer_after_a_lost_answer(&a, &b, &relay, &library, book, &id);
    let deleted = page_of(&b, &library, book, &id);
    relay.cut_open_connections();
    delete(&b, &library, book, &id);
    assert_eq!(b.client.pending_changes().unwrap().highlights, 1);
    relay.open();
    undo(&b, &library, book, &deleted);
    let stored = page_of(&a, &library, book, &id).note;
    assert_eq!(stored.as_deref(), Some(NEWER));
}

#[test]
fn a_fault_during_the_delete_keeps_the_newer_note_that_the_page_shows() {
    for fault in [
        "the read",
        "the delete",
        "the marks",
        "the read after the queue",
    ] {
        let (a, b, relay, library, book, id) = behind_a_relay();
        let shown = newer_after_a_lost_answer(&a, &b, &relay, &library, book, &id);
        let marks = a.paths.queue_marks_folder();
        let away = marks.with_extension("away");
        match fault {
            "the read" => relay.lose_answers(),
            "the delete" => relay.cut_open_connections(),
            "the marks" => {
                std::fs::rename(&marks, &away).unwrap();
                for file in std::fs::read_dir(&away).unwrap().flatten() {
                    std::fs::create_dir_all(marks.join(file.file_name())).unwrap();
                }
            }
            _ => {
                b.client.check_connection().unwrap();
                assert_eq!(b.client.pending_changes().unwrap().highlights, 0);
                relay.cut_open_connections();
            }
        }
        let deleted = read_for_undo(&b, &library, book, &shown);
        if fault == "the read" {
            relay.open();
        }
        delete(&b, &library, book, &id);
        let on_a = a.client.book(&library, book).unwrap().into_highlight(&id);
        assert_eq!(
            on_a.is_none(),
            fault == "the read",
            "Mac A has the delete after a fault of {fault}"
        );
        relay.open();
        if away.exists() {
            std::fs::remove_dir_all(&marks).unwrap();
            std::fs::rename(&away, &marks).unwrap();
        }
        undo(&b, &library, book, &deleted);
        let stored = page_of(&a, &library, book, &id).note;
        assert_eq!(stored.as_deref(), Some(NEWER), "a fault of {fault}");
    }
}

#[test]
fn an_undo_keeps_a_note_that_another_mac_wrote_between_the_read_and_the_delete() {
    let (a, b, _relay, library, book, id) = behind_a_relay();
    noted(&b, &library, book, &id, (None, OLDER));
    let read = page_of(&b, &library, book, &id);
    noted(&a, &library, book, &id, (Some(OLDER), NEWER));
    delete(&b, &library, book, &id);
    undo(&b, &library, book, &read);
    let stored = page_of(&a, &library, book, &id).note;
    assert_eq!(stored.as_deref(), Some(NEWER));
}

#[test]
fn an_undo_after_a_delete_made_offline_keeps_the_newer_note_of_another_mac() {
    for lost_answer in [false, true] {
        let (a, b, relay, library, book, id) = behind_a_relay();
        noted(&b, &library, book, &id, (None, OLDER));
        page_of(&b, &library, book, &id);
        if lost_answer {
            relay.lose_answers();
            noted(
                &b,
                &library,
                book,
                &id,
                (Some(OLDER), "Typed before the connection was lost"),
            );
        }
        relay.cut_open_connections();
        let on_a = page_of(&a, &library, book, &id).note;
        noted(&a, &library, book, &id, (on_a.as_deref(), NEWER));
        let shown = page_of(&b, &library, book, &id);
        assert_ne!(shown.note.as_deref(), Some(NEWER));
        let deleted = read_for_undo(&b, &library, book, &shown);
        delete(&b, &library, book, &id);
        assert_eq!(
            page_of(&a, &library, book, &id).note.as_deref(),
            Some(NEWER)
        );

        relay.open();
        undo(&b, &library, book, &deleted);
        let stored = page_of(&a, &library, book, &id).note;
        assert_eq!(
            stored.as_deref(),
            Some(NEWER),
            "a lost answer: {lost_answer}"
        );
    }
}

#[test]
fn an_undo_keeps_a_note_that_still_waited_when_the_reader_read_the_book() {
    let (a, b, relay, library, book, id) = behind_a_relay();
    noted(&b, &library, book, &id, (None, OLDER));
    relay.cut_open_connections();
    noted(&b, &library, book, &id, (Some(OLDER), NEWER));
    relay.open();
    let read = page_of(&b, &library, book, &id);
    assert_eq!(read.note.as_deref(), Some(OLDER), "the note waits");
    delete(&b, &library, book, &id);
    undo(&b, &library, book, &read);
    let stored = page_of(&a, &library, book, &id).note;
    assert_eq!(stored.as_deref(), Some(NEWER));
}

#[test]
fn an_undo_keeps_a_note_typed_offline_on_a_highlight_that_another_mac_deleted() {
    let (a, b, relay, library, book, id) = behind_a_relay();
    noted(&b, &library, book, &id, (None, OLDER));
    page_of(&b, &library, book, &id);
    relay.cut_open_connections();
    noted(&b, &library, book, &id, (Some(OLDER), "Typed offline"));
    let shown = page_of(&b, &library, book, &id);
    noted(&a, &library, book, &id, (Some(OLDER), NEWER));
    delete(&a, &library, book, &id);
    delete(&b, &library, book, &id);
    relay.open();
    undo(&b, &library, book, &shown);
    let stored = page_of(&a, &library, book, &id).note;
    let both = format!("{NEWER}\n\nTyped offline");
    assert_eq!(stored.as_deref(), Some(both.as_str()));
}

#[test]
fn a_queue_that_cannot_go_still_gives_its_note_to_an_undo() {
    let a = Mac::new("Mac A");
    let b = Mac::new("Mac B");
    let (library, book) = a.library_with_a_book();
    b.pair_with(&a, Level::Reading);
    let id = highlighted(&b, &library, book).id;
    let address = a.address();
    a.server.release();
    noted(&b, &library, book, &id, (None, "Typed on the train"));
    let shown = page_of(&b, &library, book, &id);
    let queue = offline_server(&b).join("queue.jsonl");
    let waiting = std::fs::read_to_string(&queue).unwrap();
    std::fs::write(
        &queue,
        format!("{{\"t\":\"of a newer version\"}}\n{waiting}"),
    )
    .unwrap();

    let again = restart(&a, &address);
    let other = HighlightChange {
        color: Some(HighlightColor::Green),
        ..HighlightChange::default()
    };
    again
        .core()
        .update_highlight(&library, book, &id, &other)
        .unwrap();
    let deleted = read_for_undo(&b, &library, book, &shown);
    assert_eq!(deleted.color, HighlightColor::Green, "the answer of Mac A");
    assert_eq!(deleted.note.as_deref(), Some("Typed on the train"));
}

fn restart(a: &Mac, address: &str) -> Arc<Server> {
    let lock = ryn_test_rules::waits::until_the_lock_is_free(|| {
        LibraryLock::try_take(&a.paths.app_support).unwrap()
    });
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
        StepClock::at(1_900_000_000_000, 1000),
        lock,
        "Mac A".into(),
    )
    .unwrap();
    again.start().unwrap();
    assert_eq!(again.status().listen_error, None);
    again
}

fn offline_server(b: &Mac) -> PathBuf {
    let offline = b.paths.app_support.join("Offline");
    std::fs::read_dir(&offline)
        .unwrap()
        .flatten()
        .find(|e| e.path().is_dir())
        .expect("a folder of the other Mac")
        .path()
}

fn kept_dir(b: &Mac, library: &LibraryId, book: BookId) -> PathBuf {
    offline_server(b)
        .join(&library.0)
        .join("books")
        .join(book.0.to_string())
}

fn epub_in(kept: &Path) -> Option<PathBuf> {
    let files = std::fs::read_dir(kept).into_iter().flatten().flatten();
    let mut epubs = files
        .map(|file| file.path())
        .filter(|path| path.extension().is_some_and(|kind| kind == "epub"));
    let epub = epubs.next();
    assert_eq!(epubs.next(), None, "a copy has one EPUB");
    epub
}

fn put_older_epub(kept: &Path, epub: &[u8]) {
    std::fs::remove_file(epub_in(kept).unwrap()).unwrap();
    let details = kept.join("detail.json");
    let mut detail: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&details).unwrap()).unwrap();
    let mut hashes = Vec::new();
    for file in detail["files"].as_array_mut().unwrap() {
        let hash = "0".repeat(64);
        file["content_hash"] = hash.as_str().into();
        if file["format"] == "epub" {
            hashes.push(hash);
        }
    }
    std::fs::write(details, serde_json::to_vec(&detail).unwrap()).unwrap();
    let key = ryn_hash::sha256_hex(hashes.join(" ").as_bytes());
    std::fs::write(kept.join(format!("book-{}.epub", &key[..16])), epub).unwrap();
}

#[test]
fn a_status_set_while_the_other_mac_is_away_waits_and_reaches_it() {
    let a = Mac::new("Mac A");
    let b = Mac::new("Mac B");
    let (library, book) = a.library_with_a_book();
    b.pair_with(&a, Level::Reading);
    b.client
        .set_available_offline(&library, book, true)
        .unwrap();
    assert_ne!(
        status_of(&b, &library, book),
        Some(ReadingStatus::DidNotFinish)
    );
    let address = a.address();
    a.server.release();

    b.client
        .set_status(&library, book, Some(ReadingStatus::DidNotFinish))
        .unwrap();
    assert_eq!(
        status_of(&b, &library, book),
        Some(ReadingStatus::DidNotFinish)
    );
    assert_eq!(b.client.pending_changes().unwrap().books, 1);

    let again = restart(&a, &address);
    assert_eq!(
        b.client.check_connection().unwrap().state,
        LinkState::Connected
    );
    assert_eq!(
        again.core().book(&library, book).unwrap().row.status,
        Some(ReadingStatus::DidNotFinish)
    );
    assert_eq!(
        b.client.pending_changes().unwrap(),
        PendingChanges::default()
    );
}

#[test]
fn a_book_opens_at_its_page_turn_that_waits_behind_a_change_that_cannot_go() {
    let a = Mac::new("Mac A");
    let b = Mac::new("Mac B");
    let (away, away_book) = a.library_with_a_book();
    let mut spec = ryn_fixtures::books::BookSpec::new("Two Chapters", "Ann Author");
    spec.chapters = vec![vec!["The first.".into()], vec!["The second.".into()]];
    let (library, book) = a.library_of(&spec);
    b.pair_with(&a, Level::Reading);
    b.client
        .set_available_offline(&library, book, true)
        .unwrap();
    let address = a.address();
    a.server.release();

    b.client
        .set_status(&away, away_book, Some(ReadingStatus::DidNotFinish))
        .unwrap();
    let reader = b.client.open_reader(&library, book).unwrap();
    let turned = ReadingPosition::new(reader.chapters.last().unwrap().clone(), 1);
    b.client
        .set_reading_position(&library, book, &turned)
        .unwrap();
    b.client.close_reader(&library, book).unwrap();

    let folder = data_folder(&a, &away);
    std::fs::rename(&folder, folder.with_extension("away")).unwrap();
    let _again = restart(&a, &address);
    assert_eq!(
        b.client.check_connection().unwrap().state,
        LinkState::Connected
    );
    assert_eq!(b.client.pending_changes().unwrap().books, 2);

    let read = || b.client.reader_book(&library, book).unwrap().position;
    let reader = b.client.open_reader(&library, book).unwrap();
    assert_eq!(reader.position.as_ref(), Some(&turned));
    assert_eq!(read(), Some(turned.clone()));
    b.client.close_reader(&library, book).unwrap();

    b.client
        .set_available_offline(&library, book, false)
        .unwrap();
    let reader = b.client.open_reader(&library, book).unwrap();
    assert_eq!(reader.position.as_ref(), Some(&turned));
    assert_eq!(read(), Some(turned.clone()));
    b.client.close_reader(&library, book).unwrap();

    b.client
        .set_available_offline(&library, book, true)
        .unwrap();
    let reader = b.client.open_reader(&library, book).unwrap();
    assert_eq!(reader.position.as_ref(), Some(&turned));
    assert_eq!(read(), Some(turned.clone()));
}

#[test]
fn a_comic_opens_at_its_page_turn_that_waits_behind_a_change_that_cannot_go() {
    let a = Mac::new("Mac A");
    let b = Mac::new("Mac B");
    let (away, away_book) = a.library_with_a_book();
    let library = a.client.create_library("Comics").unwrap().id;
    let book = a.add_comic(&library);
    b.pair_with(&a, Level::Reading);
    let turned = b.client.open_comic(&library, book).unwrap().position_of(2);
    let address = a.address();
    a.server.release();

    b.client
        .set_status(&away, away_book, Some(ReadingStatus::DidNotFinish))
        .unwrap();
    b.client
        .set_reading_position(&library, book, &turned)
        .unwrap();
    b.client.close_reader(&library, book).unwrap();

    let folder = data_folder(&a, &away);
    std::fs::rename(&folder, folder.with_extension("away")).unwrap();
    let _again = restart(&a, &address);
    b.client.check_connection().unwrap();
    assert_eq!(b.client.pending_changes().unwrap().books, 2);
    let comic = b.client.open_comic(&library, book).unwrap();
    assert_eq!(comic.position.as_ref(), Some(&turned));
    let read = b.client.comic_book(&library, book).unwrap();
    assert_eq!(read.position, Some(turned));
}

#[test]
fn a_page_of_a_comic_has_one_bookmark_after_the_answer_of_the_other_mac_was_lost() {
    let a = Mac::new("Mac A");
    let b = Mac::new("Mac B");
    let library = a.client.create_library("Comics").unwrap().id;
    let book = a.add_comic(&library);
    let relay = Relay::before(&a);
    b.pair_at(&relay.address, &a, Level::Reading);
    let comic = b.client.open_comic(&library, book).unwrap();

    relay.lose_answers();
    let made = b
        .client
        .add_bookmark(&library, book, &comic.position_of(2))
        .unwrap();
    let on_a = || a.client.book(&library, book).unwrap().bookmarks;
    assert_eq!(on_a().len(), 1, "Mac A stored the bookmark");
    assert_eq!(b.client.pending_changes().unwrap().bookmarks, 1);

    relay.open();
    b.client.check_connection().unwrap();
    assert_eq!(b.client.pending_changes().unwrap().bookmarks, 0);
    assert_eq!(on_a(), std::slice::from_ref(&made));
    b.client.remove_bookmark(&library, book, &made.id).unwrap();
    assert_eq!(on_a(), []);
}

fn listed(mac: &Mac, library: &LibraryId, query: &BookQuery) -> Vec<Vec<BookId>> {
    let rows = mac.client.list_books(library, query).unwrap();
    rows.iter().map(|row| row.book_ids()).collect()
}

#[test]
fn the_last_list_of_the_window_shows_in_each_sort_while_the_other_mac_is_away() {
    let a = Mac::new("Mac A");
    let b = Mac::new("Mac B");
    let library = a.library_with_each_standard_book();
    b.pair_with(&a, Level::Reading);
    let query = |sort, descending, group_series| BookQuery {
        sort,
        descending,
        group_series,
        ..BookQuery::default()
    };
    let mut lists = Vec::new();
    for sort in SortKey::ALL {
        for (descending, groups) in [(true, true), (true, false), (false, true), (false, false)] {
            let query = query(sort, descending, groups);
            lists.push((listed(&a, &library, &query), query));
        }
    }
    listed(&b, &library, &query(SortKey::Recent, true, true));

    a.server.release();

    for (online, query) in lists {
        assert_eq!(listed(&b, &library, &query), online, "{query:?}");
    }
}

#[test]
fn the_counts_of_the_last_list_stay_while_the_other_mac_is_away() {
    let a = Mac::new("Mac A");
    let b = Mac::new("Mac B");
    let library = a.library_with(&[1, 3]);
    b.pair_with(&a, Level::Reading);
    let all = listed(&b, &library, &BookQuery::default()).len();
    let author = b.client.facets(&library).unwrap().authors[0].clone();
    let mut query = BookQuery::default();
    query.filter.toggle_facet(FacetKind::Author, &author.value);
    let of_author = listed(&b, &library, &query).len();
    assert!(0 < of_author && of_author < all, "{of_author} of {all}");

    a.server.release();

    let facets = b.client.facets(&library).unwrap();
    assert_eq!(facets.total as usize, all);
    let facets = b.client.facets_for(&library, &query.filter).unwrap();
    assert_eq!(facets.total as usize, of_author);
}

#[test]
fn the_notebook_and_the_filters_choose_their_books_while_the_other_mac_is_away() {
    let a = Mac::new("Mac A");
    let b = Mac::new("Mac B");
    let library = a.library_with_each_standard_book();
    b.pair_with(&a, Level::Reading);
    let rows = a.client.list_books(&library, &BookQuery::default());
    let readable: Vec<BookId> = rows
        .unwrap()
        .into_iter()
        .filter(|row| row.readable && row.highlights == 0 && row.notes == 0)
        .map(|row| row.id)
        .collect();
    let [marked, read_later, kept, ..] = readable[..] else {
        panic!("the library has too few books without highlights");
    };
    let highlight = |mac: &Mac, book| {
        (0..64)
            .find_map(|chapter| {
                let new = NewHighlight {
                    chapter,
                    start: 0,
                    end: 5,
                    color: HighlightColor::Yellow,
                    note: None,
                };
                mac.client.create_highlight(&library, book, &new).ok()
            })
            .expect("a chapter with text")
    };
    for book in [marked, read_later] {
        highlight(&a, book);
        a.client.record_progress(&library, book, 10.0).unwrap();
    }
    let facets = a.client.facets(&library).unwrap();
    let mut queries = vec![BookQuery::highlighted()];
    for (kind, values) in [
        (FacetKind::Shelf, &facets.shelves),
        (FacetKind::Author, &facets.authors),
        (FacetKind::Series, &facets.series),
        (FacetKind::Language, &facets.languages),
    ] {
        assert!(!values.is_empty(), "{kind:?}");
        for value in values {
            let mut query = BookQuery::default();
            query.filter.toggle_facet(kind, &value.value);
            queries.push(query);
        }
    }
    for kind in ["ebook", "comic"] {
        let mut query = BookQuery::default();
        query.filter.toggle_facet(FacetKind::Format, kind);
        queries.push(query);
    }
    let online: Vec<_> = queries.iter().map(|q| listed(&a, &library, q)).collect();
    listed(&b, &library, &BookQuery::default());
    b.client
        .set_available_offline(&library, kept, true)
        .unwrap();
    b.client.book(&library, kept).unwrap();

    a.server.release();

    for (query, online) in queries.iter().zip(&online) {
        assert_eq!(&listed(&b, &library, query), online, "{query:?}");
    }
    b.client.open_reader(&library, kept).unwrap();
    let made = highlight(&b, kept);
    let notebook = b.client.list_books(&library, &BookQuery::highlighted());
    let row = notebook.unwrap().into_iter().find(|row| row.id == kept);
    assert_eq!(row.map(|row| (row.highlights, row.notes)), Some((1, 0)));
    b.client.delete_highlight(&library, kept, &made.id).unwrap();
    assert_eq!(listed(&b, &library, &queries[0]), online[0]);
}

#[test]
fn a_rating_names_the_fault_that_holds_the_queue_and_not_the_network() {
    let a = Mac::new("Mac A");
    let b = Mac::new("Mac B");
    let (library, book) = a.library_with_a_book();
    let archive = a.client.create_library("Archive").unwrap().id;
    let file = epub(&a.paths.home, "Old");
    let old = a.client.add_books(&archive, &[file]).unwrap().added[0];
    b.pair_with(&a, Level::Reading);
    let address = a.address();
    let folder = data_folder(&a, &archive);
    a.server.release();
    b.client
        .set_status(&archive, old, Some(ReadingStatus::Read))
        .unwrap();
    a.server.core().close_all();
    let away = folder.with_extension("away");
    std::fs::rename(&folder, &away).unwrap();
    let again = restart(&a, &address);

    let error = b
        .client
        .set_rating(&library, book, Some(4))
        .expect_err("a change of the missing library waits");
    assert_eq!(error.message, ryn_api::fault::Fault::FolderGone.message());
    assert_eq!(error.kind, ErrorKind::Io);
    assert_eq!(b.client.pending_changes().unwrap().books, 1);

    std::fs::rename(&away, &folder).unwrap();
    b.client.set_rating(&library, book, Some(4)).unwrap();
    let status = |library, book| again.core().book(library, book).unwrap().row.status;
    assert_eq!(status(&archive, old), Some(ReadingStatus::Read));

    std::fs::write(offline_server(&b).join("queue.jsonl"), "{\"future\":1}\n").unwrap();
    let error = b.client.set_rating(&library, book, Some(5)).unwrap_err();
    assert_eq!(error.message, ryn_text::text!("client-queue-newer"));
    assert_ne!(error.kind, ErrorKind::Network);
}

fn data_folder(mac: &Mac, library: &LibraryId) -> PathBuf {
    let libraries = mac.server.core().libraries().unwrap();
    let found = libraries.into_iter().find(|l| l.id == *library);
    found.unwrap().data_folder
}

fn install_voices(mac: &Mac, pack: &str) {
    let folder = mac.paths.voices_folder().join(pack);
    std::fs::create_dir_all(&folder).unwrap();
    let stamp = ryn_tts::catalog::pack(pack).unwrap().stamp();
    std::fs::write(folder.join("ready"), stamp).unwrap();
}

struct Beep;

impl ryn_tts::engine::Synth for Beep {
    fn speak(&mut self, _text: &str) -> Result<Vec<f32>, ryn_tts::TtsError> {
        Ok(vec![0.2; 2400])
    }
}

fn voices_of_beeps(mac: &Mac) -> Arc<std::sync::Mutex<Vec<String>>> {
    let used = Arc::new(std::sync::Mutex::new(Vec::new()));
    let voices = used.clone();
    mac.client.local().set_listening_parts(
        Arc::new(ryn_tts::output::Clock::new()),
        Arc::new(move |_, spec| {
            voices.lock().unwrap().push(spec.id.to_owned());
            Ok(Box::new(Beep) as Box<dyn ryn_tts::engine::Synth>)
        }),
    );
    used
}

fn german_book_of_a(a: &Mac, b: &Mac) -> (LibraryId, BookId) {
    let mut spec = ryn_fixtures::books::BookSpec::new("Das Buch", "Ann Author");
    spec.language = "de".into();
    spec.chapters = vec![vec!["Der erste Absatz des Buches.".into()]];
    let (library, book) = a.library_of(&spec);
    b.pair_with(a, Level::Reading);
    for pack in ["natural-de", "natural"] {
        install_voices(b, pack);
    }
    (library, book)
}

#[test]
fn an_audiobook_names_the_voice_of_the_language_of_its_book_while_the_other_mac_is_away() {
    let a = Mac::new("Mac A");
    let b = Mac::new("Mac B");
    let (library, book) = german_book_of_a(&a, &b);
    b.client.book(&library, book).unwrap();
    let audio = b
        .paths
        .audiobooks_folder()
        .join(&library.0)
        .join(book.0.to_string());
    std::fs::create_dir_all(&audio).unwrap();
    let manifest = r#"{"voice":"natural-anna-de","revision":"1"}"#;
    std::fs::write(audio.join("audiobook.json"), manifest).unwrap();
    let voice = || match b.client.audiobook(&library, book).unwrap() {
        AudiobookState::Ready { book_voice, .. } => book_voice.map(|voice| voice.id),
        other => panic!("{other:?}"),
    };
    let connected = voice();
    a.server.release();
    assert_eq!(voice(), connected);
    assert_eq!(connected.as_deref(), Some("natural-anna-de"));
}

#[test]
fn a_stopped_audiobook_keeps_its_audio_while_the_other_mac_is_away() {
    let a = Mac::new("Mac A");
    let b = Mac::new("Mac B");
    let (library, book) = german_book_of_a(&a, &b);
    let state = || b.client.audiobook(&library, book).unwrap();
    let AudiobookState::None {
        voice: Some(voice), ..
    } = state()
    else {
        panic!("no voice for the book: {:?}", state());
    };
    let audio = b
        .paths
        .audiobooks_folder()
        .join(&library.0)
        .join(book.0.to_string());
    std::fs::create_dir_all(&audio).unwrap();
    let pack = ryn_tts::catalog::voice(&voice.id).unwrap().pack;
    let revision = ryn_tts::catalog::pack(pack).unwrap().audio_stamp();
    let kept = serde_json::json!({ "voice": voice.id, "revision": revision, "percent": 60 });
    std::fs::write(audio.join(ryn_tts::audiobook::PROGRESS), kept.to_string()).unwrap();
    std::fs::write(audio.join("0.opus"), b"audio").unwrap();
    assert!(
        matches!(state(), AudiobookState::None { kept: Some(60), .. }),
        "{:?}",
        state()
    );

    a.server.release();
    let result = b.client.create_audiobook(&library, book);
    assert!(audio.join("0.opus").is_file(), "the audio went: {result:?}");
    assert!(audio.join(ryn_tts::audiobook::PROGRESS).is_file());
    assert_eq!(result.unwrap_err().kind, ErrorKind::Network);
}

#[test]
fn a_looked_up_term_of_a_book_of_another_mac_has_the_voice_of_listening() {
    let a = Mac::new("Mac A");
    let b = Mac::new("Mac B");
    let mut spec = ryn_fixtures::books::BookSpec::new("Mythos", "Ann Author");
    let text = "\u{2018}The colour of the harbour,\u{2019} she said, \u{2018}is a favourite of my neighbour.\u{2019}";
    spec.chapters = vec![vec![text.to_owned(); 10]];
    let (library, book) = a.library_of(&spec);
    let edit = ryn_api::BookEdit {
        voice: Some(Some("standard-joe".into())),
        ..Default::default()
    };
    a.client.edit_details(&library, book, &edit).unwrap();
    b.pair_with(&a, Level::Guest);
    install_voices(&b, "natural");
    let used = voices_of_beeps(&b);

    let words = ryn_api::WordBook {
        library: library.clone(),
        book,
    };
    b.client.speak("colour", Some(&words)).unwrap();
    let spoken = used.lock().unwrap().clone();
    let AudiobookState::None {
        voice: Some(voice), ..
    } = b.client.audiobook(&library, book).unwrap()
    else {
        panic!("no voice for the book");
    };
    assert_eq!(spoken, [voice.id]);
}

#[test]
fn a_book_keeps_its_language_and_its_chosen_voice_while_the_other_mac_is_away() {
    const CHOSEN: &str = "natural-michael-de";
    let a = Mac::new("Mac A");
    let b = Mac::new("Mac B");
    let (library, book) = german_book_of_a(&a, &b);
    let edit = ryn_api::BookEdit {
        voice: Some(Some(CHOSEN.into())),
        ..Default::default()
    };
    a.client.edit_details(&library, book, &edit).unwrap();
    b.client
        .set_available_offline(&library, book, true)
        .unwrap();
    let used = voices_of_beeps(&b);
    a.server.release();

    let words = ryn_api::WordBook {
        library: library.clone(),
        book,
    };
    b.client
        .speak("in einem Buch aus Berlin", Some(&words))
        .unwrap();
    let spoken = used.lock().unwrap().clone();

    let reader = b.client.open_reader(&library, book).unwrap();
    let request = ryn_api::ListenRequest {
        listening: ryn_api::ListenTurn::begin().listening,
        source: ryn_api::ListenSource::Book {
            library: library.clone(),
            book,
        },
        from: ReadingPosition::new(reader.chapters[0].clone(), 0),
        chapters: reader.chapters,
        word: false,
        language: Some("de".into()),
        voice: ryn_api::ListenVoice::OfBook,
        paused: false,
    };
    let listening = match b.client.listen(&request).unwrap() {
        ryn_api::ListenStart::Started(voice) => voice.id,
        other => panic!("{other:?}"),
    };
    let AudiobookState::None {
        voice: Some(audiobook),
        ..
    } = b.client.audiobook(&library, book).unwrap()
    else {
        panic!("no voice for the audiobook");
    };
    assert_eq!(
        (spoken, listening.as_str(), audiobook.id.as_str()),
        (vec![CHOSEN.to_owned()], CHOSEN, CHOSEN)
    );
}

#[test]
fn a_looked_up_term_keeps_the_language_of_a_book_that_only_the_list_showed() {
    let a = Mac::new("Mac A");
    let b = Mac::new("Mac B");
    let (library, book) = german_book_of_a(&a, &b);
    b.client
        .list_books(&library, &BookQuery::default())
        .unwrap();
    let used = voices_of_beeps(&b);
    a.server.release();
    assert!(b.client.book(&library, book).is_err());

    let words = ryn_api::WordBook { library, book };
    b.client
        .speak("in einem Buch aus Berlin", Some(&words))
        .unwrap();
    assert_eq!(*used.lock().unwrap(), ["natural-anna-de"]);
}

#[test]
fn listening_and_an_audiobook_reach_the_end_of_a_book_that_reads_from_its_copy() {
    let a = Mac::new("Mac A");
    let b = Mac::new("Mac B");
    let (library, book) = a.library_of(&small_book("One Chapter"));
    b.pair_with(&a, Level::Reading);
    b.client
        .set_available_offline(&library, book, true)
        .unwrap();
    install_voices(&b, "natural");
    voices_of_beeps(&b);
    let address = a.address();
    a.server.release();

    let reader = b.client.open_reader(&library, book).unwrap();
    let request = ryn_api::ListenRequest {
        listening: ryn_api::ListenTurn::begin().listening,
        source: ryn_api::ListenSource::Book {
            library: library.clone(),
            book,
        },
        from: ReadingPosition::new(reader.chapters.last().unwrap().clone(), 0),
        chapters: reader.chapters,
        word: false,
        language: Some("eng".into()),
        voice: ryn_api::ListenVoice::OfBook,
        paused: false,
    };
    let started = b.client.listen(&request).unwrap();
    assert!(
        matches!(started, ryn_api::ListenStart::Started(_)),
        "{started:?}"
    );
    let status = || b.client.listen_state().unwrap().status;
    wait_until("the end of the speech", || {
        use ryn_api::ListenStatus::{Playing, Preparing};
        !matches!(status(), Preparing | Playing)
    });
    assert_eq!(status(), ryn_api::ListenStatus::Ended);

    let _again = restart(&a, &address);
    b.client.create_audiobook(&library, book).unwrap();
    wait_until("the audiobook", || {
        match b.client.audiobook(&library, book).unwrap() {
            AudiobookState::Ready { .. } => true,
            AudiobookState::Failed { message, .. } => panic!("{message}"),
            _ => false,
        }
    });
}

#[test]
fn a_looked_up_term_waits_only_once_for_a_mac_that_does_not_answer() {
    let a = Mac::new("Mac A");
    let b = Mac::new("Mac B");
    let (library, book) = a.library_with_a_book();
    b.pair_with(&a, Level::Reading);
    let address = a.address();
    a.server.release();
    let listener = TcpListener::bind(&address).unwrap();
    let asked = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let count = asked.clone();
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            count.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            drop(stream);
        }
    });
    let connections = |call: &dyn Fn()| {
        let before = asked.load(std::sync::atomic::Ordering::SeqCst);
        call();
        asked.load(std::sync::atomic::Ordering::SeqCst) - before
    };
    let one_call = || {
        let error = b.client.book_voice(&library, book).unwrap_err();
        assert_eq!(error.kind, ErrorKind::Network);
    };
    // The first call can still have the connection to Mac A.
    one_call();
    let one = connections(&one_call);
    assert!(one > 0);

    let words = ryn_api::WordBook {
        library: library.clone(),
        book,
    };
    let speech = connections(&|| b.client.speak("colour", Some(&words)).unwrap());
    assert_eq!(speech, one);
}

#[test]
fn a_stop_while_another_mac_looks_for_the_voice_of_the_book_stops_the_speech() {
    use ryn_tts::output::Output;

    let clock = StepClock::at(1_800_000_000_000, 1000);
    let a = Mac::with_core("Mac A", None, |paths, http| {
        core_with_clock(paths, http, clock.clone())
    });
    let b = Mac::new("Mac B");
    let (library, book) = a.library_with_a_book();
    b.pair_with(&a, Level::Reading);
    install_voices(&b, "natural");
    let output = Arc::new(ryn_tts::output::Manual::new(24_000));
    b.client.local().set_listening_parts(
        output.clone(),
        Arc::new(|_, _| Ok(Box::new(Beep) as Box<dyn ryn_tts::engine::Synth>)),
    );

    let words = ryn_api::WordBook { library, book };
    // The first speech of an imported book stores its voice, and the store asks the clock.
    clock.hold();
    let (looked, queued) = std::thread::scope(|scope| {
        let speech = scope.spawn(|| b.client.speak("colour", Some(&words)));
        let looked = comes(|| clock.a_read_waited());
        b.client.stop_speaking().unwrap();
        clock.release();
        comes(|| speech.is_finished() || !output.queued().is_empty());
        let queued = output.queued();
        b.client.stop_speaking().unwrap();
        speech.join().unwrap().unwrap();
        (looked, queued)
    });
    assert!(looked, "no voice was looked up");
    assert!(queued.is_empty(), "{queued:?}");
}

#[test]
fn a_removal_on_the_other_mac_takes_the_audiobooks_of_this_mac() {
    let a = Mac::new("Mac A");
    let b = Mac::new("Mac B");
    let library = a.client.create_library("Kids").unwrap().id;
    let other = a.client.create_library("Other").unwrap().id;
    let files: Vec<PathBuf> = ["One", "Two", "Three", "Four"]
        .map(|title| epub(&a.paths.home, title))
        .into();
    let books = a.client.add_books(&library, &files).unwrap().added;
    b.pair_with(&a, Level::Admin);
    let audiobooks = b.paths.audiobooks_folder();
    let spoken = |library: &LibraryId, book: BookId| {
        let folder = audiobooks.join(&library.0).join(book.0.to_string());
        std::fs::create_dir_all(&folder).unwrap();
        std::fs::write(folder.join("0.opus"), b"audio").unwrap();
        folder
    };
    let of_books: Vec<PathBuf> = books.iter().map(|&book| spoken(&library, book)).collect();
    let of_other = spoken(&other, BookId(1));

    b.client.remove_book(&library, books[0]).unwrap();
    assert!(!of_books[0].exists());
    b.client.remove_books(&library, &books[1..2]).unwrap();
    assert!(!of_books[1].exists());
    a.client.remove_book(&library, books[2]).unwrap();
    let job = b.client.start_compact(&library).unwrap();
    assert!(!of_books[2].exists());
    assert!(of_books[3].join("0.opus").is_file());
    finished(&a.client, job.id);
    b.client.delete_library(&library).unwrap();
    assert!(!audiobooks.join(&library.0).exists());
    assert!(of_other.join("0.opus").is_file());
}

#[test]
fn a_change_made_online_does_not_overtake_the_changes_that_wait() {
    let a = Mac::new("Mac A");
    let b = Mac::new("Mac B");
    let (library, book) = a.library_with_a_book();
    b.pair_with(&a, Level::Reading);
    let address = a.address();
    a.server.release();

    b.client
        .set_status(&library, book, Some(ReadingStatus::DidNotFinish))
        .unwrap();
    b.client.record_progress(&library, book, 30.0).unwrap();

    let again = restart(&a, &address);
    b.client
        .set_status(&library, book, Some(ReadingStatus::Read))
        .unwrap();
    b.client.record_progress(&library, book, 60.0).unwrap();
    b.client.check_connection().unwrap();

    let row = again.core().book(&library, book).unwrap().row;
    assert_eq!(row.status, Some(ReadingStatus::Read));
    assert_eq!(row.percent_read, Some(60.0));
    assert_eq!(
        b.client.pending_changes().unwrap(),
        PendingChanges::default()
    );
}

#[test]
fn a_sync_goes_after_the_changes_that_wait() {
    type Call = fn(&Client, &LibraryId, &Path);
    let calls: [(&str, Call); 7] = [
        ("preview_service_sync", |c, l, _| {
            let _ = c.preview_service_sync(l, "goodreads");
        }),
        ("sync_service", |c, l, _| {
            let _ = c.sync_service(l, "goodreads", &[]);
        }),
        ("preview_device_sync", |c, l, d| {
            let _ = c.preview_device_sync(l, d, ryn_api::SyncDirection::FromDevice);
        }),
        ("apply_device_sync", |c, l, _| {
            let _ = c.apply_device_sync(l, 0, &ryn_api::SyncChoices::default());
        }),
        ("send_to_device", |c, l, _| {
            let _ = c.send_to_device(l, &[]);
        }),
        ("open_reader", |c, l, _| {
            let _ = c.open_reader(l, BookId(u64::MAX));
        }),
        ("open_comic", |c, l, _| {
            let _ = c.open_comic(l, BookId(u64::MAX));
        }),
    ];
    let a = Mac::new("Mac A");
    let b = Mac::new("Mac B");
    let (library, book) = a.library_with_a_book();
    b.pair_with(&a, Level::Reading);
    let address = a.address();
    a.server.release();
    let mut statuses = [ReadingStatus::DidNotFinish, ReadingStatus::ToRead]
        .into_iter()
        .cycle();
    for (name, call) in calls {
        let status = statuses.next();
        b.client.set_status(&library, book, status).unwrap();
        let again = restart(&a, &address);
        let on_a = || again.core().book(&library, book).unwrap().row.status;
        assert_ne!(on_a(), status, "{name}: the change waits");

        call(&b.client, &library, &b.paths.home.join("no device"));
        assert_eq!(on_a(), status, "{name} went before the changes that wait");
        assert_eq!(
            b.client.pending_changes().unwrap(),
            PendingChanges::default(),
            "{name}"
        );
        again.release();
    }
}

#[test]
fn a_reading_that_goes_on_offline_keeps_its_place_and_the_time_read_before() {
    for from_copy in [false, true] {
        // The queue uses the real clock: the changes that wait must be the newer ones.
        let clock = StepClock::at(1_700_000_000_000, 1);
        let with_the_clock = |name| {
            Mac::with_core(name, None, |paths, http| {
                core_with_clock(paths, http, clock.clone())
            })
        };
        let (a, b) = (with_the_clock("Mac A"), with_the_clock("Mac B"));
        let (library, book) = a.library_with_a_book();
        b.pair_with(&a, Level::Reading);
        b.client
            .set_available_offline(&library, book, true)
            .unwrap();
        let time_read = |server: &Server| {
            let detail = server.core().book(&library, book).unwrap();
            detail.time_spent_seconds.unwrap_or(0)
        };
        let before = time_read(&a.server);
        let reader = b.client.open_reader(&library, book).unwrap();
        b.client.reader_chapter(&library, book, 0).unwrap();
        let turn_page = |offset| {
            clock.advance(60);
            let place = place_in(&reader, offset);
            b.client
                .set_reading_position(&library, book, &place)
                .unwrap();
        };
        turn_page(1);
        let address = a.address();
        a.server.release();

        if from_copy {
            b.client.reader_chapter(&library, book, 0).unwrap();
        }
        turn_page(2);
        turn_page(3);
        b.client.close_reader(&library, book).unwrap();
        assert_eq!(b.client.pending_changes().unwrap().books, 1);

        let again = restart(&a, &address);
        b.client.check_connection().unwrap();
        let case = format!("from the copy: {from_copy}");
        // Mac A counts the time until it stopped.
        assert_eq!(time_read(&again) - before, 60, "{case}");
        let place = again.core().open_position(&library, book).unwrap();
        assert_eq!(place, Some(place_in(&reader, 3)), "{case}");
    }
}

#[test]
fn the_status_of_many_books_set_while_the_other_mac_is_away_waits_and_reaches_it() {
    let a = Mac::new("Mac A");
    let b = Mac::new("Mac B");
    let library = a.library_with(&[1, 2]);
    b.pair_with(&a, Level::Reading);
    let books = [BookId(1), BookId(2)];
    b.client
        .list_books(&library, &BookQuery::default())
        .unwrap();
    let address = a.address();
    a.server.release();

    b.client
        .set_books_status(&library, &books, Some(ReadingStatus::NextUp))
        .unwrap();
    let rows = b
        .client
        .list_books(&library, &BookQuery::default())
        .unwrap();
    for book in &books {
        let row = rows.iter().find(|r| r.id == *book).unwrap();
        assert_eq!(row.status, Some(ReadingStatus::NextUp));
    }
    assert_eq!(b.client.pending_changes().unwrap().books, 2);

    let again = restart(&a, &address);
    assert_eq!(
        b.client.check_connection().unwrap().state,
        LinkState::Connected
    );
    for &book in &books {
        assert_eq!(
            again.core().book(&library, book).unwrap().row.status,
            Some(ReadingStatus::NextUp)
        );
    }
    assert_eq!(
        b.client.pending_changes().unwrap(),
        PendingChanges::default()
    );
}

#[test]
fn a_kept_book_gets_the_new_epub_of_the_other_mac() {
    let a = Mac::new("Mac A");
    let b = Mac::new("Mac B");
    let (library, book) = a.library_with_a_book();
    b.pair_with(&a, Level::Reading);
    b.client
        .set_available_offline(&library, book, true)
        .unwrap();
    let kept = kept_dir(&b, &library, book);
    put_older_epub(&kept, b"an older EPUB");

    b.client.open_reader(&library, book).unwrap();
    let read = a.client.book(&library, book).unwrap();
    let server = std::fs::read(&read.reading_epub().unwrap().path).unwrap();
    copies_are_written(&b);
    let is_new = std::fs::read(epub_in(&kept).unwrap()).unwrap() == server;
    assert!(is_new, "the kept EPUB is still the old one");
    b.client.close_reader(&library, book).unwrap();
    assert_eq!(b.client.offline_books(&library).unwrap(), [book]);
}

fn image_in(chapter: &ryn_api::RenderChapter) -> PathBuf {
    let image = chapter.blocks.iter().find_map(|block| match block {
        ryn_api::RenderBlock::Image(image) => Some(image.path.clone()),
        _ => None,
    });
    image.expect("the image")
}

#[test]
fn a_new_epub_of_a_kept_book_shows_its_own_images() {
    let a = Mac::new("Mac A");
    let b = Mac::new("Mac B");
    let showcase = || ryn_fixtures::books::showcase("Showcase", "Ann Author");
    let (library, book) = a.library_of(&showcase());
    b.pair_with(&a, Level::Reading);
    b.client
        .set_available_offline(&library, book, true)
        .unwrap();
    let kept = kept_dir(&b, &library, book);
    let mut old = showcase();
    old.images[0].1 = ryn_fixtures::books::cover_jpeg([10, 200, 10], [10, 10, 200]);
    put_older_epub(&kept, &ryn_fixtures::books::epub(&old));
    let address = a.address();
    a.server.release();

    b.client.open_reader(&library, book).unwrap();
    b.client.reader_chapter(&library, book, 0).unwrap();
    let again = restart(&a, &address);
    b.client
        .set_available_offline(&library, book, true)
        .unwrap();
    let chapter = b.client.reader_chapter(&library, book, 0).unwrap();
    assert!(image_in(&chapter).is_file());
    b.client.close_reader(&library, book).unwrap();

    again.release();
    b.client.open_reader(&library, book).unwrap();
    let chapter = b.client.reader_chapter(&library, book, 0).unwrap();
    assert!(
        std::fs::read(image_in(&chapter)).unwrap() == showcase().images[0].1,
        "the new copy shows the image of the old EPUB"
    );
}

#[test]
fn the_books_kept_offline_are_counted_and_removed_together() {
    let a = Mac::new("Mac A");
    let b = Mac::new("Mac B");
    let library = a.library_with(&[1, 3]);
    let (book, other) = (BookId(1), BookId(3));
    assert_eq!(b.client.offline_storage().unwrap(), Default::default());
    b.pair_with(&a, Level::Reading);
    b.client
        .set_available_offline(&library, book, true)
        .unwrap();
    b.client.open_reader(&library, other).unwrap();
    let file = a.client.book_file(&library, book).unwrap();
    let kept = b.client.offline_storage().unwrap();
    assert_eq!(kept.books, 1);
    assert!(
        kept.bytes >= std::fs::metadata(&file).unwrap().len(),
        "{kept:?}"
    );

    b.client.remove_offline_books().unwrap();
    assert_eq!(b.client.offline_storage().unwrap().books, 0);
    assert!(b.client.offline_books(&library).unwrap().is_empty());
}

#[test]
fn this_mac_shows_its_own_libraries_also_while_another_mac_shows() {
    let a = Mac::new("Mac A");
    let b = Mac::new("Mac B");
    a.client.create_library("A’s books").unwrap();
    let names = |mac: &Mac| -> Vec<String> {
        let libraries = mac.client.this_mac_libraries().unwrap();
        libraries.into_iter().map(|l| l.name).collect()
    };
    assert_eq!(names(&b), ["My library"]);
    b.pair_with(&a, Level::Reading);
    assert_eq!(names(&b), ["My library"]);
    let own = b.client.local().create_library("B’s books").unwrap();
    let libraries = b.client.this_mac_libraries().unwrap();
    assert_eq!(libraries.len(), 2);
    assert!(libraries.iter().any(|l| l.id == own.id));
}

#[test]
fn an_import_of_this_mac_stays_a_job_of_the_app_while_another_mac_shows() {
    let a = Mac::new("Mac A");
    let b = Mac::new("Mac B");
    let start = |mac: &Mac| {
        let root = mac.paths.home.join("Calibre Library");
        ryn_fixtures::calibre::write_standard_books(&root, &[1]);
        mac.server.core().hold_jobs(true);
        let into = ImportInto::NewLibrary("Books".into());
        mac.client.start_import(None, &into, &[]).unwrap()
    };
    let (of_a, of_b) = (start(&a), start(&b));
    b.pair_with(&a, Level::Admin);

    let jobs = b.client.app_jobs().unwrap();
    let libraries: Vec<&LibraryId> = jobs.iter().map(|job| &job.library).collect();
    assert_eq!(libraries, [&of_b.library]);
    b.client.stop_job(jobs[0].id).unwrap();
    assert_eq!(
        finished(b.client.local().as_ref(), of_b.id).state,
        JobState::Stopped
    );
    let shown = b.client.jobs().unwrap();
    let shown: Vec<_> = shown.iter().map(|job| (&job.library, job.state)).collect();
    assert_eq!(shown, [(&of_a.library, JobState::Running)]);
    a.server.core().hold_jobs(false);
}

#[test]
fn the_jobs_of_the_other_mac_are_an_error_and_not_an_empty_list_while_it_is_away() {
    let a = Mac::new("Mac A");
    let b = Mac::new("Mac B");
    let relay = Relay::before(&a);
    b.pair_at(&relay.address, &a, Level::Admin);
    let root = a.paths.home.join("Calibre Library");
    ryn_fixtures::calibre::write_standard_books(&root, &[1]);
    a.server.core().hold_jobs(true);
    let into = ImportInto::NewLibrary("Books".into());
    let job = a.client.start_import(None, &into, &[]).unwrap();
    let shown = || b.client.jobs().map(|jobs| jobs[0].state);
    assert_eq!(shown().unwrap(), JobState::Running);

    relay.lose_answers();
    let away = b.client.jobs().unwrap_err();
    assert_eq!(away.kind, ErrorKind::Network, "{away:?}");
    a.server.core().hold_jobs(false);
    finished(&a.client, job.id);

    relay.open();
    b.client.check_connection().unwrap();
    assert_eq!(shown().unwrap(), JobState::Done);
}

#[test]
fn readwyn_server_cannot_turn_on_while_another_mac_shows() {
    let a = Mac::new("Mac A");
    let b = Mac::new("Mac B");
    b.pair_with(&a, Level::Reading);
    assert_eq!(
        b.client.set_server_enabled(true).unwrap_err().kind,
        ErrorKind::Invalid
    );
}

#[test]
fn the_dictionaries_belong_to_the_mac_that_shows_the_window() {
    let a = Mac::new("Mac A");
    let b = Mac::new("Mac B");
    b.pair_with(&a, Level::Guest);
    assert_eq!(b.client.dictionaries().unwrap(), []);
    b.client.set_dictionary_order(&[]).unwrap();
    let error = b
        .client
        .download_dictionary("Open English WordNet")
        .unwrap_err();
    assert!(error.message.contains("no dictionary"), "{error:?}");
    assert!(
        b.client
            .stop_dictionary_download("Open English WordNet")
            .is_ok()
    );
}

#[test]
fn reading_stats_reach_a_reading_mac_but_not_a_guest() {
    use ryn_api::{StatsQuery, StatsRange, StatsScope};
    let a = Mac::new("Mac A");
    let b = Mac::new("Mac B");
    let c = Mac::new("Mac C");
    let (library, book) = a.library_with_a_book();
    a.client
        .set_status(&library, book, Some(ReadingStatus::Read))
        .unwrap();
    b.pair_with(&a, Level::Reading);
    c.pair_with(&a, Level::Guest);
    let query = StatsQuery {
        scope: StatsScope::Library(library.clone()),
        range: StatsRange::AllTime,
        day: None,
        zone: None,
        years_of: None,
    };
    let here = a.client.reading_stats(&query).unwrap();
    let there = b.client.reading_stats(&query).unwrap();
    assert!(there.finished_count >= 1);
    assert_eq!(there.finished_count, here.finished_count);
    assert!(there.finished.iter().any(|f| f.row.id == book));
    assert_eq!(
        c.client.reading_stats(&query).unwrap_err().kind,
        ErrorKind::Forbidden
    );
    let year = there.finished[0].finished.year;
    let review = b.client.year_review(&query, year).unwrap();
    assert_eq!(review.year, year);
    assert_eq!(
        c.client.year_review(&query, year).unwrap_err().kind,
        ErrorKind::Forbidden
    );
}

#[test]
fn an_admin_mac_merges_and_splits_books() {
    let a = Mac::new("Mac A");
    let b = Mac::new("Mac B");
    let library = a.library_with(&[1, 2]);
    b.pair_with(&a, Level::Admin);
    let request = ryn_api::MergeRequest {
        books: vec![BookId(1), BookId(2)],
        title: "Two Books".into(),
        authors: vec!["Ann Author".into()],
        series: None,
        cover: None,
        cover_pages: false,
        remove_books: false,
    };
    let merged = b.client.merge_books(&library, &request).unwrap().book;
    assert_eq!(
        a.client.book(&library, merged).unwrap().row.title,
        "Two Books"
    );
    let outline = b.client.split_outline(&library, merged).unwrap();
    let starts: Vec<u32> = outline
        .entries
        .iter()
        .enumerate()
        .filter(|(_, e)| e.depth == 0)
        .map(|(i, _)| i as u32)
        .collect();
    assert_eq!(starts.len(), 2, "{outline:?}");
    let split = ryn_api::SplitRequest {
        book: merged,
        parts: starts
            .iter()
            .map(|&entry| ryn_api::SplitPart {
                entry,
                title: format!("Part {entry}"),
            })
            .collect(),
        remove_book: true,
    };
    let report = b.client.split_book(&library, &split).unwrap();
    assert_eq!(report.books.len(), 2);
    assert!(a.client.book(&library, merged).is_err());
}

#[test]
fn ignore_for_this_book_on_one_mac_hides_the_finding_on_the_other_mac() {
    use ryn_api::health::Check;
    let a = Mac::new("Mac A");
    let b = Mac::new("Mac B");
    let library = a.library_with(&[3, 12]);
    b.pair_with(&a, Level::Admin);
    let findings = a
        .client
        .health_findings(&library, Check::MissingDetails)
        .unwrap();
    assert!(findings.total > 0, "the standard library misses details");
    let book = findings.findings[0].row.id;
    let seen = b
        .client
        .health_findings(&library, Check::MissingDetails)
        .unwrap();
    assert!(seen.findings.iter().any(|f| f.row.id == book));
    b.client
        .ignore_finding(&library, book, Check::MissingDetails, true)
        .unwrap();
    let after = a
        .client
        .health_findings(&library, Check::MissingDetails)
        .unwrap();
    assert!(after.findings.iter().all(|f| f.row.id != book));
    assert_eq!((after.total, after.ignored), (findings.total - 1, 1));
    let health = b.client.library_health(&library).unwrap();
    assert_eq!(health.count(Check::MissingDetails), findings.total - 1);
}

#[test]
fn each_screen_shows_the_covers_of_the_books_of_another_mac() {
    use ryn_api::health::Check;
    use ryn_api::{SeriesPlace, StatsQuery, StatsRange, StatsScope};
    let a = Mac::new("Mac A");
    let b = Mac::new("Mac B");
    let (library, dune) = a.library_with_a_book();
    a.client
        .set_status(&library, dune, Some(ReadingStatus::Read))
        .unwrap();
    b.pair_with(&a, Level::Reading);
    let query = StatsQuery {
        scope: StatsScope::Library(library.clone()),
        range: StatsRange::AllTime,
        day: None,
        zone: None,
        years_of: None,
    };
    let of_rows = |rows: Vec<ryn_api::BookRow>| -> Vec<Option<PathBuf>> {
        rows.into_iter().map(|row| row.thumb_path).collect()
    };
    let of_places = |places: Vec<SeriesPlace>| -> Vec<Option<PathBuf>> {
        let covers = places.into_iter().map(|place| match place {
            SeriesPlace::Book { row, .. } => Some(row.thumb_path),
            SeriesPlace::Missing { .. } => None,
        });
        covers.flatten().collect()
    };
    // Library health knows the size of a cover after this check.
    a.server.core().check_library_files(&library).unwrap();
    let small_covers = || b.client.health_findings(&library, Check::SmallCover);
    let found = small_covers().unwrap().findings;
    a.client
        .ignore_finding(&library, dune, Check::SmallCover, true)
        .unwrap();
    let ignored = small_covers().unwrap().ignored_findings;
    let stats = b.client.reading_stats(&query).unwrap();
    let year = stats.finished[0].finished.year;
    let mut review = b.client.year_review(&query, year).unwrap();
    let mut of_the_review = Vec::new();
    ryn_api::stats::each_review_book_mut(&mut review, &mut |book| {
        of_the_review.push(book.cover.clone());
    });
    let shelf = b.client.preview_smart_shelf(&library, &smart_rules());
    let series = b.client.series_page(&library, "Dune").unwrap();
    let page = b.client.book(&library, dune).unwrap();
    let screens = [
        ("the page of the book", vec![page.row.thumb_path]),
        ("the page of the series", of_places(series.places)),
        ("a new smart shelf", of_rows(shelf.unwrap().books)),
        (
            "Statistics",
            of_rows(stats.finished.into_iter().map(|one| one.row).collect()),
        ),
        ("the review of the year", of_the_review),
        (
            "Library health",
            of_rows(found.into_iter().map(|one| one.row).collect()),
        ),
        (
            "the ignored findings",
            of_rows(ignored.into_iter().map(|one| one.row).collect()),
        ),
    ];
    for (screen, covers) in screens {
        assert!(!covers.is_empty(), "{screen} has no book");
        for cover in covers {
            let is_here = cover
                .as_ref()
                .is_some_and(|path| path.starts_with(&b.paths.cache_root) && path.is_file());
            assert!(is_here, "{screen}: {cover:?}");
        }
    }
}

#[test]
fn an_admin_mac_gets_a_taller_cover_from_the_mac_of_the_library() {
    use ryn_http::{Method, Response};
    let a = Mac::with_core("Mac A", None, |paths, http| {
        let clock = StepClock::at(1_800_000_000_000, 1000);
        let services = ryn_core::Services {
            metadata_sources: ryn_core::default_metadata_sources(http.clone(), None),
            ..services(clock, Arc::default(), http.clone())
        };
        Arc::new(Core::new(paths.clone(), services).unwrap())
    });
    let b = Mac::new("Mac B");
    let (library, book) = a.library_with_a_book();
    let tall = ryn_fixtures::books::cover_jpeg_sized([20, 90, 60], [200, 180, 40], 400, 600);
    let edition = r#"{"key": "/books/OL1M", "isbn_13": ["9780441013593"], "covers": [77]}"#;
    a.http.on(
        Method::Get,
        "https://openlibrary.org/isbn/9780441013593.json",
        Response::ok(edition),
    );
    a.http.on(
        Method::Get,
        "https://covers.openlibrary.org/b/id/77.jpg",
        Response::ok(tall),
    );
    b.pair_with(&a, Level::Admin);

    let cover = b.client.fetch_taller_cover(&library, book).unwrap();

    let cover = cover.expect("the cover of Open Library is taller than 180 pixels");
    assert_eq!((cover.width, cover.height), (400, 600));
    assert!(b.http.requests().is_empty(), "Mac A asks the source");
}

#[test]
fn an_admin_mac_fetches_the_missing_details_on_the_mac_of_the_library() {
    use ryn_api::health::{Check, DetailsKept};
    let a = Mac::new("Mac A");
    let b = Mac::new("Mac B");
    let library = a.library_with(&[3, 12]);
    b.pair_with(&a, Level::Admin);
    let findings = a
        .client
        .health_findings(&library, Check::MissingDetails)
        .unwrap();
    assert!(findings.total > 0, "{findings:?}");

    let job = b
        .client
        .start_health_fetch(&library, Check::MissingDetails)
        .unwrap();

    assert_eq!(job.kind, ryn_api::JobKind::FetchDetails);
    assert_eq!(job.total, findings.total);
    finished(&b.client, job.id);
    let found = b.client.found_details(job.id).unwrap();
    assert!(found.changes.is_empty(), "{found:?}");
    assert_eq!(found.kept.len() as u32, findings.total);
    assert!(found.kept.iter().all(|k| k.reason == DetailsKept::NotFound));
    let applied = b.client.apply_found_details(job.id, &[]).unwrap();
    assert_eq!(applied, AppliedFound::default());
}

#[test]
fn an_admin_mac_reviews_a_file_that_matches_a_book_of_the_other_mac() {
    use ryn_api::health::{AddAction, AddChoice, MatchStrength};
    let a = Mac::new("Mac A");
    let b = Mac::new("Mac B");
    let (library, _) = a.library_with_a_book();
    b.pair_with(&a, Level::Admin);
    let path = b.paths.home.parent().unwrap().join("dune-again.epub");
    let mut spec = ryn_fixtures::books::BookSpec::new("Dune: Deluxe Edition", "Herbert, Frank");
    spec.isbn = Some("978-0-441-01359-3".into());
    std::fs::write(&path, ryn_fixtures::books::epub(&spec)).unwrap();
    let report = b
        .client
        .add_books(&library, std::slice::from_ref(&path))
        .unwrap();
    assert!(report.added.is_empty(), "{report:?}");
    let review = &report.review[0];
    assert_eq!(review.path, path, "the review keeps the path of this Mac");
    assert_eq!(review.strength, MatchStrength::SameEdition);
    assert_eq!(review.book.title, "Dune");
    let report = b
        .client
        .add_reviewed(
            &library,
            &[AddChoice {
                path,
                action: AddAction::NewBook,
            }],
        )
        .unwrap();
    assert_eq!(report.added.len(), 1, "{report:?}");
}

fn make_series(mac: &Mac, library: &LibraryId) -> (BookId, BookId) {
    let (first, second) = (BookId(1), BookId(2));
    for (book, index) in [(first, 1.0), (second, 3.0)] {
        mac.client
            .edit_details(
                library,
                book,
                &ryn_api::BookEdit {
                    series: Some(Some(ryn_api::SeriesRef {
                        name: "Saga".into(),
                        index,
                    })),
                    ..ryn_api::BookEdit::default()
                },
            )
            .unwrap();
    }
    mac.client
        .set_status(library, first, Some(ReadingStatus::Read))
        .unwrap();
    (first, second)
}

fn grouped() -> BookQuery {
    BookQuery {
        group_series: true,
        ..BookQuery::default()
    }
}

#[test]
fn a_reading_mac_gets_the_groups_and_the_page_of_a_series() {
    let a = Mac::new("Mac A");
    let b = Mac::new("Mac B");
    let library = a.library_with(&[1, 2, 3]);
    let (first, second) = make_series(&a, &library);
    b.pair_with(&a, Level::Reading);
    let rows = b.client.list_books(&library, &grouped()).unwrap();
    let group = rows
        .iter()
        .find_map(|r| r.series_group.as_ref())
        .expect("a row of the series");
    assert_eq!(group.rows.len(), 2);
    assert_eq!((group.size, group.read), (Some(3), Some(1)));
    let page = b.client.series_page(&library, "Saga").unwrap();
    assert_eq!(page.read, Some(1));
    assert_eq!(page.next.as_ref().map(|n| n.book), Some(second));
    assert_eq!(page.places.len(), 3, "{:?}", page.places);
    assert!(matches!(
        &page.places[0],
        ryn_api::SeriesPlace::Book { row, finished: true, .. } if row.id == first
    ));
}

#[test]
fn a_guest_mac_gets_the_lists_and_the_page_of_a_series_without_reading_values() {
    let a = Mac::new("Mac A");
    let b = Mac::new("Mac B");
    let library = a.library_with(&[1, 2, 3]);
    let (first, second) = make_series(&a, &library);
    for book in [first, second] {
        a.client.record_progress(&library, book, 40.0).unwrap();
    }
    a.client
        .set_review(&library, first, Some("Good.".into()))
        .unwrap();
    b.pair_with(&a, Level::Guest);
    type Shows = fn(&ryn_api::BookRow) -> bool;
    let values: [(&str, Shows); 4] = [
        ("the last read time", |row| row.last_read.is_some()),
        ("the review", |row| row.reviewed),
        ("the status", |row| row.status.is_some()),
        ("the progress", |row| row.percent_read.is_some()),
    ];
    for query in [BookQuery::default(), grouped()] {
        let rows = |mac: &Mac| mac.client.list_books(&library, &query).unwrap();
        let (own, guest) = (rows(&a), rows(&b));
        assert_eq!(ryn_api::book_rows(&guest).count(), 3);
        for (value, shows) in values {
            let shown = |rows: &[ryn_api::BookRow]| {
                let groups_and_books = rows.iter().chain(ryn_api::book_rows(rows));
                groups_and_books.filter(|row| shows(row)).count()
            };
            assert!(shown(&own) > 0, "the owner sees {value}");
            assert_eq!(shown(&guest), 0, "the guest sees {value}");
        }
    }
    assert!(!b.client.book(&library, first).unwrap().row.reviewed);

    let rows = b.client.list_books(&library, &grouped()).unwrap();
    let group = rows.iter().find_map(|row| row.series_group.as_ref());
    let group = group.expect("a row of the series");
    assert_eq!((group.rows.len(), group.read), (2, None));
    let page = b.client.series_page(&library, "Saga").unwrap();
    assert_eq!((page.books, page.read), (2, None));
    let next = page.next.as_ref().unwrap();
    assert_eq!((next.step, next.book), (ryn_api::SeriesStep::Start, first));
    assert!(page.places.iter().all(|place| match place {
        ryn_api::SeriesPlace::Book { row, finished, .. } =>
            !finished && row.status.is_none() && row.percent_read.is_none(),
        ryn_api::SeriesPlace::Missing { .. } => true,
    }));
}

fn smart_rules() -> ryn_api::SmartRules {
    ryn_api::SmartRules {
        matching: ryn_api::SmartMatch::All,
        rules: vec![ryn_api::SmartRule {
            field: ryn_api::SmartField::DateAdded,
            condition: ryn_api::SmartCondition::InLastDays,
            value: "36500".into(),
        }],
    }
}

fn in_smart_shelf(id: &str) -> BookQuery {
    BookQuery {
        filter: ryn_api::Filter {
            smart_shelves: vec![id.to_owned()],
            ..ryn_api::Filter::default()
        },
        ..BookQuery::default()
    }
}

#[test]
fn a_reading_mac_makes_a_smart_shelf_and_a_guest_mac_only_reads_it() {
    let a = Mac::new("Mac A");
    let b = Mac::new("Mac B");
    let c = Mac::new("Mac C");
    let library = a.library_with(&[1, 3]);
    b.pair_with(&a, Level::Reading);
    let rules = smart_rules();
    let preview = b.client.preview_smart_shelf(&library, &rules).unwrap();
    assert_eq!(preview.count, 2);
    let shelf = b
        .client
        .save_smart_shelf(&library, None, "Lately", &rules)
        .unwrap();
    let on_a = a.client.facets(&library).unwrap().smart_shelves;
    assert_eq!(on_a[0].name, "Lately");
    assert_eq!(on_a[0].count, preview.count);
    let query = in_smart_shelf(&shelf.id);
    let rows = b.client.list_books(&library, &query).unwrap();
    assert_eq!(rows.len() as u32, preview.count);

    c.pair_with(&a, Level::Guest);
    let seen = c.client.facets(&library).unwrap().smart_shelves;
    assert_eq!(seen[0].count, preview.count);
    let rows = c.client.list_books(&library, &query).unwrap();
    assert_eq!(rows.len() as u32, preview.count);
    let forbidden = |result: ryn_api::ApiResult<()>| {
        assert_eq!(result.unwrap_err().kind, ErrorKind::Forbidden);
    };
    forbidden(c.client.remove_smart_shelf(&library, &shelf.id));
    forbidden(
        c.client
            .save_smart_shelf(&library, None, "Mine", &rules)
            .map(|_| ()),
    );
    forbidden(c.client.preview_smart_shelf(&library, &rules).map(|_| ()));
    b.client.remove_smart_shelf(&library, &shelf.id).unwrap();
    assert!(a.client.facets(&library).unwrap().smart_shelves.is_empty());
}

#[test]
fn a_mac_whose_other_mac_is_away_has_no_smart_shelves_and_saves_none() {
    let a = Mac::new("Mac A");
    let b = Mac::new("Mac B");
    let (library, _) = a.library_with_a_book();
    let shelf = a
        .client
        .save_smart_shelf(&library, None, "Lately", &smart_rules())
        .unwrap();
    b.pair_with(&a, Level::Reading);
    b.client
        .list_books(&library, &BookQuery::default())
        .unwrap();
    a.server.release();
    let network = |result: ryn_api::ApiResult<()>| {
        assert_eq!(result.unwrap_err().kind, ErrorKind::Network);
    };
    network(
        b.client
            .save_smart_shelf(&library, None, "Mine", &smart_rules())
            .map(|_| ()),
    );
    network(b.client.remove_smart_shelf(&library, &shelf.id));
    assert!(b.client.facets(&library).unwrap().smart_shelves.is_empty());
}

#[test]
fn a_mac_whose_other_mac_is_away_groups_the_books_that_it_keeps() {
    let a = Mac::new("Mac A");
    let b = Mac::new("Mac B");
    let library = a.library_with(&[1, 2, 3]);
    let (first, second) = make_series(&a, &library);
    b.pair_with(&a, Level::Reading);
    b.client
        .list_books(&library, &BookQuery::default())
        .unwrap();
    a.server.release();
    let rows = b.client.list_books(&library, &grouped()).unwrap();
    let row = rows
        .iter()
        .find(|r| r.series_group.is_some())
        .expect("a row of the series");
    assert_eq!(row.book_ids(), [first, second]);
    let page = b.client.series_page(&library, "Saga").unwrap();
    assert_eq!(page.books, 2);
    assert_eq!(page.size, Some(3));
    assert_eq!(page.read, Some(1));
}

#[test]
fn a_file_from_the_desktop_asks_the_libraries_that_the_app_shows() {
    let a = Mac::new("Mac A");
    let b = Mac::new("Mac B");
    let library = a.client.create_library("Here").unwrap().id;
    let folder = tempfile::tempdir().unwrap();
    let on_a = epub(folder.path(), "On Mac A");
    let added = a
        .client
        .add_books(&library, std::slice::from_ref(&on_a))
        .unwrap()
        .added[0];
    let on_b_only = epub(folder.path(), "On Mac B only");
    let local = b.client.libraries().unwrap().remove(0).id;
    b.client
        .add_books(&local, std::slice::from_ref(&on_b_only))
        .unwrap();
    b.pair_with(&a, Level::Guest);

    assert_eq!(
        b.client.open_file(&on_a, None).unwrap(),
        FileOpening::InLibrary {
            library: library.clone(),
            book: added
        }
    );
    let FileOpening::Outside(file) = b.client.open_file(&on_b_only, Some(&library)).unwrap() else {
        panic!("the file is in no library that the app shows");
    };
    assert!(file.copy.starts_with(&b.paths.cache_root));
    assert!(b.client.file_chapter(file.id, 0).is_ok());
    assert!(!a.paths.cache_root.join("opened-files").exists());
    b.client.close_file(file.id).unwrap();
}

#[test]
fn a_file_opens_while_the_other_mac_cannot_be_reached() {
    let a = Mac::new("Mac A");
    let b = Mac::new("Mac B");
    let library = a.client.create_library("Here").unwrap().id;
    let folder = tempfile::tempdir().unwrap();
    let path = epub(folder.path(), "On Mac A");
    a.client
        .add_books(&library, std::slice::from_ref(&path))
        .unwrap();
    b.pair_with(&a, Level::Reading);
    a.server.release();
    let FileOpening::Outside(file) = b.client.open_file(&path, Some(&library)).unwrap() else {
        panic!("the Mac with the file cannot be reached");
    };
    assert!(b.client.file_chapter(file.id, 0).is_ok());
    b.client.close_file(file.id).unwrap();
}

#[test]
fn a_book_whose_title_starts_with_dots_reaches_a_kindle_through_the_other_mac() {
    use ryn_fixtures::kindle::{KindleBook, write_kindle};
    const TITLE: &str = "...And Ladies of the Club";
    let ladies = small_book(TITLE);
    let a = Mac::new("Mac A");
    let b = Mac::new("Mac B");
    let (library_a, ladies_a) = a.library_of(&ladies);
    let (library_b, ladies_b) = b.library_of(&ladies);

    let mount = b.paths.mount_roots[0].join("Kindle");
    let mut other = BookSpec::new("Not Here", "Nobody");
    other.chapters = vec![vec!["Only on the Kindle.".into()]];
    write_kindle(
        &mount,
        &[KindleBook::new("documents/Not Here.mobi", other, 9)],
    );

    let report = b.client.send_to_device(&library_b, &[ladies_b]).unwrap();
    assert_eq!(report.copied, [ladies_b], "{report:?}");
    let files = b.client.device_files(&library_b, ladies_b).unwrap();
    assert_eq!(files.len(), 1, "the local send: {files:?}");
    let names: Vec<String> = std::fs::read_dir(mount.join("documents"))
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    assert!(
        names
            .iter()
            .any(|n| n.starts_with("And Ladies of the Club")),
        "{names:?}"
    );
    assert!(!names.iter().any(|n| n.starts_with('.')), "{names:?}");
    b.client
        .remove_from_device(&library_b, ladies_b, &mount)
        .unwrap();
    assert!(
        b.client
            .device_files(&library_b, ladies_b)
            .unwrap()
            .is_empty()
    );

    b.pair_with(&a, Level::Reading);
    let report = b.client.send_to_device(&library_a, &[ladies_a]).unwrap();
    assert_eq!(report.copied, [ladies_a], "{report:?}");
    let files = b.client.device_files(&library_a, ladies_a).unwrap();
    assert_eq!(
        files.len(),
        1,
        "through another Mac, \"Send to device\" puts \"{TITLE}\" on the Kindle"
    );
}

/// 40×60 pixels, and a private chunk that makes the file longer than `length`. An app that makes a
/// picture smaller removes the chunk, so no test sends a long message.
fn long_png(length: usize) -> Vec<u8> {
    let mut bytes = Vec::new();
    let mut encoder = png::Encoder::new(&mut bytes, 40, 60);
    encoder.set_color(png::ColorType::Rgb);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder.write_header().unwrap();
    writer
        .write_image_data(&[200, 40, 40].repeat(40 * 60))
        .unwrap();
    let private = png::chunk::ChunkType(*b"prVt");
    writer.write_chunk(private, &vec![0; length]).unwrap();
    writer.finish().unwrap();
    bytes
}

const MB: usize = 1 << 20;

#[test]
fn a_picture_over_16_mb_comes_smaller_through_another_mac() {
    let a = Mac::new("Mac A");
    let b = Mac::new("Mac B");
    let mut spec = small_book("Scanned");
    spec.cover = Some(long_png(16 * MB));
    let (library, book) = a.library_of(&spec);
    b.pair_with(&a, Level::Admin);
    let file = b.paths.mount_roots[0].join("scan.png");
    std::fs::write(&file, long_png(16 * MB)).unwrap();

    let cover = |source| b.client.cover_image(&library, book, &source).unwrap();
    let of_the_file = cover(CoverSource::File(file));
    let pasted = SpineSource::Pasted(long_png(16 * MB));
    let spine = b.client.spine_image(&library, book, &pasted).unwrap();
    let covers = [
        ("a file", of_the_file.clone()),
        (
            "a pasted cover",
            cover(CoverSource::Pasted(long_png(16 * MB))),
        ),
        ("the file of the book", cover(CoverSource::BookFile)),
    ];
    let sizes = covers.map(|(source, cover)| (source, cover.width, cover.height, cover.bytes));
    for (source, width, height, bytes) in
        sizes
            .into_iter()
            .chain([("a pasted spine", spine.width, spine.height, spine.bytes)])
    {
        assert!((30..=40).contains(&width), "{source}: {width}×{height}");
        assert!((45..=60).contains(&height), "{source}: {width}×{height}");
        assert!(bytes.len() < MB, "{source}: {} bytes", bytes.len());
    }

    let edit = BookEdit {
        cover: Some(Some(of_the_file.clone())),
        ..BookEdit::default()
    };
    b.client.edit_details(&library, book, &edit).unwrap();
    let stored = a.client.book(&library, book).unwrap().row.cover_path;
    assert_eq!(std::fs::read(stored.unwrap()).unwrap(), of_the_file.bytes);
}

#[test]
fn a_cover_and_a_spine_that_fit_only_alone_are_saved_together_through_another_mac() {
    let a = Mac::new("Mac A");
    let b = Mac::new("Mac B");
    let (library, book) = a.library_of(&small_book("Scanned"));
    b.pair_with(&a, Level::Admin);
    let edit = BookEdit {
        cover: Some(Some(ryn_covers::checked_image(&long_png(9 * MB)).unwrap())),
        spine: Some(Some(SpineSource::Pasted(long_png(9 * MB)))),
        ..BookEdit::default()
    };
    b.client.edit_details(&library, book, &edit).unwrap();
    let detail = a.client.book(&library, book).unwrap();
    let spine = detail.spine.unwrap();
    assert!((30..=40).contains(&spine.width), "{spine:?}");
    let cover = std::fs::read(detail.row.cover_path.unwrap()).unwrap();
    let cover = ryn_covers::checked_image(&cover).unwrap();
    assert!((30..=40).contains(&cover.width), "{}", cover.width);
}

#[test]
fn a_message_with_pictures_at_the_limit_is_accepted() {
    use ryn_protocol::wire::{Call, MAX_PICTURES, MAX_VALUES, values_within};
    let edit = BookEdit {
        spine: Some(Some(SpineSource::Pasted(vec![7, 7, 7]))),
        tags: Some(vec!["a tag".into(); 1000]),
        ..BookEdit::default()
    };
    let (library, book) = (LibraryId("any".into()), BookId(1));
    let call = Call::EditDetails {
        library,
        book,
        edit,
    };
    // The encoding of so many bytes takes some seconds in a test build.
    let message = serde_json::to_string(&call).unwrap();
    let picture = "0,".repeat(MAX_PICTURES - 1) + "0";
    let long = message.replace("7,7,7", &picture);
    assert!(long.len() > 2 * MAX_PICTURES);
    assert!(values_within(long.as_bytes(), MAX_VALUES));
}

#[test]
fn a_note_saved_from_an_old_page_goes_below_the_note_of_the_other_mac() {
    let below = |text: &str| Some(format!("{NEWER}\n\n{text}"));
    for offline in [false, true] {
        let (a, b, relay, library, book, id) = behind_a_relay();
        noted(&b, &library, book, &id, (None, OLDER));
        page_of(&b, &library, book, &id);
        if offline {
            relay.cut_open_connections();
        }
        noted(&a, &library, book, &id, (Some(OLDER), NEWER));
        noted(&b, &library, book, &id, (Some(OLDER), "one"));
        // Before a page shows the note of Mac A, the user goes on with the same text.
        noted(&b, &library, book, &id, (Some("one"), "one two"));
        relay.open();
        b.client.check_connection().unwrap();
        assert!(b.client.pending_changes().unwrap().is_empty());
        let on_a = || page_of(&a, &library, book, &id).note;
        assert_eq!(on_a(), below("one two"), "offline: {offline}");
        noted(&b, &library, book, &id, (Some("one two"), "three"));
        assert_eq!(on_a(), below("three"), "offline: {offline}");

        let shown = page_of(&b, &library, book, &id).note;
        assert_eq!(shown, on_a(), "offline: {offline}");
        noted(&b, &library, book, &id, (shown.as_deref(), "Both seen"));
        assert_eq!(on_a().as_deref(), Some("Both seen"), "offline: {offline}");
    }
}

#[test]
fn an_empty_note_saved_from_an_old_page_keeps_the_note_of_the_other_mac() {
    for offline in [false, true] {
        let (a, b, relay, library, book, id) = behind_a_relay();
        noted(&b, &library, book, &id, (None, OLDER));
        page_of(&b, &library, book, &id);
        if offline {
            relay.cut_open_connections();
        }
        noted(&a, &library, book, &id, (Some(OLDER), NEWER));
        let removal = HighlightChange::note(None).over(Some(OLDER));
        b.client
            .update_highlight(&library, book, &id, &removal)
            .unwrap();
        relay.open();
        b.client.check_connection().unwrap();
        let on_a = page_of(&a, &library, book, &id).note;
        assert_eq!(on_a.as_deref(), Some(NEWER), "offline: {offline}");
    }
}

#[test]
fn a_kept_copy_shows_the_note_that_the_other_mac_joined_from_the_queue() {
    let (a, b, relay, library, book, id) = behind_a_relay();
    noted(&b, &library, book, &id, (None, OLDER));
    b.client
        .set_available_offline(&library, book, true)
        .unwrap();
    relay.cut_open_connections();
    noted(&a, &library, book, &id, (Some(OLDER), NEWER));
    noted(&b, &library, book, &id, (Some(OLDER), "one"));
    relay.open();
    b.client.check_connection().unwrap();
    assert!(b.client.pending_changes().unwrap().is_empty());
    relay.cut_open_connections();
    let shown = page_of(&b, &library, book, &id).note;
    assert_eq!(shown, Some(format!("{NEWER}\n\none")));
    relay.open();
}

#[test]
fn a_page_shows_two_waiting_texts_below_the_note_of_the_other_mac_one_time() {
    let (a, b, relay, library, book, id) = behind_a_relay();
    relay.lose_answers();
    noted(&b, &library, book, &id, (None, "one"));
    relay.cut();
    noted(&b, &library, book, &id, (Some("one"), "one two"));
    noted(&a, &library, book, &id, (Some("one"), NEWER));
    relay.open();
    let shown = page_of(&b, &library, book, &id).note;
    assert_eq!(shown.as_deref(), Some(NEWER));
    assert_eq!(b.client.pending_changes().unwrap().highlights, 1);

    relay.cut_open_connections();
    let both = Some(format!("{NEWER}\n\none two"));
    assert_eq!(page_of(&b, &library, book, &id).note, both);
    relay.open();
    b.client.check_connection().unwrap();
    assert!(b.client.pending_changes().unwrap().is_empty());
    assert_eq!(page_of(&a, &library, book, &id).note, both);
}

/// As the app does for a page that opens now.
fn unsaved_notes_on(mac: &Mac) -> UnsavedNotes {
    let unsaved = UnsavedNotes::default();
    unsaved.show_computer(&mac.client.connection().unwrap());
    unsaved.of_shown_computer()
}

/// The reader. A chapter loads again only in a test that asks for it.
struct NotePage<'a> {
    mac: &'a Mac,
    page: ReaderModel,
}

impl<'a> NotePage<'a> {
    fn open(mac: &'a Mac, library: &LibraryId, book: BookId) -> Self {
        let source = Source::Library(library.clone());
        let opened = mac.client.open_reader(library, book).unwrap();
        let mut page = ReaderModel::new(source, opened, ReaderSettings::default());
        page.keep_chapter(0, 1, mac.client.reader_chapter(library, book, 0).unwrap());
        page.marks.unsaved = unsaved_notes_on(mac);
        Self { mac, page }
    }

    fn note(&self) -> Option<String> {
        self.page.pages.chapters[&0].highlights[0].note.clone()
    }

    fn open_field(&mut self) -> String {
        let highlight = self.page.pages.chapters[&0].highlights[0].clone();
        self.page.open_highlight(&highlight);
        self.page.begin_note_edit().expect("the field opens")
    }

    fn save(&mut self, text: impl FnOnce(&str) -> String) {
        let field = self.open_field();
        self.save_open_field(text(&field));
    }

    fn save_open_field(&mut self, text: String) {
        let store = self.page.save_note(text).expect("a store");
        if let Some(stored) = store.run(&self.mac.client).unwrap() {
            self.page.note_stored(&stored);
        }
    }
}

#[test]
fn a_page_shows_the_note_of_the_library_after_an_offline_and_an_online_save() {
    for is_kept in [false, true] {
        let (a, b, relay, library, book, id) = behind_a_relay();
        if is_kept {
            b.client
                .set_available_offline(&library, book, true)
                .unwrap();
        }
        let mut page = NotePage::open(&b, &library, book);
        let on_a = || page_of(&a, &library, book, &id).note;
        relay.cut_open_connections();
        noted(&a, &library, book, &id, (None, NEWER));
        page.save(|_| "one".into());
        assert_eq!(page.note().as_deref(), Some("one"), "kept: {is_kept}");

        relay.open();
        b.client.check_connection().unwrap();
        for (added, wanted) in [(" two", "one two"), ("!", "one two!")] {
            page.save(|field| format!("{field}{added}"));
            let wanted = Some(format!("{NEWER}\n\n{wanted}"));
            assert_eq!(on_a(), wanted, "kept: {is_kept}");
            assert_eq!(page.note(), wanted, "kept: {is_kept}");
        }
    }
}

#[test]
fn a_short_connection_between_two_offline_saves_leaves_the_page_and_the_library_equal() {
    for ways in 0..8 {
        let [is_kept, is_open, last_is_offline] = [1, 2, 4].map(|way| ways & way != 0);
        let way = format!("kept: {is_kept}, open: {is_open}, last offline: {last_is_offline}");
        let (a, b, relay, library, book, id) = behind_a_relay();
        if is_kept {
            b.client
                .set_available_offline(&library, book, true)
                .unwrap();
        }
        let mut page = NotePage::open(&b, &library, book);
        let on_a = || page_of(&a, &library, book, &id).note;
        let connect = || {
            relay.open();
            b.client.check_connection().unwrap();
        };
        // An open book whose copy this computer does not have loads no chapter offline.
        let load = |page: &mut NotePage, read| {
            if let Ok(chapter) = b.client.reader_chapter(&library, book, 0) {
                page.page.keep_chapter(0, read, chapter);
            }
        };
        // Only after the cut: the thread that keeps the copy would else show this note to the user,
        // who then replaces it.
        relay.cut_open_connections();
        noted(&a, &library, book, &id, (None, NEWER));
        page.save(|_| "one".into());
        load(&mut page, 2);
        if is_open {
            page.open_field();
        }
        connect();
        if is_open {
            load(&mut page, 3);
        }
        assert_eq!(on_a(), Some(format!("{NEWER}\n\none")), "{way}");

        relay.cut_open_connections();
        if !is_open {
            page.open_field();
        }
        page.save_open_field("two".into());
        let both = Some(format!("{NEWER}\n\ntwo"));
        assert_eq!(page.note(), both, "{way}");
        load(&mut page, 4);
        assert_eq!(page.note(), both, "{way}");
        if !last_is_offline {
            connect();
            assert_eq!(on_a(), both, "{way}");
        }
        page.save(|field| format!("{field}!"));
        connect();
        load(&mut page, 5);
        assert_eq!(on_a(), Some(format!("{NEWER}\n\ntwo!")), "{way}");
        assert_eq!(page.note(), on_a(), "{way}");
    }
}

#[test]
fn a_removal_at_a_quit_after_a_reconnect_takes_only_the_own_text() {
    let (a, b, relay, library, book, id) = behind_a_relay();
    let mut page = NotePage::open(&b, &library, book);
    relay.cut_open_connections();
    noted(&a, &library, book, &id, (None, NEWER));
    page.save(|_| "one".into());
    relay.open();
    b.client.check_connection().unwrap();
    page.open_field();
    page.page.save_note(String::new()).expect("a store");
    let waiting = page.page.marks.unsaved.stop_at_end(&b.client);
    assert!(b.client.store_waiting_notes(&waiting).is_empty());
    let left = page_of(&a, &library, book, &id).note;
    assert_eq!(left.as_deref(), Some(NEWER));
}

#[test]
fn a_note_that_only_a_chapter_showed_is_in_the_offline_copy() {
    let (a, b, relay, library, book, id) = behind_a_relay();
    noted(&a, &library, book, &id, (None, OLDER));
    let mut page = NotePage::open(&b, &library, book);
    copies_are_written(&b);
    b.client
        .set_available_offline(&library, book, true)
        .unwrap();
    noted(&a, &library, book, &id, (Some(OLDER), NEWER));
    let chapter = b.client.reader_chapter(&library, book, 0).unwrap();
    page.page.keep_chapter(0, 2, chapter);
    relay.cut_open_connections();
    page.save(|field| format!("{field}!"));
    page.save(|field| format!("{field}?"));
    let wanted = Some(format!("{NEWER}!?"));
    assert_eq!(page.note(), wanted);
    relay.open();
    b.client.check_connection().unwrap();
    assert_eq!(page_of(&a, &library, book, &id).note, wanted);
}

/// As a full disk: the folder `Offline` takes no new file, and no file of it can be replaced.
#[cfg(unix)]
fn close_offline_folder(mac: &Mac, is_closed: bool) {
    use std::os::unix::fs::PermissionsExt as _;
    let mode = if is_closed { 0o500 } else { 0o700 };
    let mut folders = vec![mac.paths.app_support.join("Offline")];
    while let Some(folder) = folders.pop() {
        let inside = std::fs::read_dir(&folder).unwrap().flatten();
        folders.extend(inside.map(|e| e.path()).filter(|path| path.is_dir()));
        std::fs::set_permissions(&folder, std::fs::Permissions::from_mode(mode)).unwrap();
    }
}

#[cfg(unix)]
fn fill_the_disk(mac: &Mac) -> bool {
    close_offline_folder(mac, true);
    let is_full = std::fs::write(offline_server(mac).join("probe"), b"").is_err();
    if !is_full {
        ryn_test_rules::skip("the test runs as the superuser, who writes in each folder");
    }
    is_full
}

#[cfg(unix)]
#[test]
fn a_note_saved_while_the_disk_is_full_is_in_the_offline_copy() {
    for ways in 0..8 {
        let [loads_while_full, loads_after, loads_offline] = [1, 2, 4].map(|way| ways & way != 0);
        let way = format!(
            "loads while full: {loads_while_full}, after: {loads_after}, offline: {loads_offline}"
        );
        let (a, b, relay, library, book, id) = behind_a_relay();
        noted(&a, &library, book, &id, (None, OLDER));
        b.client
            .set_available_offline(&library, book, true)
            .unwrap();
        let mut page = NotePage::open(&b, &library, book);
        let load = |page: &mut NotePage, read| {
            let chapter = b.client.reader_chapter(&library, book, 0).unwrap();
            page.page.keep_chapter(0, read, chapter);
        };

        if !fill_the_disk(&b) {
            return;
        }
        page.save(|_| "one".into());
        if loads_while_full {
            load(&mut page, 2);
        }
        close_offline_folder(&b, false);
        if loads_after {
            load(&mut page, 3);
        }
        relay.cut_open_connections();
        if loads_offline {
            load(&mut page, 4);
        }
        page.save(|field| format!("{field} two"));
        load(&mut page, 5);
        assert_eq!(page.note().as_deref(), Some("one two"), "{way}");
        page.save(|field| format!("{field} three"));
        relay.open();
        b.client.check_connection().unwrap();
        let on_a = page_of(&a, &library, book, &id).note;
        assert_eq!(on_a.as_deref(), Some("one two three"), "{way}");
    }
}

#[cfg(unix)]
#[test]
fn a_note_saved_while_the_disk_was_full_is_in_the_offline_copy_after_a_new_start() {
    for (is_free_before_the_quit, starts_with_the_list) in
        [(true, false), (false, true), (false, false)]
    {
        let (a, mut b, relay, library, book, id) = behind_a_relay();
        noted(&a, &library, book, &id, (None, OLDER));
        b.client.libraries().unwrap();
        b.client
            .set_available_offline(&library, book, true)
            .unwrap();
        if !fill_the_disk(&b) {
            return;
        }
        noted(&b, &library, book, &id, (Some(OLDER), "one"));
        if is_free_before_the_quit {
            close_offline_folder(&b, false);
            // Offline: only this computer can complete the write.
            relay.cut_open_connections();
            b.client.check_connection().unwrap();
        }
        b.reopen_app();
        close_offline_folder(&b, false);
        if !is_free_before_the_quit {
            if starts_with_the_list {
                let all = BookQuery::default();
                b.client.list_books(&library, &all).unwrap();
            } else {
                b.client.check_connection().unwrap();
            }
            wait_for_note(&kept_dir(&b, &library, book), &id, "one");
            relay.cut_open_connections();
        }

        let mut page = NotePage::open(&b, &library, book);
        page.save(|field| format!("{field} two"));
        relay.open();
        b.client.check_connection().unwrap();
        let on_a = page_of(&a, &library, book, &id).note;
        assert_eq!(on_a.as_deref(), Some("one two"));
    }
}

#[cfg(unix)]
#[test]
fn a_note_that_waits_for_the_disk_reaches_its_copy_after_a_switch_to_another_mac() {
    // The switch comes after the note, or the switch passes it.
    for passes in [false, true] {
        let (a, b, _relay, library, book, id) = behind_a_relay();
        noted(&a, &library, book, &id, (None, OLDER));
        b.client.libraries().unwrap();
        b.client
            .set_available_offline(&library, book, true)
            .unwrap();
        let kept = kept_dir(&b, &library, book);
        let c = Mac::new("Mac C");
        let code = c.client.new_pairing_code(Level::Reading).unwrap().code;
        let address = c.address();
        let to_c = move |backend: &dyn Backend| {
            backend.connect_to(&address)?;
            backend.pair_with_code(&code)
        };
        if !fill_the_disk(&b) {
            return;
        }
        if passes {
            let (library, id) = (library.clone(), id.clone());
            let change = HighlightChange::note(Some(NEWER.to_owned())).over(Some(OLDER));
            change_passed_by_a_switch(
                &b.client,
                move |backend| {
                    backend
                        .update_highlight(&library, book, &id, &change)
                        .map(drop)
                },
                to_c,
                || (),
            );
        } else {
            noted(&b, &library, book, &id, (Some(OLDER), NEWER));
            to_c(&b.client).unwrap();
        }
        assert_eq!(
            page_of(&a, &library, book, &id).note.as_deref(),
            Some(NEWER)
        );
        let copy = std::fs::read_to_string(kept.join("detail.json")).unwrap();
        assert!(copy.contains(OLDER), "precondition: the write failed");

        close_offline_folder(&b, false);
        b.client.check_connection().unwrap();
        wait_for_note(&kept, &id, NEWER);
        let offline = b.paths.app_support.join("Offline");
        for server in std::fs::read_dir(&offline).unwrap().flatten() {
            let has_library = server.path().join(&library.0).exists();
            assert_eq!(has_library, kept.starts_with(server.path()));
        }
    }
}

#[cfg(unix)]
#[test]
fn a_note_saved_while_the_disk_was_full_is_in_a_copy_with_an_older_epub_after_a_new_start() {
    let (a, mut b, relay, library, book, id) = behind_a_relay();
    noted(&a, &library, book, &id, (None, OLDER));
    b.client.libraries().unwrap();
    b.client
        .set_available_offline(&library, book, true)
        .unwrap();
    take_epub_of_another_book(&a, &library, book);
    if !fill_the_disk(&b) {
        return;
    }
    noted(&b, &library, book, &id, (Some(OLDER), "one"));
    b.reopen_app();
    close_offline_folder(&b, false);
    b.client.check_connection().unwrap();
    wait_for_note(&kept_dir(&b, &library, book), &id, "one");
    relay.cut_open_connections();

    b.client.open_reader(&library, book).unwrap();
    let shown = b.client.reader_chapter(&library, book, 0).unwrap();
    let shown = shown.highlights.iter().find(|shown| shown.id == id);
    let shown = shown.expect("the highlight at its place in the older EPUB");
    assert_eq!(shown.note.as_deref(), Some("one"));
    noted(&b, &library, book, &id, (Some("one"), "one two"));
    relay.open();
    b.client.check_connection().unwrap();
    let on_a = page_of(&a, &library, book, &id).note;
    assert_eq!(on_a.as_deref(), Some("one two"));
}

fn take_epub_of_another_book(mac: &Mac, library: &LibraryId, book: BookId) {
    let other = epub(&mac.paths.home, "Another file of it");
    let other = mac.client.add_books(library, &[other]).unwrap().added[0];
    let files = mac.client.book(library, other).unwrap().files;
    let merge = ryn_api::health::BookMerge {
        keep: book,
        others: vec![other],
        files: files.iter().map(|file| (file.format, other)).collect(),
        progress: None,
    };
    mac.client.merge_duplicates(library, &merge).unwrap();
}

#[test]
fn an_offline_copy_keeps_its_notes_after_a_new_start_as_a_guest() {
    // The list shows a guest the same row of a book without reading values.
    let (a, b, _relay, library, _, _) = behind_a_relay();
    let file = epub(&a.paths.home, "A book that nobody began");
    let book = a.client.add_books(&library, &[file]).unwrap().added[0];
    keeps_its_notes_as_a_guest(&a, b, &library, book, false);
}

#[test]
fn an_offline_copy_keeps_its_reading_values_as_a_guest() {
    let (a, b, _relay, library, _, _) = behind_a_relay();
    let file = epub(&a.paths.home, "A book that somebody reads");
    let book = a.client.add_books(&library, &[file]).unwrap().added[0];
    let reader = a.client.open_reader(&library, book).unwrap();
    let place = ReadingPosition::new(reader.chapters[0].clone(), 9);
    a.client
        .set_reading_position(&library, book, &place)
        .unwrap();
    a.client.close_reader(&library, book).unwrap();
    keeps_its_notes_as_a_guest(&a, b, &library, book, false);
}

#[test]
fn an_offline_copy_takes_the_bookmarks_that_a_guest_sees() {
    let a = Mac::new("Mac A");
    let b = Mac::new("Mac B");
    let (library, book) = a.library_with_a_book();
    let relay = Relay::before(&a);
    b.pair_at(&relay.address, &a, Level::Guest);
    let sees = ryn_api::GuestSees {
        progress: true,
        ..Default::default()
    };
    a.client.set_guest_sees(sees).unwrap();
    let reader = a.client.open_reader(&library, book).unwrap();
    let add = |offset| {
        let place = ReadingPosition::new(reader.chapters[0].clone(), offset);
        a.client.add_bookmark(&library, book, &place).unwrap()
    };
    let first = add(0);
    b.client.open_reader(&library, book).unwrap();
    b.client.book(&library, book).unwrap();
    copies_are_written(&b);
    let copy = kept_dir(&b, &library, book).join("detail.json");
    assert!(copy.is_file(), "no copy for the reader");

    let second = add(3);
    a.client.remove_bookmark(&library, book, &first.id).unwrap();
    let online = b.client.book(&library, book).unwrap().bookmarks;
    assert_eq!(online, std::slice::from_ref(&second));
    relay.cut_open_connections();
    assert_eq!(b.client.book(&library, book).unwrap().bookmarks, online);
    let reader = b.client.open_reader(&library, book).unwrap();
    assert_eq!(reader.bookmarks, online);
}

#[test]
fn an_offline_copy_with_an_older_epub_keeps_its_notes_and_places_as_a_guest() {
    let (a, b, _relay, library, book, _) = behind_a_relay();
    keeps_its_notes_as_a_guest(&a, b, &library, book, true);
}

fn keeps_its_notes_as_a_guest(
    a: &Mac,
    mut b: Mac,
    library: &LibraryId,
    book: BookId,
    is_older_epub: bool,
) {
    let id = highlighted(&b, library, book).id;
    noted(a, library, book, &id, (None, OLDER));
    // An open book on the other Mac would make its copy again in a thread.
    let reader = a.client.open_reader(library, book).unwrap();
    let place = ReadingPosition::new(reader.chapters[0].clone(), 3);
    a.client.add_bookmark(library, book, &place).unwrap();
    a.client.close_reader(library, book).unwrap();
    b.client.libraries().unwrap();
    b.client.set_available_offline(library, book, true).unwrap();
    let kept = kept_dir(&b, library, book);
    let copy = || -> ryn_api::BookDetail {
        serde_json::from_slice(&std::fs::read(kept.join("detail.json")).unwrap()).unwrap()
    };
    if is_older_epub {
        take_epub_of_another_book(a, library, book);
    }
    let before = copy();
    assert_eq!(before.bookmarks[0].position, place);
    let reading_place = || std::fs::read(kept.join("position.json")).ok();
    let place_before = reading_place();
    let is_reading = before.row.percent_read.is_some() && !before.row.is_finished();
    assert_eq!(place_before.is_some(), is_reading);

    let mac = a.client.connected_macs().unwrap().macs[0].id.clone();
    a.client.set_mac_level(&mac, Level::Guest).unwrap();
    // The new start knows only the level of before.
    b.reopen_app();
    b.client.list_books(library, &BookQuery::default()).unwrap();
    copies_are_written(&b);
    let page = b.client.book(library, book).unwrap();
    assert!(
        page.annotations.is_empty(),
        "the library gives a guest none"
    );
    let after = ryn_api::BookDetail {
        guest_sees: None,
        ..copy()
    };
    assert_eq!(after, before);
    assert_eq!(reading_place(), place_before);

    noted(a, library, book, &id, (Some(OLDER), NEWER));
    a.client.set_mac_level(&mac, Level::Reading).unwrap();
    b.client.check_connection().unwrap();
    wait_for_note(&kept, &id, NEWER);
    assert_eq!(copy().files, before.files);
    assert_eq!(copy().bookmarks, before.bookmarks);
}

fn wait_for_note(kept: &Path, id: &str, note: &str) {
    wait_until("the note in the offline copy", || {
        let bytes = std::fs::read(kept.join("detail.json")).unwrap();
        let detail: ryn_api::BookDetail = serde_json::from_slice(&bytes).unwrap();
        let shown = detail.into_highlight(id).and_then(|shown| shown.note);
        shown.as_deref() == Some(note)
    });
}

#[cfg(unix)]
#[test]
fn a_change_that_waited_for_the_disk_replaces_no_newer_note_in_the_offline_copy() {
    let (a, b, relay, library, book, id) = behind_a_relay();
    b.client
        .set_available_offline(&library, book, true)
        .unwrap();
    if !fill_the_disk(&b) {
        return;
    }
    noted(&b, &library, book, &id, (None, OLDER));
    close_offline_folder(&b, false);
    noted(&a, &library, book, &id, (Some(OLDER), NEWER));
    let second = second_client(&b);
    second.book(&library, book).unwrap();
    wait_for_note(&kept_dir(&b, &library, book), &id, NEWER);

    // Offline: the library cannot repair the copy.
    relay.cut_open_connections();
    b.client.check_connection().unwrap();
    wait_for_note(&kept_dir(&b, &library, book), &id, NEWER);
    assert_eq!(
        page_of(&b, &library, book, &id).note.as_deref(),
        Some(NEWER)
    );
}

/// The place in a kept book. The clock of the library is in the past, so a page turn that waited in
/// the queue is newer.
fn kept_at_a_place() -> (Mac, Mac, Relay, LibraryId, BookId) {
    let clock = || StepClock::at(1_700_000_000_000, 1000);
    let a = Mac::with_core("Mac A", None, |paths, http| {
        core_with_clock(paths, http, clock())
    });
    let (a, b, relay, library, book, _) = behind_a_relay_of(a);
    turn_to(&a, &library, book, 1);
    b.client.libraries().unwrap();
    b.client
        .set_available_offline(&library, book, true)
        .unwrap();
    assert_eq!(place_file(&b, &library, book), Some(1));
    (a, b, relay, library, book)
}

fn turn_to(mac: &Mac, library: &LibraryId, book: BookId, offset: u32) {
    let reader = mac.client.open_reader(library, book).unwrap();
    let place = ReadingPosition::new(reader.chapters[0].clone(), offset);
    mac.client
        .set_reading_position(library, book, &place)
        .unwrap();
    mac.client.close_reader(library, book).unwrap();
}

fn opens_at(mac: &Mac, library: &LibraryId, book: BookId) -> Option<u32> {
    let reader = mac.client.open_reader(library, book).unwrap();
    mac.client.close_reader(library, book).unwrap();
    reader.position.map(|place| place.offset)
}

fn place_file(b: &Mac, library: &LibraryId, book: BookId) -> Option<u32> {
    let bytes = std::fs::read(kept_dir(b, library, book).join("position.json")).ok()?;
    let place: ReadingPosition = serde_json::from_slice(&bytes).unwrap();
    Some(place.offset)
}

fn comes(mut is_so: impl FnMut() -> bool) -> bool {
    let end = std::time::Instant::now() + WAIT;
    while !is_so() {
        if std::time::Instant::now() > end {
            return false;
        }
        std::thread::sleep(std::time::Duration::from_millis(1));
    }
    true
}

fn wait_until(what: &str, is_so: impl FnMut() -> bool) {
    assert!(comes(is_so), "{what}");
}

fn copies_are_written(mac: &Mac) {
    wait_until("the offline copies", || mac.client.copy_threads() == 0);
}

#[cfg(unix)]
#[test]
fn a_place_that_the_offline_copy_did_not_take_on_a_full_disk_replaces_no_newer_one() {
    #[derive(Debug, Clone, Copy, PartialEq)]
    enum Way {
        List,
        Page,
        Reader,
        OwnPageTurn,
    }
    for way in [Way::List, Way::Page, Way::Reader, Way::OwnPageTurn] {
        for has_new_start in [false, true] {
            let (a, mut b, relay, library, book) = kept_at_a_place();
            if !fill_the_disk(&b) {
                return;
            }
            if way != Way::OwnPageTurn {
                turn_to(&a, &library, book, 63);
            }
            match way {
                Way::List => drop(listed(&b, &library, &BookQuery::default())),
                Way::Page => drop(b.client.book(&library, book).unwrap()),
                Way::Reader => drop(b.client.open_reader(&library, book).unwrap()),
                Way::OwnPageTurn => turn_to(&b, &library, book, 63),
            }
            let case = format!("{way:?}, new start: {has_new_start}");
            if has_new_start {
                b.reopen_app();
                close_offline_folder(&b, false);
                b.client.check_connection().unwrap();
                wait_until(&case, || place_file(&b, &library, book) == Some(63));
                relay.cut_open_connections();
            } else {
                // Offline: only this computer can complete the write.
                relay.cut_open_connections();
                wait_until(&case, || opens_at(&b, &library, book) == Some(63));
                assert_eq!(place_file(&b, &library, book), Some(1), "{case}");
                close_offline_folder(&b, false);
                b.client.check_connection().unwrap();
                assert_eq!(place_file(&b, &library, book), Some(63), "{case}");
            }

            let next = opens_at(&b, &library, book).unwrap() + 1;
            turn_to(&b, &library, book, next);
            relay.open();
            b.client.check_connection().unwrap();
            assert_eq!(opens_at(&a, &library, book), Some(64), "{case}");
        }
    }
}

#[cfg(unix)]
#[test]
fn a_finished_book_opens_at_its_start_after_its_copy_took_no_change_on_a_full_disk() {
    let (a, b, relay, library, book) = kept_at_a_place();
    if !fill_the_disk(&b) {
        return;
    }
    a.client.record_progress(&library, book, 100.0).unwrap();
    assert_eq!(a.client.open_position(&library, book).unwrap(), None);
    listed(&b, &library, &BookQuery::default());
    relay.cut_open_connections();
    assert_eq!(opens_at(&b, &library, book), None);
    assert_eq!(place_file(&b, &library, book), Some(1));
    close_offline_folder(&b, false);
    b.client.check_connection().unwrap();
    assert_eq!(place_file(&b, &library, book), None);
}

fn calls_of_a_book(a: &Mac, b: &Mac, read: impl Fn()) -> Vec<&'static str> {
    let (called, calls) = std::sync::mpsc::channel();
    a.server.watch_calls(move |call| {
        let name = match call {
            Call::Book { .. } => "book",
            Call::OpenPosition { .. } => "place",
            _ => return,
        };
        let _ = called.send(name);
    });
    read();
    copies_are_written(b);
    a.server.watch_calls(|_| {});
    calls.try_iter().collect()
}

#[test]
fn a_kept_book_that_did_not_change_is_read_once_in_each_start_and_never_for_the_list_of_a_guest() {
    let (a, mut b, _relay, library, book, _) = behind_a_relay();
    let is_settled = |b: &Mac| {
        let of_check = calls_of_a_book(&a, b, || drop(b.client.check_connection().unwrap()));
        of_check.is_empty()
    };
    turn_to(&a, &library, book, 1);
    b.client.libraries().unwrap();
    b.client
        .set_available_offline(&library, book, true)
        .unwrap();
    assert!(is_settled(&b));
    b.reopen_app();
    let first = calls_of_a_book(&a, &b, || drop(b.client.check_connection().unwrap()));
    assert_eq!(first, ["book", "place"]);
    assert!(is_settled(&b));

    let mac = a.client.connected_macs().unwrap().macs[0].id.clone();
    a.client.set_mac_level(&mac, Level::Guest).unwrap();
    b.client.check_connection().unwrap();
    let all = BookQuery::default();
    let of_the_list = calls_of_a_book(&a, &b, || drop(listed(&b, &library, &all)));
    assert!(of_the_list.is_empty(), "{of_the_list:?}");
    a.client.set_guest_sees(ryn_api::GuestSees::ALL).unwrap();
    turn_to(&a, &library, book, 63);
    let of_the_page = calls_of_a_book(&a, &b, || drop(b.client.book(&library, book).unwrap()));
    assert_eq!(of_the_page, ["book"], "the server refuses the place");
    assert_eq!(place_file(&b, &library, book), Some(1));

    a.client.set_mac_level(&mac, Level::Reading).unwrap();
    b.client.check_connection().unwrap();
    wait_until("the place", || place_file(&b, &library, book) == Some(63));
}

/// The next place that Mac A gives waits until the sender goes. The function waits for the next call
/// of a place.
fn hold_a_place(a: &Mac, relay: &Relay) -> (impl Fn(), std::sync::mpsc::Sender<()>) {
    hold_an_answer(a, relay, |call| {
        matches!(call, ryn_protocol::wire::Call::OpenPosition { .. })
    })
}

fn hold_an_answer(
    a: &Mac,
    relay: &Relay,
    is_held: impl Fn(&ryn_protocol::wire::Call) -> bool + Send + Sync + 'static,
) -> (impl Fn(), std::sync::mpsc::Sender<()>) {
    let (asked, asks) = std::sync::mpsc::channel();
    let (goes_on, waits) = std::sync::mpsc::channel::<()>();
    let (late, waits) = (relay.late.clone(), std::sync::Mutex::new(Some(waits)));
    a.server.watch_calls(move |call| {
        if is_held(call) {
            if let Some(waits) = waits.lock().unwrap().take() {
                *late.lock().unwrap() = Some(waits);
            }
            let _ = asked.send(());
        }
    });
    let asks = move || {
        let asked = asks.recv_timeout(WAIT);
        asked.expect("the call");
    };
    (asks, goes_on)
}

#[test]
fn a_late_answer_of_a_check_replaces_no_page_turn_of_a_book_that_opened_meanwhile() {
    let (a, mut b, relay, library, book, _) = behind_a_relay();
    turn_to(&a, &library, book, 1);
    b.client.libraries().unwrap();
    b.client
        .set_available_offline(&library, book, true)
        .unwrap();
    b.reopen_app();
    let (asks, goes_on) = hold_a_place(&a, &relay);
    b.client.check_connection().unwrap();
    asks();
    wait_until("the late answer", || relay.late.lock().unwrap().is_none());
    let reader = b.client.open_reader(&library, book).unwrap();
    asks();
    // The copy of the reader has its place now, not after the page turn. The check still waits.
    wait_until("the copy of the reader", || b.client.copy_threads() == 1);
    let place = ReadingPosition::new(reader.chapters[0].clone(), 63);
    b.client
        .set_reading_position(&library, book, &place)
        .unwrap();
    assert_eq!(place_file(&b, &library, book), Some(63));
    drop(goes_on);
    copies_are_written(&b);
    assert_eq!(place_file(&b, &library, book), Some(63));
}

#[test]
fn a_reader_whose_copy_loses_the_connection_leaves_the_newest_place_in_the_copy() {
    for has_copy in [false, true] {
        let (a, b, relay, library, book, _) = behind_a_relay();
        turn_to(&a, &library, book, 1);
        b.client.libraries().unwrap();
        if has_copy {
            b.client
                .set_available_offline(&library, book, true)
                .unwrap();
        }
        let (asks, goes_on) = hold_a_place(&a, &relay);
        let reader = b.client.open_reader(&library, book).unwrap();
        asks();
        wait_until("the late answer", || relay.late.lock().unwrap().is_none());
        if has_copy {
            let place = ReadingPosition::new(reader.chapters[0].clone(), 63);
            b.client
                .set_reading_position(&library, book, &place)
                .unwrap();
        }
        relay.cut_open_connections();
        drop(goes_on);
        copies_are_written(&b);
        let newest = if has_copy { 63 } else { 1 };
        assert_eq!(place_file(&b, &library, book), Some(newest));
    }
}

#[test]
fn a_copy_that_is_read_during_a_switch_stays_with_its_mac() {
    let (a, mut b, _relay, library, book, id) = behind_a_relay();
    noted(&a, &library, book, &id, (None, OLDER));
    b.client.libraries().unwrap();
    b.client
        .set_available_offline(&library, book, true)
        .unwrap();
    let kept = kept_dir(&b, &library, book);
    noted(&a, &library, book, &id, (Some(OLDER), NEWER));
    let c = Mac::new("Mac C");
    b.reopen_app();

    let (came, comes) = std::sync::mpsc::channel();
    let (goes_on, go_on) = std::sync::mpsc::channel::<()>();
    let go_on = std::sync::Mutex::new(go_on);
    a.server.watch_calls(move |call| {
        if matches!(call, ryn_protocol::wire::Call::Book { .. }) {
            let _ = came.send(());
            let _ = go_on.lock().unwrap().recv();
        }
    });
    b.client.check_connection().unwrap();
    comes.recv_timeout(WAIT).expect("the read of the copy");
    b.client.connect_to(&c.address()).unwrap();
    let code = c.client.new_pairing_code(Level::Reading).unwrap().code;
    let connection = b.client.pair_with_code(&code).unwrap();
    assert_eq!(connection.name, "Mac C");
    drop(goes_on);

    wait_for_note(&kept, &id, NEWER);
    let offline = b.paths.app_support.join("Offline");
    for server in std::fs::read_dir(&offline).unwrap().flatten() {
        let has_library = server.path().join(&library.0).exists();
        assert_eq!(has_library, kept.starts_with(server.path()));
    }
}

#[derive(Debug, Clone, Copy)]
enum Leaves {
    ToAnotherMac,
    AndComesBack,
    ToThisMac,
}

const EACH_WAY: [Leaves; 3] = [
    Leaves::ToAnotherMac,
    Leaves::AndComesBack,
    Leaves::ToThisMac,
];

type IsHeld = fn(&Call) -> bool;

struct ThreeMacs {
    a: Mac,
    b: Mac,
    c: Mac,
    relay: Relay,
    library: LibraryId,
    book: BookId,
}

impl ThreeMacs {
    fn new() -> ThreeMacs {
        let (a, b, relay, library, book, _) = behind_a_relay();
        turn_to(&a, &library, book, 63);
        let c = Mac::new("Mac C");
        b.pair_with(&c, Level::Reading);
        let macs = ThreeMacs {
            a,
            b,
            c,
            relay,
            library,
            book,
        };
        macs.connect(&macs.relay.address);
        macs
    }

    fn with_a_kept_book() -> ThreeMacs {
        let macs = ThreeMacs::new();
        let client = &macs.b.client;
        client
            .set_available_offline(&macs.library, macs.book, true)
            .unwrap();
        macs
    }

    fn connect(&self, address: &str) {
        let connection = self.b.client.connect_to(address).unwrap();
        assert_eq!(connection.state, LinkState::Connected, "{connection:?}");
    }

    fn leave(&self, way: Leaves) {
        match way {
            Leaves::ToAnotherMac => self.connect(&self.c.address()),
            Leaves::AndComesBack => {
                self.connect(&self.c.address());
                self.connect(&self.relay.address);
            }
            Leaves::ToThisMac => drop(self.b.client.use_this_mac().unwrap()),
        }
    }

    fn during_the_download<T: Send>(
        &self,
        start: impl FnOnce() -> T + Send,
        meanwhile: impl FnOnce(),
    ) -> T {
        self.before_the_answer(
            |call| matches!(call, Call::GetFile { .. }),
            start,
            meanwhile,
        )
    }

    fn before_the_answer<T: Send>(
        &self,
        is_held: IsHeld,
        start: impl FnOnce() -> T + Send,
        meanwhile: impl FnOnce(),
    ) -> T {
        let (asks, goes_on) = hold_an_answer(&self.a, &self.relay, is_held);
        let done = std::thread::scope(|scope| {
            let started = scope.spawn(start);
            asks();
            wait_until("the late answer", || {
                self.relay.late.lock().unwrap().is_none()
            });
            meanwhile();
            drop(goes_on);
            started.join().unwrap()
        });
        copies_are_written(&self.b);
        done
    }

    fn folder_of(&self, mac: &Mac) -> PathBuf {
        let server = mac.server.core().device_id();
        let offline = self.b.paths.app_support.join("Offline").join(server);
        offline.join(&self.library.0)
    }

    fn copy_of(&self, mac: &Mac) -> PathBuf {
        let book = self.book.0.to_string();
        self.folder_of(mac).join("books").join(book)
    }

    fn place_in_the_copy(&self) -> u32 {
        let place = std::fs::read(self.copy_of(&self.a).join("position.json")).unwrap();
        let place: ReadingPosition = serde_json::from_slice(&place).unwrap();
        place.offset
    }

    fn highlights_in_the_copy(&self) -> Vec<Annotation> {
        let detail = std::fs::read(self.copy_of(&self.a).join("detail.json")).unwrap();
        let detail: ryn_api::BookDetail = serde_json::from_slice(&detail).unwrap();
        detail.annotations
    }

    fn notes_in_the_copy(&self) -> Vec<Option<String>> {
        let highlights = self.highlights_in_the_copy().into_iter();
        highlights.map(|highlight| highlight.note).collect()
    }

    fn servers_with_a_copy(&self) -> Vec<&str> {
        [&self.a, &self.c]
            .into_iter()
            .filter(|mac| epub_in(&self.copy_of(mac)).is_some())
            .map(|mac| mac.name.as_str())
            .collect()
    }
}

#[test]
fn a_book_made_available_offline_stays_with_its_mac_after_a_switch_during_the_download() {
    for way in EACH_WAY {
        let download = ThreeMacs::new();
        let (client, library) = (&download.b.client, &download.library);
        let made = download.during_the_download(
            || client.set_available_offline(library, download.book, true),
            || download.leave(way),
        );
        assert_eq!(made, Ok(()), "{way:?}");
        assert_eq!(download.servers_with_a_copy(), ["Mac A"], "{way:?}");
        assert!(!download.copy_of(&download.a).join("for-reader").exists());
        download.connect(&download.relay.address);
        assert_eq!(client.offline_books(library).unwrap(), [download.book]);
    }
}

#[test]
fn the_copy_of_a_reader_stays_with_its_mac_after_a_switch_during_the_download() {
    for way in EACH_WAY {
        let download = ThreeMacs::new();
        let (client, library) = (&download.b.client, &download.library);
        download.during_the_download(
            || client.open_reader(library, download.book).unwrap(),
            || download.leave(way),
        );
        assert_eq!(download.servers_with_a_copy(), ["Mac A"], "{way:?}");
        assert_eq!(download.place_in_the_copy(), 63, "{way:?}");
    }
}

#[test]
fn a_reader_that_closes_after_a_switch_during_the_download_leaves_no_copy() {
    let download = ThreeMacs::new();
    let (client, library) = (&download.b.client, &download.library);
    download.during_the_download(
        || client.open_reader(library, download.book).unwrap(),
        || {
            download.leave(Leaves::ToAnotherMac);
            let _ = client.close_reader(library, download.book);
        },
    );
    assert!(download.servers_with_a_copy().is_empty());
}

#[test]
fn a_reader_that_closes_after_a_switch_takes_its_copy_with_it() {
    let macs = ThreeMacs::new();
    let (client, library) = (&macs.b.client, &macs.library);
    client.open_reader(library, macs.book).unwrap();
    copies_are_written(&macs.b);
    assert_eq!(macs.servers_with_a_copy(), ["Mac A"]);
    macs.leave(Leaves::ToAnotherMac);
    let _ = client.close_reader(library, macs.book);
    assert!(!macs.copy_of(&macs.a).exists());
}

#[test]
fn a_mac_that_goes_away_shows_its_own_libraries_after_a_late_list_of_another_mac() {
    let macs = ThreeMacs::new();
    let client = &macs.b.client;
    let (of_c, _) = macs.c.library_with_a_book();
    macs.connect(&macs.c.address());
    client.libraries().unwrap();
    macs.connect(&macs.relay.address);
    let late = macs.before_the_answer(
        |call| matches!(call, Call::Libraries),
        || client.libraries().unwrap(),
        || macs.leave(Leaves::ToAnotherMac),
    );
    assert!(late.iter().any(|library| library.id == macs.library));
    macs.c.server.release();
    let shown = client.libraries().unwrap();
    assert!(shown.iter().any(|library| library.id == of_c), "{shown:?}");
    assert!(shown.iter().all(|library| library.id != macs.library));
}

#[test]
fn a_late_list_of_the_books_stays_with_its_mac() {
    let macs = ThreeMacs::new();
    let (client, library) = (&macs.b.client, &macs.library);
    let added = macs.a.add(library, &small_book("The New Book"));
    macs.before_the_answer(
        |call| matches!(call, Call::ListBooks { .. }),
        || drop(client.list_books(library, &BookQuery::default()).unwrap()),
        || macs.leave(Leaves::ToAnotherMac),
    );
    assert!(!macs.folder_of(&macs.c).exists());
    macs.connect(&macs.relay.address);
    macs.relay.cut_open_connections();
    let shown = listed(&macs.b, library, &BookQuery::default());
    assert!(shown.contains(&vec![added]), "{shown:?}");
}

#[test]
fn late_details_of_a_book_stay_with_its_mac() {
    type Read = fn(&Client, &LibraryId, BookId);
    let reads: [(&str, IsHeld, Read); 2] = [
        (
            "the page of the book",
            |call| matches!(call, Call::Book { .. }),
            |client, library, book| drop(client.book(library, book).unwrap()),
        ),
        (
            "a chapter",
            |call| matches!(call, Call::ReaderChapter { .. }),
            |client, library, book| drop(client.reader_chapter(library, book, 0).unwrap()),
        ),
    ];
    for (name, is_held, read) in reads {
        let macs = ThreeMacs::with_a_kept_book();
        let (client, library) = (&macs.b.client, &macs.library);
        let id = macs.highlights_in_the_copy()[0].id.clone();
        noted(&macs.a, library, macs.book, &id, (None, NEWER));
        macs.before_the_answer(
            is_held,
            || read(client, library, macs.book),
            || macs.leave(Leaves::ToAnotherMac),
        );
        assert_eq!(macs.notes_in_the_copy(), [Some(NEWER.into())], "{name}");
        assert!(!macs.folder_of(&macs.c).exists(), "{name}");
    }
}

#[test]
fn a_late_place_of_a_reader_stays_with_its_mac() {
    type Step = fn(&ThreeMacs);
    let open: Step = |macs| {
        let opened = macs.b.client.open_reader(&macs.library, macs.book);
        assert_eq!(opened.unwrap().position.unwrap().offset, 40);
    };
    let close: Step = |macs| {
        let closed = macs.b.client.close_reader(&macs.library, macs.book);
        closed.unwrap();
    };
    let turn: Step = |macs| {
        let reader = macs.a.client.reader_book(&macs.library, macs.book).unwrap();
        let place = ReadingPosition::new(reader.chapters[0].clone(), 40);
        let client = &macs.b.client;
        client
            .set_reading_position(&macs.library, macs.book, &place)
            .unwrap();
    };
    let of_another_mac: Step = |macs| turn_to(&macs.a, &macs.library, macs.book, 40);
    let is_sent: IsHeld = |call| matches!(call, Call::SendQueued { .. });
    let is_opened: IsHeld = |call| matches!(call, Call::OpenReader { .. });
    let opens: Step = |macs| {
        let client = &macs.b.client;
        client.open_reader(&macs.library, macs.book).unwrap();
        copies_are_written(&macs.b);
        turn_to(&macs.a, &macs.library, macs.book, 40);
    };
    let nothing: Step = |_| ();
    for (name, before, is_held, step) in [
        ("an open", of_another_mac, is_opened, open),
        ("a close", opens, is_sent, close),
        ("a page turn", nothing, is_sent, turn),
    ] {
        let macs = ThreeMacs::with_a_kept_book();
        before(&macs);
        macs.before_the_answer(is_held, || step(&macs), || macs.leave(Leaves::ToAnotherMac));
        assert_eq!(macs.place_in_the_copy(), 40, "{name}");
    }
}

#[test]
fn a_kept_book_whose_open_fails_after_a_switch_does_not_open_from_its_copy() {
    let macs = ThreeMacs::with_a_kept_book();
    let (client, library) = (&macs.b.client, &macs.library);
    let opened = macs.before_the_answer(
        |call| matches!(call, Call::OpenReader { .. }),
        || client.open_reader(library, macs.book),
        || {
            macs.leave(Leaves::ToAnotherMac);
            macs.relay.cut_open_connections();
        },
    );
    assert_eq!(opened.unwrap_err().kind, ErrorKind::Network);
}

#[test]
fn the_place_of_an_added_file_that_is_stored_during_a_switch_waits_for_its_mac() {
    let mut macs = ThreeMacs::new();
    macs.book = macs.a.add(&macs.library, &small_book("The New Book"));
    let (client, library, book) = (&macs.b.client, &macs.library, macs.book);
    client.set_available_offline(library, book, true).unwrap();
    let on_a = || macs.a.client.reader_book(library, book).unwrap();
    let mut left = on_a();
    assert_eq!(left.position, None);
    left.position = Some(ReadingPosition::new(left.chapters[0].clone(), 12));
    let add = PlaceOfAdd::default();
    add.begin(true);
    let target = BookTarget {
        library: library.clone(),
        book,
    };
    assert!(add.added(target, false).is_none());
    let place = add.leave(FileContent::Book(left.clone())).unwrap();
    let stores = OpenStores::default();
    let store = place.begin(&stores);
    let stored = macs.before_the_answer(
        |call| matches!(call, Call::ReaderBook { .. }),
        || store.run(client).unwrap(),
        || {
            macs.leave(Leaves::ToAnotherMac);
            macs.relay.cut_open_connections();
        },
    );
    assert_eq!(stored, Ok(()));
    macs.relay.open();
    macs.connect(&macs.relay.address);
    client.check_connection().unwrap();
    assert_eq!(on_a().position, left.position);
}

#[test]
fn a_change_that_is_sent_during_a_switch_is_in_the_copy_of_its_mac() {
    let macs = ThreeMacs::with_a_kept_book();
    let (client, library) = (&macs.b.client, &macs.library);
    let highlight = macs.highlights_in_the_copy()[0].clone();
    macs.before_the_answer(
        |call| matches!(call, Call::SendQueued { .. }),
        || noted(&macs.b, library, macs.book, &highlight.id, (None, OLDER)),
        || macs.leave(Leaves::ToAnotherMac),
    );
    assert_eq!(macs.notes_in_the_copy(), [Some(OLDER.into())]);

    macs.connect(&macs.relay.address);
    let shown = page_of(&macs.b, library, macs.book, &highlight.id);
    delete(&macs.b, library, macs.book, &highlight.id);
    assert!(macs.highlights_in_the_copy().is_empty());
    macs.before_the_answer(
        |call| matches!(call, Call::RestoreHighlight { .. }),
        || {
            client
                .restore_highlight(library, macs.book, &shown)
                .unwrap()
        },
        || macs.leave(Leaves::ToAnotherMac),
    );
    assert_eq!(macs.notes_in_the_copy(), [Some(OLDER.into())]);
}

#[test]
fn a_waiting_change_that_is_sent_during_a_switch_is_in_the_copy_of_its_mac() {
    let macs = ThreeMacs::with_a_kept_book();
    let id = macs.highlights_in_the_copy()[0].id.clone();
    macs.relay.cut_open_connections();
    noted(&macs.b, &macs.library, macs.book, &id, (None, OLDER));
    assert_eq!(macs.b.client.pending_changes().unwrap().highlights, 1);
    macs.relay.open();
    macs.before_the_answer(
        |call| matches!(call, Call::SendQueued { .. }),
        || drop(macs.b.client.check_connection().unwrap()),
        // A connect to Mac C waits for the end of this flush.
        || macs.leave(Leaves::ToThisMac),
    );
    assert_eq!(macs.notes_in_the_copy(), [Some(OLDER.into())]);
}

#[test]
fn a_change_that_fails_after_a_switch_waits_for_its_mac() {
    let macs = ThreeMacs::new();
    let (client, library) = (&macs.b.client, &macs.library);
    let read = Some(ReadingStatus::Read);
    macs.before_the_answer(
        |call| matches!(call, Call::SendQueued { .. }),
        || client.set_status(library, macs.book, read).unwrap(),
        || {
            macs.leave(Leaves::ToAnotherMac);
            macs.relay.cut_open_connections();
        },
    );
    assert_eq!(client.pending_changes().unwrap(), PendingChanges::default());
    macs.relay.open();
    macs.connect(&macs.relay.address);
    assert_eq!(status_of(&macs.a, library, macs.book), read);
    assert!(client.take_refused_books().unwrap().is_empty());
}

#[test]
fn a_page_keeps_the_sent_note_after_the_offline_copy_goes() {
    let (a, b, relay, library, book, id) = behind_a_relay();
    noted(&a, &library, book, &id, (None, OLDER));
    b.client
        .set_available_offline(&library, book, true)
        .unwrap();
    relay.cut_open_connections();
    let mut page = NotePage::open(&b, &library, book);
    page.save(|_| "one".into());
    relay.open();
    b.client.check_connection().unwrap();
    b.client.remove_offline_books().unwrap();
    let chapter = b.client.reader_chapter(&library, book, 0).unwrap();
    page.page.keep_chapter(0, 2, chapter);
    assert_eq!(page.note().as_deref(), Some("one"));
    page.save(|field| format!("{field}, longer"));
    b.client.check_connection().unwrap();
    let last = page_of(&a, &library, book, &id).note;
    assert_eq!(last.as_deref(), Some("one, longer"));
}

#[test]
fn an_open_page_keeps_its_offline_highlights_after_the_offline_copy_goes() {
    let (_a, b, relay, library, book, id) = behind_a_relay();
    b.client
        .set_available_offline(&library, book, true)
        .unwrap();
    relay.cut_open_connections();
    b.client.open_reader(&library, book).unwrap();
    let new = NewHighlight {
        chapter: 0,
        start: 10,
        end: 15,
        color: HighlightColor::Pink,
        note: None,
    };
    let made = b.client.create_highlight(&library, book, &new).unwrap().id;
    b.client.delete_highlight(&library, book, &id).unwrap();
    relay.open();
    b.client.check_connection().unwrap();
    b.client.remove_offline_books().unwrap();
    let chapter = b.client.reader_chapter(&library, book, 0).unwrap();
    let shown: Vec<_> = chapter.highlights.into_iter().map(|h| h.id).collect();
    assert_eq!(shown, [made]);
}

#[test]
fn a_save_after_a_refused_one_replaces_the_note_that_the_user_replaced() {
    for refused in ["one", ""] {
        let (a, b, relay, library, book, id) = behind_a_relay();
        noted(&a, &library, book, &id, (None, OLDER));
        b.client
            .set_available_offline(&library, book, true)
            .unwrap();
        relay.cut_open_connections();
        let mut page = NotePage::open(&b, &library, book);
        page.save(|_| refused.into());
        let pink = HighlightChange::color(HighlightColor::Pink);
        b.client
            .update_highlight(&library, book, &id, &pink)
            .unwrap();
        let mac = a.client.connected_macs().unwrap().macs[0].id.clone();
        a.client.set_mac_level(&mac, Level::Guest).unwrap();
        relay.open();
        b.client.check_connection().unwrap();
        a.client.set_mac_level(&mac, Level::Reading).unwrap();
        assert_eq!(b.client.take_refused_books().unwrap().len(), 1);
        let chapter = b.client.reader_chapter(&library, book, 0).unwrap();
        page.page.keep_chapter(0, 2, chapter);
        assert_eq!(page.note().unwrap_or_default(), refused);

        page.save(|field| format!("{field}two"));
        b.client.check_connection().unwrap();
        let wanted = Some(format!("{refused}two"));
        assert_eq!(page_of(&a, &library, book, &id).note, wanted);
        assert_eq!(page.note(), wanted);
    }
}

fn place_in(reader: &ryn_api::ReaderBook, offset: u32) -> ReadingPosition {
    ReadingPosition::new(reader.chapters[0].clone(), offset)
}

fn check_until_settled(a: &Mac, b: &Mac) {
    wait_until("each copy is settled", || {
        let of_check = calls_of_a_book(a, b, || drop(b.client.check_connection().unwrap()));
        of_check.is_empty()
    });
}

#[test]
fn a_late_answer_to_an_open_reader_replaces_no_page_turn() {
    for closes_online in [false, true] {
        let (a, b, relay, library, book) = kept_at_a_place();
        let (asks, goes_on) = hold_a_place(&a, &relay);
        let reader = b.client.open_reader(&library, book).unwrap();
        asks();
        wait_until("the late answer", || relay.late.lock().unwrap().is_none());
        let turned = place_in(&reader, 63);
        b.client
            .set_reading_position(&library, book, &turned)
            .unwrap();
        drop(goes_on);
        copies_are_written(&b);
        assert_eq!(place_file(&b, &library, book), Some(63));

        if closes_online {
            // The list reads the values of the page turn, so the check has nothing to read.
            listed(&b, &library, &BookQuery::default());
            let of_check = calls_of_a_book(&a, &b, || drop(b.client.check_connection().unwrap()));
            assert!(of_check.is_empty(), "{of_check:?}");
            turn_to(&a, &library, book, 80);
            b.client.close_reader(&library, book).unwrap();
            assert_eq!(place_file(&b, &library, book), Some(80));
            check_until_settled(&a, &b);
            continue;
        }
        relay.cut_open_connections();
        b.client.close_reader(&library, book).unwrap();
        let next = opens_at(&b, &library, book).unwrap() + 1;
        turn_to(&b, &library, book, next);
        relay.open();
        b.client.check_connection().unwrap();
        assert_eq!(opens_at(&a, &library, book), Some(64));
    }
}

/// Each asks the library for the reading place, and the test can wait for its end.
const PLACE_READS: [fn(&Mac, &LibraryId, BookId); 3] = [
    |b, library, _| drop(listed(b, library, &BookQuery::default())),
    |b, library, book| drop(b.client.book(library, book).unwrap()),
    |b, library, book| {
        let kept = b.client.set_available_offline(library, book, true);
        kept.unwrap();
    },
];

#[test]
fn a_late_answer_that_passes_a_whole_reading_replaces_no_page_turn() {
    for (way, read) in PLACE_READS.into_iter().enumerate() {
        let (a, b, relay, library, book) = kept_at_a_place();
        turn_to(&a, &library, book, 2);
        let (asks, goes_on) = hold_a_place(&a, &relay);
        std::thread::scope(|scope| {
            let late = scope.spawn(|| read(&b, &library, book));
            asks();
            wait_until("the late answer", || relay.late.lock().unwrap().is_none());
            turn_to(&b, &library, book, 63);
            drop(goes_on);
            late.join().unwrap();
        });
        assert_eq!(place_file(&b, &library, book), Some(63), "{way}");
        check_until_settled(&a, &b);
        assert_eq!(place_file(&b, &library, book), Some(63), "{way}");
        turn_to(&a, &library, book, 80);
        listed(&b, &library, &BookQuery::default());
        assert_eq!(place_file(&b, &library, book), Some(80), "{way}");
    }
}

#[test]
fn a_late_answer_to_the_open_of_a_book_replaces_no_page_turn() {
    let (a, b, relay, library, book) = kept_at_a_place();
    let reader = a.client.reader_book(&library, book).unwrap();
    let (opens, open_goes_on) = hold_an_answer(&a, &relay, |call| {
        matches!(call, ryn_protocol::wire::Call::OpenReader { .. })
    });
    std::thread::scope(|scope| {
        let open = scope.spawn(|| b.client.open_reader(&library, book).unwrap());
        opens();
        wait_until("the late answer", || relay.late.lock().unwrap().is_none());
        let turned = place_in(&reader, 63);
        b.client
            .set_reading_position(&library, book, &turned)
            .unwrap();
        // The next answer with a place must not repair the copy before the check.
        let (asks, goes_on) = hold_a_place(&a, &relay);
        drop(open_goes_on);
        open.join().unwrap();
        asks();
        assert_eq!(place_file(&b, &library, book), Some(63));
        drop(goes_on);
    });
}

/// As `readwyn-cli`: a second client of the same app folder.
fn second_client(mac: &Mac) -> Client {
    let core = mac.server.core().clone();
    let identity = Identity {
        mac_id: core.device_id().to_owned(),
        mac_name: mac.name.clone(),
    };
    let host = Host::InProcess(mac.server.clone());
    Client::new(core, host, identity, mac.secrets.clone(), Arc::new(NoAgent))
}

/// The connection goes before the next read.
#[test]
fn an_older_answer_of_a_second_client_does_not_hold_back_the_newer_place_of_the_app() {
    for (way, read) in PLACE_READS.into_iter().enumerate() {
        for second_turns in [false, true] {
            let case = format!("{way}, the second client turns the page: {second_turns}");
            let (a, b, relay, library, book) = kept_at_a_place();
            turn_to(&a, &library, book, 2);
            let second = second_client(&b);
            let (asks, second_goes_on) = hold_a_place(&a, &relay);
            std::thread::scope(|scope| {
                let older = scope.spawn(|| drop(second.book(&library, book).unwrap()));
                asks();
                wait_until("the second client", || relay.late.lock().unwrap().is_none());
                turn_to(&a, &library, book, 80);
                let (asks, goes_on) = hold_a_place(&a, &relay);
                let newer = scope.spawn(|| read(&b, &library, book));
                asks();
                wait_until("the app", || relay.late.lock().unwrap().is_none());
                drop(second_goes_on);
                older.join().unwrap();
                assert_eq!(place_file(&b, &library, book), Some(2), "{case}");
                if second_turns {
                    let reader = a.client.reader_book(&library, book).unwrap();
                    let turned = place_in(&reader, 63);
                    let sent = second.set_reading_position(&library, book, &turned);
                    sent.unwrap();
                }
                drop(goes_on);
                newer.join().unwrap();
            });
            relay.cut_open_connections();
            let kept = if second_turns { 63 } else { 80 };
            assert_eq!(opens_at(&b, &library, book), Some(kept), "{case}");
            turn_to(&b, &library, book, kept + 1);
            relay.open();
            b.client.check_connection().unwrap();
            assert_eq!(opens_at(&a, &library, book), Some(kept + 1), "{case}");
        }
    }
}

/// The connection goes before the thread of the reader has its answer.
#[test]
fn an_answer_that_passes_the_open_of_a_book_leaves_the_place_that_the_user_saw() {
    for (way, read) in PLACE_READS.into_iter().enumerate() {
        for comes_before_the_open in [true, false] {
            let case = format!("{way}, before the open: {comes_before_the_open}");
            let (a, b, relay, library, book) = kept_at_a_place();
            turn_to(&a, &library, book, 2);
            let (asks, goes_on) = hold_a_place(&a, &relay);
            std::thread::scope(|scope| {
                let late = scope.spawn(|| read(&b, &library, book));
                asks();
                wait_until("the late answer", || relay.late.lock().unwrap().is_none());
                turn_to(&a, &library, book, 80);
                let (opens, open_goes_on) = hold_an_answer(&a, &relay, |call| {
                    matches!(call, ryn_protocol::wire::Call::OpenReader { .. })
                });
                let open = scope.spawn(|| b.client.open_reader(&library, book).unwrap());
                opens();
                wait_until("the late open", || relay.late.lock().unwrap().is_none());
                let mut answer = Some((late, goes_on));
                let mut let_the_answer_come = || {
                    let (late, goes_on) = answer.take().unwrap();
                    drop(goes_on);
                    late.join().unwrap();
                };
                if comes_before_the_open {
                    let_the_answer_come();
                }
                let (asks, reader_goes_on) = hold_a_place(&a, &relay);
                drop(open_goes_on);
                let shown = open.join().unwrap().position;
                assert_eq!(shown.map(|place| place.offset), Some(80), "{case}");
                asks();
                if !comes_before_the_open {
                    let_the_answer_come();
                }
                assert_eq!(place_file(&b, &library, book), Some(80), "{case}");
                relay.cut_open_connections();
                drop(reader_goes_on);
            });
            b.client.close_reader(&library, book).unwrap();
            let next = opens_at(&b, &library, book).unwrap() + 1;
            turn_to(&b, &library, book, next);
            relay.open();
            b.client.check_connection().unwrap();
            assert_eq!(opens_at(&a, &library, book), Some(81), "{case}");
        }
    }
}

#[cfg(unix)]
#[test]
fn a_page_turn_that_waited_behind_a_change_gives_way_to_a_newer_one_of_another_mac() {
    // The queue uses the real clock: the page turn of Mac A must be the newer one.
    let tomorrow = ryn_api::Timestamp::now().0 + 24 * 60 * 60 * 1000;
    let a = Mac::with_core("Mac A", None, |paths, http| {
        core_with_clock(paths, http, StepClock::at(tomorrow, 1000))
    });
    let (a, b, relay, library, book, _) = behind_a_relay_of(a);
    turn_to(&a, &library, book, 1);
    b.client.libraries().unwrap();
    b.client
        .set_available_offline(&library, book, true)
        .unwrap();
    let away = a.client.create_library("Away").unwrap().id;
    let file = epub(&a.paths.home, "Two");
    let away_book = a.client.add_books(&away, &[file]).unwrap().added[0];

    relay.cut_open_connections();
    b.client
        .set_status(&away, away_book, Some(ReadingStatus::DidNotFinish))
        .unwrap();
    turn_to(&b, &library, book, 63);
    turn_to(&a, &library, book, 80);
    let folder = data_folder(&a, &away);
    std::fs::rename(&folder, folder.with_extension("away")).unwrap();
    relay.open();
    b.client.check_connection().unwrap();
    b.client.book(&library, book).unwrap();
    assert_eq!(opens_at(&b, &library, book), Some(63), "it waits");

    std::fs::rename(folder.with_extension("away"), &folder).unwrap();
    b.client.check_connection().unwrap();
    wait_until("the newer place", || {
        place_file(&b, &library, book) == Some(80)
    });
}

#[test]
fn an_admin_device_learns_which_files_are_books_of_the_library() {
    let (a, b) = (Mac::new("Studio"), Mac::new("MacBook"));
    let library = a.client.create_library("Here").unwrap().id;
    let file = epub(a.paths.home.parent().unwrap(), "Sample Ledger");
    let hash = |bytes: &[u8]| FileHash::new(&ryn_hash::sha256_hex(bytes)).unwrap();
    let known = hash(&std::fs::read(&file).unwrap());
    let unknown = hash(b"a file of no library");
    let added = a.client.add_books(&library, &[file]).unwrap().added;

    b.pair_with(&a, Level::Admin);
    let files = [unknown, known.clone()];
    let books = b.client.books_with_files(&library, &files).unwrap();
    assert_eq!(books, std::collections::BTreeMap::from([(known, added[0])]));

    a.client.remove_book(&library, added[0]).unwrap();
    let books = b.client.books_with_files(&library, &files).unwrap();
    assert!(books.is_empty(), "{books:?}");
}

struct ReviewPage<'a> {
    mac: &'a Mac,
    state: ryn_view::state::ViewState,
    unsaved: UnsavedNotes,
    field: String,
}

impl<'a> ReviewPage<'a> {
    fn open(mac: &'a Mac, library: &LibraryId, book: BookId) -> Self {
        let mut state = ryn_view::state::ViewState::default();
        state.library.current = Some(library.clone());
        state.server.connection = mac.client.connection().unwrap();
        let mut page = Self {
            mac,
            state,
            unsaved: unsaved_notes_on(mac),
            field: String::new(),
        };
        page.show(book);
        page
    }

    fn show(&mut self, book: BookId) {
        use ryn_view::book::{ReviewField, actions};
        let client = &self.mac.client;
        self.state.open_book(book);
        let asked = self.state.detail_request(book).unwrap();
        let detail = actions::load_detail(client, &asked).unwrap().unwrap();
        let waiting = actions::load_waiting_reviews(client, &self.unsaved, &asked, &detail);
        self.state.apply_book_detail(&asked, Some(detail.clone()));
        let state = &mut self.state.book;
        state.apply_waiting_reviews(&asked, waiting);
        let place = Some(asked.place.clone());
        let fields = state.apply_detail_fields(place, &detail, &self.field);
        if let Some(ReviewField::Sync(text) | ReviewField::Set(text)) = fields.review {
            self.field = text;
        }
        (self.unsaved).open_review(&self.state.book.review);
    }

    fn type_only(&mut self, text: &str) {
        self.field = text.to_owned();
        self.state.book.review.edited(text);
    }

    fn change(&mut self, text: &str) {
        self.type_only(text);
        let save = self.begin_save();
        let result = self.unsaved.review(save.clone()).run(&self.mac.client);
        self.answer(&save, result);
    }

    fn begin_save(&mut self) -> ryn_view::book::ReviewSave {
        let draft = &mut self.state.book.review;
        let save = draft.save_request(&self.field).unwrap();
        assert!(draft.begin_save(&save));
        save
    }

    fn answer(
        &mut self,
        save: &ryn_view::book::ReviewSave,
        result: ryn_api::ApiResult<ReviewOutcome>,
    ) {
        use ryn_view::book::OtherReview;
        let book = &mut self.state.book;
        match result {
            Ok(ReviewOutcome::Stored) => {
                book.apply_review_saved(save, &self.field);
            }
            Ok(ReviewOutcome::NotSent) => {
                book.review.save_not_sent(save, &self.field);
            }
            Ok(ReviewOutcome::Other { review, waiting }) => {
                let next = book.apply_other_review(save, review, waiting, &self.field);
                if let OtherReview::Waits { field, waiting } = next {
                    self.field = field.unwrap_or_else(|| self.field.clone());
                    let undecided = self.unsaved.take_back(save, &waiting);
                    (self.unsaved).keep_undecided(&self.mac.client, &undecided);
                }
            }
            Err(_) => book.review.save_failed(save),
        }
    }

    fn lost_at_a_quit(&mut self) -> Vec<String> {
        let texts = self.unsaved.typed_texts(|texts| {
            let saves = self.state.book.review.unsaved_saves(&self.field);
            for save in saves.clone() {
                texts.review(save);
            }
            saves
        });
        let checked = self.unsaved.check_at_end(&self.mac.client, texts);
        (self.state.book).apply_check_of_quit(&checked, &self.field);
        let lost = checked.lost(&checked.asked).unwrap().into_iter();
        lost.filter_map(|note| note.text).collect()
    }

    fn quit(mut self) {
        for save in self.state.book.review.take_unsaved(&self.field) {
            self.unsaved.review(save);
        }
        let waiting = self.unsaved.stop_at_end(&self.mac.client);
        assert_eq!(self.mac.client.store_waiting_notes(&waiting), []);
    }
}

#[test]
fn a_step_back_after_a_lost_reply_leaves_no_text_that_the_user_took_back() {
    for (chooses, saves) in [(true, true), (true, false), (false, false)] {
        let way = format!("chooses: {chooses}, saves: {saves}");
        let (a, b, relay, library, book, _) = behind_a_relay();
        let on_a = || a.client.book(&library, book).unwrap().review;
        let mut page = ReviewPage::open(&b, &library, book);
        page.type_only("Typed.");
        a.client
            .set_review(&library, book, Some("New.".into()))
            .unwrap();
        page.quit();
        assert_eq!(on_a().as_deref(), Some("New."), "the quit");

        let mut page = ReviewPage::open(&b, &library, book);
        assert_eq!(page.field, "New.\n\nTyped.");
        relay.lose_answers();
        page.change("New.\n\nTyped.x");
        let lost = Some("New.\n\nTyped.x");
        assert_eq!(on_a().as_deref(), lost, "only the reply was lost");
        relay.cut();
        page.change("New.\n\nTyped.");
        assert_eq!(on_a().as_deref(), lost, "the library is away");
        relay.open();
        b.client.check_connection().unwrap();
        if saves {
            page.change("New.");
            let line = page.state.book.review.line();
            assert_eq!(line, ryn_view::book::ReviewLine::Saved);
        } else {
            if chooses {
                page.type_only("New.");
            }
            page.quit();
        }
        assert_eq!(on_a().as_deref(), Some("New."), "{way}");
        let waiting = b.client.waiting_reviews(&library, book, Some("New."));
        assert_eq!(waiting.len(), usize::from(!chooses), "{way}");
    }
}

#[test]
fn a_review_put_back_after_a_check_of_a_quit_that_lost_its_reply_is_in_the_library_again() {
    for quits_at_once in [false, true] {
        let (a, mut b, relay, library, book, _) = behind_a_relay();
        let on_a = || a.client.book(&library, book).unwrap().review;
        let old = Some("Old.".to_owned());
        a.client.set_review(&library, book, old.clone()).unwrap();
        let mut page = ReviewPage::open(&b, &library, book);
        let file = b.paths.app_support.join("waiting-notes.json");
        // The file cannot replace a folder: the disk takes no text.
        std::fs::create_dir(&file).unwrap();
        relay.lose_answers();
        page.type_only("Last.");
        assert_eq!(page.lost_at_a_quit(), ["Last."]);
        assert_eq!(on_a().as_deref(), Some("Last."), "only the reply was lost");
        std::fs::remove_dir(&file).unwrap();
        page.type_only("Old.");
        if quits_at_once {
            page.quit();
            relay.open();
            b.reopen_app();
            b.client.waiting_notes_come_first().unwrap();
            b.client.store_notes_of_last_run().unwrap();
        } else {
            relay.open();
            b.client.check_connection().unwrap();
            page.change("Old.");
        }
        assert_eq!(on_a(), old, "quits at once: {quits_at_once}");
        let field = ReviewPage::open(&b, &library, book).field;
        assert_eq!(field, "Old.", "quits at once: {quits_at_once}");
    }
}

#[test]
fn a_review_of_a_quit_without_the_library_waits_also_if_the_offline_copy_has_it() {
    let (a, b, relay, library, book, _) = behind_a_relay();
    let old = Some("Old.".to_owned());
    a.client.set_review(&library, book, old.clone()).unwrap();
    let mut page = ReviewPage::open(&b, &library, book);
    relay.lose_answers();
    page.change("Old. More.");
    relay.cut();
    page.change("Old.");
    page.quit();
    let waiting = b.client.waiting_reviews(&library, book, Some("Another."));
    assert_eq!(waiting.len(), 1, "the review waits for the library");
    relay.open();
    b.client.check_connection().unwrap();
    assert_eq!(b.client.store_waiting_notes(&waiting), []);
    assert_eq!(a.client.book(&library, book).unwrap().review, old);
}

fn page_with_two_reviews<'a>(
    a: &Mac,
    b: &'a Mac,
    library: &LibraryId,
    book: BookId,
) -> ReviewPage<'a> {
    let mut page = ReviewPage::open(b, library, book);
    page.type_only("Typed.");
    let new = Some("New.".into());
    a.client.set_review(library, book, new).unwrap();
    page.quit();
    let page = ReviewPage::open(b, library, book);
    assert_eq!(page.field, "New.\n\nTyped.");
    page
}

#[test]
fn a_quit_beside_a_save_loses_no_typed_review_that_the_user_put_back() {
    for runs in [true, false] {
        let (a, b, relay, library, book, _) = behind_a_relay();
        let on_a = || a.client.book(&library, book).unwrap().review;
        let mut page = page_with_two_reviews(&a, &b, &library, book);
        page.type_only("New.\n\nTyped.x");
        let save = page.begin_save();
        let store = page.unsaved.review(save);
        let client = &b.client;
        if runs {
            std::thread::scope(|scope| {
                let (go, goes) = std::sync::mpsc::channel();
                *relay.late.lock().unwrap() = Some(goes);
                let run = scope.spawn(move || store.run(client));
                wait_until("the library has the text", || {
                    on_a().as_deref() == Some("New.\n\nTyped.x")
                });
                page.type_only("New.\n\nTyped.");
                let end = scope.spawn(move || page.quit());
                let file = b.paths.app_support.join("waiting-notes.json");
                wait_until("the quit wrote the disk", || {
                    std::fs::read_to_string(&file).unwrap().contains("Typed.x")
                });
                go.send(()).unwrap();
                assert_eq!(run.join().unwrap(), Ok(ReviewOutcome::Stored));
                end.join().unwrap();
            });
        } else {
            assert_eq!(store.run(client), Ok(ReviewOutcome::Stored));
            page.type_only("New.\n\nTyped.");
            page.quit();
        }
        assert_eq!(on_a().as_deref(), Some("New."), "runs: {runs}");
        let page = ReviewPage::open(&b, &library, book);
        assert_eq!(page.field, "New.\n\nTyped.", "runs: {runs}");
    }
}

#[test]
fn a_repeated_save_replaces_no_review_of_another_computer() {
    let (a, b, relay, library, book, _) = behind_a_relay();
    let on_a = || a.client.book(&library, book).unwrap().review;
    let mut page = ReviewPage::open(&b, &library, book);
    relay.cut_open_connections();
    page.change("Typed.");
    a.client
        .set_review(&library, book, Some("New.".into()))
        .unwrap();
    relay.open();
    b.client.check_connection().unwrap();
    page.change("Typed.");
    assert_eq!(on_a().as_deref(), Some("New."));
    assert_eq!(page.field, "New.\n\nTyped.");
    let line = page.state.book.review.line();
    assert_eq!(line, ryn_view::book::ReviewLine::NotSaved);
    page.quit();
    let mut page = ReviewPage::open(&b, &library, book);
    assert_eq!(page.field, "New.\n\nTyped.");
    page.change("Typed.");
    assert_eq!(on_a().as_deref(), Some("Typed."));
    assert_eq!(b.client.waiting_reviews(&library, book, Some("-")), []);
}

#[test]
fn a_step_back_after_a_failed_read_replaces_no_review_of_another_computer() {
    struct WithoutReads<'a>(&'a Mac, &'a Relay);
    impl ryn_api::PartialBackend for WithoutReads<'_> {
        fn book(
            &self,
            library: &LibraryId,
            book: BookId,
        ) -> ryn_api::ApiResult<ryn_api::BookDetail> {
            self.1.cut_open_connections();
            let detail = self.0.client.book(library, book);
            self.1.open();
            self.0.client.check_connection().unwrap();
            detail
        }
        fn change_review(
            &self,
            library: &LibraryId,
            book: BookId,
            change: &ryn_api::ReviewChange,
        ) -> ryn_api::ApiResult<ryn_api::ReviewAnswer> {
            self.0.client.change_review(library, book, change)
        }
        fn keep_waiting_notes(
            &self,
            notes: &[ryn_api::WaitingNote],
            old: &[ryn_api::WaitingNote],
        ) -> ryn_api::ApiResult<()> {
            self.0.client.keep_waiting_notes(notes, old)
        }
    }
    let (a, b, relay, library, book, _) = behind_a_relay();
    let mut page = page_with_two_reviews(&a, &b, &library, book);
    relay.cut_open_connections();
    page.change("New.\n\nTyped.x");
    relay.open();
    b.client.check_connection().unwrap();
    let newest = Some("Newest.".into());
    a.client.set_review(&library, book, newest).unwrap();
    page.type_only("New.\n\nTyped.");
    let save = page.begin_save();
    let result = (page.unsaved.review(save.clone())).run(&WithoutReads(&b, &relay));
    page.answer(&save, result);
    let review = a.client.book(&library, book).unwrap().review;
    assert_eq!(review.as_deref(), Some("Newest."));
    assert_eq!(page.field, "Newest.\n\nTyped.\n\nNew.");
    let waiting = b.client.waiting_reviews(&library, book, Some("Newest."));
    assert_eq!(waiting.len(), 2);
}

#[test]
fn a_step_back_replaces_no_review_of_another_field_of_the_app() {
    let (a, b, relay, library, book, _) = behind_a_relay();
    let mut one = page_with_two_reviews(&a, &b, &library, book);
    let mut two = ReviewPage::open(&b, &library, book);
    two.unsaved = one.unsaved.clone();
    relay.cut_open_connections();
    one.change("New.\n\nTyped.x");
    relay.open();
    b.client.check_connection().unwrap();
    two.change("Mine of field two.");
    one.change("New.\n\nTyped.");
    let review = a.client.book(&library, book).unwrap().review;
    assert_eq!(review.as_deref(), Some("Mine of field two."));
    assert!(
        one.field.starts_with("Mine of field two."),
        "{:?}",
        one.field
    );
}

/// The offline copy did not take the last save, for example on a full disk.
fn with_the_older_copy(mac: &Mac, library: &LibraryId, book: BookId, save: impl FnOnce()) {
    let books = kept_dir(mac, library, book);
    let folder = books.parent().unwrap().with_file_name("details");
    let file = folder.join(format!("{}.json", book.0));
    let older = std::fs::read(&file).unwrap();
    save();
    std::fs::write(&file, older).unwrap();
}

#[test]
fn a_save_over_the_offline_copy_replaces_no_saved_review_that_the_field_did_not_show() {
    let (a, b) = (Mac::new("Mac A"), Mac::new("Mac B"));
    let library = a.library_with(&[1, 3]);
    let (book, other) = (BookId(1), BookId(3));
    let relay = Relay::before(&a);
    b.pair_at(&relay.address, &a, Level::Reading);
    let on_a = || a.client.book(&library, book).unwrap().review;
    for leaves in [true, false] {
        a.client
            .set_review(&library, book, Some("Old.".into()))
            .unwrap();
        let mut page = ReviewPage::open(&b, &library, book);
        let long = "Old. My long review.";
        with_the_older_copy(&b, &library, book, || page.change(long));
        assert_eq!(on_a().as_deref(), Some(long));
        if leaves {
            page.show(other);
        }
        relay.cut_open_connections();
        page.show(book);
        assert_eq!(page.field, "Old.", "leaves: {leaves}");
        relay.open();
        b.client.check_connection().unwrap();
        page.change("Old. One more word.");
        assert_eq!(on_a().as_deref(), Some(long), "leaves: {leaves}");
        let both = format!("{long}\n\nOld. One more word.");
        assert_eq!(page.field, both, "leaves: {leaves}");
        page.change(&format!("{both}!"));
        assert_eq!(on_a(), Some(format!("{both}!")), "leaves: {leaves}");
    }
}

#[cfg(unix)]
#[test]
fn a_refused_review_stays_after_a_cancelled_quit_and_a_step_back_on_a_full_disk() {
    use std::os::unix::fs::PermissionsExt as _;
    let (new, both) = ("New.", "New.\n\nMy long typed review.");
    for (is_away, is_full) in [(true, true), (true, false), (false, true), (false, false)] {
        let way = format!("away: {is_away}, full at the second quit: {is_full}");
        let (a, b, relay, library, book, _) = behind_a_relay();
        let write = |text: &str| a.client.set_review(&library, book, Some(text.into()));
        let folder = |mode| {
            let mode = std::fs::Permissions::from_mode(mode);
            std::fs::set_permissions(&b.paths.app_support, mode).unwrap();
        };
        write("Old.").unwrap();
        let mut page = ReviewPage::open(&b, &library, book);
        write(new).unwrap();
        folder(0o500);
        if std::fs::write(b.paths.app_support.join("probe"), b"").is_ok() {
            return ryn_test_rules::skip("the test runs as the superuser");
        }
        page.change("My long typed review.");
        assert_eq!(page.field, both, "{way}");
        if is_away {
            relay.cut_open_connections();
        } else {
            write("Newest.").unwrap();
        }
        page.type_only(&format!("{both}x"));
        assert_eq!(page.lost_at_a_quit(), [format!("{both}x")], "{way}");
        page.type_only(both);
        if !is_full {
            folder(0o700);
        }
        // Without a reply, the library can have the text of the first quit instead of its review.
        let named: &[&str] = match (is_full, is_away) {
            (true, true) => &["My long typed review.", "New."],
            (true, false) => &["My long typed review."],
            (false, _) => &[],
        };
        assert_eq!(page.lost_at_a_quit(), named, "{way}");
        folder(0o700);
        page.quit();
        relay.open();
        b.client.check_connection().unwrap();
        let review = if is_away { new } else { "Newest." };
        let shown = format!("{review}\n\nMy long typed review.");
        assert_eq!(ReviewPage::open(&b, &library, book).field, shown, "{way}");
    }
}

#[cfg(unix)]
fn take_back_on_a_disk_that_fills_after_a_cancelled_quit(waits: bool, lasts: &[&str]) {
    use std::os::unix::fs::PermissionsExt as _;
    let folder = |mac: &Mac, mode| {
        let mode = std::fs::Permissions::from_mode(mode);
        std::fs::set_permissions(&mac.paths.app_support, mode).unwrap();
    };
    for last in lasts {
        for is_away in [false, true] {
            let way = format!("a review waits: {waits}, last: {last:?}, away: {is_away}");
            let (a, mut b, relay, library, book, _) = behind_a_relay();
            let on_a = || a.client.book(&library, book).unwrap().review;
            let write = |text: &str| a.client.set_review(&library, book, Some(text.into()));
            write("Old.").unwrap();
            let mut page = ReviewPage::open(&b, &library, book);
            let mut review = "Old.";
            if waits {
                page.type_only("Typed.");
                write("New.").unwrap();
                review = "New.";
                page.quit();
                b.reopen_app();
                page = ReviewPage::open(&b, &library, book);
            }
            let shown = page.field.clone();
            assert_eq!(shown.contains("Typed."), waits, "{way}");
            if is_away {
                relay.cut_open_connections();
            }
            page.type_only(last);
            assert_eq!(page.lost_at_a_quit(), [""; 0], "{way}");
            folder(&b, 0o500);
            if std::fs::write(b.paths.app_support.join("probe"), b"").is_ok() {
                return ryn_test_rules::skip("the test runs as the superuser");
            }
            page.type_only(&shown);
            page.lost_at_a_quit();
            page.quit();
            folder(&b, 0o700);
            relay.open();
            for _ in 0..2 {
                b.reopen_app();
                b.client.waiting_notes_come_first().unwrap();
                b.client.store_notes_of_last_run().unwrap();
                assert_eq!(on_a().as_deref(), Some(review), "{way}");
                let field = ReviewPage::open(&b, &library, book).field;
                assert!(field.starts_with(&shown), "{way}: {field:?}");
            }
        }
    }
}

#[cfg(unix)]
#[test]
fn a_review_taken_back_on_a_disk_that_fills_after_a_cancelled_quit_replaces_nothing() {
    take_back_on_a_disk_that_fills_after_a_cancelled_quit(false, &["Last.", ""]);
}

#[cfg(unix)]
#[test]
fn a_review_taken_back_on_a_disk_that_fills_after_a_cancelled_quit_ends_no_waiting_review() {
    take_back_on_a_disk_that_fills_after_a_cancelled_quit(true, &["Last."]);
}

#[cfg(unix)]
#[test]
fn an_emptied_review_taken_back_on_a_disk_that_fills_after_a_cancelled_quit_ends_no_waiting_review()
{
    take_back_on_a_disk_that_fills_after_a_cancelled_quit(true, &[""]);
}

#[cfg(unix)]
#[test]
fn a_review_of_a_cancelled_quit_waits_also_if_the_disk_is_full_at_the_next_quit() {
    use std::os::unix::fs::PermissionsExt as _;
    let (a, mut b, relay, library, book, _) = behind_a_relay();
    let old = Some("Old.".to_owned());
    a.client.set_review(&library, book, old.clone()).unwrap();
    let mut page = ReviewPage::open(&b, &library, book);
    relay.cut_open_connections();
    page.type_only("Last.");
    assert_eq!(page.lost_at_a_quit(), [""; 0]);
    let folder = b.paths.app_support.clone();
    let set = |mode| std::fs::set_permissions(&folder, std::fs::Permissions::from_mode(mode));
    set(0o500).unwrap();
    if std::fs::write(folder.join("probe"), b"").is_ok() {
        return ryn_test_rules::skip("the test runs as the superuser");
    }
    assert_eq!(page.lost_at_a_quit(), [""; 0]);
    page.quit();
    set(0o700).unwrap();
    relay.open();
    b.reopen_app();
    b.client.waiting_notes_come_first().unwrap();
    b.client.store_notes_of_last_run().unwrap();
    assert_eq!(a.client.book(&library, book).unwrap().review, old);
    let field = ReviewPage::open(&b, &library, book).field;
    assert_eq!(field, "Old.\n\nLast.");
}

#[test]
fn a_save_over_the_offline_copy_that_opened_during_a_late_check_replaces_no_newer_review() {
    let (a, b) = (Mac::new("Mac A"), Mac::new("Mac B"));
    let library = a.library_with(&[1, 3]);
    let (book, other) = (BookId(1), BookId(3));
    let relay = Relay::before(&a);
    b.pair_at(&relay.address, &a, Level::Reading);
    let on_a = || a.client.book(&library, book).unwrap().review;
    let old = Some("Old.".to_owned());
    a.client.set_review(&library, book, old).unwrap();
    let long = "Old. My long review.";
    let mut page = ReviewPage::open(&b, &library, book);
    page.type_only(long);
    page.state.book.review.begin_check(long);
    with_the_older_copy(&b, &library, book, || page.change(long));
    assert_eq!(on_a().as_deref(), Some(long));
    let save = page.state.book.review.leave(long).unwrap();
    assert!(page.state.book.review.begin_save(&save));
    page.show(other);
    let mut result = None;
    with_the_older_copy(&b, &library, book, || {
        result = Some(page.unsaved.review(save.clone()).run(&b.client));
    });
    page.answer(&save, result.unwrap());
    relay.cut_open_connections();
    page.show(book);
    assert_eq!(page.field, "Old.");
    assert_eq!(page.state.book.review.to_save("Old."), None);
    page.state.book.review.end_check();
    page.type_only("Old.");
    relay.open();
    b.client.check_connection().unwrap();
    page.change("Old. One more word.");
    assert_eq!(on_a().as_deref(), Some(long));
    assert_eq!(page.field, format!("{long}\n\nOld. One more word."));
}

#[test]
fn a_waiting_review_shows_as_not_saved_until_the_library_has_it() {
    use ryn_view::book::ReviewLine;
    // At `loses_reply`, the offline copy has the typed text already, and the library another one.
    for (typed, loses_reply) in [("Typed.", false), ("", false), ("Old.", true)] {
        let way = format!("{typed:?}, loses the reply: {loses_reply}");
        let (a, mut b, relay, library, book, _) = behind_a_relay();
        let on_a = || a.client.book(&library, book).unwrap().review;
        let old = Some("Old.".to_owned());
        a.client.set_review(&library, book, old).unwrap();
        let mut page = ReviewPage::open(&b, &library, book);
        if loses_reply {
            relay.lose_answers();
            page.change("Old. More.");
        }
        relay.cut_open_connections();
        page.type_only(typed);
        page.quit();
        b.reopen_app();
        b.client.waiting_notes_come_first().unwrap();
        b.client.store_notes_of_last_run().unwrap();
        let mut page = ReviewPage::open(&b, &library, book);
        assert_eq!(page.field, typed, "{way}");
        let line = page.state.book.review.line();
        assert_eq!(line, ReviewLine::NotSaved, "{way}");
        page.change(typed);
        let line = page.state.book.review.line();
        assert_eq!(line, ReviewLine::NotSaved, "still away: {way}");
        relay.open();
        b.client.check_connection().unwrap();
        page.change(typed);
        let line = page.state.book.review.line();
        assert_eq!(line, ReviewLine::Saved, "{way}");
        assert_eq!(on_a().unwrap_or_default(), typed, "{way}");
        assert_eq!(b.client.waiting_reviews(&library, book, Some("-")), []);
    }
}

fn lose_the_reply_of_the_start(
    a: &Mac,
    b: &mut Mac,
    relay: &Relay,
    (library, book): (&LibraryId, BookId),
) {
    let on_a = || a.client.book(library, book).unwrap().review;
    let old = Some("Old.".to_owned());
    a.client.set_review(library, book, old).unwrap();
    let mut page = ReviewPage::open(b, library, book);
    relay.cut_open_connections();
    page.type_only("Typed.");
    page.quit();
    relay.open();
    b.reopen_app();
    b.client.waiting_notes_come_first().unwrap();
    b.client.check_connection().unwrap();
    relay.lose_answers();
    b.client.store_notes_of_last_run().unwrap();
    assert_eq!(on_a().as_deref(), Some("Typed."), "only the reply was lost");
    relay.cut_open_connections();
    assert_eq!(ReviewPage::open(b, library, book).field, "Typed.");
}

#[test]
fn a_waiting_review_whose_reply_was_lost_does_not_come_back_below_the_edited_review() {
    let (a, mut b, relay, library, book, _) = behind_a_relay();
    lose_the_reply_of_the_start(&a, &mut b, &relay, (&library, book));
    relay.open();
    b.client.check_connection().unwrap();
    let mut page = ReviewPage::open(&b, &library, book);
    assert_eq!(page.field, "Typed.");
    assert!(!b.paths.app_support.join("waiting-notes.json").exists());
    page.change("Typed. More.");
    let review = a.client.book(&library, book).unwrap().review;
    assert_eq!(review.as_deref(), Some("Typed. More."));
    b.reopen_app();
    b.client.waiting_notes_come_first().unwrap();
    b.client.store_notes_of_last_run().unwrap();
    let page = ReviewPage::open(&b, &library, book);
    assert_eq!(page.field, "Typed. More.");
}

#[test]
fn a_waiting_review_whose_reply_was_lost_stays_if_the_library_has_another_review() {
    let (a, mut b, relay, library, book, _) = behind_a_relay();
    lose_the_reply_of_the_start(&a, &mut b, &relay, (&library, book));
    let new = Some("New.".to_owned());
    a.client.set_review(&library, book, new).unwrap();
    relay.open();
    b.client.check_connection().unwrap();
    for _ in 0..2 {
        let page = ReviewPage::open(&b, &library, book);
        assert_eq!(page.field, "New.\n\nTyped.");
        b.reopen_app();
        b.client.waiting_notes_come_first().unwrap();
        b.client.store_notes_of_last_run().unwrap();
    }
}

#[test]
fn the_offline_copy_has_each_saved_value_of_a_book() {
    let (_a, b, relay, library, book, _) = behind_a_relay();
    let client = &b.client;
    let shelf = "Favourites";
    client.book(&library, book).unwrap();
    client
        .set_status(&library, book, Some(ReadingStatus::ToRead))
        .unwrap();
    client.set_rating(&library, book, Some(14)).unwrap();
    client.record_progress(&library, book, 40.).unwrap();
    client.set_shelf(&library, book, shelf, true).unwrap();
    client.set_review_spoilers(&library, book, true).unwrap();
    client
        .set_review(&library, book, Some("One.".into()))
        .unwrap();
    let change = ryn_api::ReviewChange {
        review: Some(" Two.\n".into()),
        replaces: vec![Some("One.".into())],
    };
    client.change_review(&library, book, &change).unwrap();
    relay.cut_open_connections();
    let copy = client.book(&library, book).unwrap();
    assert_eq!(copy.review.as_deref(), Some("Two."));
    assert!(copy.row.reviewed && copy.review_spoilers);
    assert_eq!(copy.row.rating, Some(14));
    assert_eq!(copy.row.status, Some(ReadingStatus::ToRead));
    assert_eq!(copy.row.percent_read, Some(40.));
    assert!(copy.row.shelves.iter().any(|on| on == shelf));
    relay.open();
    client.check_connection().unwrap();
    client
        .set_books_status(&library, &[book], Some(ReadingStatus::NextUp))
        .unwrap();
    client
        .set_books_shelf(&library, &[book], shelf, false)
        .unwrap();
    client.set_review(&library, book, None).unwrap();
    relay.cut_open_connections();
    let copy = client.book(&library, book).unwrap();
    assert_eq!((copy.review, copy.row.reviewed), (None, false));
    assert_eq!(copy.row.status, Some(ReadingStatus::NextUp));
    assert!(!copy.row.shelves.iter().any(|on| on == shelf));
}

#[test]
fn a_refused_save_gives_the_review_of_the_library_to_the_offline_copy() {
    let (a, b, relay, library, book, _) = behind_a_relay();
    b.client.book(&library, book).unwrap();
    let new = Some("New.".to_owned());
    a.client.set_review(&library, book, new.clone()).unwrap();
    let change = ryn_api::ReviewChange {
        review: Some("Typed.".into()),
        replaces: vec![None],
    };
    let answer = b.client.change_review(&library, book, &change).unwrap();
    assert_eq!(answer, ryn_api::ReviewAnswer::Other(new.clone()));
    relay.cut_open_connections();
    assert_eq!(b.client.book(&library, book).unwrap().review, new);
}

#[test]
fn the_end_of_the_process_during_a_slow_save_loses_no_later_text_of_the_quit() {
    use ryn_view::book::{BookTarget, NoteEdit};
    let (a, mut b, relay, library, book, id) = behind_a_relay();
    let unsaved = unsaved_notes_on(&b);
    let target = BookTarget {
        library: library.clone(),
        book,
    };
    let typed = |text: &str, opened: Option<&str>| {
        let change = HighlightChange::note(Some(text.to_owned()));
        let edit = NoteEdit {
            id: id.clone(),
            change,
        };
        unsaved.book_page_note(target.clone(), edit, Some(opened.map(str::to_owned)))
    };
    b.client.book(&library, book).unwrap();
    typed("A", None).run(&b.client).unwrap();
    let slow = typed("B", Some("A"));
    let (asks, goes_on) = hold_an_answer(&a, &relay, |call| format!("{call:?}").contains("Update"));
    let file = b.paths.app_support.join("waiting-notes.json");
    std::thread::scope(|scope| {
        let runs = scope.spawn(|| slow.run(&b.client).map(drop));
        asks();
        typed("A", Some("B"));
        let quits = scope.spawn(|| unsaved.stop_at_end(&b.client));
        wait_until("the text on the disk", || file.exists());
        drop(goes_on);
        runs.join().unwrap().unwrap();
        assert_eq!(quits.join().unwrap().len(), 1);
    });
    assert_eq!(page_of(&a, &library, book, &id).note.as_deref(), Some("B"));
    b.reopen_app();
    b.client.waiting_notes_come_first().unwrap();
    b.client.store_notes_of_last_run().unwrap();
    assert_eq!(page_of(&b, &library, book, &id).note.as_deref(), Some("A"));
    assert!(!file.exists());
}

#[test]
fn a_text_for_a_computer_goes_to_it_also_at_another_address() {
    let (a, mut b, relay, library, book, id) = behind_a_relay();
    a.client.set_review(&library, book, None).unwrap();
    let of_relay = ryn_api::Computer::from(&b.client.connection().unwrap());
    let note = ryn_api::WaitingNote {
        computer: of_relay.clone(),
        library: library.clone(),
        book,
        highlight: Some(id.clone()),
        text: Some("Typed.".into()),
        replaces: vec![None],
        joined: Vec::new(),
    };
    let review = ryn_api::WaitingNote {
        highlight: None,
        ..note.clone()
    };
    let typed = [note, review];
    relay.cut_open_connections();
    b.client.keep_waiting_notes(&typed, &[]).unwrap();

    b.reopen_app();
    b.client.waiting_notes_come_first().unwrap();
    let _ = b.client.check_connection();
    let away = b.client.connection().unwrap();
    assert!(away.is_unreachable(), "{away:?}");
    assert_eq!(
        ryn_api::Computer::from(&away),
        of_relay,
        "away at the start"
    );
    assert_eq!(b.client.computer_of_calls(), Some(of_relay.clone()));
    let connection = b.client.connect_to(&a.address()).unwrap();
    assert_ne!(a.address(), relay.address);
    assert_eq!(ryn_api::Computer::from(&connection), of_relay);
    b.client.book(&library, book).unwrap();
    b.client.store_notes_of_last_run().unwrap();
    assert_eq!(
        page_of(&a, &library, book, &id).note.as_deref(),
        Some("Typed.")
    );
    let review = a.client.book(&library, book).unwrap().review;
    assert_eq!(review.as_deref(), Some("Typed."));
}

fn begin_status(
    stores: &OpenStores,
    (library, book): (&LibraryId, BookId),
    status: ReadingStatus,
) -> OpenStore<ryn_api::ApiResult<()>> {
    let library = library.clone();
    let touched = Touched::fields(&library, [book], vec![BookField::Status]);
    stores.begin_change_without_limit(touched, move |backend| {
        backend.set_status(&library, book, Some(status))
    })
}

fn status_after_a_change_at_each_address(arrives_late: bool) -> Option<ReadingStatus> {
    let clock = StepClock::at(1_700_000_000_000, 1000);
    let (a, b, relay, library, book, _) =
        behind_a_relay_of(Mac::with_core("Mac A", None, |paths, http| {
            core_with_clock(paths, http, clock)
        }));
    let (stores, client) = (OpenStores::default(), &b.client);
    relay.cut_open_connections();
    let comes = relay.hold();
    let older = begin_status(&stores, (&library, book), ReadingStatus::CurrentlyReading);
    std::thread::scope(|scope| {
        scope.spawn(|| older.run(client));
        comes.recv_timeout(WAIT).unwrap();
        let address = a.address();
        let switch = stores.begin_switch(move |backend| backend.connect_to(&address));
        let connected = |connection: ryn_api::ApiResult<Connection>| connection.unwrap().state;
        let state = switch.run(client).unwrap().show(connected);
        assert_eq!(state, LinkState::Connected);
        let newer = begin_status(&stores, (&library, book), ReadingStatus::Read);
        let newer = scope.spawn(move || newer.run(client));
        until_the_other_threads_wait();
        match arrives_late {
            true => relay.open(),
            false => relay.cut(),
        }
        newer.join().unwrap().unwrap().unwrap();
    });
    client.check_connection().unwrap();
    status_of(&a, &library, book)
}

#[test]
fn a_request_that_arrives_late_at_one_address_does_not_replace_a_newer_change_at_the_other() {
    ryn_test_rules::own_process!();
    let status = status_after_a_change_at_each_address(true);
    assert_eq!(status, Some(ReadingStatus::Read));
}

#[test]
fn a_change_in_the_queue_of_one_address_does_not_replace_a_newer_change_at_the_other() {
    ryn_test_rules::own_process!();
    let status = status_after_a_change_at_each_address(false);
    assert_eq!(status, Some(ReadingStatus::Read));
}

#[test]
fn a_change_for_this_computer_does_not_wait_for_another_computer_that_hangs() {
    let (_a, b, relay, library, book, _) = behind_a_relay();
    let (stores, client) = (OpenStores::default(), &b.client);
    relay.cut_open_connections();
    let comes = relay.hold();
    let older = begin_status(&stores, (&library, book), ReadingStatus::CurrentlyReading);
    std::thread::scope(|scope| {
        scope.spawn(|| older.run(client));
        comes.recv_timeout(WAIT).unwrap();
        let switch = stores.begin_switch(|backend| backend.use_this_mac());
        let shown = switch.run(client).unwrap();
        shown.show(|connection| connection.unwrap());
        let touched = Touched::fields(&library, [book], vec![BookField::Status]);
        let newer = stores.begin_change_without_limit(touched, |_| ());
        let (ends, ended) = std::sync::mpsc::channel();
        scope.spawn(move || ends.send(newer.run(client)));
        let stored = ended.recv_timeout(WAIT);
        let is_open = older.without_reply().is_open() && !older.without_reply().is_passed();
        relay.cut();
        assert_eq!(stored, Ok(Some(())), "it waits for the other computer");
        assert!(is_open, "the quit goes on without the change of Mac A");
    });
}

#[test]
fn a_computer_that_connects_to_its_own_server_stays_the_same_computer() {
    let mac = Mac::new("Mac A");
    mac.pair_with(&mac, Level::Reading);
    let connection = mac.client.connection().unwrap();
    assert!(connection.shows_another_mac(), "{connection:?}");
    let this = ryn_api::Computer::default();
    assert_eq!(ryn_api::Computer::from(&connection), this);
    assert_eq!(mac.client.computer_of_calls(), Some(this.clone()));
    let chosen = mac.client.chosen_server().unwrap();
    assert_eq!(chosen.computer(), Some(this));
}
