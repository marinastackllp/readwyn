//! The queue of the book downloads over the real client, the real server, and real libraries.

use std::io::{Read, Write};
use std::net::{Shutdown, TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use ryn_api::calls::*;
use ryn_api::{
    BookEntry, BookQuery, BookQueue, BookQueueControl, BookQueueState, BookQueueStop, FileHash,
    Level, LibraryId, LinkState, SourceFile,
};
use ryn_client::{Client, Host, Identity, NoAgent};
use ryn_core::config::Paths;
use ryn_core::{Core, MemorySecrets, Services};
use ryn_fixtures::book_server::{BookServer, ServerFault};
use ryn_protocol::wire::Call;
use ryn_server::{LibraryLock, Server, ServerConfig};
use ryn_store::StepClock;

const SOURCE: &str = "readwyn-classics";

struct Computer {
    dir: tempfile::TempDir,
    server: Arc<Server>,
    client: Arc<Client>,
}

impl Computer {
    fn new(name: &str, books: &BookServer) -> Computer {
        let dir = tempfile::tempdir().unwrap();
        ServerConfig {
            enabled: true,
            port: 0,
            ..ServerConfig::default()
        }
        .save(&paths_of(&dir).app_support)
        .unwrap();
        Computer::start(dir, name, books, Arc::default())
    }

    fn start(
        dir: tempfile::TempDir,
        name: &str,
        books: &BookServer,
        secrets: Arc<MemorySecrets>,
    ) -> Computer {
        let paths = paths_of(&dir);
        let clock = StepClock::at(1_800_000_000_000, 1000);
        let services = Services {
            clock: clock.clone(),
            secrets: Arc::new(MemorySecrets::default()),
            http: books.client(),
            metadata_sources: Vec::new(),
            sync_services: Vec::new(),
            dictionaries: ryn_dict::Dictionaries::default(),
            speaker: Arc::new(ryn_speech::Silent),
        };
        let core = Arc::new(Core::new(paths.clone(), services).unwrap());
        let lock = LibraryLock::try_take(&paths.app_support).unwrap().unwrap();
        let server = Server::with_lock(core.clone(), clock, lock, name.to_owned()).unwrap();
        server.start().unwrap();
        let identity = Identity {
            mac_id: core.device_id().to_owned(),
            mac_name: name.to_owned(),
        };
        let client = Arc::new(Client::new(
            core,
            Host::InProcess(server.clone()),
            identity,
            secrets,
            Arc::new(NoAgent),
        ));
        client.start_book_downloads_of_last_run().unwrap();
        Computer {
            dir,
            server,
            client,
        }
    }

    fn library(&self, name: &str) -> LibraryId {
        self.client.create_library(name).unwrap().id
    }

    fn pair_with(&self, other: &Computer, address: &str) {
        let code = other.client.new_pairing_code(Level::Admin).unwrap();
        self.client.connect_to(address).unwrap();
        let connection = self.client.pair_with_code(&code.code).unwrap();
        assert_eq!(connection.state, LinkState::Connected, "{connection:?}");
    }

    fn address(&self) -> String {
        self.server.tcp_address().unwrap().to_string()
    }

    fn download(&self, books: &[Book], library: &LibraryId) {
        let entries: Vec<BookEntry> = books.iter().map(|book| book.entry.clone()).collect();
        self.client
            .start_book_downloads(SOURCE, &entries, library)
            .unwrap();
    }

    fn wait(&self, what: &str, until: impl Fn(&BookQueue) -> bool) -> BookQueue {
        let deadline = Instant::now() + Duration::from_secs(60);
        loop {
            let queue = self.client.book_queue().unwrap();
            if until(&queue) {
                return queue;
            }
            assert!(Instant::now() < deadline, "never {what}: {queue:?}");
            std::thread::sleep(Duration::from_millis(10));
        }
    }

    fn wait_end(&self) -> BookQueue {
        self.wait("ended", |queue| {
            matches!(queue.state, BookQueueState::Ended { .. })
        })
    }

    fn wait_stop(&self, reason: BookQueueStop) -> BookQueue {
        self.wait("stopped", |queue| {
            queue.state == BookQueueState::Stopped(reason)
        })
    }

    /// The library has these books once, and each file is whole.
    fn has(&self, library: &LibraryId, books: &[Book]) {
        let rows = self
            .client
            .list_books(library, &BookQuery::default())
            .unwrap();
        let mut titles: Vec<String> = rows.iter().map(|row| row.title.clone()).collect();
        titles.sort();
        let wanted: Vec<String> = books.iter().map(|b| b.entry.title.clone()).collect();
        assert_eq!(titles, wanted);
        for row in rows {
            let file = self.client.book_file(library, row.id).unwrap();
            let bytes = std::fs::read(file).unwrap();
            assert!(books.iter().any(|book| book.bytes == bytes));
        }
    }

    fn downloads_folder_is_empty(&self) {
        let folder = paths_of(&self.dir).book_downloads_folder();
        let names = std::fs::read_dir(folder).unwrap().flatten();
        let names: Vec<_> = names.map(|entry| entry.file_name()).collect();
        assert_eq!(names, ["queue.lock"]);
    }
}

fn paths_of(dir: &tempfile::TempDir) -> Paths {
    Paths::for_home(&dir.path().join("home"))
}

struct Book {
    entry: BookEntry,
    bytes: Vec<u8>,
}

fn file_of(bytes: &[u8]) -> SourceFile {
    SourceFile {
        sha256: FileHash::new(&ryn_hash::sha256_hex(bytes)).unwrap(),
        size: bytes.len() as u64,
    }
}

fn path_of(book: &Book) -> String {
    format!("/books/{}", book.entry.epub.sha256.as_str())
}

/// The titles are in the order of the alphabet.
fn books(server: &BookServer, count: usize) -> Vec<Book> {
    let book = |n: usize| {
        let title = format!("Sample Book {n}");
        let mut spec = ryn_fixtures::BookSpec::new(&title, "Ann Author");
        spec.chapters = vec![vec![format!("The first paragraph of book {n}.")]];
        let bytes = ryn_fixtures::books::epub(&spec);
        let entry = BookEntry {
            id: format!("sample-{n}"),
            title,
            subtitle: None,
            authors: vec!["Ann Author".to_owned()],
            translators: Vec::new(),
            year: Some(1880),
            language: "en".to_owned(),
            description: "A sample.".to_owned(),
            genres: vec!["Adventure".to_owned()],
            words: 10,
            added: "2027-01-15".to_owned(),
            epub: file_of(&bytes),
            cover: file_of(b"cover"),
        };
        let book = Book { entry, bytes };
        server.put(&path_of(&book), book.bytes.clone());
        book
    };
    (1..=count).map(book).collect()
}

/// The road between the two computers.
struct Road {
    address: String,
    closed: Arc<AtomicBool>,
    streams: Arc<Mutex<Vec<TcpStream>>>,
}

impl Road {
    fn to(server: String) -> Road {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let road = Road {
            address: listener.local_addr().unwrap().to_string(),
            closed: Arc::default(),
            streams: Arc::default(),
        };
        let (closed, streams) = (road.closed.clone(), road.streams.clone());
        std::thread::spawn(move || {
            for near in listener.incoming().map_while(Result::ok) {
                if closed.load(Ordering::SeqCst) {
                    continue;
                }
                let far = TcpStream::connect(&server).unwrap();
                let copies = [&near, &far].map(|stream| stream.try_clone().unwrap());
                streams.lock().unwrap().extend(copies);
                pass(near.try_clone().unwrap(), far.try_clone().unwrap());
                pass(far, near);
            }
        });
        road
    }

    fn close(&self) {
        self.closed.store(true, Ordering::SeqCst);
        for stream in self.streams.lock().unwrap().drain(..) {
            let _ = stream.shutdown(Shutdown::Both);
        }
    }

    fn open(&self) {
        self.closed.store(false, Ordering::SeqCst);
    }
}

fn pass(mut from: TcpStream, mut to: TcpStream) {
    std::thread::spawn(move || {
        let mut bytes = [0; 8192];
        while let Ok(read @ 1..) = from.read(&mut bytes) {
            if to.write_all(&bytes[..read]).is_err() {
                break;
            }
        }
        let _ = to.shutdown(Shutdown::Both);
        let _ = from.shutdown(Shutdown::Both);
    });
}

#[test]
fn the_books_go_to_a_library_of_this_computer_and_one_book_only_once() {
    let source = BookServer::new();
    let books = books(&source, 3);
    let here = Computer::new("Here", &source);
    let library = here.library("Home library");
    // The library has the file of the first book already, as after an end of the app in an add.
    here.download(&books[..1], &library);
    here.wait_end();
    here.client
        .control_book_queue(&BookQueueControl::EndShown)
        .unwrap();
    here.download(&books, &library);
    let end = here.wait_end();
    assert_eq!((end.added(), end.failed().count()), (3, 0));
    assert_eq!(end.libraries[0].name, "Home library");
    assert_eq!(end.libraries[0].computer, None);
    here.has(&library, &books);
    here.client
        .control_book_queue(&BookQueueControl::EndShown)
        .unwrap();
    here.downloads_folder_is_empty();
}

#[test]
fn the_queue_goes_on_at_the_next_start_of_the_app() {
    let source = BookServer::new();
    let books = books(&source, 2);
    source.fail(&path_of(&books[0]), ServerFault::Hold(200));
    let here = Computer::new("Here", &source);
    let library = here.library("Home library");
    here.download(&books, &library);
    here.wait("held", |queue| queue.done == 200);

    let Computer {
        dir,
        server,
        client,
    } = here;
    server.release();
    drop((client, server));
    // The download of the ended app sees no app any more.
    source.mend();
    let deadline = Instant::now() + Duration::from_secs(30);
    let lock = paths_of(&dir).book_downloads_folder().join("queue.lock");
    while std::fs::File::open(&lock).unwrap().try_lock().is_err() {
        assert!(Instant::now() < deadline, "the ended app holds the queue");
        std::thread::sleep(Duration::from_millis(10));
    }
    let here = Computer::start(dir, "Here", &source, Arc::default());
    here.wait_end();
    here.has(&library, &books);
}

#[test]
fn a_deleted_library_stops_the_queue_and_the_other_one_still_gets_its_books() {
    let source = BookServer::new();
    let books = books(&source, 2);
    let here = Computer::new("Here", &source);
    let (gone, stays) = (here.library("Old library"), here.library("Home library"));
    source.fail(&path_of(&books[0]), ServerFault::Hold(10));
    here.download(&books[..1], &gone);
    here.download(&books, &stays);
    here.client.delete_library(&gone).unwrap();
    source.mend();
    let end = here.wait_end();
    let failed: Vec<_> = end
        .failed()
        .map(|(book, fault)| (book.library.clone(), fault))
        .collect();
    assert_eq!(
        failed,
        [(gone.clone(), ryn_api::BookQueueFault::LibraryGone)]
    );
    assert_eq!(end.library(&gone).unwrap().name, "Old library");
    here.has(&stays, &books);
}

#[test]
fn the_books_go_to_a_library_on_another_computer() {
    let source = BookServer::new();
    let books = books(&source, 3);
    let there = Computer::new("There", &source);
    let here = Computer::new("Here", &source);
    let library = there.library("Home library");
    here.pair_with(&there, &there.address());
    here.download(&books, &library);
    let end = here.wait_end();
    assert_eq!((end.added(), end.failed().count()), (3, 0));
    assert_eq!(end.libraries[0].computer.as_deref(), Some("There"));
    there.has(&library, &books);
    here.client
        .control_book_queue(&BookQueueControl::EndShown)
        .unwrap();
    here.downloads_folder_is_empty();
}

#[test]
fn a_lost_answer_of_the_other_computer_doubles_no_book() {
    let source = BookServer::new();
    let books = books(&source, 2);
    let there = Computer::new("There", &source);
    let here = Computer::new("Here", &source);
    let library = there.library("Home library");
    let road = Arc::new(Road::to(there.address()));
    here.pair_with(&there, &road.address);
    // The other computer gets the call, and its answer never comes.
    let cut = road.clone();
    let once = AtomicBool::new(true);
    there.server.watch_calls(move |call| {
        if matches!(call, Call::AddReviewed { .. }) && once.swap(false, Ordering::SeqCst) {
            cut.close();
        }
    });
    here.download(&books, &library);
    let stopped = here.wait_stop(BookQueueStop::LibraryOutOfReach);
    assert_eq!(stopped.books.len(), 2);
    let deadline = Instant::now() + Duration::from_secs(30);
    let count = || {
        let rows = there.client.list_books(&library, &BookQuery::default());
        rows.unwrap().len()
    };
    while count() == 0 {
        assert!(Instant::now() < deadline, "the add did not end");
        std::thread::sleep(Duration::from_millis(10));
    }
    road.open();
    here.client
        .control_book_queue(&BookQueueControl::Continue)
        .unwrap();
    let end = here.wait_end();
    assert_eq!((end.added(), end.failed().count()), (2, 0));
    there.has(&library, &books);
}

#[test]
fn the_queue_keeps_its_library_if_the_window_shows_another_computer() {
    let source = BookServer::new();
    let books = books(&source, 2);
    let there = Computer::new("There", &source);
    let here = Computer::new("Here", &source);
    let own = here.library("Own library");
    let library = there.library("Home library");
    source.fail(&path_of(&books[0]), ServerFault::Hold(10));
    here.download(&books, &own);
    here.pair_with(&there, &there.address());
    source.mend();
    here.wait_end();
    here.client
        .control_book_queue(&BookQueueControl::EndShown)
        .unwrap();

    source.fail(&path_of(&books[0]), ServerFault::Hold(10));
    here.download(&books, &library);
    here.client.use_this_mac().unwrap();
    source.mend();
    let stopped = here.wait_stop(BookQueueStop::LibraryOutOfReach);
    assert_eq!(stopped.libraries[0].computer.as_deref(), Some("There"));
    assert_eq!(stopped.libraries[0].name, "Home library");
    here.has(&own, &books);
    there.has(&library, &[]);

    // The window shows the other computer again.
    here.client.connect_to(&there.address()).unwrap();
    let end = here.wait_end();
    assert_eq!((end.added(), end.failed().count()), (2, 0));
    there.has(&library, &books);
}

#[test]
fn the_queue_goes_on_when_the_other_computer_answers_again() {
    let source = BookServer::new();
    let books = books(&source, 1);
    let there = Computer::new("There", &source);
    let here = Computer::new("Here", &source);
    let library = there.library("Home library");
    let road = Road::to(there.address());
    here.pair_with(&there, &road.address);
    source.fail(&path_of(&books[0]), ServerFault::Hold(10));
    here.download(&books, &library);
    here.wait("held", |queue| queue.done == 10);
    road.close();
    source.mend();
    here.wait_stop(BookQueueStop::LibraryOutOfReach);
    road.open();
    // The window reads its library every few seconds.
    here.wait("in reach", |_| here.client.libraries().is_ok());
    here.wait_end();
    there.has(&library, &books);
}

#[test]
fn a_lost_level_stops_the_queue_until_the_user_gets_it_back() {
    let source = BookServer::new();
    let books = books(&source, 1);
    let there = Computer::new("There", &source);
    let here = Computer::new("Here", &source);
    let library = there.library("Home library");
    here.pair_with(&there, &there.address());
    let id = there.client.connected_macs().unwrap().macs[0].id.clone();
    there.client.set_mac_level(&id, Level::Reading).unwrap();
    here.download(&books, &library);
    here.wait_stop(BookQueueStop::NotAllowed);
    there.client.set_mac_level(&id, Level::Admin).unwrap();
    here.client
        .control_book_queue(&BookQueueControl::Continue)
        .unwrap();
    here.wait_end();
    there.has(&library, &books);

    there.client.delete_library(&library).unwrap();
    let kept = there.library("Another library");
    here.download(&books, &kept);
    here.wait_end();
    there.has(&kept, &books);
}

#[test]
fn another_computer_almost_out_of_space_stops_the_queue() {
    let source = BookServer::new();
    let books = books(&source, 1);
    let there = Computer::new("There", &source);
    let here = Computer::new("Here", &source);
    let library = there.library("Home library");
    here.pair_with(&there, &there.address());
    let space = |free| {
        there.server.set_volume_space(move |_| {
            Ok(ryn_api::volume::VolumeSpace {
                free,
                total: 1_000_000_000,
            })
        });
    };
    space(1_000_000);
    here.download(&books, &library);
    here.wait_stop(BookQueueStop::LibraryDiskFull);
    there.has(&library, &[]);
    space(900_000_000);
    here.client
        .control_book_queue(&BookQueueControl::Continue)
        .unwrap();
    here.wait_end();
    there.has(&library, &books);
}
