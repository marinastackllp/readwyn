use std::cell::RefCell;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use super::*;
use crate::{Speaker, Speech, Voice};

type Heard = Arc<Mutex<Vec<(String, Option<String>)>>>;

#[derive(Default)]
struct FailsOnce {
    thread: SpeechThread,
    threads: Arc<AtomicUsize>,
    heard: Heard,
}

impl FailsOnce {
    fn run(&self) -> impl FnOnce(Receiver<Command>, &State) + Send + 'static {
        let (threads, heard) = (self.threads.clone(), self.heard.clone());
        move |commands, state| {
            if threads.fetch_add(1, Ordering::SeqCst) == 0 {
                // The first text is lost, so the next one finds the thread gone.
                let _ = commands.recv();
                return;
            }
            for command in commands {
                state.take();
                if let Command::Start { text, voice } = command {
                    heard.lock().push((text, voice));
                }
                state.ended();
            }
        }
    }
}

impl Speaker for FailsOnce {
    fn voices(&self) -> Vec<Voice> {
        Vec::new()
    }

    fn voice_for(&self, _language: &str) -> Option<Voice> {
        None
    }

    fn default_language(&self) -> Option<String> {
        None
    }

    fn start(&self, text: &str, voice: Option<&str>) {
        self.thread.start(text, voice, self.run());
    }

    fn stop(&self) {
        self.thread.stop();
    }

    fn is_speaking(&self) -> bool {
        self.thread.is_speaking()
    }
}

fn speak_returns(speech: &Arc<Speech>, text: &'static str) -> bool {
    let speech = speech.clone();
    let (done, returned) = mpsc::channel();
    std::thread::spawn(move || {
        speech.begin(|| ()).speak(text, None);
        let _ = done.send(());
    });
    returned.recv_timeout(Duration::from_secs(10)).is_ok()
}

#[test]
fn each_speech_ends_after_the_speech_thread_failed_and_a_later_one_sounds() {
    let speaker = Arc::new(FailsOnce::default());
    let speech = Arc::new(Speech::new(speaker.clone()));
    assert!(speak_returns(&speech, "forlorn"), "the first click");
    assert!(speak_returns(&speech, "perfunctory"), "the second click");
    assert!(!speaker.is_speaking());
    assert!(speak_returns(&speech, "laconic"), "the third click");
    assert_eq!(*speaker.heard.lock(), [("laconic".to_owned(), None)]);
}

struct GatedSound {
    begun: Sender<String>,
    gate: Receiver<()>,
}

impl Sound for GatedSound {
    fn start(&mut self, text: &str, _voice: Option<&str>) {
        let _ = self.begun.send(text.to_owned());
        let _ = self.gate.recv();
    }

    fn stop(&mut self) {}

    fn sounds(&mut self) -> bool {
        true
    }
}

#[test]
fn a_word_that_starts_directly_after_a_stop_counts_as_speaking_until_its_end() {
    let limit = Duration::from_secs(10);
    let (begun, begins) = mpsc::channel();
    let (open, gate) = mpsc::channel();
    let thread = SpeechThread::default();
    thread.start("forlorn", None, move |commands, state| {
        serve(&commands, state, &mut GatedSound { begun, gate });
    });
    assert_eq!(begins.recv_timeout(limit).as_deref(), Ok("forlorn"));

    thread.stop();
    assert!(!thread.is_speaking());
    thread.start("perfunctory", None, |_, _| ());
    open.send(()).unwrap();
    assert_eq!(begins.recv_timeout(limit).as_deref(), Ok("perfunctory"));
    assert!(thread.is_speaking(), "the new word speaks");
}

thread_local! {
    /// Its drop at the end of a thread tells that the thread did all its work.
    static AT_THE_END: RefCell<Option<Sender<()>>> = const { RefCell::new(None) };
}

#[test]
fn the_late_end_of_a_failed_thread_does_not_end_a_new_speech() {
    let limit = Duration::from_secs(10);
    let (failed, fails) = mpsc::channel();
    let (go_on, gate) = mpsc::channel::<()>();
    let (at_the_end, end) = mpsc::channel();
    let thread = SpeechThread::default();
    thread.start("forlorn", None, move |commands, _| {
        AT_THE_END.set(Some(at_the_end));
        let _ = commands.recv();
        drop(commands);
        let _ = failed.send(());
        let _ = gate.recv();
    });
    assert_eq!(fails.recv_timeout(limit), Ok(()));
    thread.start("perfunctory", None, |_, _| ());

    let (stop_speaking, speaks) = mpsc::channel::<()>();
    thread.start("laconic", None, move |commands, _| {
        let _ = commands.recv();
        let _ = speaks.recv();
    });
    assert!(thread.is_speaking(), "the new speech starts");
    drop(go_on);
    assert_eq!(
        end.recv_timeout(limit),
        Err(mpsc::RecvTimeoutError::Disconnected),
        "the failed thread ends"
    );
    assert!(thread.is_speaking(), "the new speech goes on");
    drop(stop_speaking);
}
