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
                return;
            }
            for command in commands {
                state.queued.fetch_sub(1, Ordering::SeqCst);
                if let Command::Start { text, voice } = command {
                    heard.lock().push((text, voice));
                }
                state.speaking.store(false, Ordering::SeqCst);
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
        self.thread.stop(self.run());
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
