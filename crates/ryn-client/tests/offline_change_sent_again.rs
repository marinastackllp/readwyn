//! A change that this Mac queued offline, whose answer was lost, goes again at the next
//! flush. It must not write the old change over what the user changed on the other Mac
//! after the server stored the first send: the server applies each queued change once
//! (`docs/engine/server.md`, "When the server cannot be reached").

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use ryn_api::calls::*;
use ryn_api::*;
use ryn_client::offline::{Offline, OpenReading, Queued};
use ryn_core::config::Paths;
use ryn_core::{Core, MemorySecrets, Services};
use ryn_store::StepClock;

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

#[derive(Clone, Copy, Debug, PartialEq)]
enum Mode {
    None,
    /// The server does call k, then the answer is lost (a network error).
    AfterNet(usize),
}

/// The server, with a lost answer at one call.
struct Stopper {
    core: Arc<Core>,
    calls: AtomicUsize,
    mode: Mutex<Mode>,
}

impl Stopper {
    fn new(core: Arc<Core>, mode: Mode) -> Stopper {
        Stopper {
            core,
            calls: AtomicUsize::new(0),
            mode: Mutex::new(mode),
        }
    }

    fn hook<T>(&self, f: impl FnOnce() -> ApiResult<T>) -> ApiResult<T> {
        let k = self.calls.fetch_add(1, Ordering::SeqCst);
        let mode = *self.mode.lock().unwrap();
        let result = f();
        match mode {
            Mode::AfterNet(n) if n == k => {
                Err(ApiError::new(ErrorKind::Network, "the answer is lost"))
            }
            _ => result,
        }
    }
}

fn logged<T>(_name: &str, f: impl FnOnce() -> T) -> T {
    f()
}

include!("common/forward.rs");

fn offline_at(dir: &Path) -> Offline {
    let offline = Offline::new(dir.to_owned());
    offline.set_server(Some("server"));
    offline
}

fn note_on_server(core: &Core, library: &LibraryId, book: BookId, id: &str) -> Option<String> {
    core.book(library, book)
        .unwrap()
        .annotations
        .into_iter()
        .find(|a| a.id == id)
        .expect("the highlight is on the server")
        .note
}

