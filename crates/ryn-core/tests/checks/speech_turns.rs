//! The core lives for the rest of the test process: the speech that a failed test leaves never
//! ends.

use crate::support;

use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, mpsc};
use std::time::{Duration, Instant};

use crate::support::Env;
use ryn_api::calls::*;
use ryn_api::{BookEdit, BookId, WordBook};
use ryn_core::{Core, Services};
use ryn_speech::{FakeSpeaker, Speaker, Voice};
use ryn_store::{Clock, StepClock};
use ryn_tts::TtsError;
use ryn_tts::engine::Synth;
use ryn_tts::output::{Manual, Output};

const PIRANESI: BookId = BookId(7);
const ARAM: BookId = BookId(9);
const LONG: Duration = Duration::from_secs(10);

struct FakeVoice;

impl Synth for FakeVoice {
    fn speak(&mut self, _text: &str) -> Result<Vec<f32>, TtsError> {
        Ok(vec![0.2; 4800])
    }
}

fn fake_voice() -> ryn_core::listening::VoiceMaker {
    Arc::new(|_folder: &Path, _spec| Ok(Box::new(FakeVoice) as Box<dyn Synth>))
}

#[derive(Default)]
struct Gate {
    closed: AtomicBool,
    reached: AtomicBool,
}

impl Gate {
    fn pass(&self) {
        while self.closed.load(Ordering::SeqCst) {
            self.reached.store(true, Ordering::SeqCst);
            std::thread::sleep(Duration::from_millis(5));
        }
    }
}

struct GatedSpeaker {
    gate: Arc<Gate>,
    fake: Arc<FakeSpeaker>,
}

impl Speaker for GatedSpeaker {
    fn voices(&self) -> Vec<Voice> {
        self.fake.voices()
    }

    fn voice_for(&self, language: &str) -> Option<Voice> {
        self.gate.pass();
        self.fake.voice_for(language)
    }

    fn default_language(&self) -> Option<String> {
        self.fake.default_language()
    }

    fn start(&self, text: &str, voice: Option<&str>) {
        self.fake.start(text, voice);
    }

    fn stop(&self) {
        self.fake.stop();
    }

    fn is_speaking(&self) -> bool {
        self.fake.is_speaking()
    }
}

fn tamil_speaker() -> Arc<FakeSpeaker> {
    Arc::new(FakeSpeaker::new(&[("ta-IN.Vani", "ta-IN")], "en-US"))
}

fn speech_core(
    output: Arc<Manual>,
    maker: ryn_core::listening::VoiceMaker,
) -> (&'static Core, WordBook) {
    speech_core_with(
        output,
        maker,
        Arc::new(ryn_store::SystemClock),
        tamil_speaker(),
    )
}

fn speech_core_with(
    output: Arc<Manual>,
    maker: ryn_core::listening::VoiceMaker,
    clock: Arc<dyn Clock>,
    speaker: Arc<dyn Speaker>,
) -> (&'static Core, WordBook) {
    let mut env = Env::new();
    env.core = Core::new(
        env.paths.clone(),
        Services {
            clock,
            secrets: env.secrets.clone(),
            http: env.http.clone(),
            metadata_sources: Vec::new(),
            sync_services: Vec::new(),
            dictionaries: ryn_dict::Dictionaries::default(),
            speaker,
        },
    )
    .unwrap();
    let lib = env.imported_books(&[PIRANESI, ARAM]);
    env.core.set_listening_parts(output, maker);
    let folder = env.paths.voices_folder().join("natural");
    std::fs::create_dir_all(&folder).unwrap();
    let stamp = ryn_tts::catalog::pack("natural").unwrap().stamp();
    std::fs::write(folder.join("ready"), stamp).unwrap();
    let env: &'static Env = Box::leak(Box::new(env));
    (
        &env.core,
        WordBook {
            library: lib,
            book: PIRANESI,
        },
    )
}

fn in_thread(speech: impl FnOnce() + Send + 'static) -> mpsc::Receiver<()> {
    let (done, ended) = mpsc::channel();
    std::thread::spawn(move || {
        speech();
        let _ = done.send(());
    });
    ended
}

fn until(what: &str, mut done: impl FnMut() -> bool) {
    let start = Instant::now();
    while !done() {
        assert!(start.elapsed() < LONG, "{what}");
        std::thread::sleep(Duration::from_millis(10));
    }
}

#[test]
fn a_stop_while_the_voice_loads_stops_the_speech_of_the_term() {
    let output = Arc::new(Manual::new(24_000));
    let loading = Arc::new(AtomicBool::new(false));
    let release = Arc::new(AtomicBool::new(false));
    let (l, r) = (loading.clone(), release.clone());
    let (core, book) = speech_core(
        output.clone(),
        Arc::new(move |_folder: &Path, _spec| {
            l.store(true, Ordering::SeqCst);
            while !r.load(Ordering::SeqCst) {
                std::thread::sleep(Duration::from_millis(5));
            }
            Ok(Box::new(FakeVoice) as Box<dyn Synth>)
        }),
    );
    let ended = in_thread(move || core.speak("forlorn", Some(&book)).unwrap());
    until("the voice loads", || loading.load(Ordering::SeqCst));
    core.stop_speaking().unwrap();
    release.store(true, Ordering::SeqCst);
    assert!(
        ended.recv_timeout(LONG).is_ok(),
        "the speech of the term goes on after the stop"
    );
    assert!(output.queued().is_empty(), "{:?}", output.queued());
}

