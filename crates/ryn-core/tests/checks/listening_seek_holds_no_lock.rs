use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, mpsc};
use std::time::{Duration, Instant};

use crate::support::{Env, control};
use ryn_api::calls::*;
use ryn_api::{
    BookId, ListenControl, ListenRequest, ListenSource, ListenStart, ListenState, ListenStatus,
    ListenTurn, ListenVoice, ReadingPosition,
};
use ryn_core::Core;
use ryn_core::listening::Fetch;
use ryn_tts::TtsError;
use ryn_tts::engine::Synth;
use ryn_tts::output::{Manual, Output, Playing};

const PIRANESI: BookId = BookId(7);
const SEEK: &str = "test seek";
const LONG: Duration = Duration::from_secs(10);

struct FakeVoice;

impl Synth for FakeVoice {
    fn speak(&mut self, _text: &str) -> Result<Vec<f32>, TtsError> {
        Ok(vec![0.2; 4800])
    }
}

struct Watched {
    inner: Manual,
    paused: AtomicBool,
}

impl Output for Watched {
    fn rate(&self) -> u32 {
        self.inner.rate()
    }
    fn push(&self, id: u64, samples: Vec<f32>) {
        self.inner.push(id, samples);
    }
    fn clear(&self) {
        self.inner.clear();
    }
    fn set_paused(&self, paused: bool) {
        self.paused.store(paused, Ordering::SeqCst);
        self.inner.set_paused(paused);
    }
    fn playing(&self) -> Option<Playing> {
        self.inner.playing()
    }
    fn queued(&self) -> Vec<u64> {
        self.inner.queued()
    }
}

struct Stalled {
    core: &'static Core,
    output: Arc<Watched>,
    release: mpsc::Sender<()>,
    seek_done: mpsc::Receiver<()>,
    held_by_narrator: Arc<()>,
    _dir: tempfile::TempDir,
}

fn stalled_seek() -> Stalled {
    let env = Env::new();
    let lib = env.imported_books(&[PIRANESI]);
    let output = Arc::new(Watched {
        inner: Manual::new(24_000),
        paused: AtomicBool::new(false),
    });
    env.core.set_listening_parts(
        output.clone(),
        Arc::new(|_folder: &Path, _spec| Ok(Box::new(FakeVoice) as Box<dyn Synth>)),
    );
    let folder = env.paths.voices_folder().join("natural");
    std::fs::create_dir_all(&folder).unwrap();
    let stamp = ryn_tts::catalog::pack("natural").unwrap().stamp();
    std::fs::write(folder.join("ready"), stamp).unwrap();

    let book = env.core.open_reader(&lib, PIRANESI).unwrap();
    let source = ListenSource::Book {
        library: lib.clone(),
        book: PIRANESI,
    };
    // Chapters after the end of the book: the narrator never loads them on its own.
    let mut chapters = book.chapters.clone();
    let count = chapters.len();
    let far = count + 10;
    chapters.extend((count..=far).map(|i| format!("after-{i}.xhtml")));
    let request = ListenRequest {
        listening: ListenTurn::begin().listening,
        source: source.clone(),
        from: ReadingPosition {
            chapter: book.chapters[0].clone(),
            offset: 0,
        },
        word: false,
        chapters: chapters.clone(),
        language: book.language,
        voice: ListenVoice::OfBook,
        paused: false,
    };

    let base = env.core.local_fetch(&source).unwrap();
    let (entered_tx, entered_rx) = mpsc::channel::<()>();
    let (release_tx, release_rx) = mpsc::channel::<()>();
    let entered = Mutex::new(entered_tx);
    let release = Mutex::new(release_rx);
    let held_by_narrator = Arc::new(());
    let held = held_by_narrator.clone();
    let fetch: Fetch = Arc::new(move |index| {
        let _held = &held;
        if index as usize == far && std::thread::current().name() == Some(SEEK) {
            let _ = entered.lock().unwrap().send(());
            let _ = release.lock().unwrap().recv();
        }
        base(index)
    });
    // If the test fails, the threads of the seek may never end, so their core must not be dropped.
    let Env { dir, core, .. } = env;
    let core: &'static Core = Box::leak(Box::new(core));
    assert!(matches!(
        core.listen_with(&request, fetch, None, None).unwrap(),
        ListenStart::Started(_)
    ));
    let start = Instant::now();
    while core.listen_state().unwrap().status != ListenStatus::Playing {
        assert!(start.elapsed() < LONG, "playing");
        std::thread::sleep(Duration::from_millis(10));
    }

    let (done_tx, seek_done) = mpsc::channel();
    let place = ReadingPosition {
        chapter: chapters[far].clone(),
        offset: 0,
    };
    std::thread::Builder::new()
        .name(SEEK.to_owned())
        .spawn(move || {
            let _ = control(core, &ListenControl::Seek(place));
            let _ = done_tx.send(());
        })
        .unwrap();
    entered_rx
        .recv_timeout(LONG)
        .expect("the seek loads its chapter");
    Stalled {
        core,
        output,
        release: release_tx,
        seek_done,
        held_by_narrator,
        _dir: dir,
    }
}

fn within<T: Send + 'static>(call: impl FnOnce() -> T + Send + 'static) -> Option<T> {
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let _ = tx.send(call());
    });
    rx.recv_timeout(LONG).ok()
}

#[test]
fn the_state_of_listening_answers_while_a_seek_loads_its_chapter() {
    let s = stalled_seek();
    let core = s.core;
    let state: Option<ListenState> = within(move || core.listen_state().unwrap());
    let _ = s.release.send(());
    let state = state.expect("listen_state waited for the seek");
    assert_eq!(state.status, ListenStatus::Playing);
    s.seek_done.recv_timeout(LONG).expect("the seek ends");
}

#[test]
fn a_stop_during_a_seek_stops_the_sound_at_once_and_leaves_the_output_unpaused() {
    let s = stalled_seek();
    let core = s.core;
    assert!(!s.output.queued().is_empty(), "the sound plays");
    let (pause_tx, pause_done) = mpsc::channel();
    std::thread::spawn(move || {
        let _ = control(core, &ListenControl::Pause);
        let _ = pause_tx.send(());
    });
    let (stop_tx, stop_done) = mpsc::channel();
    std::thread::spawn(move || {
        let _ = control(core, &ListenControl::Stop);
        let _ = stop_tx.send(());
    });
    let start = Instant::now();
    let quiet = loop {
        let off = within(move || core.listen_state().unwrap().status == ListenStatus::Off);
        if off == Some(true) && s.output.queued().is_empty() {
            break true;
        }
        if off.is_none() || start.elapsed() > LONG {
            break false;
        }
        std::thread::sleep(Duration::from_millis(10));
    };
    let _ = s.release.send(());
    assert!(quiet, "the stop waited for the seek");
    s.seek_done.recv_timeout(LONG).expect("the seek ends");
    stop_done.recv_timeout(LONG).expect("the stop ends");
    pause_done.recv_timeout(LONG).expect("the pause ends");
    let start = Instant::now();
    while Arc::strong_count(&s.held_by_narrator) > 1 {
        assert!(start.elapsed() < LONG, "the narrator ends");
        std::thread::sleep(Duration::from_millis(1));
    }
    assert!(s.output.queued().is_empty());
    assert!(!s.output.paused.load(Ordering::SeqCst));
    assert_eq!(core.listen_state().unwrap().status, ListenStatus::Off);
}
