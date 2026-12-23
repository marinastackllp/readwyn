//! Two Macs in one process: Mac A with its libraries, and Mac B that pairs with it over
//! TCP on 127.0.0.1. These tests check the pairing, the levels, and the offline rules
//! through the Backend that the UI calls.

use std::io::{Read, Write};
use std::net::{Shutdown, TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use ryn_api::calls::*;
use ryn_api::{
    AudiobookState, BookId, BookQuery, Connection, ErrorKind, FacetKind, FileOpening, Filter,
    HighlightChange, HighlightColor, ImportInto, Job, JobId, JobState, Level, LibraryId, LinkState,
    NewHighlight, PendingChanges, ReadingPosition, ReadingStatus, SortKey, StatusFilter, Target,
    UpdateKind,
};
use ryn_client::{Client, Host, Identity, NoAgent};
use ryn_core::config::Paths;
use ryn_core::{Core, MemorySecrets, SecretStore, Services};
use ryn_server::{LibraryLock, Server, ServerConfig};
use ryn_store::StepClock;

struct Mac {
    _dir: tempfile::TempDir,
    paths: Paths,
    server: Arc<Server>,
    client: Client,
    secrets: Arc<MemorySecrets>,
    name: String,
    http: Arc<ryn_http::FakeHttp>,
}

fn core(paths: &Paths, http: &Arc<ryn_http::FakeHttp>) -> Arc<Core> {
    let http = http.clone();
    Arc::new(
        Core::new(
            paths.clone(),
            Services {
                clock: StepClock::at(1_800_000_000_000, 1000),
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
    fn new(name: &str) -> Mac {
        Mac::with_mount_root(name, None)
    }

    fn with_mount_root(name: &str, mount_root: Option<PathBuf>) -> Mac {
        let dir = tempfile::tempdir().unwrap();
        let mut paths = Paths::for_home(&dir.path().join("home"));
        paths.mount_roots = vec![mount_root.unwrap_or_else(|| dir.path().join("Volumes"))];
        std::fs::create_dir_all(&paths.mount_roots[0]).unwrap();
        // Port 0: the system picks a free port for each test server. Readwyn server is
        // on, so other Macs can connect.
        ServerConfig {
            enabled: true,
            port: 0,
            ..ServerConfig::default()
        }
        .save(&paths.app_support)
        .unwrap();
        let http = Arc::new(ryn_http::FakeHttp::new());
        let core = core(&paths, &http);
        let lock = LibraryLock::try_take(&paths.app_support).unwrap().unwrap();
        let server = Server::with_lock(
            core.clone(),
            StepClock::at(1_800_000_000_000, 1000),
            lock,
            name.to_owned(),
        )
        .unwrap();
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
            client,
            secrets,
            name: name.to_owned(),
            http,
        }
    }

    /// The app quits and opens again: a new client with the same Keychain.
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
            .expect("the standard library has a readable book")
            .id;
        (library, book)
    }

    fn pair_with(&self, other: &Mac, level: Level) {
        let code = other.client.new_pairing_code(level).unwrap();
        let connection = self.client.connect_to(&other.address()).unwrap();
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

fn epub(dir: &Path, title: &str) -> PathBuf {
    let path = dir.join(format!("{title}.epub"));
    let mut spec = ryn_fixtures::books::BookSpec::new(title, "Ann Author");
    spec.chapters = vec![vec!["The first paragraph of the book.".into()]];
    std::fs::write(&path, ryn_fixtures::books::epub(&spec)).unwrap();
    path
}

/// What a [`Relay`] does with a new connection.
enum Road {
    Open,
    /// The network is away: each connection ends at once.
    Cut,
    /// Each connection waits at the relay, which tells the sender that it came.
    Held(std::sync::mpsc::Sender<()>),
    /// Each call reaches Mac A, and the connection ends at the answer, also an open one.
    AnswersLost,
}

/// The network between two Macs: a TCP relay in front of Mac A, whose road the test opens,
/// cuts, and holds.
struct Relay {
    address: String,
    to: String,
    road: Arc<std::sync::Mutex<Road>>,
    held: Arc<std::sync::Mutex<Vec<TcpStream>>>,
}

impl Relay {
    fn before(mac: &Mac) -> Relay {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let relay = Relay {
            address: listener.local_addr().unwrap().to_string(),
            to: mac.address(),
            road: Arc::new(std::sync::Mutex::new(Road::Open)),
            held: Arc::default(),
        };
        let (to, road, held) = (relay.to.clone(), relay.road.clone(), relay.held.clone());
        let passes = road.clone();
        std::thread::spawn(move || {
            for stream in listener.incoming().map_while(Result::ok) {
                match &*road.lock().unwrap() {
                    Road::Open | Road::AnswersLost => forward(stream, &to, &passes),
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

    /// Holds each new connection. The receiver gets a message for each one.
    fn hold(&self) -> std::sync::mpsc::Receiver<()> {
        let (came, comes) = std::sync::mpsc::channel();
        *self.road.lock().unwrap() = Road::Held(came);
        comes
    }

    fn lose_answers(&self) {
        *self.road.lock().unwrap() = Road::AnswersLost;
    }

    /// Ends the held connections, and each new one.
    fn cut(&self) {
        *self.road.lock().unwrap() = Road::Cut;
        self.held.lock().unwrap().clear();
    }

    /// Lets the held connections and each new one through.
    fn open(&self) {
        *self.road.lock().unwrap() = Road::Open;
        self.release();
    }

    /// Lets the held connections through.
    fn release(&self) {
        for stream in self.held.lock().unwrap().drain(..) {
            forward(stream, &self.to, &self.road);
        }
    }
}

/// Copies the bytes of `near` to a new connection to `to`, and back while `road` loses no
/// answers.
fn forward(near: TcpStream, to: &str, road: &Arc<std::sync::Mutex<Road>>) {
    let Ok(far) = TcpStream::connect(to) else {
        return;
    };
    let (near_read, far_read) = (near.try_clone().unwrap(), far.try_clone().unwrap());
    for (mut from, mut into, answers) in [(near_read, far, false), (far_read, near, true)] {
        let road = road.clone();
        std::thread::spawn(move || {
            let mut bytes = [0; 8192];
            while let Ok(read @ 1..) = from.read(&mut bytes) {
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

/// Mac A allows the request to pair that waits.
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
    let (library, _) = a.library_with_books();
    b.pair_with(&a, Level::Reading);
    let connection = b.client.connection().unwrap();
    assert_eq!(connection.name, "Mac A");
    assert!(matches!(connection.target, Target::AnotherMac { .. }));
    // Mac A has its first library, "My library", and the import.
    let libraries = b.client.libraries().unwrap();
    assert_eq!(libraries.len(), 2);
    assert!(libraries.iter().any(|l| l.id == library));
    let rows = b
        .client
        .list_books(&library, &BookQuery::default())
        .unwrap();
    assert!(!rows.is_empty());
    // The covers come to this Mac.
    for row in rows.iter().filter(|r| r.thumb_path.is_some()) {
        assert!(
            row.thumb_path
                .as_ref()
                .unwrap()
                .starts_with(&b.paths.cache_root)
        );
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
    // The server of this Mac is the app itself: no server notice.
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
    b.pair_with(&a, Level::Reading);
    let notices = b.client.update_notices().unwrap();
    if linux {
        // The test server runs on Linux: the app card first, then the server card.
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
        // The Mac app makes no check.
        assert!(notices.is_empty());
        assert!(b.http.requests().is_empty());
    }
    // The check is a call of this Mac: Mac A gets no request.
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
    // An app server: the code is in Settings.
    let connection = b.client.connect_to(&a.address()).unwrap();
    assert_eq!(connection.state, LinkState::NeedsPairing);
    assert!(!connection.headless);
    // `ryn-server`: the owner runs `ryn-server code`.
    a.server.set_headless();
    let connection = b.client.connect_to(&a.address()).unwrap();
    assert_eq!(connection.state, LinkState::NeedsPairing);
    assert!(connection.headless, "{connection:?}");
    let connection = b.client.pair_with_code("000000").unwrap();
    assert_eq!(
        connection.message.as_deref(),
        Some("home-nas has no pairing code. Run ryn-server code there first.")
    );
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
}

#[test]
fn a_reading_mac_changes_reading_data_but_not_books() {
    let a = Mac::new("Mac A");
    let b = Mac::new("Mac B");
    let (library, book) = a.library_with_books();
    b.pair_with(&a, Level::Reading);
    b.client
        .set_status(&library, book, Some(ReadingStatus::Read))
        .unwrap();
    assert_eq!(status_of(&a, &library, book), Some(ReadingStatus::Read));
    let reader = b.client.open_reader(&library, book).unwrap();
    let position = ReadingPosition {
        chapter: reader.chapters.last().unwrap().clone(),
        offset: 1,
    };
    b.client
        .set_reading_position(&library, book, &position)
        .unwrap();
    b.client.close_reader(&library, book).unwrap();
    let progress = a.client.book(&library, book).unwrap().row.percent_read;
    assert!(progress.is_some_and(|p| p > 0.0), "{progress:?}");
    let error = b
        .client
        .add_books(&library, &[epub(b.paths.home.parent().unwrap(), "New")])
        .unwrap_err();
    assert_eq!(error.kind, ErrorKind::Forbidden);
    assert_eq!(
        b.client.remove_book(&library, book).unwrap_err().kind,
        ErrorKind::Forbidden
    );
}

#[test]
fn a_reading_mac_sets_the_status_of_many_books_but_does_not_edit_them() {
    let a = Mac::new("Mac A");
    let b = Mac::new("Mac B");
    let (library, _) = a.library_with_books();
    b.pair_with(&a, Level::Reading);
    let books: Vec<BookId> = b
        .client
        .list_books(&library, &BookQuery::default())
        .unwrap()
        .iter()
        .map(|r| r.id)
        .take(2)
        .collect();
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
    assert_eq!(
        b.client
            .edit_books(&library, &books, &edit)
            .unwrap_err()
            .kind,
        ErrorKind::Forbidden
    );
    assert_eq!(
        b.client.remove_books(&library, &books).unwrap_err().kind,
        ErrorKind::Forbidden
    );
    // The Admin level edits them.
    let report = a.client.edit_books(&library, &books, &edit).unwrap();
    assert_eq!(report.books_changed, 2);
}

#[test]
fn the_spoiler_flag_the_notebook_search_and_the_time_left_reach_another_mac() {
    let a = Mac::new("Mac A");
    let b = Mac::new("Mac B");
    let (library, book) = a.library_with_books();
    b.pair_with(&a, Level::Reading);
    b.client.set_review_spoilers(&library, book, true).unwrap();
    assert!(a.client.book(&library, book).unwrap().review_spoilers);
    // The search finds the same highlights on both Macs.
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
    // The time left comes from the server of the library.
    let reader = b.client.open_reader(&library, book).unwrap();
    let start = ReadingPosition {
        chapter: reader.chapters[0].clone(),
        offset: 0,
    };
    let left = b.client.reading_time_left(&library, book, &start).unwrap();
    assert_eq!(left.words_per_minute, 250);
    assert!(left.book_seconds.is_some_and(|s| s > 0));
    b.client.close_reader(&library, book).unwrap();
}

#[test]
fn a_reading_mac_deletes_a_highlight_and_brings_it_back() {
    let a = Mac::new("Mac A");
    let b = Mac::new("Mac B");
    let (library, book) = a.library_with_books();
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
fn a_reading_mac_sets_and_removes_a_bookmark() {
    let a = Mac::new("Mac A");
    let b = Mac::new("Mac B");
    let (library, book) = a.library_with_books();
    b.pair_with(&a, Level::Reading);
    let reader = b.client.open_reader(&library, book).unwrap();
    let position = ReadingPosition {
        chapter: reader.chapters[0].clone(),
        offset: 0,
    };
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
}

#[test]
fn a_guest_mac_makes_no_bookmark() {
    let a = Mac::new("Mac A");
    let b = Mac::new("Mac B");
    let (library, book) = a.library_with_books();
    b.pair_with(&a, Level::Guest);
    let reader = b.client.open_reader(&library, book).unwrap();
    let position = ReadingPosition {
        chapter: reader.chapters[0].clone(),
        offset: 0,
    };
    assert!(b.client.add_bookmark(&library, book, &position).is_err());
    assert!(a.client.book(&library, book).unwrap().bookmarks.is_empty());
}

/// A library of `a` with a comic of the corpus, a private file (`ryn_test_rules::private`).
/// `None` after a skip if the private files are absent: the caller returns.
fn lantern_comic(a: &Mac) -> Option<(LibraryId, BookId)> {
    let file = ryn_test_rules::private::file("corpus/comics/the-lantern-keeper-1.cbz")?;
    let library = a.client.create_library("Comics").unwrap().id;
    let report = a.client.add_books(&library, &[file]).unwrap();
    assert_eq!(report.failed, []);
    Some((library, report.added[0]))
}

#[test]
fn a_reading_mac_marks_a_page_of_a_comic_and_removes_it() {
    let a = Mac::new("Mac A");
    let b = Mac::new("Mac B");
    let Some((library, book)) = lantern_comic(&a) else {
        return;
    };
    b.pair_with(&a, Level::Reading);
    let comic = b.client.open_comic(&library, book).unwrap();
    let made = b
        .client
        .add_bookmark(&library, book, &comic.position_of(2))
        .unwrap();
    assert_eq!(made.text, "");
    assert_eq!(
        a.client.book(&library, book).unwrap().bookmarks,
        std::slice::from_ref(&made)
    );
    assert_eq!(
        b.client.open_comic(&library, book).unwrap().bookmarks,
        std::slice::from_ref(&made)
    );
    b.client.remove_bookmark(&library, book, &made.id).unwrap();
    assert!(a.client.book(&library, book).unwrap().bookmarks.is_empty());
}

#[test]
fn a_guest_mac_sees_the_bookmarks_of_a_comic_and_makes_none() {
    let a = Mac::new("Mac A");
    let b = Mac::new("Mac B");
    let Some((library, book)) = lantern_comic(&a) else {
        return;
    };
    let comic = a.client.open_comic(&library, book).unwrap();
    let made = a
        .client
        .add_bookmark(&library, book, &comic.position_of(2))
        .unwrap();
    a.client.close_reader(&library, book).unwrap();
    b.pair_with(&a, Level::Guest);
    let seen = b.client.open_comic(&library, book).unwrap();
    assert_eq!(seen.bookmarks, std::slice::from_ref(&made));
    assert!(
        b.client
            .add_bookmark(&library, book, &seen.position_of(3))
            .is_err()
    );
    assert!(b.client.remove_bookmark(&library, book, &made.id).is_err());
    assert_eq!(a.client.book(&library, book).unwrap().bookmarks, [made]);
}

/// A comic has no copy on this Mac, but a page that it shows stays. A bookmark made while
/// the other Mac is away waits in the queue, with its ID, and reaches the server once.
#[test]
fn a_page_of_a_comic_marked_while_the_other_mac_is_away_waits_in_the_queue() {
    let a = Mac::new("Mac A");
    let b = Mac::new("Mac B");
    let Some((library, book)) = lantern_comic(&a) else {
        return;
    };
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
fn an_admin_mac_adds_a_book_that_the_other_mac_shows() {
    let a = Mac::new("Mac A");
    let b = Mac::new("Mac B");
    let (library, _) = a.library_with_books();
    b.pair_with(&a, Level::Admin);
    let before = a
        .client
        .list_books(&library, &BookQuery::default())
        .unwrap()
        .len();
    // The window of Mac A reloads when the version of the library changes.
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
    // A new library changes the version of the list of libraries.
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
    let (library, book) = a.library_with_books();
    b.pair_with(&a, Level::Guest);
    let before = a.client.book(&library, book).unwrap();
    let reader = b.client.open_reader(&library, book).unwrap();
    b.client.reader_chapter(&library, book, 0).unwrap();
    let position = ReadingPosition {
        chapter: reader.chapters.last().unwrap().clone(),
        offset: 1,
    };
    assert_eq!(
        b.client
            .set_reading_position(&library, book, &position)
            .unwrap_err()
            .kind,
        ErrorKind::Forbidden
    );
    assert_eq!(
        b.client
            .set_status(&library, book, Some(ReadingStatus::Read))
            .unwrap_err()
            .kind,
        ErrorKind::Forbidden
    );
    assert_eq!(
        b.client
            .set_review_spoilers(&library, book, true)
            .unwrap_err()
            .kind,
        ErrorKind::Forbidden
    );
    // "Available offline" needs the Reading level.
    assert_eq!(
        b.client
            .set_available_offline(&library, book, true)
            .unwrap_err()
            .kind,
        ErrorKind::Forbidden
    );
    b.client.close_reader(&library, book).unwrap();
    let after = a.client.book(&library, book).unwrap();
    assert_eq!(after.row.percent_read, before.row.percent_read);
    assert_eq!(after.row.status, before.row.status);
    assert_eq!(after.reads, before.reads);
}

/// The 3D library of another Mac: at the Guest level, the books have no status and no
/// progress, as the book screen of a Guest Mac shows none
/// (`docs/information/server.md`, "What a level can see and do").
#[test]
fn a_guest_mac_gets_the_3d_library_without_reading_values() {
    let a = Mac::new("Mac A");
    let b = Mac::new("Mac B");
    let (library, _) = a.library_with_books();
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
    // The rest is the same: the genres, the covers, the order.
    let same = |books: &[ryn_api::Library3dBook]| -> Vec<_> {
        books
            .iter()
            .map(|book| (book.id, book.genre, book.cover_color, book.surname.clone()))
            .collect()
    };
    assert_eq!(same(&guest), same(&own));
    // At the Read level, the reading values come.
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

/// A book of the corpus with a spine scan, a private file (`ryn_test_rules::private`).
/// `None` after a skip if the private files are absent: the caller returns.
fn tom_sawyer() -> Option<PathBuf> {
    ryn_test_rules::private::file("corpus/epub2.0/the-adventures-of-tom-sawyer-pg74wb20090325.epub")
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

/// The real covers and spines of the 3D library over the wire: a Guest Mac gets the cover
/// of a book that it takes out and the spine images, as Mac A does, and cannot choose a
/// spine.
#[test]
fn a_guest_mac_gets_the_cover_and_the_spines_and_cannot_choose_a_spine() {
    let a = Mac::new("Mac A");
    let b = Mac::new("Mac B");
    let (library, _) = a.library_with_books();
    let Some(tom) = tom_sawyer() else {
        return;
    };
    let tom = a.client.add_books(&library, &[tom]).unwrap().added[0];
    let dune = BookId(1);
    b.pair_with(&a, Level::Guest);
    let cover = a.client.library_3d_cover(&library, dune).unwrap();
    assert!(cover.is_some());
    assert_eq!(b.client.library_3d_cover(&library, dune).unwrap(), cover);
    let books = [tom, dune, BookId(999)];
    let own = a.client.library_3d_spines(&library, &books).unwrap();
    assert_eq!(own[0].as_ref().unwrap().kind, ryn_api::SpineKind::Printed);
    assert_eq!(own[1].as_ref().unwrap().kind, ryn_api::SpineKind::Ground);
    assert_eq!(own[2], None);
    assert_eq!(b.client.library_3d_spines(&library, &books).unwrap(), own);
    // 32 spines, the batch of the renderer, fit in one answer.
    let batch: Vec<BookId> = std::iter::repeat_n(dune, 31)
        .chain(std::iter::once(tom))
        .collect();
    assert_eq!(
        b.client.library_3d_spines(&library, &batch).unwrap().len(),
        32
    );
    // The ratio of the printed spine comes with the books.
    let shelf = b.client.library_3d_books(&library).unwrap();
    assert_eq!(
        shelf
            .iter()
            .find(|book| book.id == tom)
            .unwrap()
            .spine_ratio,
        Some(95.0 / 480.0)
    );
    // A Guest chooses no spine and reads no spine source.
    let pasted = ryn_api::BookEdit {
        spine: Some(Some(ryn_api::SpineSource::Pasted(png(20, 200)))),
        ..ryn_api::BookEdit::default()
    };
    assert_eq!(
        b.client
            .edit_details(&library, tom, &pasted)
            .unwrap_err()
            .kind,
        ErrorKind::Forbidden
    );
    let removed = ryn_api::BookEdit {
        spine: Some(None),
        ..ryn_api::BookEdit::default()
    };
    assert_eq!(
        b.client
            .edit_details(&library, tom, &removed)
            .unwrap_err()
            .kind,
        ErrorKind::Forbidden
    );
    assert_eq!(
        b.client
            .spine_image(&library, tom, &ryn_api::SpineSource::BookFile)
            .unwrap_err()
            .kind,
        ErrorKind::Forbidden
    );
    assert_eq!(
        a.client.book(&library, tom).unwrap().spine.unwrap().origin,
        ryn_api::SpineOrigin::BookFile
    );
}

/// An Admin Mac chooses a spine image file of its own disk: the file goes over the wire,
/// for the preview and for the edit, and the spine of the book shows on this Mac.
#[test]
fn an_admin_mac_chooses_a_spine_file_over_the_wire() {
    let a = Mac::new("Mac A");
    let b = Mac::new("Mac B");
    let (library, _) = a.library_with_books();
    let Some(tom) = tom_sawyer() else {
        return;
    };
    let tom = a.client.add_books(&library, &[tom]).unwrap().added[0];
    b.pair_with(&a, Level::Admin);
    let file = b.paths.home.join("my spine.png");
    std::fs::create_dir_all(&b.paths.home).unwrap();
    let bytes = png(30, 300);
    std::fs::write(&file, &bytes).unwrap();
    let source = ryn_api::SpineSource::File(file.clone());
    let preview = b.client.spine_image(&library, tom, &source).unwrap();
    assert_eq!(
        (preview.bytes.as_slice(), preview.width, preview.height),
        (bytes.as_slice(), 30, 300)
    );
    let file_spine = b
        .client
        .spine_image(&library, tom, &ryn_api::SpineSource::BookFile)
        .unwrap();
    assert_eq!((file_spine.width, file_spine.height), (95, 480));
    let edit = ryn_api::BookEdit {
        spine: Some(Some(source)),
        ..ryn_api::BookEdit::default()
    };
    let report = b.client.edit_details(&library, tom, &edit).unwrap();
    assert_eq!(report.changed_fields, ["spine"]);
    let on_a = a.client.book(&library, tom).unwrap().spine.unwrap();
    assert_eq!(
        (on_a.origin, on_a.width, on_a.height),
        (ryn_api::SpineOrigin::Chosen, 30, 300)
    );
    // Mac B shows the spine from its own copy of the file.
    let detail = b.client.book(&library, tom).unwrap();
    let on_b = detail.spine.unwrap();
    assert!(on_b.thumb_path.starts_with(&b.paths.cache_root), "{on_b:?}");
    assert_eq!(std::fs::read(&on_b.thumb_path).unwrap(), bytes);
    assert!(detail.file_spine);
    // "Remove spine" over the wire.
    let removed = ryn_api::BookEdit {
        spine: Some(None),
        ..ryn_api::BookEdit::default()
    };
    b.client.edit_details(&library, tom, &removed).unwrap();
    assert_eq!(a.client.book(&library, tom).unwrap().spine, None);
}

#[test]
fn a_mac_pairs_with_approval_on_the_other_mac() {
    let a = Mac::new("Mac A");
    let b = Mac::new("Mac B");
    a.library_with_books();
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
    // "My library" and the import of Mac A.
    assert_eq!(b.client.libraries().unwrap().len(), 2);
}

#[test]
fn a_request_still_waits_after_the_app_opens_again() {
    let a = Mac::new("Mac A");
    let mut b = Mac::new("Mac B");
    a.library_with_books();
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
    // "My library" and the import of Mac A.
    assert_eq!(b.client.libraries().unwrap().len(), 2);
}

/// The network goes away for one check while a request waits: the request goes on, and the
/// Allow that comes later lets this Mac in.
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

/// The owner allows the request while this Mac does not check it: a new Connect uses the
/// key of the request. A Mac that was paired and removed still has its old key.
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

/// Both users compare the pairing number: it shows again after Cancel and a new Connect.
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

/// The user goes back to the libraries of this Mac while a call to the other Mac still
/// waits for its answer: the network error of the call says nothing about this Mac.
#[test]
fn a_call_that_fails_after_the_user_left_the_other_mac_changes_no_state() {
    let a = Mac::new("Mac A");
    let mut b = Mac::new("Mac B");
    let relay = Relay::before(&a);
    let code = a.client.new_pairing_code(Level::Reading).unwrap();
    b.client.connect_to(&relay.address).unwrap();
    b.client.pair_with_code(&code.code).unwrap();
    let calls: [fn(&Client); 2] = [
        |client| drop(client.libraries()),
        |client| drop(client.check_connection()),
    ];
    for call in calls {
        relay.open();
        let connection = b.client.connect_to(&relay.address).unwrap();
        assert_eq!(connection.state, LinkState::Connected, "{connection:?}");
        // The app opens again: its first call makes a new connection.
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

/// Cancel ends the wait for Allow, also while a check of the request runs: an Allow that
/// this check finds does not bring the libraries of the other Mac. The check makes two
/// connections: one reads the answer of the owner, and the next one signs in.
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
fn a_mac_whose_readwyn_server_is_off_accepts_no_other_mac() {
    let a = Mac::new("Mac A");
    let b = Mac::new("Mac B");
    a.library_with_books();
    let address = a.address();
    // A Mac that is connected when Readwyn server turns off loses its connection.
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
    // Nothing answers: Mac B did not connect, and shows its own libraries.
    let connection = b.client.connect_to(&address).unwrap();
    assert_eq!(connection.state, LinkState::NoAnswer, "{connection:?}");
    assert!(!connection.shows_another_mac());
    assert!(connection.message.unwrap().starts_with("Can’t reach"));
    assert_eq!(b.client.libraries().unwrap().len(), 1);
    assert_eq!(
        a.client.new_pairing_code(Level::Reading).unwrap_err().kind,
        ErrorKind::Invalid
    );
    // The app of Mac A still works: "My library" and the import.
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
    assert_eq!(
        b.client.check_connection().unwrap().state,
        LinkState::Denied
    );
}

#[test]
fn a_server_with_another_key_is_refused_before_this_mac_sends_anything() {
    let a = Mac::new("Mac A");
    let mut b = Mac::new("Mac B");
    b.pair_with(&a, Level::Reading);
    // The pinned key of Mac A is no longer the key of the server at its address: as
    // after a new key of Mac A, or another machine at that address.
    let name = format!("server-key:{}", a.server.core().device_id());
    let mut item: serde_json::Value =
        serde_json::from_str(&b.secrets.get(&name).unwrap().unwrap()).unwrap();
    item["server"]["key"] =
        serde_json::to_value(ryn_protocol::keys::HybridKey::generate().public()).unwrap();
    b.secrets.set(&name, &item.to_string()).unwrap();
    b.reopen_app();
    let connection = b.client.check_connection().unwrap();
    assert_eq!(connection.state, LinkState::Denied, "{connection:?}");
    assert_eq!(
        connection.message,
        Some(format!(
            "This is not the Mac A that {} paired with.",
            ryn_api::system::words("this Mac")
        ))
    );
    // Settings says that nothing went to it (`PairWrongServer.dc.html`).
    assert!(connection.sent_nothing);
    assert_eq!(
        connection.message_note(),
        Some("Readwyn closed the connection and sent nothing to it.")
    );
    assert!(!connection.shows_another_mac());
}

/// Gives the pin of `server` on `mac` another key, as after a new key of that server
/// (a reinstall), and opens the app of `mac` again. Returns the pinned key before.
fn pin_another_key(mac: &mut Mac, server: &Mac) -> serde_json::Value {
    let name = format!("server-key:{}", server.server.id());
    let mut item: serde_json::Value =
        serde_json::from_str(&mac.secrets.get(&name).unwrap().unwrap()).unwrap();
    let before = item["server"]["key"].clone();
    item["server"]["key"] =
        serde_json::to_value(ryn_protocol::keys::HybridKey::generate().public()).unwrap();
    mac.secrets.set(&name, &item.to_string()).unwrap();
    mac.reopen_app();
    before
}

#[test]
fn forget_deletes_the_pin_of_a_server_with_another_key_and_a_new_pairing_pins_its_key() {
    let a = Mac::new("Mac A");
    let mut b = Mac::new("Mac B");
    let c = Mac::new("Mac C");
    // Mac B also paired with Mac C: forget leaves that pin alone.
    b.pair_with(&c, Level::Reading);
    b.pair_with(&a, Level::Reading);
    let name_a = format!("server-key:{}", a.server.id());
    let name_c = format!("server-key:{}", c.server.id());
    let key_of_a = pin_another_key(&mut b, &a);
    let connection = b.client.check_connection().unwrap();
    assert_eq!(connection.state, LinkState::Denied, "{connection:?}");
    assert!(connection.sent_nothing);
    // Settings offers "Forget Mac A…" for the pin that refused the device.
    assert_eq!(connection.refused_pin.as_deref(), Some(a.server.id()));

    let connection = b.client.forget_server(a.server.id()).unwrap();
    assert!(b.secrets.get(&name_a).unwrap().is_none());
    assert!(b.secrets.get(&name_c).unwrap().is_some());
    // This Mac has no key for Mac A: the code entry, as for a Mac that lost its key.
    assert_eq!(connection.state, LinkState::NeedsPairing, "{connection:?}");
    assert_eq!(connection.name, "Mac A");
    assert_eq!(connection.message, None);
    assert!(!connection.sent_nothing);
    assert_eq!(connection.refused_pin, None);
    assert!(!connection.shows_another_mac());
    assert_eq!(b.client.connection().unwrap(), connection);

    // A new pairing pins the key that Mac A shows now.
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
    // A good connection: a click cannot forget a good pin.
    let error = b.client.forget_server(a.server.id()).unwrap_err();
    assert_eq!(error.kind, ErrorKind::Invalid, "{error:?}");
    assert!(b.secrets.get(&name_a).unwrap().is_some());

    pin_another_key(&mut b, &a);
    let connection = b.client.check_connection().unwrap();
    assert_eq!(connection.state, LinkState::Denied, "{connection:?}");
    // Another server than the server of the refused connection.
    let error = b.client.forget_server(c.server.id()).unwrap_err();
    assert_eq!(error.kind, ErrorKind::Invalid, "{error:?}");
    assert!(b.secrets.get(&name_c).unwrap().is_some());
    assert!(b.secrets.get(&name_a).unwrap().is_some());
    assert_eq!(b.client.connection().unwrap(), connection);

    // A refusal of the other Mac is not a refusal of the pin.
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
fn a_denied_mac_has_no_note_under_the_message() {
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
fn a_removed_mac_cannot_connect_until_it_pairs_again() {
    let a = Mac::new("Mac A");
    let b = Mac::new("Mac B");
    a.library_with_books();
    b.pair_with(&a, Level::Reading);
    let id = a.client.connected_macs().unwrap().macs[0].id.clone();
    a.client.remove_mac(&id).unwrap();
    let error = b.client.libraries().unwrap_err();
    assert_eq!(error.kind, ErrorKind::NotConnected, "{error:?}");
    let connection = b.client.connection().unwrap();
    assert_eq!(connection.state, LinkState::Removed);
    // Mac B shows its own libraries again, at the Admin level, and no window waits.
    assert!(!connection.shows_another_mac());
    assert_eq!(connection.effective_level(), Level::Admin);
    assert_eq!(b.client.libraries().unwrap().len(), 1);
    let connection = b.client.connect_to(&a.address()).unwrap();
    assert_eq!(connection.state, LinkState::Removed);
    b.pair_with(&a, Level::Guest);
}

#[test]
fn a_mac_that_needs_pairing_shows_its_own_libraries_and_no_error() {
    let a = Mac::new("Mac A");
    let b = Mac::new("Mac B");
    a.library_with_books();
    let connection = b.client.connect_to(&a.address()).unwrap();
    assert_eq!(connection.state, LinkState::NeedsPairing);
    assert_eq!(connection.name, "Mac A");
    // The state says that Mac A needs this Mac first: that is not an error.
    assert_eq!(connection.message, None);
    // Until the pairing succeeds, Mac B shows its own libraries, not Mac A as a Guest.
    assert!(!connection.shows_another_mac());
    assert_eq!(connection.effective_level(), Level::Admin);
    assert_eq!(b.client.libraries().unwrap().len(), 1);
}

#[test]
fn an_app_without_the_key_of_the_other_mac_must_pair_again() {
    let a = Mac::new("Mac A");
    let mut b = Mac::new("Mac B");
    a.library_with_books();
    b.pair_with(&a, Level::Admin);
    // A reinstall or a new signature removed the key from the Keychain.
    b.secrets
        .delete(&format!("server-key:{}", a.server.id()))
        .unwrap();
    b.reopen_app();
    let connection = b.client.connection().unwrap();
    assert_eq!(connection.state, LinkState::NeedsPairing, "{connection:?}");
    assert_eq!(connection.name, "Mac A");
    assert!(matches!(connection.target, Target::AnotherMac { .. }));
    assert!(!connection.shows_another_mac());
    // No level that this Mac does not have: it shows its own libraries.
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
    a.library_with_books();
    b.pair_with(&a, Level::Reading);
    let id = a.client.connected_macs().unwrap().macs[0].id.clone();
    a.client.remove_mac(&id).unwrap();
    b.reopen_app();
    // The first call finds out; the next one shows the libraries of this Mac.
    let _ = b.client.libraries();
    let connection = b.client.connection().unwrap();
    assert_eq!(connection.state, LinkState::Removed, "{connection:?}");
    assert!(!connection.shows_another_mac());
    assert_eq!(b.client.libraries().unwrap().len(), 1);
    b.pair_with(&a, Level::Reading);
}

#[test]
fn switching_back_shows_this_macs_libraries_unchanged() {
    let a = Mac::new("Mac A");
    let b = Mac::new("Mac B");
    a.library_with_books();
    let own = b.client.create_library("B’s books").unwrap();
    b.pair_with(&a, Level::Reading);
    assert!(b.client.libraries().unwrap().iter().all(|l| l.id != own.id));
    let connection = b.client.use_this_mac().unwrap();
    assert_eq!(connection.target, Target::ThisMac);
    // Mac B has its first library, "My library", and its own.
    let libraries = b.client.libraries().unwrap();
    assert_eq!(libraries.len(), 2);
    assert!(libraries.iter().any(|l| l.id == own.id));
}

#[test]
fn a_book_available_offline_reads_while_the_other_mac_is_away() {
    let a = Mac::new("Mac A");
    let b = Mac::new("Mac B");
    let (library, book) = a.library_with_books();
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

    // The other Mac is away: the library shows the last list, and the kept book opens.
    let rows = b
        .client
        .list_books(&library, &BookQuery::default())
        .unwrap();
    assert!(!rows.is_empty());
    assert_eq!(b.client.connection().unwrap().state, LinkState::Unreachable);
    let reader = b.client.open_reader(&library, book).unwrap();
    b.client.reader_chapter(&library, book, 0).unwrap();
    let position = ReadingPosition {
        chapter: reader.chapters.last().unwrap().clone(),
        offset: 1,
    };
    b.client
        .set_reading_position(&library, book, &position)
        .unwrap();
    b.client.close_reader(&library, book).unwrap();

    // Mac A runs again on the same port: the change goes there.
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
        StepClock::at(1_900_000_000_000, 1000),
        lock,
        "Mac A".into(),
    )
    .unwrap();
    again.start().unwrap();
    assert_eq!(
        b.client.check_connection().unwrap().state,
        LinkState::Connected
    );
    let progress = again.core().book(&library, book).unwrap().row.percent_read;
    assert!(progress.is_some_and(|p| p > 0.0), "{progress:?}");
}

#[test]
fn a_note_and_a_bookmark_made_online_show_in_the_kept_copy() {
    let a = Mac::new("Mac A");
    let b = Mac::new("Mac B");
    let (library, book) = a.library_with_books();
    b.pair_with(&a, Level::Reading);
    b.client
        .set_available_offline(&library, book, true)
        .unwrap();

    // While Mac A can be reached, Mac B makes a highlight, rewrites its note, and marks
    // a page: each change goes to Mac A at once.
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
            &HighlightChange::note(Some("Second thoughts.".into())),
        )
        .unwrap();
    // The chapter path of the place, from Mac A: an online open on Mac B would keep the
    // details of the book again.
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
            &ReadingPosition {
                chapter: chapters[chapter as usize].clone(),
                offset: 0,
            },
        )
        .unwrap();
    assert!(b.client.pending_changes().unwrap().is_empty());

    // Mac A is away: the kept copy opens with the note and the bookmark of Mac B.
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

/// Waits until the job is no longer running, as the other Mac sees it.
fn finished(client: &dyn ryn_api::Backend, id: JobId) -> Job {
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(60);
    loop {
        let job = client
            .jobs()
            .unwrap()
            .into_iter()
            .find(|j| j.id == id)
            .expect("the job is listed");
        if job.state != JobState::Running {
            return job;
        }
        assert!(std::time::Instant::now() < deadline, "{job:?}");
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
}

#[test]
fn a_new_server_has_one_empty_library_named_my_library() {
    let a = Mac::new("Mac A");
    let libraries = a.client.libraries().unwrap();
    assert_eq!(libraries.len(), 1);
    assert_eq!(libraries[0].name, "My library");
    assert_eq!(a.client.library_stats(&libraries[0].id).unwrap().books, 0);
}

#[test]
fn an_admin_mac_counts_renames_compacts_and_imports_on_the_other_mac() {
    let a = Mac::new("Mac A");
    let b = Mac::new("Mac B");
    let (library, book) = a.library_with_books();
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
    let books = a
        .client
        .list_books(&library, &BookQuery::default())
        .unwrap()
        .len();
    assert_eq!(
        b.client.library_stats(&library).unwrap().books as usize,
        books
    );
    let renamed = b.client.rename_library(&library, "Shared").unwrap();
    assert_eq!(renamed.name, "Shared");
    assert!(
        a.client
            .libraries()
            .unwrap()
            .iter()
            .any(|l| l.id == library && l.name == "Shared")
    );
    b.client.remove_book(&library, book).unwrap();
    let job = b.client.start_compact(&library).unwrap();
    assert_eq!(finished(&b.client, job.id).state, JobState::Done);
    assert_eq!(a.client.library_stats(&library).unwrap().removed_books, 0);

    // The calibre library is on Mac B: the scan reads it there, and the import sends it.
    let root = b.paths.home.join("Calibre Library");
    ryn_fixtures::calibre::write_standard_library(&root);
    let scan = b.client.scan_calibre(None).unwrap();
    assert_eq!(scan.books, 8);
    let job = b
        .client
        .start_import(None, &ImportInto::NewLibrary("From Mac B".into()), &[])
        .unwrap();
    let done = finished(&b.client, job.id);
    assert_eq!(done.state, JobState::Done, "{done:?}");
    assert_eq!(
        a.client
            .list_books(&job.library, &BookQuery::default())
            .unwrap()
            .len(),
        8
    );
    assert!(
        a.client
            .libraries()
            .unwrap()
            .iter()
            .any(|l| l.name == "From Mac B")
    );
}

#[test]
fn a_guest_mac_sees_the_figures_but_changes_no_library() {
    let a = Mac::new("Mac A");
    let b = Mac::new("Mac B");
    let (library, _) = a.library_with_books();
    b.pair_with(&a, Level::Guest);
    assert!(b.client.library_stats(&library).unwrap().books > 0);
    b.client.facets_for(&library, &Filter::default()).unwrap();
    b.client.notebook_counts(&library).unwrap();
    b.client.jobs().unwrap();
    let forbidden = |result: ryn_api::ApiResult<()>| {
        assert_eq!(result.unwrap_err().kind, ErrorKind::Forbidden);
    };
    forbidden(b.client.rename_library(&library, "Mine").map(|_| ()));
    forbidden(b.client.start_compact(&library).map(|_| ()));
    forbidden(
        b.client
            .start_import(
                Some(a.paths.home.join("Calibre Library")),
                &ImportInto::NewLibrary("X".into()),
                &[],
            )
            .map(|_| ()),
    );
    forbidden(b.client.stop_job(JobId(1)));
}

/// A Kobo on Mac B, which shows the libraries of Mac A: the counts, the collections,
/// the recent syncs, the known devices, the book file on the device, and its removal go
/// through the server of Mac A; the device stays on Mac B.
#[test]
fn a_kobo_on_a_reading_mac_syncs_through_the_other_mac() {
    use ryn_api::{SyncChoices, SyncDirection, SyncItem};
    let a = Mac::new("Mac A");
    let b = Mac::new("Mac B");
    let (library, _) = a.library_with_books();
    let dune = BookId(1);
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
    // The device is known in the library of Mac A, and connected to Mac B.
    let known = b.client.known_devices().unwrap();
    assert_eq!(known.len(), 1);
    assert_eq!(known[0].connected.as_deref(), Some(mount.as_path()));
    b.client
        .rename_device(&known[0].key, Some("Travel Kobo"))
        .unwrap();
    assert_eq!(a.client.known_devices().unwrap()[0].name, "Travel Kobo");
    // A Reading Mac cannot forget a device.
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
fn a_kindle_on_a_reading_mac_syncs_through_the_other_mac() {
    use ryn_api::{SyncChoices, SyncDirection, SyncField, SyncItem};
    use ryn_fixtures::kindle::{KindleBook, MbpEntry, kindle_mbp, write_kindle};
    let a = Mac::new("Mac A");
    let b = Mac::new("Mac B");
    let (library, _) = a.library_with_books();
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
    // A KFX book, which Readwyn cannot read, with a highlight in `My Clippings.txt`.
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

    // Device → Readwyn on the copy: the highlights and the progress reach Mac A.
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
    let emma = a
        .client
        .list_books(&library, &Default::default())
        .unwrap()
        .into_iter()
        .find(|b| b.title == "Emma")
        .unwrap()
        .id;
    let clipped = a.client.book(&library, emma).unwrap().annotations;
    assert_eq!(clipped.len(), 1, "{clipped:?}");
    assert_eq!(clipped[0].text, "the text of Emma.");
    assert!(clipped[0].anchor.is_some());
    // The identity file came back to the Kindle.
    assert!(mount.join(".readwyn/device-id").is_file());
    let known = b.client.known_devices().unwrap();
    assert_eq!(known.len(), 1);
    assert!(known[0].key.starts_with("kindle:"));
    assert_eq!(known[0].connected.as_deref(), Some(mount.as_path()));
    // The book that only the Kindle has is listed with its title.
    let contents = b.client.device_books(&library).unwrap();
    assert_eq!(contents.not_in_library.len(), 1);
    assert_eq!(contents.not_in_library[0].title, "Not Here");

    // Readwyn → Device: progress goes to the `.mbp` file on the Kindle of Mac B, and the
    // shelf of Dune to a new `system/collections.json`.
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
    // The book files on the Kindle are whole: only the `.mbp` file changed.
    let mobi = std::fs::read(mount.join("documents/Dune - Frank Herbert.mobi")).unwrap();
    assert!(ryn_convert::mobi_text(&mobi).is_ok());

    b.client.remove_from_device(&library, dune, &mount).unwrap();
    assert!(!mount.join("documents/Dune - Frank Herbert.mobi").exists());
    assert!(!mbp.exists());
    assert!(!b.client.detect_devices().unwrap()[0].writing);
}

/// The owner's Kindle image (`~/kindle/kindle.img`) on a Reading Mac that shows the
/// libraries of another Mac. Ignored: run it in the test VM on a clone of the image
/// (`tools/readwyn-vm kindle ~/kindle/kindle.img`) with `RYN_IMAGE_MOUNT_ROOT=/Volumes`.
/// It writes to the clone.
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

    // Device → Readwyn on the copy: progress of the four books and the guide's note.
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
    // The identity file came back to the Kindle; the note is in the library of Mac A.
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

    // Readwyn → Device: progress of one book to its `.mbp` file on the Kindle of Mac B.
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
    // Mac B kept a backup of the `.mbp` file before the write-back.
    let backups = b.paths.app_support.join("kobo-backups");
    let backup = std::fs::read_dir(&backups)
        .unwrap()
        .flatten()
        .find(|e| e.file_name().to_string_lossy().ends_with("-kindle"))
        .expect("a backup of the Kindle files on Mac B");
    println!("backup on Mac B: {}", backup.path().display());
    // Every book file on the Kindle is whole.
    for entry in [
        "documents/cujaataa/nkrm - cujaataa.mobi",
        "documents/Kindle_Users_Guide.azw",
    ] {
        let bytes = std::fs::read(mount.join(entry)).unwrap();
        assert!(ryn_convert::mobi_text(&bytes).is_ok(), "{entry}");
    }
    // The device paths of the books on the Kindle are recorded in Mac A's library.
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
    let (library, book) = a.library_with_books();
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

    // The request still waits at the next check.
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
    // Asking again clears the answer.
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
    // The connection of Mac B stays open: the level comes with the check.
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
    let (library, book) = a.library_with_books();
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
        let position = ReadingPosition {
            chapter: reader.chapters[0].clone(),
            offset,
        };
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
    // A highlight made and deleted while the other Mac is away never goes there.
    let gone = b
        .client
        .create_highlight(&library, book, &highlight(20))
        .unwrap();
    b.client.delete_highlight(&library, book, &gone.id).unwrap();
    let place = ReadingPosition {
        chapter: reader.chapters[0].clone(),
        offset: 7,
    };
    // A bookmark made and removed while the other Mac is away never goes there either.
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

/// Mac A runs again on the port of `address`, after `a.server.release()`.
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
        StepClock::at(1_900_000_000_000, 1000),
        lock,
        "Mac A".into(),
    )
    .unwrap();
    again.start().unwrap();
    again
}

fn kept_dir(b: &Mac, library: &LibraryId, book: BookId) -> PathBuf {
    let offline = b.paths.app_support.join("Offline");
    let server = std::fs::read_dir(&offline)
        .unwrap()
        .flatten()
        .find(|e| e.path().is_dir())
        .expect("a folder of the other Mac")
        .path();
    server
        .join(&library.0)
        .join("books")
        .join(book.0.to_string())
}

#[test]
fn a_status_set_while_the_other_mac_is_away_waits_and_reaches_it() {
    let a = Mac::new("Mac A");
    let b = Mac::new("Mac B");
    let (library, book) = a.library_with_books();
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

    // "Did not finish" while Mac A is away: the book screen shows it at once.
    b.client
        .set_status(&library, book, Some(ReadingStatus::DidNotFinish))
        .unwrap();
    assert_eq!(
        status_of(&b, &library, book),
        Some(ReadingStatus::DidNotFinish)
    );
    assert_eq!(b.client.pending_changes().unwrap().books, 1);

    // Mac A runs again: the status goes there.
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

/// The disk of one library is away when Mac A comes back, so a change of that library stops
/// the queue. A page turn of another library waits behind it: the book opens there, from
/// its copy, or from the server if this Mac has no copy.
#[test]
fn a_book_opens_at_its_page_turn_that_waits_behind_a_change_that_cannot_go() {
    let a = Mac::new("Mac A");
    let b = Mac::new("Mac B");
    let (away, away_book) = a.library_with_books();
    let library = a.client.create_library("Here").unwrap().id;
    let mut spec = ryn_fixtures::books::BookSpec::new("Two Chapters", "Ann Author");
    spec.chapters = vec![vec!["The first.".into()], vec!["The second.".into()]];
    let file = a.paths.home.join("Two Chapters.epub");
    std::fs::write(&file, ryn_fixtures::books::epub(&spec)).unwrap();
    let book = a.client.add_books(&library, &[file]).unwrap().added[0];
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
    let turned = ReadingPosition {
        chapter: reader.chapters.last().unwrap().clone(),
        offset: 1,
    };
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

    let reader = b.client.open_reader(&library, book).unwrap();
    assert_eq!(reader.position.as_ref(), Some(&turned));
    b.client.close_reader(&library, book).unwrap();

    b.client
        .set_available_offline(&library, book, false)
        .unwrap();
    let reader = b.client.open_reader(&library, book).unwrap();
    assert_eq!(reader.position.as_ref(), Some(&turned));
    b.client.close_reader(&library, book).unwrap();

    // A copy that this Mac makes now also opens there.
    b.client
        .set_available_offline(&library, book, true)
        .unwrap();
    let reader = b.client.open_reader(&library, book).unwrap();
    assert_eq!(reader.position.as_ref(), Some(&turned));
}

/// As for a book: a comic opens at its page turn that waits, not at the older page of the
/// server.
#[test]
fn a_comic_opens_at_its_page_turn_that_waits_behind_a_change_that_cannot_go() {
    let a = Mac::new("Mac A");
    let b = Mac::new("Mac B");
    let (away, away_book) = a.library_with_books();
    let library = a.client.create_library("Comics").unwrap().id;
    let file = a.paths.home.join("Panels.cbz");
    std::fs::write(&file, ryn_fixtures::books::cbz("Panels", "Ann Author", 4)).unwrap();
    let book = a.client.add_books(&library, &[file]).unwrap().added[0];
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
}

/// Mac A stores the bookmark of a page, and its answer is lost: the bookmark that waits on
/// Mac B is the same one.
#[test]
fn a_page_of_a_comic_has_one_bookmark_after_the_answer_of_the_other_mac_was_lost() {
    let a = Mac::new("Mac A");
    let b = Mac::new("Mac B");
    let library = a.client.create_library("Comics").unwrap().id;
    let file = a.paths.home.join("Panels.cbz");
    std::fs::write(&file, ryn_fixtures::books::cbz("Panels", "Ann Author", 4)).unwrap();
    let book = a.client.add_books(&library, &[file]).unwrap().added[0];
    let relay = Relay::before(&a);
    let code = a.client.new_pairing_code(Level::Reading).unwrap();
    b.client.connect_to(&relay.address).unwrap();
    b.client.pair_with_code(&code.code).unwrap();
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

/// The books of the list of `query`, and for the row of a series its books.
fn listed(mac: &Mac, library: &LibraryId, query: &BookQuery) -> Vec<Vec<BookId>> {
    let rows = mac.client.list_books(library, query).unwrap();
    rows.iter().map(|row| row.book_ids()).collect()
}

#[test]
fn the_last_list_of_the_window_shows_in_each_sort_while_the_other_mac_is_away() {
    let a = Mac::new("Mac A");
    let b = Mac::new("Mac B");
    let (library, _) = a.library_with_books();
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
    // The window of Mac B shows only its first sort, with the series in groups.
    listed(&b, &library, &query(SortKey::Recent, true, true));

    a.server.release();

    for (online, query) in lists {
        assert_eq!(listed(&b, &library, &query), online, "{query:?}");
    }
}

/// The Notebook of Mac B shows the books with a highlight or a note, the last read first, and
/// a chosen facet narrows the list, as they do while Mac A is there.
#[test]
fn the_notebook_and_the_filters_choose_their_books_while_the_other_mac_is_away() {
    let a = Mac::new("Mac A");
    let b = Mac::new("Mac B");
    let (library, _) = a.library_with_books();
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
    // A highlight made while Mac A is away brings its book into the Notebook.
    b.client.open_reader(&library, kept).unwrap();
    let made = highlight(&b, kept);
    let notebook = b.client.list_books(&library, &BookQuery::highlighted());
    let row = notebook.unwrap().into_iter().find(|row| row.id == kept);
    assert_eq!(row.map(|row| (row.highlights, row.notes)), Some((1, 0)));
    b.client.delete_highlight(&library, kept, &made.id).unwrap();
    assert_eq!(listed(&b, &library, &queries[0]), online[0]);
}

/// The folder of `library` on the disk of `mac`.
fn data_folder(mac: &Mac, library: &LibraryId) -> PathBuf {
    let libraries = mac.server.core().libraries().unwrap();
    let found = libraries.into_iter().find(|l| l.id == *library);
    found.unwrap().data_folder
}

/// "Continue" of a stopped audiobook while the other Mac is away: without the language and
/// the voice of the book, the app knows no voice for it. The audio so far stays.
#[test]
fn a_stopped_audiobook_keeps_its_audio_while_the_other_mac_is_away() {
    let a = Mac::new("Mac A");
    let b = Mac::new("Mac B");
    let library = a.client.create_library("German").unwrap().id;
    let mut spec = ryn_fixtures::books::BookSpec::new("Das Buch", "Ann Author");
    spec.language = "de".into();
    spec.chapters = vec![vec!["Der erste Absatz des Buches.".into()]];
    let file = a.paths.home.join("Das Buch.epub");
    std::fs::write(&file, ryn_fixtures::books::epub(&spec)).unwrap();
    let book = a.client.add_books(&library, &[file]).unwrap().added[0];
    b.pair_with(&a, Level::Reading);
    // A German and an English voice are on Mac B.
    for pack in ["natural-de", "natural"] {
        let folder = b.paths.voices_folder().join(pack);
        std::fs::create_dir_all(&folder).unwrap();
        let stamp = ryn_tts::catalog::pack(pack).unwrap().stamp();
        std::fs::write(folder.join("ready"), stamp).unwrap();
    }
    let state = || b.client.audiobook(&library, book).unwrap();
    let AudiobookState::None {
        voice: Some(voice), ..
    } = state()
    else {
        panic!("no voice for the book: {:?}", state());
    };
    // The run in the voice of the book stopped at 60 %.
    let audio = b
        .paths
        .audiobooks_folder()
        .join(&library.0)
        .join(book.0.to_string());
    std::fs::create_dir_all(&audio).unwrap();
    let kept = serde_json::json!({ "voice": voice.id, "percent": 60 }).to_string();
    std::fs::write(audio.join(ryn_tts::audiobook::PROGRESS), kept).unwrap();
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

/// The audiobooks of a library of another Mac are on the Mac that made them: they go with
/// the books and the library that this Mac deletes there.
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
    // Mac A removes a book; "Free space" of Mac B takes its audiobook.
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
    let (library, book) = a.library_with_books();
    b.pair_with(&a, Level::Reading);
    let address = a.address();
    a.server.release();

    // While Mac A is away: "Did not finish", and 30 %.
    b.client
        .set_status(&library, book, Some(ReadingStatus::DidNotFinish))
        .unwrap();
    b.client.record_progress(&library, book, 30.0).unwrap();

    // Mac A is back; before the next check, the user sets "Read" and 60 %.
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

/// Each call that writes reading data (a sync with a reading service, a device sync)
/// first sends the changes that wait, whatever its own result.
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
    for (name, call) in calls {
        let a = Mac::new("Mac A");
        let b = Mac::new("Mac B");
        let (library, book) = a.library_with_books();
        b.pair_with(&a, Level::Reading);
        let address = a.address();
        a.server.release();
        b.client
            .set_status(&library, book, Some(ReadingStatus::DidNotFinish))
            .unwrap();
        let again = restart(&a, &address);

        call(&b.client, &library, &b.paths.home.join("no device"));
        assert_eq!(
            again.core().book(&library, book).unwrap().row.status,
            Some(ReadingStatus::DidNotFinish),
            "{name} went before the changes that wait"
        );
        assert_eq!(
            b.client.pending_changes().unwrap(),
            PendingChanges::default(),
            "{name}"
        );
    }
}

fn queued_kinds(b: &Mac) -> Vec<String> {
    let offline = b.paths.app_support.join("Offline");
    let server = std::fs::read_dir(&offline)
        .unwrap()
        .flatten()
        .find(|e| e.path().is_dir())
        .unwrap()
        .path();
    std::fs::read_to_string(server.join("queue.jsonl"))
        .unwrap_or_default()
        .lines()
        .map(|line| {
            let value: serde_json::Value = serde_json::from_str(line).unwrap();
            value["kind"].as_str().unwrap().to_owned()
        })
        .collect()
}

/// A book that was open while Mac A went away reads on without Mac A. Its reading
/// session on Mac A ends before the first page that waits, and the close of the book
/// waits too: on the flush, Mac A writes the time up to the drop only, and the pages
/// that waited add no time (`docs/information/reader.md`, "Reading time").
#[test]
fn a_reading_that_goes_on_offline_ends_its_session_on_the_other_mac_first() {
    for from_copy in [false, true] {
        let a = Mac::new("Mac A");
        let b = Mac::new("Mac B");
        let (library, book) = a.library_with_books();
        b.pair_with(&a, Level::Reading);
        b.client
            .set_available_offline(&library, book, true)
            .unwrap();
        let reader = b.client.open_reader(&library, book).unwrap();
        b.client.reader_chapter(&library, book, 0).unwrap();
        let at = |offset| ReadingPosition {
            chapter: reader.chapters[0].clone(),
            offset,
        };
        b.client
            .set_reading_position(&library, book, &at(1))
            .unwrap();
        a.server.release();

        if from_copy {
            // The next chapter comes from the copy on this Mac.
            b.client.reader_chapter(&library, book, 0).unwrap();
        }
        // A comic reads on the same way: its pages wait as positions.
        b.client
            .set_reading_position(&library, book, &at(2))
            .unwrap();
        b.client
            .set_reading_position(&library, book, &at(3))
            .unwrap();
        b.client.close_reader(&library, book).unwrap();
        assert_eq!(
            queued_kinds(&b),
            ["close", "position", "position", "close"],
            "from the copy: {from_copy}"
        );
        assert_eq!(b.client.pending_changes().unwrap().books, 1);
    }
}

#[test]
fn forty_calls_at_once_to_the_other_mac_all_get_an_answer() {
    let a = Mac::new("Mac A");
    let b = Mac::new("Mac B");
    let (library, book) = a.library_with_books();
    b.pair_with(&a, Level::Reading);
    let results: Vec<_> = std::thread::scope(|s| {
        let calls: Vec<_> = (0..40)
            .map(|_| s.spawn(|| b.client.book(&library, book).map(|d| d.row.id)))
            .collect();
        calls.into_iter().map(|c| c.join().unwrap()).collect()
    });
    for result in results {
        assert_eq!(result.unwrap(), book);
    }
}

#[test]
fn the_status_of_many_books_set_while_the_other_mac_is_away_waits_and_reaches_it() {
    let a = Mac::new("Mac A");
    let b = Mac::new("Mac B");
    let (library, _) = a.library_with_books();
    b.pair_with(&a, Level::Reading);
    let books: Vec<BookId> = b
        .client
        .list_books(&library, &BookQuery::default())
        .unwrap()
        .iter()
        .filter(|r| r.status != Some(ReadingStatus::NextUp))
        .map(|r| r.id)
        .take(2)
        .collect();
    assert_eq!(books.len(), 2);
    let address = a.address();
    a.server.release();

    // "Next up" for two books while Mac A is away: the last list shows it at once.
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

    // Mac A runs again: the statuses go there.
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
    let (library, book) = a.library_with_books();
    b.pair_with(&a, Level::Reading);
    b.client
        .set_available_offline(&library, book, true)
        .unwrap();
    // The copy is from before Mac A converted the book again: another EPUB, with the
    // hashes of its time.
    let kept = kept_dir(&b, &library, book);
    std::fs::write(kept.join("book.epub"), b"an older EPUB").unwrap();
    let mut detail: serde_json::Value =
        serde_json::from_slice(&std::fs::read(kept.join("detail.json")).unwrap()).unwrap();
    for file in detail["files"].as_array_mut().unwrap() {
        file["content_hash"] = "0".repeat(64).into();
    }
    std::fs::write(
        kept.join("detail.json"),
        serde_json::to_vec(&detail).unwrap(),
    )
    .unwrap();

    // An open while Mac A can be reached replaces the copy.
    b.client.open_reader(&library, book).unwrap();
    let server = std::fs::read(a.client.book_file(&library, book).unwrap()).unwrap();
    let start = std::time::Instant::now();
    while std::fs::read(kept.join("book.epub")).unwrap() != server {
        assert!(
            start.elapsed() < std::time::Duration::from_secs(10),
            "the kept EPUB is still the old one"
        );
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    b.client.close_reader(&library, book).unwrap();
    assert_eq!(b.client.offline_books(&library).unwrap(), [book]);
}

fn image_in(chapter: &ryn_api::RenderChapter, name: &str) -> PathBuf {
    fn find(value: &serde_json::Value, name: &str) -> Option<String> {
        match value {
            serde_json::Value::String(s) if s.ends_with(name) => Some(s.clone()),
            serde_json::Value::Array(items) => items.iter().find_map(|v| find(v, name)),
            serde_json::Value::Object(map) => map.values().find_map(|v| find(v, name)),
            _ => None,
        }
    }
    PathBuf::from(find(&serde_json::to_value(chapter).unwrap(), name).expect("the image"))
}

#[test]
fn a_new_epub_of_a_kept_book_shows_its_own_images() {
    let a = Mac::new("Mac A");
    let b = Mac::new("Mac B");
    let (library, _) = a.library_with_books();
    let file = a.paths.home.join("Showcase.epub");
    std::fs::write(
        &file,
        ryn_fixtures::books::epub(&ryn_fixtures::books::showcase("Showcase", "Ann Author")),
    )
    .unwrap();
    let book = a.client.add_books(&library, &[file]).unwrap().added[0];
    b.pair_with(&a, Level::Reading);
    b.client
        .set_available_offline(&library, book, true)
        .unwrap();
    // The copy is from before Mac A changed the image of the book.
    let kept = kept_dir(&b, &library, book);
    let mut old = ryn_fixtures::books::showcase("Showcase", "Ann Author");
    old.images[0].1 = ryn_fixtures::books::cover_jpeg([10, 200, 10], [10, 10, 200]);
    std::fs::write(kept.join("book.epub"), ryn_fixtures::books::epub(&old)).unwrap();
    let mut detail: serde_json::Value =
        serde_json::from_slice(&std::fs::read(kept.join("detail.json")).unwrap()).unwrap();
    for file in detail["files"].as_array_mut().unwrap() {
        file["content_hash"] = "0".repeat(64).into();
    }
    std::fs::write(
        kept.join("detail.json"),
        serde_json::to_vec(&detail).unwrap(),
    )
    .unwrap();
    let address = a.address();
    a.server.release();

    // The old copy is open while Mac A is away.
    b.client.open_reader(&library, book).unwrap();
    b.client.reader_chapter(&library, book, 0).unwrap();
    // Mac A is back, and the copy gets the new EPUB while the old one is still open.
    let _again = restart(&a, &address);
    b.client
        .set_available_offline(&library, book, true)
        .unwrap();
    let chapter = b.client.reader_chapter(&library, book, 0).unwrap();
    assert!(image_in(&chapter, "hall.jpg").is_file());
    b.client.close_reader(&library, book).unwrap();

    // Mac A is away again: the new copy opens with the image of the new EPUB.
    _again.release();
    b.client.open_reader(&library, book).unwrap();
    let chapter = b.client.reader_chapter(&library, book, 0).unwrap();
    let new = ryn_fixtures::books::showcase("Showcase", "Ann Author");
    assert!(
        std::fs::read(image_in(&chapter, "hall.jpg")).unwrap() == new.images[0].1,
        "the new copy shows the image of the old EPUB"
    );
}

#[test]
fn the_books_kept_offline_are_counted_and_removed_together() {
    let a = Mac::new("Mac A");
    let b = Mac::new("Mac B");
    let (library, book) = a.library_with_books();
    assert_eq!(b.client.offline_storage().unwrap(), Default::default());
    b.pair_with(&a, Level::Reading);
    b.client
        .set_available_offline(&library, book, true)
        .unwrap();
    // The copy of the open book for the reader does not count.
    let other = b
        .client
        .list_books(&library, &BookQuery::default())
        .unwrap()
        .into_iter()
        .find(|r| r.readable && r.id != book)
        .map(|r| r.id);
    if let Some(other) = other {
        b.client.open_reader(&library, other).unwrap();
    }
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
    a.library_with_books();
    let names = |mac: &Mac| -> Vec<String> {
        let libraries = mac.client.this_mac_libraries().unwrap();
        libraries.into_iter().map(|l| l.name).collect()
    };
    // A new server has one empty library.
    assert_eq!(names(&b), ["My library"]);
    b.pair_with(&a, Level::Reading);
    assert_eq!(names(&b), ["My library"]);
    let own = b.client.local().create_library("B’s books").unwrap();
    let libraries = b.client.this_mac_libraries().unwrap();
    assert_eq!(libraries.len(), 2);
    assert!(libraries.iter().any(|l| l.id == own.id));
}

/// The import runs in the process of the app of Mac B, and a quit ends it, whatever Mac the
/// app shows.
#[test]
fn an_import_of_this_mac_stays_a_job_of_the_app_while_another_mac_shows() {
    let a = Mac::new("Mac A");
    let b = Mac::new("Mac B");
    let start = |mac: &Mac| {
        let root = mac.paths.home.join("Calibre Library");
        ryn_fixtures::calibre::write_standard_library(&root);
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
fn readwyn_server_cannot_turn_on_while_another_mac_shows() {
    let a = Mac::new("Mac A");
    let b = Mac::new("Mac B");
    b.pair_with(&a, Level::Reading);
    assert_eq!(
        b.client.set_server_enabled(true).unwrap_err().kind,
        ErrorKind::Invalid
    );
}

/// The dictionaries belong to the Mac that shows the window, also while it shows the
/// libraries of another Mac: the calls go to the core of this Mac, not to the server.
#[test]
fn the_dictionaries_belong_to_the_mac_that_shows_the_window() {
    let a = Mac::new("Mac A");
    let b = Mac::new("Mac B");
    b.pair_with(&a, Level::Guest);
    // The core of Mac B answers: the server would answer "This Mac answers this".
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

/// Reading stats are reading data: a Reading Mac gets the
/// figures and a year in review of the other Mac's library, with the finished books and
/// their covers; a Guest Mac gets none.
#[test]
fn reading_stats_reach_a_reading_mac_but_not_a_guest() {
    use ryn_api::{StatsQuery, StatsRange, StatsScope};
    let a = Mac::new("Mac A");
    let b = Mac::new("Mac B");
    let c = Mac::new("Mac C");
    let (library, book) = a.library_with_books();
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
fn an_admin_mac_merges_and_splits_books_and_a_reading_mac_cannot() {
    let a = Mac::new("Mac A");
    let b = Mac::new("Mac B");
    let c = Mac::new("Mac C");
    let (library, _) = a.library_with_books();
    b.pair_with(&a, Level::Admin);
    c.pair_with(&a, Level::Reading);
    let books: Vec<BookId> = b
        .client
        .list_books(&library, &BookQuery::default())
        .unwrap()
        .iter()
        .map(|r| r.id)
        .take(2)
        .collect();
    let request = ryn_api::MergeRequest {
        books: books.clone(),
        title: "Two Books".into(),
        authors: vec!["Ann Author".into()],
        series: None,
        cover: None,
        cover_pages: false,
        remove_books: false,
    };
    assert_eq!(
        c.client.merge_books(&library, &request).unwrap_err().kind,
        ErrorKind::Forbidden
    );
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
    assert_eq!(
        c.client.split_book(&library, &split).unwrap_err().kind,
        ErrorKind::Forbidden
    );
    let report = b.client.split_book(&library, &split).unwrap();
    assert_eq!(report.books.len(), 2);
    assert!(a.client.book(&library, merged).is_err());
}

// Library health.

#[test]
fn ignore_for_this_book_on_one_mac_hides_the_finding_on_the_other_mac() {
    use ryn_api::health::Check;
    let a = Mac::new("Mac A");
    let b = Mac::new("Mac B");
    let (library, _) = a.library_with_books();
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

/// "Fetch a cover" of a Small cover finding asks the sources of the Mac of the library.
/// The Macs of these tests have no metadata source: the core of Mac A says so, and the
/// finding stays.
#[test]
fn an_admin_mac_asks_the_mac_of_the_library_for_a_taller_cover() {
    use ryn_api::health::Check;
    let a = Mac::new("Mac A");
    let b = Mac::new("Mac B");
    let (library, _) = a.library_with_books();
    b.pair_with(&a, Level::Admin);
    let before = a
        .client
        .health_findings(&library, Check::SmallCover)
        .unwrap();

    let error = b
        .client
        .fetch_taller_cover(&library, BookId(1))
        .unwrap_err();

    assert_eq!(error.kind, ErrorKind::NotFound, "{error:?}");
    assert!(error.message.contains("metadata source"), "{error:?}");
    let after = a
        .client
        .health_findings(&library, Check::SmallCover)
        .unwrap();
    assert_eq!((after.total, after.settled), (before.total, 0));
}

#[test]
fn a_reading_mac_sees_library_health_and_changes_nothing() {
    use ryn_api::health::Check;
    let a = Mac::new("Mac A");
    let b = Mac::new("Mac B");
    let (library, book) = a.library_with_books();
    b.pair_with(&a, Level::Reading);
    let health = b.client.library_health(&library).unwrap();
    assert_eq!(health.checks.len(), Check::ALL.len());
    let error = b
        .client
        .ignore_finding(&library, book, Check::MissingDetails, true)
        .unwrap_err();
    assert_eq!(error.kind, ErrorKind::Forbidden);
    let error = b
        .client
        .set_not_duplicates(&library, &[book, BookId(book.0 + 1)])
        .unwrap_err();
    assert_eq!(error.kind, ErrorKind::Forbidden);
    let error = b.client.fetch_taller_cover(&library, book).unwrap_err();
    assert_eq!(error.kind, ErrorKind::Forbidden);
    let error = b
        .client
        .start_health_fetch(&library, Check::MissingDetails)
        .unwrap_err();
    assert_eq!(error.kind, ErrorKind::Forbidden);
}

/// "Fetch missing details" of an Admin Mac runs on the Mac of the library. The Macs of
/// these tests have no metadata source: every book stays, as unknown to the sources.
#[test]
fn an_admin_mac_fetches_the_missing_details_on_the_mac_of_the_library() {
    use ryn_api::health::{Check, DetailsKept};
    let a = Mac::new("Mac A");
    let b = Mac::new("Mac B");
    let (library, _) = a.library_with_books();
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
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(60);
    while b
        .client
        .jobs()
        .unwrap()
        .iter()
        .any(|j| j.id == job.id && j.state == ryn_api::JobState::Running)
    {
        assert!(std::time::Instant::now() < deadline, "the run did not end");
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    let found = b.client.found_details(job.id).unwrap();
    assert!(found.changes.is_empty(), "{found:?}");
    assert_eq!(found.kept.len() as u32, findings.total);
    assert!(found.kept.iter().all(|k| k.reason == DetailsKept::NotFound));
    assert_eq!(b.client.apply_found_details(job.id, &[]).unwrap(), 0);
}

#[test]
fn an_admin_mac_reviews_a_file_that_matches_a_book_of_the_other_mac() {
    use ryn_api::health::{AddAction, AddChoice, MatchStrength};
    let a = Mac::new("Mac A");
    let b = Mac::new("Mac B");
    let (library, _) = a.library_with_books();
    b.pair_with(&a, Level::Admin);
    // Dune of the standard library has this ISBN.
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
    let rows = mac
        .client
        .list_books(library, &BookQuery::default())
        .unwrap();
    let (first, second) = (rows[0].id, rows[1].id);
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
    let (library, _) = a.library_with_books();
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
fn a_guest_mac_gets_the_groups_and_the_page_without_reading_values() {
    let a = Mac::new("Mac A");
    let b = Mac::new("Mac B");
    let (library, _) = a.library_with_books();
    let (first, _) = make_series(&a, &library);
    b.pair_with(&a, Level::Guest);
    let rows = b.client.list_books(&library, &grouped()).unwrap();
    let group = rows
        .iter()
        .find_map(|r| r.series_group.as_ref())
        .expect("a row of the series");
    assert_eq!(group.rows.len(), 2);
    assert_eq!(group.read, None);
    let page = b.client.series_page(&library, "Saga").unwrap();
    assert_eq!(page.read, None);
    assert_eq!(page.books, 2);
    let next = page.next.as_ref().unwrap();
    assert_eq!((next.step, next.book), (ryn_api::SeriesStep::Start, first));
    assert!(page.places.iter().all(|place| match place {
        ryn_api::SeriesPlace::Book { row, finished, .. } =>
            !finished && row.status.is_none() && row.percent_read.is_none(),
        ryn_api::SeriesPlace::Missing { .. } => true,
    }));
}

#[test]
fn a_guest_mac_gets_the_lists_without_the_last_read_time() {
    let a = Mac::new("Mac A");
    let b = Mac::new("Mac B");
    let (library, _) = a.library_with_books();
    let (first, second) = make_series(&a, &library);
    for book in [first, second] {
        a.client.record_progress(&library, book, 40.0).unwrap();
    }
    // The books with a last-read time: the rows of the list, and the books of each series.
    let dated = |mac: &Mac, query: &BookQuery| -> Vec<BookId> {
        let rows = mac.client.list_books(&library, query).unwrap();
        assert_eq!(
            ryn_api::book_rows(&rows).count(),
            8,
            "every book is in the list"
        );
        rows.iter()
            .chain(ryn_api::book_rows(&rows))
            .filter(|row| row.last_read.is_some())
            .map(|row| row.id)
            .collect()
    };
    b.pair_with(&a, Level::Guest);
    for query in [BookQuery::default(), grouped()] {
        for book in [first, second] {
            assert!(dated(&a, &query).contains(&book), "the owner sees the time");
        }
        assert_eq!(dated(&b, &query), []);
    }
}

#[test]
fn a_guest_mac_does_not_get_which_books_have_a_review() {
    let a = Mac::new("Mac A");
    let b = Mac::new("Mac B");
    let (library, _) = a.library_with_books();
    let (first, _) = make_series(&a, &library);
    a.client
        .set_review(&library, first, Some("Good.".into()))
        .unwrap();
    let reviewed = |mac: &Mac, query: &BookQuery| -> Vec<BookId> {
        let rows = mac.client.list_books(&library, query).unwrap();
        rows.iter()
            .chain(ryn_api::book_rows(&rows))
            .filter(|row| row.reviewed)
            .map(|row| row.id)
            .collect()
    };
    b.pair_with(&a, Level::Guest);
    for query in [BookQuery::default(), grouped()] {
        assert!(reviewed(&a, &query).contains(&first));
        assert_eq!(reviewed(&b, &query), []);
    }
    let book = b.client.book(&library, first).unwrap();
    assert!(!book.row.reviewed);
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
    let (library, _) = a.library_with_books();
    b.pair_with(&a, Level::Reading);
    let rules = smart_rules();
    let preview = b.client.preview_smart_shelf(&library, &rules).unwrap();
    assert!(preview.count > 0);
    // The covers are copies on this Mac.
    let cover = preview.books.iter().find_map(|r| r.cover_path.as_ref());
    assert!(cover.is_none_or(|path| !path.starts_with(&a.paths.home)));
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
    let (library, _) = a.library_with_books();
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
    let (library, _) = a.library_with_books();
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

/// A file from the desktop while the app shows Mac A: Mac A answers which library has it,
/// and a file that no library of Mac A has stays on Mac B.
#[test]
fn a_file_from_the_desktop_asks_the_libraries_that_the_app_shows() {
    let a = Mac::new("Mac A");
    let b = Mac::new("Mac B");
    let (library, _) = a.library_with_books();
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
    // Mac B has this file, but the window shows the libraries of Mac A.
    let FileOpening::Outside(file) = b.client.open_file(&on_b_only, Some(&library)).unwrap() else {
        panic!("the file is in no library that the app shows");
    };
    assert!(file.copy.starts_with(&b.paths.cache_root));
    assert!(b.client.file_chapter(file.id, 0).is_ok());
    assert!(!a.paths.cache_root.join("opened-files").exists());
    b.client.close_file(file.id).unwrap();
}

/// A file whose Mac cannot be reached still opens at once: the libraries of that Mac
/// count as libraries without the file.
#[test]
fn a_file_opens_while_the_other_mac_cannot_be_reached() {
    let a = Mac::new("Mac A");
    let b = Mac::new("Mac B");
    let (library, _) = a.library_with_books();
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

/// A title that starts with dots does not make a hidden file on the Kindle: the write-back
/// of the other Mac takes the sent book, and the Kindle lists it.
#[test]
fn a_book_whose_title_starts_with_dots_reaches_a_kindle_through_the_other_mac() {
    use ryn_fixtures::books::BookSpec;
    use ryn_fixtures::kindle::{KindleBook, write_kindle};
    // A real title that starts with dots (Helen Hooven Santmyer, 1982).
    const TITLE: &str = "...And Ladies of the Club";
    let add_ladies = |mac: &Mac, library: &LibraryId| -> BookId {
        let mut spec = BookSpec::new(TITLE, "Helen Hooven Santmyer");
        spec.chapters = vec![vec![
            "The first paragraph of the book.".into(),
            "The second paragraph of the book.".into(),
        ]];
        std::fs::create_dir_all(&mac.paths.home).unwrap();
        let file = mac.paths.home.join("ladies.epub");
        std::fs::write(&file, ryn_fixtures::books::epub(&spec)).unwrap();
        let report = mac.client.add_books(library, &[file]).unwrap();
        assert_eq!(report.added.len(), 1, "{report:?}");
        report.added[0]
    };
    let a = Mac::new("Mac A");
    let b = Mac::new("Mac B");
    let (library_a, _) = a.library_with_books();
    let (library_b, _) = b.library_with_books();
    let ladies_a = add_ladies(&a, &library_a);
    let ladies_b = add_ladies(&b, &library_b);

    // A classic Kindle on Mac B with one book of its own.
    let mount = b.paths.mount_roots[0].join("Kindle");
    let mut other = BookSpec::new("Not Here", "Nobody");
    other.chapters = vec![vec!["Only on the Kindle.".into()]];
    write_kindle(
        &mount,
        &[KindleBook::new("documents/Not Here.mobi", other, 9)],
    );

    // Mac B sends the book from its own library. The file is on the Kindle, and its name
    // does not start with a dot.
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
    // The reader takes it off the Kindle again, so the Kindle is as it was.
    b.client
        .remove_from_device(&library_b, ladies_b, &mount)
        .unwrap();
    assert!(
        b.client
            .device_files(&library_b, ladies_b)
            .unwrap()
            .is_empty()
    );

    // The same Kindle on Mac B, which now shows the libraries of Mac A.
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
