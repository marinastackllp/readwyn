//! The flush of the offline queue against the business logic of a server, with a stop
//! at a chosen call: the app stops, or the answer of the server is lost.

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
    /// The server does call k, then the app stops before it hears the answer.
    After(usize),
    /// The server does call k, then the answer is lost (a network error).
    AfterNet(usize),
}

/// The server, with a stop at one call.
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
            Mode::After(n) if n == k => panic!("the app stops after call {k}"),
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

/// A server with the standard library, and this Mac with a highlight and a note on it
/// made offline in the kept copy of a book.
struct Setup {
    _dir: tempfile::TempDir,
    core: Arc<Core>,
    library: LibraryId,
    book: BookId,
    offline_dir: PathBuf,
    local: Annotation,
    before: usize,
}

fn setup() -> Setup {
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
    let before = core.book(&library, book).unwrap().annotations.len();
    let offline_dir = dir.path().join("Offline");
    let offline = offline_at(&offline_dir);
    let detail = core.book(&library, book).unwrap();
    let file = core.book_file(&library, book).unwrap();
    offline.keep_book(&library, &detail, &file, false).unwrap();
    let reader = offline.open_reader(&library, book).unwrap();
    let local = (0..reader.chapters.len() as u32)
        .find_map(|chapter| {
            let new = NewHighlight {
                chapter,
                start: 0,
                end: 20,
                color: HighlightColor::Yellow,
                note: None,
            };
            offline.queue_highlight(&library, book, &new).ok()
        })
        .expect("a chapter with text");
    offline
        .queue_update(
            &library,
            book,
            &local.id,
            &HighlightChange::both(Some("A note".into()), HighlightColor::Blue),
        )
        .unwrap();
    offline.close_reader(&library, book);
    Setup {
        _dir: dir,
        core,
        library,
        book,
        offline_dir,
        local,
        before,
    }
}

/// The highlight reaches the server, and then the first flush stops in `mode`. The
/// second flush runs through: the server has the highlight once, with its note.
fn made_once(mode: Mode) {
    let s = setup();
    let first = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        offline_at(&s.offline_dir).flush(&Stopper::new(s.core.clone(), mode))
    }));
    match mode {
        Mode::AfterNet(_) => assert_eq!(first.unwrap().unwrap_err().kind, ErrorKind::Network),
        _ => assert!(first.is_err()),
    }
    let offline = offline_at(&s.offline_dir);
    offline
        .flush(&Stopper::new(s.core.clone(), Mode::None))
        .unwrap();
    assert!(offline.queued().is_empty());
    let annotations = s.core.book(&s.library, s.book).unwrap().annotations;
    assert_eq!(annotations.len(), s.before + 1, "{annotations:#?}");
    let made = annotations
        .iter()
        .find(|a| a.text == s.local.text)
        .expect("the highlight");
    assert_eq!(made.note.as_deref(), Some("A note"));
    assert_eq!(made.color, HighlightColor::Blue);
}

#[test]
fn a_highlight_whose_answer_was_lost_is_made_once() {
    made_once(Mode::AfterNet(0));
}

#[test]
fn a_highlight_made_before_the_app_stopped_is_made_once() {
    made_once(Mode::After(0));
}

/// The flush ends the reading of a book whose reader stays open, and opens it on the
/// server again; if that open fails (a second drop right after the flush), the next
/// flush opens it.
#[test]
fn a_reading_that_did_not_open_again_opens_at_the_next_flush() {
    let s = setup();
    let offline = offline_at(&s.offline_dir);
    // Clear the highlight and the note of the setup.
    offline
        .flush(&Stopper::new(s.core.clone(), Mode::None))
        .unwrap();
    let reader = s.core.open_reader(&s.library, s.book).unwrap();
    let ebook = OpenReading {
        comic: false,
        private: false,
    };
    offline.opened_on_server(&s.library, s.book, ebook);
    // One page waits: the close of the reading goes before it.
    offline
        .queue_position(
            &s.library,
            s.book,
            &ReadingPosition {
                chapter: reader.chapters[0].clone(),
                offset: 4,
            },
        )
        .unwrap();
    // Calls: the close (0), the page (1), the open again (2), whose answer is lost.
    let first = Stopper::new(s.core.clone(), Mode::AfterNet(2));
    offline.flush(&first).unwrap();
    assert_eq!(first.calls.load(Ordering::SeqCst), 3);
    let second = Stopper::new(s.core.clone(), Mode::None);
    offline.flush(&second).unwrap();
    assert_eq!(
        second.calls.load(Ordering::SeqCst),
        1,
        "the second flush opens the reading again"
    );
    let third = Stopper::new(s.core.clone(), Mode::None);
    offline.flush(&third).unwrap();
    assert_eq!(third.calls.load(Ordering::SeqCst), 0);
}

/// A bookmark made in the kept copy reaches the server once, also if the answer of the
/// server is lost. The copy opens with it while it waits.
#[test]
fn a_bookmark_made_offline_reaches_the_server_once() {
    let s = setup();
    let offline = offline_at(&s.offline_dir);
    let reader = offline.open_reader(&s.library, s.book).unwrap();
    let position = ReadingPosition {
        chapter: reader.chapters[0].clone(),
        offset: 0,
    };
    let made = offline
        .queue_bookmark(&s.library, s.book, &position)
        .unwrap();
    let gone = offline
        .queue_bookmark(
            &s.library,
            s.book,
            &ReadingPosition {
                chapter: reader.chapters[0].clone(),
                offset: 1,
            },
        )
        .unwrap();
    offline
        .queue_bookmark_removal(&s.library, s.book, &gone.id)
        .unwrap();
    assert_eq!(offline.pending().bookmarks, 1);
    offline.close_reader(&s.library, s.book);
    let again = offline.open_reader(&s.library, s.book).unwrap();
    assert_eq!(again.bookmarks, std::slice::from_ref(&made));
    offline.close_reader(&s.library, s.book);
    // Each change of the queue is one call. The answer of the bookmark is lost, and the
    // second flush sends it again.
    let call = offline
        .queued()
        .iter()
        .position(|change| matches!(change, Queued::Bookmark { .. }))
        .unwrap();
    let first = Stopper::new(s.core.clone(), Mode::AfterNet(call));
    assert_eq!(offline.flush(&first).unwrap_err().kind, ErrorKind::Network);
    assert_eq!(
        s.core.book(&s.library, s.book).unwrap().bookmarks,
        std::slice::from_ref(&made)
    );
    let second = Stopper::new(s.core.clone(), Mode::None);
    offline.flush(&second).unwrap();
    assert_eq!(s.core.book(&s.library, s.book).unwrap().bookmarks, [made]);
    assert_eq!(offline.pending(), PendingChanges::default());
}