#[test]
fn a_new_term_or_sample_replaces_the_one_that_plays() {
    let output = Arc::new(Manual::new(24_000));
    let (core, book) = speech_core(output.clone(), fake_voice());
    let term = book.clone();
    let first = in_thread(move || core.speak("forlorn", Some(&term)).unwrap());
    until("the first term plays", || output.queued().len() == 1);
    let playing = output.queued()[0];

    let term = book.clone();
    let second = in_thread(move || core.speak("vestibule", Some(&term)).unwrap());
    assert!(first.recv_timeout(LONG).is_ok(), "the first term goes on");
    until("the second term plays", || {
        output.queued().iter().any(|id| *id != playing)
    });
    let queued = output.queued();
    assert_eq!(queued.len(), 1, "{queued:?}");
    let playing = queued[0];

    let sample = in_thread(move || core.play_voice_sample("natural-heart").unwrap());
    assert!(second.recv_timeout(LONG).is_ok(), "the second term goes on");
    until("the sample plays", || {
        output.queued().iter().any(|id| *id != playing)
    });
    assert_eq!(output.queued().len(), 1, "{:?}", output.queued());

    core.stop_speaking().unwrap();
    assert!(sample.recv_timeout(LONG).is_ok(), "the sample goes on");
    assert!(output.queued().is_empty(), "{:?}", output.queued());
}

#[test]
fn a_word_of_a_book_with_the_system_voice_speaks_in_the_system_voice() {
    let output = Arc::new(Manual::new(24_000));
    let speaker = tamil_speaker();
    let (core, book) = speech_core_with(
        output.clone(),
        fake_voice(),
        Arc::new(ryn_store::SystemClock),
        speaker.clone(),
    );
    let edit = BookEdit {
        voice: Some(Some("en".into())),
        ..BookEdit::default()
    };
    core.edit_details(&book.library, book.book, &edit).unwrap();
    let ended = in_thread(move || core.speak("forlorn", Some(&book)).unwrap());
    until("a voice speaks", || {
        !speaker.started().is_empty() || !output.queued().is_empty()
    });
    assert_eq!(speaker.started(), [("forlorn".to_owned(), None)]);
    assert!(output.queued().is_empty(), "{:?}", output.queued());
    speaker.finish();
    assert!(ended.recv_timeout(LONG).is_ok(), "the speech goes on");
}

#[test]
fn a_stop_while_the_voice_of_the_book_is_looked_up_stops_the_speech() {
    let output = Arc::new(Manual::new(24_000));
    let clock = StepClock::at(support::START, 1000);
    let (core, book) =
        speech_core_with(output.clone(), fake_voice(), clock.clone(), tamil_speaker());
    // The first speech of an imported book stores its voice, and the store asks the clock.
    clock.hold();
    let ended = in_thread(move || core.speak("forlorn", Some(&book)).unwrap());
    until("the voice is looked up", || clock.a_read_waited());
    core.stop_speaking().unwrap();
    clock.release();
    until("the speech ends or sounds", || {
        ended.try_recv().is_ok() || !output.queued().is_empty()
    });
    assert!(output.queued().is_empty(), "{:?}", output.queued());
}

#[test]
fn a_stop_while_the_system_looks_for_a_voice_stops_the_speech() {
    let gate = Arc::new(Gate::default());
    let fake = tamil_speaker();
    let (core, book) = speech_core_with(
        Arc::new(Manual::new(24_000)),
        fake_voice(),
        Arc::new(ryn_store::SystemClock),
        Arc::new(GatedSpeaker {
            gate: gate.clone(),
            fake: fake.clone(),
        }),
    );
    let aram = WordBook { book: ARAM, ..book };
    gate.closed.store(true, Ordering::SeqCst);
    let ended = in_thread(move || core.speak("அறம்", Some(&aram)).unwrap());
    until("the system looks for a voice", || {
        gate.reached.load(Ordering::SeqCst)
    });
    core.stop_speaking().unwrap();
    gate.closed.store(false, Ordering::SeqCst);
    until("the speech ends or sounds", || {
        ended.try_recv().is_ok() || !fake.started().is_empty()
    });
    assert!(fake.started().is_empty(), "{:?}", fake.started());
}

#[test]
fn a_new_word_or_sample_stops_the_one_of_the_other_kind_of_voice() {
    let output = Arc::new(Manual::new(24_000));
    let speaker = tamil_speaker();
    let (core, english) = speech_core_with(
        output.clone(),
        fake_voice(),
        Arc::new(ryn_store::SystemClock),
        speaker.clone(),
    );
    let tamil = WordBook {
        book: ARAM,
        ..english.clone()
    };
    let system_word = |count: usize| {
        let tamil = tamil.clone();
        let ended = in_thread(move || core.speak("அறம்", Some(&tamil)).unwrap());
        until("the system speaks", || speaker.started().len() == count);
        ended
    };

    let first = system_word(1);
    let second = in_thread(move || core.speak("forlorn", Some(&english)).unwrap());
    until("the downloaded voice speaks", || output.queued().len() == 1);
    assert!(!speaker.is_speaking(), "the word of the system goes on");
    assert!(first.recv_timeout(LONG).is_ok(), "the first call goes on");

    let third = system_word(2);
    assert!(output.queued().is_empty(), "{:?}", output.queued());
    assert!(second.recv_timeout(LONG).is_ok(), "the second call goes on");

    let sample = in_thread(move || core.play_voice_sample("natural-heart").unwrap());
    until("the sample plays", || output.queued().len() == 1);
    assert!(!speaker.is_speaking(), "the word of the system goes on");
    assert!(third.recv_timeout(LONG).is_ok(), "the third call goes on");
    core.stop_speaking().unwrap();
    assert!(sample.recv_timeout(LONG).is_ok(), "the sample goes on");
}
