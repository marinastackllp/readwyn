use std::collections::VecDeque;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use std::sync::mpsc::{Receiver, Sender, channel};

use ryn_api::{BookQueueLibrary, QueuedBookKey};
use ryn_fixtures::book_server::{Asked, BookServer, ServerFault};

use super::*;
use crate::support::{SOURCE, TestSources, entry, file_of};

type Hook = Box<dyn FnOnce() + Send>;

/// Each library holds the bytes of its books, and a file only once, as the real ones do.
#[derive(Default)]
struct Shelves {
    books: Mutex<Vec<(LibraryId, String, Vec<u8>)>>,
    faults: Mutex<VecDeque<(LibraryId, LibraryFault)>>,
    before_add: Mutex<Option<Hook>>,
    /// Runs after the library has the book, and before the queue knows it.
    after_add: Mutex<Option<Hook>>,
    /// In place of the usual name of each library.
    name: Mutex<Option<String>>,
    away: AtomicBool,
}

impl Shelves {
    fn fail(&self, library: &LibraryId, fault: LibraryFault) {
        self.faults.lock().push_back((library.clone(), fault));
    }

    fn files(&self, library: &LibraryId) -> Vec<Vec<u8>> {
        let books = self.books.lock();
        let of = books.iter().filter(|(at, ..)| at == library);
        of.map(|(_, _, bytes)| bytes.clone()).collect()
    }
}

impl QueueLibraries for Shelves {
    fn place(&self, library: &LibraryId) -> ApiResult<LibraryPlace> {
        let name = self.name.lock().clone();
        Ok(LibraryPlace {
            id: library.clone(),
            name: name.unwrap_or_else(|| format!("{library} library")),
            computer: None,
        })
    }

    fn in_reach(&self, _at: &LibraryPlace) -> bool {
        !self.away.load(Ordering::SeqCst)
    }

    fn add_new_book(&self, at: &LibraryPlace, file: &Path) -> Result<(), LibraryFault> {
        if let Some(hook) = self.before_add.lock().take() {
            hook();
        }
        if !self.in_reach(at) {
            return Err(LibraryFault::OutOfReach);
        }
        let mut faults = self.faults.lock();
        if let Some(found) = faults.iter().position(|(library, _)| *library == at.id) {
            return Err(faults.remove(found).unwrap().1);
        }
        drop(faults);
        let name = file.file_name().unwrap().to_str().unwrap().to_owned();
        let bytes = std::fs::read(file).unwrap();
        let mut books = self.books.lock();
        if !books.iter().any(|(l, _, b)| *l == at.id && *b == bytes) {
            books.push((at.id.clone(), name, bytes));
        }
        drop(books);
        if let Some(hook) = self.after_add.lock().take() {
            hook();
        }
        Ok(())
    }
}

/// The add tells the first channel that it is there, and waits for the second one.
fn held_at(at: &Mutex<Option<Hook>>) -> (Receiver<()>, Sender<()>) {
    let (is_there, there) = channel();
    let (goes_on, waits) = channel();
    *at.lock() = Some(Box::new(move || {
        is_there.send(()).unwrap();
        let _ = waits.recv();
    }));
    (there, goes_on)
}

struct App {
    sources: TestSources,
    shelves: Arc<Shelves>,
}

fn book_bytes(n: u8) -> Vec<u8> {
    let pattern: Vec<u8> = (0..251).map(|i| i ^ n).collect();
    let mut bytes = pattern.repeat(200_000 / pattern.len() + 1);
    bytes.truncate(200_000);
    bytes
}

/// Each poll of [`App::wait`] asks for one.
fn book(n: u8) -> BookEntry {
    static BOOKS: [OnceLock<BookEntry>; 10] = [const { OnceLock::new() }; 10];
    let book = BOOKS[usize::from(n)].get_or_init(|| BookEntry {
        epub: file_of(&book_bytes(n)),
        ..entry(n)
    });
    book.clone()
}

fn path_of(n: u8) -> String {
    format!("/books/{}", book(n).epub.sha256.as_str())
}

fn home() -> LibraryId {
    LibraryId("home".to_owned())
}

fn key(n: u8) -> QueuedBookKey {
    QueuedBookKey {
        source: SOURCE.to_owned(),
        entry: book(n).id,
        library: home(),
    }
}

fn server(books: &[u8]) -> BookServer {
    let server = BookServer::new();
    for n in books {
        server.put(&path_of(*n), book_bytes(*n));
    }
    server
}

fn copy_folder(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for entry in std::fs::read_dir(from).unwrap().flatten() {
        let path = to.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() {
            copy_folder(&entry.path(), &path);
        } else {
            std::fs::copy(entry.path(), path).unwrap();
        }
    }
}

impl App {
    fn new(server: &BookServer) -> App {
        App::with(server, Arc::default())
    }

    fn with(server: &BookServer, shelves: Arc<Shelves>) -> App {
        let sources = TestSources::new();
        sources.host.use_http(server.client());
        let weak = Arc::downgrade(&shelves);
        sources.sources().set_queue_libraries(weak);
        App { sources, shelves }
    }

    /// What the next start finds if the power goes now.
    fn next_start(&self, server: &BookServer) -> App {
        let next = App::with(server, self.shelves.clone());
        copy_folder(&self.folder(), &next.folder());
        next.control(BookQueueControl::AppStarted);
        next
    }

