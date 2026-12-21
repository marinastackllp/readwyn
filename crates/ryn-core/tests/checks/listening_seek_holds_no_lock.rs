//! A control of the player bar does not hold the state of listening across its call of
//! the narrator. A seek, a step forward, or a step back loads a chapter through a
//! `Fetch`: a read of the book file, or a call over the network for a book of another
//! Mac. Meanwhile the poll of the player bar (`listen_state`) still answers, and a stop
//! still stops the sound at once.
//!
//! The test gives listening a `Fetch` that does not finish for the chapter of a seek, as
//! a server that stalls.

#[path = "../support/mod.rs"]
mod support;

use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, mpsc};
use std::time::{Duration, Instant};

use ryn_api::calls::*;
use ryn_api::{
    BookId, ListenControl, ListenRequest, ListenSource, ListenStart, ListenState, ListenStatus,
    ReadingPosition,
};
use ryn_core::Core;
use ryn_core::listening::Fetch;
use ryn_tts::TtsError;
use ryn_tts::engine::Synth;
use ryn_tts::output::{Manual, Output, Playing};
use support::Env;

const PIRANESI: BookId = BookId(7);
/// The name of the thread that seeks: only its chapter load stalls.
const SEEK: &str = "test seek";
const LONG: Duration = Duration::from_secs(10);

/// A voice that says each text as 0.2 s of sound.
struct FakeVoice;

impl Synth for FakeVoice {
    fn speak(&mut self, _text: &str) -> Result<Vec<f32>, TtsError> {
        Ok(vec![0.2; 4800])
    }
}

/// A [`Manual`] output that tells whether it is paused.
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

/// A listening that plays, and a seek whose chapter load stalls until `release` gets a
/// message.
struct Stalled {
    core: &'static Core,
    output: Arc<Watched>,
    release: mpsc::Sender<()>,
    seek_done: mpsc::Receiver<()>,
    _dir: tempfile::TempDir,
}

fn stalled_seek() -> Stalled {
    let env = Env::new();
    let lib = env.imported();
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
    // Chapters after the end of the book: the narrator never loads them on its own,
    // because it stops at the first chapter that is not there.
    let mut chapters = book.chapters.clone();
    let count = chapters.len();
    let far = count + 10;
    chapters.extend((count..=far).map(|i| format!("after-{i}.xhtml")));
    let request = ListenRequest {
        source: source.clone(),
        from: ReadingPosition {
            chapter: book.chapters[0].clone(),
            offset: 0,
        },
        word: false,
        chapters: chapters.clone(),
        language: book.language,
    };

    let base = env.core.local_fetch(&source).unwrap();
    let (entered_tx, entered_rx) = mpsc::channel::<()>();
    let (release_tx, release_rx) = mpsc::channel::<()>();
    let entered = Mutex::new(entered_tx);
    let release = Mutex::new(release_rx);
    let fetch: Fetch = Arc::new(move |index| {
        if index as usize == far && std::thread::current().name() == Some(SEEK) {
            let _ = entered.lock().unwrap().send(());
            let _ = release.lock().unwrap().recv();
        }
        base(index)
    });
    // If the test fails, the threads of the seek may never end: they get a core that
    // lives for the rest of the test process.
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
            let _ = core.listen_control(&ListenControl::Seek(place));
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
        _dir: dir,
    }
}

/// Runs `call` on a thread of its own. `None` if it gives no answer in [`LONG`].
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
    // A pause and a stop come while the seek loads its chapter.
    let (pause_tx, pause_done) = mpsc::channel();
    std::thread::spawn(move || {
        let _ = core.listen_control(&ListenControl::Pause);
        let _ = pause_tx.send(());
    });
    let (stop_tx, stop_done) = mpsc::channel();
    std::thread::spawn(move || {
        let _ = core.listen_control(&ListenControl::Stop);
        let _ = stop_tx.send(());
    });
    // The state says Off, and the sound stops, before the seek ends.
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
    // The seek and the pause of the stopped narrator leave the output as the stop left
    // it: empty and not paused, for the next listening.
    std::thread::sleep(Duration::from_millis(200));
    assert!(s.output.queued().is_empty());
    assert!(!s.output.paused.load(Ordering::SeqCst));
    assert_eq!(core.listen_state().unwrap().status, ListenStatus::Off);
}