#[test]
fn a_note_change_that_goes_again_keeps_a_newer_note() {
    let dir = tempfile::tempdir().unwrap();
    let paths = Paths::for_home(&dir.path().join("home"));
    let core = core(&paths);
    ryn_fixtures::calibre::write_standard_library(&paths.home.join("Calibre Library"));
    let library = core.import_calibre(None).unwrap().library.id;
    let book = core
        .list_books(&library, &BookQuery::default())
        .unwrap()
        .into_iter()
        .find(|r| r.readable)
        .unwrap()
        .id;
    // A highlight with a note, made on the iMac (the server).
    let made = (0..64)
        .find_map(|chapter| {
            core.create_highlight(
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
        })
        .expect("a chapter with text");

    // On the train, the MacBook cannot reach the iMac. In the book screen, the reader
    // rewrites the note: the change waits in the queue (`Offline::queue_update`).
    let offline_dir: PathBuf = dir.path().join("Offline");
    let offline = offline_at(&offline_dir);
    offline
        .queue_update(
            &library,
            book,
            &made.id,
            &HighlightChange::note(Some("Written on the train.".into())),
        )
        .unwrap();

    // The MacBook comes back. The flush sends the change, the server stores it, and the
    // answer is lost (the Wi-Fi drops again): the change stays in the queue.
    let call = offline
        .queued()
        .iter()
        .position(|change| matches!(change, Queued::Update { .. }))
        .expect("the change waits in the queue");
    let first = Stopper::new(core.clone(), Mode::AfterNet(call));
    assert_eq!(offline.flush(&first).unwrap_err().kind, ErrorKind::Network);
    assert_eq!(
        note_on_server(&core, &library, book, &made.id).as_deref(),
        Some("Written on the train."),
        "the server stored the change before the answer was lost"
    );

    // On the iMac, the reader sees the note from the train and finishes it.
    core.update_highlight(
        &library,
        book,
        &made.id,
        &HighlightChange::note(Some("Written on the train. Finished on the iMac.".into())),
    )
    .unwrap();

    // The MacBook reaches the iMac again, and the queue goes.
    offline
        .flush(&Stopper::new(core.clone(), Mode::None))
        .unwrap();
    assert!(offline.queued().is_empty());

    assert_eq!(
        note_on_server(&core, &library, book, &made.id).as_deref(),
        Some("Written on the train. Finished on the iMac."),
        "the flush sent the queued change of the note again after its answer was lost, and \
         it wrote the old note from the train over the note that the user wrote on the \
         other Mac after the server had stored the first send"
    );
}

#[test]
fn a_progress_that_goes_again_keeps_the_progress_of_the_other_mac() {
    let dir = tempfile::tempdir().unwrap();
    let paths = Paths::for_home(&dir.path().join("home"));
    let core = core(&paths);
    ryn_fixtures::calibre::write_standard_library(&paths.home.join("Calibre Library"));
    let library = core.import_calibre(None).unwrap().library.id;
    let book = core
        .list_books(&library, &BookQuery::default())
        .unwrap()
        .into_iter()
        .find(|r| r.readable)
        .unwrap()
        .id;

    // The MacBook read offline: its progress waits. The first flush stores it, and the
    // answer is lost.
    let offline = offline_at(&dir.path().join("Offline"));
    offline.queue_progress(&library, book, 20.0).unwrap();
    let first = Stopper::new(core.clone(), Mode::AfterNet(0));
    assert_eq!(offline.flush(&first).unwrap_err().kind, ErrorKind::Network);

    // The reader goes on with the book on the iMac.
    core.record_progress(&library, book, 70.0).unwrap();

    offline
        .flush(&Stopper::new(core.clone(), Mode::None))
        .unwrap();
    assert!(offline.queued().is_empty());
    assert_eq!(
        core.book(&library, book).unwrap().row.percent_read,
        Some(70.0),
        "the progress of the MacBook went again and moved the progress of the iMac back"
    );
}

/// A change that the client sent online and whose answer was lost waits in the queue
/// with the mark of that send (`Offline::queue_lost`): the flush does not apply it again.
#[test]
fn a_word_saved_online_whose_answer_was_lost_is_not_saved_again_after_its_removal() {
    let dir = tempfile::tempdir().unwrap();
    let paths = Paths::for_home(&dir.path().join("home"));
    let core = core(&paths);
    ryn_fixtures::calibre::write_standard_library(&paths.home.join("Calibre Library"));
    let library = core.import_calibre(None).unwrap().library.id;
    let book = core
        .list_books(&library, &BookQuery::default())
        .unwrap()
        .into_iter()
        .find(|r| r.readable)
        .unwrap()
        .id;
    let offline = offline_at(&dir.path().join("Offline"));
    let term = "forlornness";
    let change = Queued::Word {
        term: term.to_owned(),
        library: library.clone(),
        book,
    };

    // The save went out and the server stored it, but the answer was lost: the client
    // queues the change with the mark of the send.
    let mark = Offline::new_mark();
    core.send_queued(&mark, &change).unwrap();
    offline
        .queue_lost(&change, &mark, || offline.queue_word(term, &library, book))
        .unwrap();

    // On the iMac, the reader removes the word from My Words.
    core.remove_words(&[term.to_owned()]).unwrap();

    offline
        .flush(&Stopper::new(core.clone(), Mode::None))
        .unwrap();
    assert!(offline.queued().is_empty());
    assert_eq!(
        core.words_saved(&[term.to_owned()]).unwrap(),
        [false],
        "the word that the reader removed on the iMac came back"
    );
}

/// A page turn that the client sent online, whose answer was lost, waits in the queue with
/// the mark of that send. The queue function of a page turn (`Offline::queue_position`)
/// first queues the close of the reading on the server, with a new mark. The server
/// applied the page turn: the flush must not apply it a second time over the place where
/// the reader stopped on the iMac since, also after the close.
#[test]
fn a_page_turn_sent_online_whose_answer_was_lost_does_not_move_the_place_back() {
    let dir = tempfile::tempdir().unwrap();
    let paths = Paths::for_home(&dir.path().join("home"));
    let core = core(&paths);
    ryn_fixtures::calibre::write_standard_library(&paths.home.join("Calibre Library"));
    let library = core.import_calibre(None).unwrap().library.id;
    let book = core
        .list_books(&library, &BookQuery::default())
        .unwrap()
        .into_iter()
        .find(|r| r.readable)
        .unwrap()
        .id;
    let reader = core.open_reader(&library, book).unwrap();
    core.close_reader(&library, book).unwrap();
    assert!(reader.chapters.len() >= 2, "the book has two chapters");
    let on_the_macbook = ReadingPosition {
        chapter: reader.chapters[0].clone(),
        offset: 10,
    };
    let on_the_imac = ReadingPosition {
        chapter: reader.chapters.last().unwrap().clone(),
        offset: 1,
    };

    // The MacBook reads the book online from the iMac.
    let offline_dir: PathBuf = dir.path().join("Offline");
    let offline = offline_at(&offline_dir);
    let ebook = OpenReading {
        comic: false,
        private: false,
    };
    offline.opened_on_server(&library, book, ebook);

    // A page turn goes out as `Client::set_reading_position` sends it to another Mac: with
    // a mark. The iMac stores it, and the answer is lost. The client queues the change
    // with the mark of the send, through the queue function of a page turn.
    let change = Queued::Position {
        library: library.clone(),
        book,
        position: on_the_macbook.clone(),
        at: None,
    };
    let mark = Offline::new_mark();
    core.send_queued(&mark, &change).unwrap();
    offline
        .queue_lost(&change, &mark, || {
            offline.queue_position(&library, book, &on_the_macbook)
        })
        .unwrap();
    assert!(
        offline
            .queued()
            .iter()
            .any(|queued| matches!(queued, Queued::Position { .. })),
        "the page turn waits in the queue"
    );

    // The reader goes on with the book on the iMac, far into it.
    core.set_reading_position(&library, book, &on_the_imac)
        .unwrap();
    let percent_on_the_imac = core.book(&library, book).unwrap().row.percent_read;
    assert_eq!(
        core.open_position(&library, book).unwrap(),
        Some(on_the_imac.clone())
    );

    // The MacBook reaches the iMac again, and the queue goes.
    offline
        .flush(&Stopper::new(core.clone(), Mode::None))
        .unwrap();
    assert!(offline.queued().is_empty());

    assert_eq!(
        core.open_position(&library, book).unwrap(),
        Some(on_the_imac),
        "the page turn of the MacBook, which the iMac had already stored, was applied a \
         second time after the queued close of the reading, over the place where the \
         reader stopped on the iMac since"
    );
    assert_eq!(
        core.book(&library, book).unwrap().row.percent_read,
        percent_on_the_imac,
        "the progress of the iMac went back to the progress of the old place"
    );
}