    fn folder(&self) -> PathBuf {
        self.sources.host.paths.book_downloads_folder()
    }

    fn part(&self, n: u8) -> PathBuf {
        let folder = self.folder().join(book(n).epub.sha256.as_str());
        folder.join(format!("Sample Book {n}.epub.part"))
    }

    fn download_to(&self, library: &LibraryId, books: &[u8]) {
        let books: Vec<BookEntry> = books.iter().map(|n| book(*n)).collect();
        let started = self
            .sources
            .sources()
            .start_downloads(SOURCE, &books, library);
        started.unwrap();
    }

    fn download(&self, books: &[u8]) {
        self.download_to(&home(), books);
    }

    fn control(&self, control: BookQueueControl) {
        self.sources.sources().control_queue(&control).unwrap();
    }

    fn queue(&self) -> BookQueue {
        self.sources.sources().queue().unwrap()
    }

    fn wait(&self, what: &str, until: impl Fn(&BookQueue) -> bool) -> BookQueue {
        let deadline = Instant::now() + Duration::from_secs(30);
        loop {
            let queue = self.queue();
            if until(&queue) {
                return queue;
            }
            assert!(Instant::now() < deadline, "never {what}: {queue:?}");
            std::thread::sleep(Duration::from_millis(5));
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

    /// The present book has a part, and the rest does not come.
    fn wait_held(&self, bytes: u64) {
        self.wait("held", |queue| {
            let present = queue.present().map(|book| book.state);
            present
                == Some(QueuedBookState::Downloading {
                    done: bytes,
                    total: book(1).epub.size,
                })
        });
    }

    fn wait_no_worker(&self) {
        self.wait("without a worker", |_| {
            let live = self.sources.fields.queue.0.live.lock();
            live.as_ref().is_none_or(|live| !live.works)
        });
    }

    fn has_no_files(&self) {
        let left: Vec<_> = std::fs::read_dir(self.folder())
            .unwrap()
            .flatten()
            .map(|entry| entry.file_name())
            .filter(|name| name != "queue.lock")
            .collect();
        assert!(left.is_empty(), "{left:?}");
    }

    fn has_books(&self, library: &LibraryId, books: &[u8]) {
        let files: Vec<Vec<u8>> = books.iter().map(|n| book_bytes(*n)).collect();
        assert!(self.shelves.files(library) == files, "other books");
    }
}

fn failed(queue: &BookQueue) -> Vec<(String, BookQueueFault)> {
    let failed = queue.failed();
    failed.map(|(book, f)| (book.entry.clone(), f)).collect()
}

fn state_of(queue: &BookQueue, n: u8) -> Option<QueuedBookState> {
    let id = book(n).id;
    queue.books.iter().find(|b| b.entry == id).map(|b| b.state)
}

#[test]
fn each_book_goes_to_the_library_and_the_queue_keeps_the_result() {
    let server = server(&[1, 2, 3]);
    let app = App::new(&server);
    app.download(&[1, 2, 3]);
    let end = app.wait_end();
    assert_eq!(end.state, BookQueueState::Ended { shown: false });
    assert_eq!(
        end.libraries,
        [BookQueueLibrary {
            id: home(),
            name: "home library".to_owned(),
            computer: None,
            added: 3,
        }]
    );
    assert_eq!((end.done, end.total), (600_000, 600_000));
    app.has_books(&home(), &[1, 2, 3]);
    let names = app.shelves.books.lock()[0].1.clone();
    assert_eq!(names, "Sample Book 1.epub", "the library shows this name");

    let next = app.next_start(&server);
    assert_eq!(next.queue(), end, "the window did not show the result yet");
    app.control(BookQueueControl::EndShown);
    assert_eq!(app.queue(), BookQueue::default());
    app.has_no_files();
}

#[test]
fn a_lost_connection_stops_the_queue_and_continue_uses_the_part() {
    let server = server(&[1, 2]);
    server.fail(&path_of(1), ServerFault::Cut(70_000));
    let app = App::new(&server);
    app.download(&[1, 2]);
    let stopped = app.wait_stop(BookQueueStop::NoNetwork);
    assert_eq!(stopped.books.len(), 2);
    assert_eq!(std::fs::metadata(app.part(1)).unwrap().len(), 70_000);
    app.has_books(&home(), &[]);

    server.mend();
    app.control(BookQueueControl::Continue);
    app.wait_end();
    app.has_books(&home(), &[1, 2]);
    let asked = |n: u8, from| Asked {
        path: path_of(n),
        from,
    };
    assert_eq!(
        server.asked(),
        [asked(1, None), asked(1, Some(70_000)), asked(2, None)]
    );
}

#[cfg(target_os = "linux")]
#[test]
fn a_full_disk_stops_the_queue_and_continue_brings_the_book() {
    let server = server(&[1]);
    let app = App::new(&server);
    let part = app.part(1);
    server.fail(&path_of(1), ServerFault::Hold(0));
    app.download(&[1]);
    app.wait_held(0);
    app.control(BookQueueControl::Stop);
    server.mend();
    app.wait_no_worker();
    let _ = std::fs::remove_file(&part);
    std::os::unix::fs::symlink("/dev/full", &part).unwrap();
    app.control(BookQueueControl::Continue);
    app.wait_stop(BookQueueStop::DiskFull);
    app.has_books(&home(), &[]);

    std::fs::remove_file(&part).unwrap();
    app.control(BookQueueControl::Continue);
    app.wait_end();
    app.has_books(&home(), &[1]);
}

#[cfg(target_os = "linux")]
#[test]
fn a_full_disk_under_the_file_of_the_queue_loses_no_book() {
    let server = server(&[1, 2]);
    let app = App::new(&server);
    server.fail(&path_of(1), ServerFault::Hold(10));
    app.download(&[1]);
    app.wait_held(10);
    let file = app.folder().join("queue.jsonl");
    let saved = std::fs::read(&file).unwrap();
    std::fs::remove_file(&file).unwrap();
    std::os::unix::fs::symlink("/dev/full", &file).unwrap();
    let refused = app
        .sources
        .sources()
        .start_downloads(SOURCE, &[book(2)], &home());
    assert_eq!(refused.unwrap_err().message, Fault::DiskFull.message());
    assert_eq!(app.queue().books.len(), 1, "the user saw an error");

    std::fs::remove_file(&file).unwrap();
    std::fs::write(&file, saved).unwrap();
    app.download(&[2]);
    server.mend();
    app.wait_end();
    app.has_books(&home(), &[1, 2]);
    assert_eq!(app.next_start(&server).queue().added(), 2);
}

#[test]
fn a_book_with_another_sha_256_fails_and_the_next_one_arrives() {
    let server = server(&[1, 2]);
    server.put(&path_of(1), book_bytes(9));
    let app = App::new(&server);
    app.download(&[1, 2]);
    let end = app.wait_end();
    assert_eq!(failed(&end), [(book(1).id, BookQueueFault::DamagedFile)]);
    assert_eq!((end.added(), end.done, end.total), (1, 200_000, 200_000));
    app.has_books(&home(), &[2]);

    server.put(&path_of(1), book_bytes(1));
    app.control(BookQueueControl::EndShown);
    assert_eq!(app.queue().state, BookQueueState::Ended { shown: true });
    app.control(BookQueueControl::TryAgain(key(1)));
    let end = app.wait_end();
    assert_eq!(end.added(), 1, "the count starts again after the result");
    app.has_books(&home(), &[2, 1]);
}

#[test]
fn a_shorter_file_is_a_damaged_one_and_blocks_nothing() {
    let server = server(&[1, 2]);
    server.put(&path_of(1), book_bytes(1)[..500].to_vec());
    let app = App::new(&server);
    app.download(&[1, 2]);
    let end = app.wait_end();
    assert_eq!(failed(&end), [(book(1).id, BookQueueFault::DamagedFile)]);
    app.has_books(&home(), &[2]);
}

#[test]
fn sec_a_download_stops_at_the_size_of_its_entry() {
    let server = server(&[1, 2]);
    let whole = book_bytes(1).len();
    let endless = [book_bytes(1), book_bytes(1)].concat();
    server.put(&path_of(1), endless);
    // The server sends one byte too many, and then waits with the rest.
    server.fail(&path_of(1), ServerFault::Hold(whole + 1));
    let app = App::new(&server);
    app.download(&[1, 2]);
    let end = app.wait_end();
    assert_eq!(failed(&end), [(book(1).id, BookQueueFault::DamagedFile)]);
    app.has_books(&home(), &[2]);
    assert!(!app.part(1).exists());
}

#[test]
fn a_damaged_part_of_an_earlier_download_is_no_fault_of_the_book() {
    let server = server(&[1]);
    let app = App::new(&server);
    let part = app.part(1);
    std::fs::create_dir_all(part.parent().unwrap()).unwrap();
    server.fail(&path_of(1), ServerFault::Cut(1_000));
    app.download(&[1]);
    app.wait_stop(BookQueueStop::NoNetwork);
    std::fs::write(&part, vec![7; 90_000]).unwrap();
    server.mend();
    app.control(BookQueueControl::Continue);
    assert_eq!(failed(&app.wait_end()), []);
    app.has_books(&home(), &[1]);
}

#[test]
fn a_wrong_file_of_the_server_after_a_damaged_part_fails_after_one_more_try() {
    let server = server(&[1]);
    server.put(&path_of(1), book_bytes(9));
    server.fail(&path_of(1), ServerFault::Cut(1_000));
    let app = App::new(&server);
    app.download(&[1]);
    app.wait_stop(BookQueueStop::NoNetwork);
    server.mend();
    app.control(BookQueueControl::Continue);
    let end = app.wait_end();
    assert_eq!(failed(&end), [(book(1).id, BookQueueFault::DamagedFile)]);
    let from: Vec<Option<usize>> = server.asked().iter().map(|asked| asked.from).collect();
    assert_eq!(from, [None, Some(1_000), None]);
}

#[test]
fn a_file_that_the_server_does_not_have_fails_and_try_again_takes_each_failed_book() {
    let server = server(&[2]);
    let app = App::new(&server);
    app.download(&[1, 2, 3]);
    let end = app.wait_end();
    let gone = |n| (book(n).id, BookQueueFault::NotOnServer);
    assert_eq!(failed(&end), [gone(1), gone(3)]);
    server.put(&path_of(1), book_bytes(1));
    server.put(&path_of(3), book_bytes(3));
    app.control(BookQueueControl::TryAgainAll);
    assert_eq!(failed(&app.wait_end()), []);
    app.has_books(&home(), &[2, 1, 3]);
}

#[test]
fn a_server_with_an_error_stops_the_queue_and_fails_no_book() {
    let server = server(&[1, 2]);
    server.fail(&path_of(1), ServerFault::Status(503));
    let app = App::new(&server);
    app.download(&[1, 2]);
    let stopped = app.wait_stop(BookQueueStop::NoNetwork);
    assert_eq!(failed(&stopped), []);
    assert_eq!(server.asked().len(), 1);
}

#[test]
fn the_next_start_goes_on_after_an_end_of_the_app_during_a_download() {
    let first = server(&[1, 2]);
    first.fail(&path_of(1), ServerFault::Hold(131_072));
    let app = App::new(&first);
    app.download(&[1, 2]);
    app.wait_held(131_072);
    let server = server(&[1, 2]);
    let next = app.next_start(&server);
    let end = next.wait_end();
    assert_eq!(end.added(), 2);
    next.has_books(&home(), &[1, 2]);
    assert_eq!(server.asked()[0].from, Some(131_072));
}

#[test]
fn the_next_start_doubles_no_book_after_an_end_of_the_app_during_an_add() {
    let server = server(&[1, 2]);
    let app = App::new(&server);
    let at_add = tempfile::tempdir().unwrap();
    let (from, to) = (app.folder(), at_add.path().to_owned());
    let copied: Hook = Box::new(move || copy_folder(&from, &to));
    *app.shelves.after_add.lock() = Some(copied);
    app.download(&[1]);
    app.wait_end();

    let next = App::with(&server, app.shelves.clone());
    copy_folder(at_add.path(), &next.folder());
    assert_eq!(state_of(&next.queue(), 1), Some(QueuedBookState::Waiting));
    next.download(&[2]);
    let end = next.wait_end();
    assert_eq!((end.added(), failed(&end)), (2, vec![]));
    next.has_books(&home(), &[1, 2]);
    assert_eq!(
        server.asked().len(),
        2,
        "the file of the add was still here"
    );
}

#[test]
fn a_stop_of_the_user_holds_at_the_next_start_and_continue_goes_on() {
    let first = server(&[1, 2]);
    first.fail(&path_of(1), ServerFault::Hold(65_536));
    let app = App::new(&first);
    app.download(&[1, 2]);
    app.wait_held(65_536);
    app.control(BookQueueControl::Stop);
    let stopped = app.queue();
    assert_eq!(stopped.state, BookQueueState::Stopped(BookQueueStop::User));
    let part = QueuedBookState::Downloading {
        done: 65_536,
        total: 200_000,
    };
    assert_eq!(state_of(&stopped, 1), Some(part));
    assert_eq!(state_of(&stopped, 2), Some(QueuedBookState::Waiting));
    assert_eq!((stopped.done, stopped.total), (65_536, 400_000));

    let server = server(&[1, 2]);
    let next = app.next_start(&server);
    assert_eq!(next.queue(), stopped);
    next.wait_no_worker();
    assert_eq!(server.asked(), []);
    next.control(BookQueueControl::Continue);
    next.wait_end();
    next.has_books(&home(), &[1, 2]);
    assert_eq!(server.asked()[0].from, Some(65_536));
}

#[test]
fn a_queue_that_a_fault_stopped_goes_on_at_the_next_start() {
    let first = server(&[1]);
    first.fail(&path_of(1), ServerFault::Cut(10));
    let app = App::new(&first);
    app.download(&[1]);
    app.wait_stop(BookQueueStop::NoNetwork);
    let next = app.next_start(&server(&[1]));
    next.wait_end();
    next.has_books(&home(), &[1]);
}

#[test]
fn continue_directly_after_stop_goes_on() {
    let server = server(&[1, 2]);
    server.fail(&path_of(1), ServerFault::Hold(65_536));
    let app = App::new(&server);
    app.download(&[1, 2]);
    app.wait_held(65_536);
    app.control(BookQueueControl::Stop);
    app.control(BookQueueControl::Continue);
    server.mend();
    app.wait_end();
    app.has_books(&home(), &[1, 2]);
}

#[test]
fn download_continues_a_stopped_queue() {
    let server = server(&[1, 2]);
    server.fail(&path_of(1), ServerFault::Cut(10));
    let app = App::new(&server);
    app.download(&[1]);
    app.wait_stop(BookQueueStop::NoNetwork);
    app.control(BookQueueControl::AppStarted);
    app.wait_stop(BookQueueStop::NoNetwork);
    server.mend();
    app.download(&[2]);
    app.wait_end();
    app.has_books(&home(), &[1, 2]);
}

#[test]
fn a_library_out_of_reach_stops_the_queue_and_keeps_the_book() {
    let faults = [
        (LibraryFault::OutOfReach, BookQueueStop::LibraryOutOfReach),
        (LibraryFault::DiskFull, BookQueueStop::DiskFull),
        (
            LibraryFault::LibraryDiskFull,
            BookQueueStop::LibraryDiskFull,
        ),
        (LibraryFault::NotAllowed, BookQueueStop::NotAllowed),
        (LibraryFault::Gone, BookQueueStop::LibraryGone),
    ];
    for (fault, reason) in faults {
        let server = server(&[1, 2]);
        let app = App::new(&server);
        app.shelves.fail(&home(), fault);
        app.download(&[1, 2]);
        let stopped = app.wait_stop(reason);
        assert_eq!((stopped.books.len(), failed(&stopped)), (2, vec![]));
        assert_eq!(stopped.done, 200_000, "the book is here");
        app.control(BookQueueControl::Continue);
        app.wait_end();
        app.has_books(&home(), &[1, 2]);
        assert_eq!(server.asked().len(), 2, "the book was here already");
    }
}

#[test]
fn a_library_that_refuses_one_book_gets_the_next_one() {
    let server = server(&[1, 2]);
    let app = App::new(&server);
    app.shelves.fail(&home(), LibraryFault::Refused);
    app.download(&[1, 2]);
    let end = app.wait_end();
    assert_eq!(failed(&end), [(book(1).id, BookQueueFault::LibraryRefused)]);
    app.has_books(&home(), &[2]);
}

#[test]
fn the_books_of_a_library_that_is_gone_fail_and_the_other_library_gets_its_books() {
    let faults = [
        (LibraryFault::Gone, BookQueueFault::LibraryGone),
        (LibraryFault::NotAllowed, BookQueueFault::NotAllowed),
    ];
    for (fault, reason) in faults {
        let server = server(&[1, 2, 3]);
        let app = App::new(&server);
        let other = LibraryId("other".to_owned());
        server.fail(&path_of(1), ServerFault::Hold(0));
        app.shelves.fail(&home(), fault);
        app.download(&[1, 2]);
        app.download_to(&other, &[1, 3]);
        server.mend();
        let end = app.wait_end();
        assert_eq!(failed(&end), [(book(1).id, reason), (book(2).id, reason)]);
        app.has_books(&home(), &[]);
        app.has_books(&other, &[1, 3]);
        let added: Vec<(&str, u32)> = end
            .libraries
            .iter()
            .map(|library| (library.id.0.as_str(), library.added))
            .collect();
        assert_eq!(added, [("home", 0), ("other", 2)]);
    }
}

#[test]
fn the_queue_holds_a_book_once_for_each_library() {
    let server = server(&[1, 2, 5]);
    server.fail(&path_of(1), ServerFault::Hold(0));
    let app = App::new(&server);
    let other = LibraryId("other".to_owned());
    app.download(&[1, 2, 2]);
    app.download(&[2, 1]);
    app.download_to(&other, &[2]);
    assert_eq!(app.queue().books.len(), 3);

    let corrected = BookEntry {
        epub: book(5).epub,
        ..book(2)
    };
    let sources = app.sources.sources();
    sources
        .start_downloads(SOURCE, &[corrected], &home())
        .unwrap();
    assert_eq!(app.queue().books.len(), 3);
    server.mend();
    app.wait_end();
    app.has_books(&home(), &[1, 5]);
    app.has_books(&other, &[2]);
}

#[test]
fn a_book_that_the_user_takes_out_does_not_arrive() {
    let server = server(&[1, 2, 3]);
    server.fail(&path_of(1), ServerFault::Hold(65_536));
    let app = App::new(&server);
    app.download(&[1, 2, 3]);
    app.wait_held(65_536);
    app.control(BookQueueControl::Dismiss(key(2)));
    app.control(BookQueueControl::Dismiss(key(1)));
    server.mend();
    let end = app.wait_end();
    assert_eq!((end.added(), end.books.len()), (1, 0));
    app.has_books(&home(), &[3]);
    app.control(BookQueueControl::EndShown);
    app.has_no_files();
}

#[test]
fn cancel_empties_the_queue_and_deletes_the_part() {
    let server = server(&[1, 2]);
    server.fail(&path_of(1), ServerFault::Hold(65_536));
    let app = App::new(&server);
    app.download(&[1, 2]);
    app.wait_held(65_536);
    app.control(BookQueueControl::DismissAll);
    assert_eq!(app.queue(), BookQueue::default());
    server.mend();
    app.wait_no_worker();
    app.has_no_files();
    app.has_books(&home(), &[]);
    assert_eq!(server.asked().len(), 1);

    app.download(&[2]);
    app.wait_end();
    app.has_books(&home(), &[2]);
}

#[test]
fn cancel_of_a_stopped_queue_deletes_the_part() {
    let server = server(&[1]);
    server.fail(&path_of(1), ServerFault::Cut(70_000));
    for control in [
        BookQueueControl::DismissAll,
        BookQueueControl::Dismiss(key(1)),
    ] {
        let app = App::new(&server);
        app.download(&[1]);
        app.wait_stop(BookQueueStop::NoNetwork);
        app.wait_no_worker();
        assert!(app.part(1).exists());
        app.control(control);
        app.has_no_files();
    }
}

#[test]
fn a_book_that_goes_to_its_library_now_does_not_leave_the_queue() {
    let server = server(&[1]);
    let app = App::new(&server);
    let (begun, goes_on) = held_at(&app.shelves.before_add);
    app.download(&[1]);
    begun.recv().unwrap();
    app.control(BookQueueControl::Dismiss(key(1)));
    assert_eq!(state_of(&app.queue(), 1), Some(QueuedBookState::Adding));
    goes_on.send(()).unwrap();
    assert_eq!(app.wait_end().added(), 1);
    app.has_books(&home(), &[1]);
}

#[test]
fn a_stop_of_the_user_stays_one_if_the_add_fails_after_it() {
    let server = server(&[1]);
    let app = App::new(&server);
    let (begun, goes_on) = held_at(&app.shelves.before_add);
    app.shelves.fail(&home(), LibraryFault::OutOfReach);
    app.download(&[1]);
    begun.recv().unwrap();
    app.control(BookQueueControl::Stop);
    goes_on.send(()).unwrap();
    app.wait_no_worker();
    assert_eq!(
        app.queue().state,
        BookQueueState::Stopped(BookQueueStop::User)
    );
}

#[test]
fn a_start_deletes_the_files_that_no_queue_names() {
    let server = server(&[]);
    let app = App::new(&server);
    let part = app.part(1);
    std::fs::create_dir_all(part.parent().unwrap()).unwrap();
    std::fs::write(&part, b"left").unwrap();
    let own = app.folder().join("not of the queue");
    std::fs::write(&own, b"kept").unwrap();
    app.control(BookQueueControl::AppStarted);
    assert!(!part.parent().unwrap().exists());
    assert!(own.exists());
}

#[test]
fn a_second_process_does_not_run_the_same_queue() {
    let server = server(&[1, 2]);
    server.fail(&path_of(1), ServerFault::Hold(10));
    let mut app = App::new(&server);
    app.download(&[1]);
    app.wait_held(10);

    let mut second = App::with(&server, app.shelves.clone());
    second.sources.host.paths = app.sources.host.paths.clone();
    second.control(BookQueueControl::AppStarted);
    assert_eq!(second.queue(), BookQueue::default());
    let refused = second
        .sources
        .sources()
        .start_downloads(SOURCE, &[book(2)], &home());
    assert!(refused.is_err());
    server.mend();
    app.wait_end();
    app.has_books(&home(), &[1]);
    assert_eq!(server.asked().len(), 1);

    // The thread of the worker can end later than the queue.
    let _thread = app.sources.fields.queue.0.clone();
    app.sources.fields = Default::default();
    second.download(&[2]);
    second.wait_end();
    second.has_books(&home(), &[1, 2]);
}

#[test]
fn another_process_can_download_as_soon_as_the_queue_shows_its_end() {
    let server = server(&[1, 2]);
    let app = App::new(&server);
    // Without a thread: the order of the steps does not depend on the load.
    let worker = {
        let (mut held, _) = app.sources.sources().live(true).unwrap();
        let live = held.as_mut().unwrap();
        live.works = true;
        Worker {
            shared: app.sources.fields.queue.0.clone(),
            http: app.sources.sources().http(),
            folder: live.folder.clone(),
        }
    };
    app.download(&[1]);
    let work = worker.next().unwrap();
    let outcome = worker.bring(&work);
    if let Some(live) = worker.shared.live.lock().as_mut() {
        live.end(&work, outcome);
    }
    assert_eq!(app.queue().state, BookQueueState::Ended { shown: false });
    app.control(BookQueueControl::EndShown);

    let mut second = App::with(&server, app.shelves.clone());
    second.sources.host.paths = app.sources.host.paths.clone();
    second.download(&[2]);
    second.wait_end();
    second.has_books(&home(), &[1, 2]);
}

#[test]
fn a_start_that_meets_the_ending_process_goes_on_when_that_one_is_gone() {
    let server = server(&[1]);
    server.fail(&path_of(1), ServerFault::Hold(10));
    let mut app = App::new(&server);
    app.download(&[1]);
    app.wait_held(10);
    let mut next = App::with(&server, app.shelves.clone());
    next.sources.host.paths = app.sources.host.paths.clone();
    next.control(BookQueueControl::AppStarted);
    assert_eq!(next.queue(), BookQueue::default());

    let gone: Weak<Shelves> = Weak::new();
    app.sources.sources().set_queue_libraries(gone);
    app.sources.fields = Default::default();
    server.mend();
    next.wait_end();
    next.has_books(&home(), &[1]);
}

#[test]
fn a_process_without_the_window_never_runs_the_queue() {
    let server = server(&[1]);
    server.fail(&path_of(1), ServerFault::Cut(10));
    let app = App::new(&server);
    app.download(&[1]);
    app.wait_stop(BookQueueStop::NoNetwork);
    let asked = server.asked().len();

    let command = TestSources::new();
    copy_folder(&app.folder(), &command.host.paths.book_downloads_folder());
    command.host.use_http(server.client());
    let sources = command.sources();
    assert_eq!(sources.queue().unwrap(), BookQueue::default());
    for control in [BookQueueControl::AppStarted, BookQueueControl::Continue] {
        assert!(sources.control_queue(&control).is_err());
    }
    assert!(
        sources
            .start_downloads(SOURCE, &[book(1)], &home())
            .is_err()
    );
    assert!(command.fields.queue.0.live.lock().is_none());
    assert_eq!(server.asked().len(), asked);
}

#[test]
fn an_empty_queue_makes_no_request_and_no_file() {
    let server = server(&[1]);
    let app = App::new(&server);
    app.control(BookQueueControl::AppStarted);
    app.control(BookQueueControl::Continue);
    app.control(BookQueueControl::TryAgainAll);
    app.control(BookQueueControl::EndShown);
    app.download(&[]);
    assert_eq!(app.queue(), BookQueue::default());
    assert!(!app.folder().exists());
    assert_eq!(server.asked(), []);
}

#[test]
fn sec_an_entry_that_is_not_valid_never_enters_the_queue() {
    let app = App::new(&server(&[]));
    let sources = app.sources.sources();
    let bad = BookEntry {
        id: "../../outside".to_owned(),
        ..book(1)
    };
    let refused = sources.start_downloads(SOURCE, &[book(2), bad], &home());
    assert_eq!(refused.unwrap_err().kind, ryn_api::ErrorKind::Invalid);
    assert!(
        sources
            .start_downloads("other", &[book(1)], &home())
            .is_err()
    );
    assert_eq!(app.queue(), BookQueue::default());
}

#[test]
fn sec_a_title_never_leads_out_of_the_folder() {
    let server = server(&[1]);
    let app = App::new(&server);
    let entry = BookEntry {
        title: "../../../a/b\\c: \u{202e}?".to_owned(),
        ..book(1)
    };
    let sources = app.sources.sources();
    sources.start_downloads(SOURCE, &[entry], &home()).unwrap();
    app.wait_end();
    let name = app.shelves.books.lock()[0].1.clone();
    assert!(
        !name.contains(['/', '\\', ':', '?', '\u{202e}']),
        "{name:?}"
    );
}

#[test]
fn a_long_queue_writes_little_and_asks_for_each_book_once() {
    const MANY: u32 = 100;
    let server = BookServer::new();
    let sample = entry(1);
    let books: Vec<BookEntry> = (0..MANY)
        .map(|n| {
            let bytes = format!("book {n}").into_bytes();
            let epub = file_of(&bytes);
            server.put(&format!("/books/{}", epub.sha256.as_str()), bytes);
            BookEntry {
                id: format!("sample-{n}"),
                epub,
                ..sample.clone()
            }
        })
        .collect();
    let app = App::new(&server);
    let sources = app.sources.sources();
    sources.start_downloads(SOURCE, &books, &home()).unwrap();
    let file = app.folder().join("queue.jsonl");
    let asked = std::fs::metadata(&file).unwrap().len();
    app.wait_end();
    assert_eq!(app.shelves.files(&home()).len(), MANY as usize);
    assert_eq!(server.asked().len(), MANY as usize);
    let after = std::fs::metadata(&file).unwrap().len();
    // One short line for each book, or the whole short queue again.
    assert!(after < asked + u64::from(MANY) * 30, "{asked} then {after}");
}

#[test]
fn the_bytes_of_an_earlier_run_do_not_count_for_the_speed() {
    let server = server(&[1]);
    server.fail(&path_of(1), ServerFault::Cut(70_000));
    let app = App::new(&server);
    app.download(&[1]);
    app.wait_stop(BookQueueStop::NoNetwork);
    app.wait_no_worker();
    server.fail(&path_of(1), ServerFault::Hold(10));
    app.control(BookQueueControl::Continue);
    app.wait_held(70_010);
    let live = app.sources.fields.queue.0.live.lock();
    let speed = live.as_ref().and_then(|live| live.speed.as_ref());
    assert_eq!(speed.unwrap().from, 70_000);
}

#[test]
fn the_time_left_comes_from_the_speed_of_this_run() {
    let ago = |seconds| Speed {
        since: Instant::now() - Duration::from_secs(seconds),
        from: 1_000,
    };
    assert_eq!(ago(1).seconds_left(2_000, 10_000), None, "too early");
    assert_eq!(ago(10).seconds_left(1_000, 10_000), None, "no speed");
    let left = ago(10).seconds_left(2_000, 10_000).unwrap();
    assert!((80..=82).contains(&left), "{left}");
}

#[test]
fn only_a_queue_that_runs_tells_the_time_left() {
    let server = server(&[1]);
    server.fail(&path_of(1), ServerFault::Hold(50_000));
    let app = App::new(&server);
    app.download(&[1]);
    app.wait_held(50_000);
    assert_eq!(app.queue().seconds_left, None, "too early");
    if let Some(live) = app.sources.fields.queue.0.live.lock().as_mut() {
        live.speed.as_mut().unwrap().since -= Duration::from_secs(10);
    }
    let left = app.queue().seconds_left.unwrap();
    assert!((30..=60).contains(&left), "{left}");
    app.control(BookQueueControl::Stop);
    assert_eq!(app.queue().seconds_left, None, "stopped");
}

#[test]
fn the_next_start_keeps_the_queue_of_a_library_with_any_name() {
    let names = [
        (
            "\u{200f}\u{5e1}\u{5e4}\u{5e8}\u{5d9}\u{5dd}".to_owned(),
            "\u{5e1}\u{5e4}\u{5e8}\u{5d9}\u{5dd}",
        ),
        ("Old\tbooks\u{200b} ".to_owned(), "Old books"),
        ("a".repeat(5_000), &"a".repeat(1_990)),
        ("\u{200b}".to_owned(), "home"),
    ];
    for (name, shown) in names {
        let first = server(&[1]);
        first.fail(&path_of(1), ServerFault::Hold(10));
        let app = App::new(&first);
        *app.shelves.name.lock() = Some(name);
        app.download(&[1]);
        app.wait_held(10);
        let next = app.next_start(&server(&[1]));
        let end = next.wait_end();
        assert_eq!(end.added(), 1);
        assert!(end.libraries[0].name.starts_with(shown), "{end:?}");
        next.has_books(&home(), &[1]);
    }
}

#[test]
fn a_corrected_book_replaces_the_one_that_downloads_now() {
    let server = server(&[1, 5]);
    server.fail(&path_of(1), ServerFault::Hold(65_536));
    let app = App::new(&server);
    app.download(&[1]);
    app.wait_held(65_536);
    let corrected = BookEntry {
        epub: book(5).epub,
        ..book(1)
    };
    let sources = app.sources.sources();
    sources
        .start_downloads(SOURCE, &[corrected], &home())
        .unwrap();
    server.mend();
    let end = app.wait_end();
    assert_eq!((end.added(), end.done, end.total), (1, 200_000, 200_000));
    app.has_books(&home(), &[5]);
    assert!(!app.part(1).parent().unwrap().exists());
}

/// The user cancels while a book goes to its library, and asks for another one: it gets the same
/// number in the queue.
#[test]
fn a_book_after_a_cancel_is_not_the_one_that_goes_to_its_library() {
    let server = server(&[1, 2]);
    let app = App::new(&server);
    let (added, goes_on) = held_at(&app.shelves.after_add);
    app.download(&[1]);
    added.recv().unwrap();
    app.control(BookQueueControl::DismissAll);
    app.download(&[2]);
    assert_eq!(state_of(&app.queue(), 2), Some(QueuedBookState::Waiting));
    app.control(BookQueueControl::Dismiss(key(2)));
    assert_eq!(app.queue(), BookQueue::default());
    goes_on.send(()).unwrap();
    app.wait_no_worker();
    app.has_books(&home(), &[1]);
    app.has_no_files();
}

#[test]
fn a_stop_about_a_library_ends_with_its_last_book() {
    let faults = [
        (LibraryFault::OutOfReach, BookQueueStop::LibraryOutOfReach),
        (
            LibraryFault::LibraryDiskFull,
            BookQueueStop::LibraryDiskFull,
        ),
    ];
    for (fault, reason) in faults {
        let server = server(&[1, 2, 3]);
        server.fail(&path_of(1), ServerFault::Hold(0));
        let app = App::new(&server);
        let other = LibraryId("other".to_owned());
        app.shelves.fail(&home(), fault);
        app.download(&[1, 2]);
        app.download_to(&other, &[3]);
        server.mend();
        app.wait_stop(reason);
        app.control(BookQueueControl::Dismiss(key(1)));
        assert_eq!(app.queue().state, BookQueueState::Stopped(reason));
        app.control(BookQueueControl::Dismiss(key(2)));
        app.wait_end();
        app.has_books(&home(), &[]);
        app.has_books(&other, &[3]);
    }
}

#[test]
fn the_queue_goes_on_when_its_library_is_in_reach_again() {
    let server = server(&[1, 2]);
    let app = App::new(&server);
    app.shelves.away.store(true, Ordering::SeqCst);
    app.download(&[1, 2]);
    app.wait_stop(BookQueueStop::LibraryOutOfReach);
    app.shelves.away.store(false, Ordering::SeqCst);
    app.wait_end();
    app.has_books(&home(), &[1, 2]);
    assert_eq!(server.asked().len(), 2);
}

#[test]
fn a_library_that_stays_in_reach_and_fails_gets_no_try_after_try() {
    let server = server(&[1]);
    let app = App::new(&server);
    app.shelves.fail(&home(), LibraryFault::OutOfReach);
    app.download(&[1]);
    app.wait_stop(BookQueueStop::LibraryOutOfReach);
    for _ in 0..10 {
        let state = app.queue().state;
        assert_eq!(
            state,
            BookQueueState::Stopped(BookQueueStop::LibraryOutOfReach)
        );
    }
    app.has_books(&home(), &[]);
}

#[test]
fn a_file_without_a_queue_goes_away_at_its_first_read() {
    for bytes in [&b""[..], b"{\"continued\":1}\n", b"\"continued\"\n"] {
        let app = App::new(&server(&[]));
        std::fs::create_dir_all(app.folder()).unwrap();
        std::fs::write(app.folder().join("queue.jsonl"), bytes).unwrap();
        for _ in 0..3 {
            assert_eq!(app.queue(), BookQueue::default());
        }
        let names = std::fs::read_dir(app.folder()).unwrap().flatten();
        let names: Vec<_> = names.map(|e| e.file_name()).collect();
        assert!(!names.iter().any(|name| name == "queue.jsonl"), "{names:?}");
        assert!(names.len() <= 2, "one damaged file and the lock: {names:?}");
    }
}
