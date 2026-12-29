use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use ryn_api::calls::*;
use ryn_api::*;
use ryn_client::offline::{Offline, Queued};
use ryn_client::{Client, Host, Identity, NoAgent};
use ryn_core::config::Paths;
use ryn_core::{Core, MemorySecrets, Services};
use ryn_server::{LibraryLock, Server, ServerConfig};
use ryn_store::StepClock;

const COMMIT_FILE: &str = "compaction.commit";

fn core(paths: &Paths) -> Arc<Core> {
    let http = Arc::new(ryn_http::FakeHttp::new());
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

struct Stopper {
    core: Arc<Core>,
    calls: AtomicUsize,
    lose: Option<usize>,
}

impl Stopper {
    fn new(core: Arc<Core>, lose: Option<usize>) -> Stopper {
        Stopper {
            core,
            calls: AtomicUsize::new(0),
            lose,
        }
    }

    fn hook<T>(&self, f: impl FnOnce() -> ApiResult<T>) -> ApiResult<T> {
        let k = self.calls.fetch_add(1, Ordering::SeqCst);
        let result = f();
        if self.lose == Some(k) {
            return Err(ApiError::new(ErrorKind::Network, "the answer is lost"));
        }
        result
    }
}

fn logged<T>(_name: &str, f: impl FnOnce() -> T) -> T {
    f()
}

include!("../common/forward.rs");

struct Setup {
    _dir: tempfile::TempDir,
    dir: PathBuf,
    core: Arc<Core>,
    library: LibraryId,
    books: (BookId, BookId),
}

fn setup() -> Setup {
    let dir = tempfile::tempdir().unwrap();
    let paths = Paths::for_home(&dir.path().join("home"));
    let core = core(&paths);
    ryn_fixtures::calibre::write_standard_library(&paths.home.join("Calibre Library"));
    let library = core.import_calibre(None).unwrap().library.id;
    let rows = core.list_books(&library, &BookQuery::default()).unwrap();
    assert!(rows.len() >= 2, "the fixture has two books");
    Setup {
        dir: dir.path().to_owned(),
        _dir: dir,
        core,
        books: (rows[0].id, rows[1].id),
        library,
    }
}

fn offline_at(dir: &Path) -> Offline {
    let offline = Offline::new(dir.join("Offline"));
    offline.set_server(Some("server"));
    offline
}

fn status(library: &LibraryId, book: BookId) -> Queued {
    Queued::Status {
        library: library.clone(),
        book,
        status: Some(ReadingStatus::Read),
        at: None,
    }
}

fn undated(mut changes: Vec<Queued>) -> Vec<Queued> {
    for change in &mut changes {
        if let Queued::Status { at, .. } = change {
            *at = None;
        }
    }
    changes
}

#[test]
fn the_flush_gives_the_change_that_the_server_refused() {
    let s = setup();
    let (gone, kept) = s.books;
    let offline = offline_at(&s.dir);
    offline
        .queue_status(&s.library, gone, Some(ReadingStatus::Read))
        .unwrap();
    offline
        .queue_status(&s.library, kept, Some(ReadingStatus::Read))
        .unwrap();
    s.core.remove_book(&s.library, gone).unwrap();

    let server: &dyn Backend = &*s.core;
    offline.flush(server).unwrap();

    assert_eq!(
        undated(offline.take_refused().unwrap()),
        vec![status(&s.library, gone)]
    );
    assert!(
        offline.queued().is_empty(),
        "the refused change left the queue: {:?}",
        offline.queued()
    );
    assert_eq!(
        s.core.book(&s.library, kept).unwrap().row.status,
        Some(ReadingStatus::Read),
        "the change after the refused one reached the server"
    );
    offline.flush(server).unwrap();
    assert!(
        offline.take_refused().unwrap().is_empty(),
        "a second flush gives the refused change again"
    );
}

#[test]
fn a_refused_change_of_a_flush_that_stopped_comes_with_the_next_flush() {
    let s = setup();
    let (gone, kept) = s.books;
    let offline = offline_at(&s.dir);
    offline
        .queue_status(&s.library, gone, Some(ReadingStatus::Read))
        .unwrap();
    offline
        .queue_status(&s.library, kept, Some(ReadingStatus::Read))
        .unwrap();
    s.core.remove_book(&s.library, gone).unwrap();

    let first = Stopper::new(s.core.clone(), Some(1));
    assert_eq!(offline.flush(&first).unwrap_err().kind, ErrorKind::Network);
    assert_eq!(undated(offline.queued()), vec![status(&s.library, kept)]);

    let second = Stopper::new(s.core.clone(), None);
    offline.flush(&second).unwrap();
    assert_eq!(
        undated(offline.take_refused().unwrap()),
        vec![status(&s.library, gone)],
        "the change that the server refused before the network error is lost"
    );
    assert!(offline.queued().is_empty());
}

fn queue_note(s: &Setup, offline: &Offline) -> Annotation {
    let rows = s.core.list_books(&s.library, &BookQuery::default());
    let book = rows.unwrap().into_iter().find(|r| r.readable).unwrap().id;
    let detail = s.core.book(&s.library, book).unwrap();
    let file = s.core.book_file(&s.library, book).unwrap();
    offline
        .keep_book(&s.library, (&detail, 0), &file, false)
        .unwrap();
    let reader = offline.open_reader(&s.library, book).unwrap();
    let made = (0..reader.chapters.len() as u32)
        .find_map(|chapter| {
            let new = NewHighlight {
                chapter,
                start: 0,
                end: 20,
                color: HighlightColor::Yellow,
                note: Some("Written on the train.".into()),
            };
            offline.queue_highlight(&s.library, book, &new).ok()
        })
        .expect("a chapter with text");
    offline.close_reader(&s.library, book);
    made
}

fn flush_around_a_damaged_file(
    s: &Setup,
    offline: &Offline,
    file: &Path,
    damage: impl Fn(Option<&[u8]>) -> Vec<u8>,
) -> Arc<Core> {
    let paths = Paths::for_home(&s.dir.join("home"));
    let before = std::fs::read(file).ok();
    let waiting = || {
        let mut changes = offline.queued();
        changes.retain(|change| !matches!(change, Queued::Close { .. }));
        changes
    };
    let queued = waiting();
    std::fs::write(file, damage(before.as_deref())).unwrap();

    let stopped = offline.flush(&*core(&paths));

    assert!(stopped.is_err(), "the flush went on: {stopped:?}");
    assert_eq!(waiting(), queued, "a change left the queue");
    assert!(offline.take_refused().unwrap().is_empty());

    match before {
        Some(before) => std::fs::write(file, before).unwrap(),
        None => std::fs::remove_file(file).unwrap(),
    }
    let again = core(&paths);
    offline.flush(&*again).unwrap();
    assert!(offline.take_refused().unwrap().is_empty());
    assert!(offline.queued().is_empty());
    again
}

fn assert_note_arrived(s: &Setup, server: &Core, made: &Annotation) {
    let rows = server.list_books(&s.library, &BookQuery::default());
    let notes: Vec<Annotation> = rows
        .unwrap()
        .into_iter()
        .flat_map(|row| server.book(&s.library, row.id).unwrap().annotations)
        .filter(|a| a.id == made.id)
        .collect();
    assert_eq!(notes.len(), 1);
    assert_eq!(notes[0].note.as_deref(), Some("Written on the train."));
}

#[test]
fn a_change_waits_while_the_server_cannot_read_the_entry_of_its_library() {
    for lost_keys in [&["data_folder"][..], &["data_folder", "id"][..]] {
        let s = setup();
        let offline = offline_at(&s.dir);
        let made = queue_note(&s, &offline);
        let list = Paths::for_home(&s.dir.join("home")).registry_file();

        let server = flush_around_a_damaged_file(&s, &offline, &list, |bytes| {
            let mut list: serde_json::Value = serde_json::from_slice(bytes.unwrap()).unwrap();
            for entry in list["libraries"].as_array_mut().unwrap() {
                for key in lost_keys {
                    entry.as_object_mut().unwrap().remove(*key);
                }
            }
            serde_json::to_vec(&list).unwrap()
        });

        assert_note_arrived(&s, &server, &made);
    }
}

#[test]
fn a_change_waits_while_the_library_on_the_server_does_not_open() {
    let s = setup();
    let offline = offline_at(&s.dir);
    let made = queue_note(&s, &offline);
    let libraries = s.core.libraries().unwrap();
    let commit = libraries[0].data_folder.join("log").join(COMMIT_FILE);

    let server = flush_around_a_damaged_file(&s, &offline, &commit, |_| b"{".to_vec());

    assert_note_arrived(&s, &server, &made);
}

#[test]
fn a_saved_word_waits_while_my_words_on_the_server_does_not_open() {
    let s = setup();
    let offline = offline_at(&s.dir);
    s.core.save_word("umbral", &s.library, s.books.0).unwrap();
    offline
        .queue_word("forlornness", &s.library, s.books.0)
        .unwrap();
    let words = Paths::for_home(&s.dir.join("home")).words_folder();

    let server =
        flush_around_a_damaged_file(&s, &offline, &words.join("log").join(COMMIT_FILE), |_| {
            b"{".to_vec()
        });

    let saved = server.words_saved(&["forlornness".to_owned()]).unwrap();
    assert_eq!(saved, [true]);
}

struct Mac {
    _dir: tempfile::TempDir,
    paths: Paths,
    server: Arc<Server>,
    client: Client,
    secrets: Arc<MemorySecrets>,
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
        let server = Server::with_lock(
            core.clone(),
            StepClock::at(1_800_000_000_000, 1000),
            lock,
            name.to_owned(),
        )
        .unwrap();
        server.start().unwrap();
        let secrets = Arc::new(MemorySecrets::default());
        let client = client_of(&server, &secrets);
        Mac {
            _dir: dir,
            paths,
            server,
            client,
            secrets,
        }
    }

    fn start_another_process(&mut self) {
        self.client = client_of(&self.server, &self.secrets);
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

fn client_of(server: &Arc<Server>, secrets: &Arc<MemorySecrets>) -> Client {
    let core = server.core();
    Client::new(
        core.clone(),
        Host::InProcess(server.clone()),
        Identity {
            mac_id: core.device_id().to_owned(),
            mac_name: "Mac".to_owned(),
        },
        secrets.clone(),
        Arc::new(NoAgent),
    )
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
        StepClock::at(1_900_000_000_000, 1000),
        lock,
        "Mac A".into(),
    )
    .unwrap();
    again.start().unwrap();
    again
}

#[test]
fn the_client_names_each_refused_book_once_with_its_title() {
    let a = Mac::new("Mac A");
    let b = Mac::new("Mac B");
    ryn_fixtures::calibre::write_standard_library(&a.paths.home.join("Calibre Library"));
    let library = a.client.import_calibre(None).unwrap().library.id;
    let book = a
        .client
        .list_books(&library, &BookQuery::default())
        .unwrap()
        .into_iter()
        .find(|r| r.readable)
        .expect("the standard library has a readable book")
        .id;
    b.pair_with(&a, Level::Reading);
    let title = b.client.book(&library, book).unwrap().row.title;
    let address = a.address();
    a.server.release();

    b.client
        .set_status(&library, book, Some(ReadingStatus::Read))
        .unwrap();
    b.client.record_progress(&library, book, 80.0).unwrap();
    assert!(!b.client.pending_changes().unwrap().is_empty());

    let again = restart(&a, &address);
    again.core().remove_book(&library, book).unwrap();
    assert_eq!(
        b.client.check_connection().unwrap().state,
        LinkState::Connected
    );
    assert_eq!(
        b.client.pending_changes().unwrap(),
        PendingChanges::default()
    );

    assert_eq!(
        b.client.take_refused_books().unwrap(),
        vec![RefusedBook {
            library: library.clone(),
            book,
            title: Some(title),
        }]
    );
    assert!(
        b.client.take_refused_books().unwrap().is_empty(),
        "a second call gives the refused book again"
    );
}

#[test]
fn the_app_names_the_books_whose_changes_a_command_sent_and_the_other_mac_refused() {
    let a = Mac::new("Mac A");
    let mut b = Mac::new("Mac B");
    ryn_fixtures::calibre::write_standard_library(&a.paths.home.join("Calibre Library"));
    let library = a.client.import_calibre(None).unwrap().library.id;
    let rows = a
        .client
        .list_books(&library, &BookQuery::default())
        .unwrap();
    let (gone, kept) = (rows[0].id, rows[1].id);
    b.pair_with(&a, Level::Reading);
    let title = b.client.book(&library, gone).unwrap().row.title;
    let address = a.address();
    a.server.release();
    b.client
        .set_status(&library, gone, Some(ReadingStatus::Read))
        .unwrap();
    let again = restart(&a, &address);
    again.core().remove_book(&library, gone).unwrap();

    b.start_another_process();
    b.client
        .set_status(&library, kept, Some(ReadingStatus::Read))
        .unwrap();
    assert_eq!(
        b.client.pending_changes().unwrap(),
        PendingChanges::default()
    );

    b.start_another_process();
    b.client.check_connection().unwrap();
    assert_eq!(
        b.client.take_refused_books().unwrap(),
        vec![RefusedBook {
            library,
            book: gone,
            title: Some(title),
        }]
    );
    b.start_another_process();
    assert!(b.client.take_refused_books().unwrap().is_empty());
}

#[test]
fn a_page_turn_of_a_book_whose_file_does_not_open_holds_back_no_other_change() {
    type Damage = fn(&Path);
    let damages: [(&str, Damage); 2] = [
        ("damaged", |file| std::fs::write(file, b"no ZIP").unwrap()),
        ("gone", |file| std::fs::remove_file(file).unwrap()),
    ];
    for (name, damage) in damages {
        let s = setup();
        let rows = s.core.list_books(&s.library, &BookQuery::default());
        let rows = rows.unwrap();
        let unread = |row: &&BookRow| row.status != Some(ReadingStatus::Read);
        let mut unread = rows.iter().filter(unread);
        let read = unread.by_ref().find(|row| row.readable).unwrap().id;
        let other = unread.next().unwrap().id;
        let place = ReadingPosition {
            chapter: s.core.reader_book(&s.library, read).unwrap().chapters[0].clone(),
            offset: 7,
        };
        let offline = offline_at(&s.dir);
        offline.queue_position(&s.library, read, &place).unwrap();
        offline
            .queue_status(&s.library, other, Some(ReadingStatus::Read))
            .unwrap();
        let detail = s.core.book(&s.library, read).unwrap();
        let file = &detail.reading_epub().unwrap().path;
        let whole = std::fs::read(file).unwrap();
        damage(file);
        let server = core(&Paths::for_home(&s.dir.join("home")));

        let flushed = offline.flush(&*server);

        assert_eq!(
            server.book(&s.library, other).unwrap().row.status,
            Some(ReadingStatus::Read),
            "{name}: the status did not arrive: {flushed:?}"
        );
        flushed.unwrap();
        let refused = offline.take_refused().unwrap();
        assert!(refused.is_empty(), "{name}: {refused:?} was refused");
        assert!(offline.queued().is_empty(), "{name}: a change waits");
        std::fs::write(file, whole).unwrap();
        assert_eq!(
            server.reader_book(&s.library, read).unwrap().position,
            Some(place),
            "{name}: the place is lost"
        );
    }
}
