use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::time::Duration;

use ryn_api::ReadingPosition;
use ryn_fixtures::narration::{self, Audio, Voice};
use ryn_host::TestHost;
use ryn_speech::{Silent, Speech};
use ryn_tts::output::{Manual, Playing};

use super::*;

const LONG: Duration = Duration::from_secs(10);

struct Device {
    name: &'static str,
    sound: Manual,
    pushed: Sender<&'static str>,
}

impl Output for Device {
    fn rate(&self) -> u32 {
        self.sound.rate()
    }
    fn push(&self, id: u64, samples: Vec<f32>) {
        self.sound.push(id, samples);
        let _ = self.pushed.send(self.name);
    }
    fn clear(&self) {
        self.sound.clear();
    }
    fn set_paused(&self, paused: bool) {
        self.sound.set_paused(paused);
    }
    fn playing(&self) -> Option<Playing> {
        self.sound.playing()
    }
    fn queued(&self) -> Vec<u64> {
        self.sound.queued()
    }
    fn state(&self) -> OutputState {
        self.sound.state()
    }
}

fn devices(names: [&'static str; 2]) -> ([Arc<Device>; 2], KeptOutput, Receiver<&'static str>) {
    let (pushed, plays) = mpsc::channel();
    let devices = names.map(|name| {
        Arc::new(Device {
            name,
            sound: Manual::new(24_000),
            pushed: pushed.clone(),
        })
    });
    let left = Mutex::new(devices.to_vec());
    let output = KeptOutput::opened_with(move || left.lock().remove(0));
    (devices, output, plays)
}

fn plays_on(plays: &Receiver<&'static str>, name: &str) -> bool {
    std::iter::from_fn(|| plays.recv_timeout(LONG).ok()).any(|device| device == name)
}

/// Starts at the last part of the book, so that the narrator decodes few clips.
fn listen(listening: &Listening, host: &TestHost, book: &Path) {
    let parts = narration::parts();
    let before = parts.iter().rev().skip(1).take_while(|p| p.chapter == 1);
    let request = ListenRequest {
        listening: ListenTurn::begin().listening,
        source: ListenSource::Book {
            library: LibraryId("library".to_owned()),
            book: BookId(1),
        },
        from: ReadingPosition {
            chapter: "chapter2.xhtml".to_owned(),
            offset: before.map(|p| p.text.chars().count() as u32 + 1).sum(),
        },
        word: false,
        chapters: ["chapter1.xhtml", "chapter2.xhtml"]
            .map(str::to_owned)
            .to_vec(),
        language: Some("en".to_owned()),
        voice: ListenVoice::OfBook,
        paused: false,
    };
    listening.begin_start(request.listening);
    let fetch: Fetch = Arc::new(|_| Ok(None));
    let start = listening
        .listen_with(host, &request, fetch, None, Some(book))
        .unwrap();
    assert_eq!(start, ListenStart::Narration);
}

#[test]
fn a_new_start_of_listening_plays_on_the_device_that_is_there_now() {
    let host = TestHost::new();
    let book = host.paths.app_support.join("night.epub");
    fs::write(
        &book,
        narration::mixed_epub(&Voice::Tone, [Audio::Mp3, Audio::Wav]).unwrap(),
    )
    .unwrap();
    let ([silent, _], output, plays) = devices(["silent", "headphones"]);
    silent.sound.set_state(OutputState::Outdated);
    let listening = Listening {
        output,
        ..Listening::default()
    };
    listen(&listening, &host, &book);
    assert!(plays_on(&plays, "silent"), "the first start");
    listening
        .control_listening(&host, ListenTurn::begin(), &ListenControl::Stop)
        .unwrap();
    listen(&listening, &host, &book);
    assert!(plays_on(&plays, "headphones"), "the second start");
    assert!(silent.queued().is_empty());
}

#[test]
fn a_sample_ends_with_its_device_and_the_next_one_plays_on_the_new_device() {
    let host = TestHost::new();
    let speech = Speech::new(Arc::new(Silent));
    let ([headset, speakers], speech_output, plays) = devices(["headset", "speakers"]);
    let listening = Listening {
        speech_output,
        ..Listening::default()
    };
    let (ended_tx, ended) = mpsc::channel();
    let (first_plays, first_ended, second_plays) = std::thread::scope(|scope| {
        let (host, speech, listening) = (&host, &speech, &listening);
        scope.spawn(move || {
            for _ in 0..2 {
                let turn = speech.begin(|| {});
                listening.play_sample(host, &turn, "natural-heart").unwrap();
                ended_tx.send(()).unwrap();
            }
        });
        let first_plays = plays_on(&plays, "headset");
        headset.sound.set_state(OutputState::Lost);
        let first_ended = first_plays && ended.recv_timeout(LONG).is_ok();
        let second_plays = first_ended && plays_on(&plays, "speakers");
        // Each sample ends when its device is empty, so the scope ends also after a fault.
        let tick = Duration::from_millis(10);
        loop {
            headset.clear();
            speakers.clear();
            if ended.recv_timeout(tick) == Err(RecvTimeoutError::Disconnected) {
                break;
            }
        }
        (first_plays, first_ended, second_plays)
    });
    assert!(first_plays, "the first sample plays");
    assert!(first_ended, "the sample ends with its device");
    assert!(second_plays, "the next sample plays on the new device");
}
