use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use ryn_api::calls::*;
use ryn_api::*;
use ryn_client::offline::{Offline, Queued};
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
    LoseAnswerOf(usize),
}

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
            Mode::LoseAnswerOf(n) if n == k => {
                Err(ApiError::new(ErrorKind::Network, "the answer is lost"))
            }
            _ => result,
        }
    }
}

fn logged<T>(_name: &str, f: impl FnOnce() -> T) -> T {
    f()
}

include!("../common/forward.rs");

fn offline_at(dir: &Path) -> Offline {
    let offline = Offline::new(dir.to_owned());
    offline.set_server(Some("server"));
    offline
}

#[test]
fn a_highlight_sent_again_keeps_the_note_of_the_other_mac() {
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
    let offline_dir: PathBuf = dir.path().join("Offline");
    let offline = offline_at(&offline_dir);

    let detail = core.book(&library, book).unwrap();
    let file = core.book_file(&library, book).unwrap();
    offline
        .keep_book(&library, (&detail, 0), &file, false)
        .unwrap();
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
    offline.close_reader(&library, book);

    let call = offline
        .queued()
        .iter()
        .position(|change| matches!(change, Queued::Highlight { .. }))
        .expect("the highlight waits in the queue");
    let first = Stopper::new(core.clone(), Mode::LoseAnswerOf(call));
    assert_eq!(offline.flush(&first).unwrap_err().kind, ErrorKind::Network);
    assert!(
        core.book(&library, book)
            .unwrap()
            .annotations
            .iter()
            .any(|a| a.id == local.id),
        "the server stored the highlight before the answer was lost"
    );

    core.update_highlight(
        &library,
        book,
        &local.id,
        &HighlightChange {
            note: Some(Some("Written on the iMac".into())),
            color: Some(HighlightColor::Green),
            ..HighlightChange::default()
        },
    )
    .unwrap();

    offline
        .flush(&Stopper::new(core.clone(), Mode::None))
        .unwrap();
    assert!(offline.queued().is_empty());

    let annotations = core.book(&library, book).unwrap().annotations;
    let stored = annotations
        .iter()
        .find(|a| a.id == local.id)
        .expect("the highlight is on the server");
    assert_eq!(
        stored.note.as_deref(),
        Some("Written on the iMac"),
        "the flush sent the offline highlight again with restore_highlight, and it \
         replaced the note that the user wrote on the other Mac after the server stored it"
    );
    assert_eq!(
        stored.color,
        HighlightColor::Green,
        "the highlight sent again took back its old colour"
    );
}
