use std::sync::mpsc;
use std::time::{Duration, Instant};

use ryn_api::ReadingPosition;
use ryn_fixtures::narration::{self, Voice};
use ryn_host::TestHost;
use ryn_speech::{Silent, Speech};
use ryn_tts::output::Manual;

use super::*;

const LONG: Duration = Duration::from_secs(10);

fn wait(what: &str, done: impl Fn() -> bool) {
    let start = Instant::now();
    while !done() {
        assert!(start.elapsed() < LONG, "{what}");
        std::thread::sleep(Duration::from_millis(10));
    }
}

fn opens(outputs: &[Arc<Manual>]) -> KeptOutput {
    let left = Mutex::new(outputs.to_vec());
    KeptOutput::opened_with(move || left.lock().remove(0))
}

fn two_outputs() -> [Arc<Manual>; 2] {
    [(); 2].map(|()| Arc::new(Manual::new(24_000)))
}

fn listen(listening: &Listening, host: &TestHost, book: &Path) {
    let request = ListenRequest {
        source: ListenSource::Book {
            library: LibraryId("library".to_owned()),
            book: BookId(1),
        },
        from: ReadingPosition {
            chapter: "chapter1.xhtml".to_owned(),
            offset: 0,
        },
        word: false,
        chapters: vec!["chapter1.xhtml".to_owned()],
        language: Some("en".to_owned()),
        voice: None,
    };
    let ticket = listening.begin_start();
    let fetch: Fetch = Arc::new(|_| Ok(None));
    let start = listening
        .listen_with(host, ticket, &request, fetch, None, Some(book))
        .unwrap();
    assert_eq!(start, ListenStart::Narration);
}

#[test]
fn a_new_start_of_listening_plays_on_the_device_that_is_there_now() {
    let host = TestHost::new();
    let book = host.paths.app_support.join("night.epub");
    fs::write(&book, narration::epub(&Voice::Tone).unwrap()).unwrap();
    let [silent, headphones] = two_outputs();
    silent.set_state(OutputState::Outdated);
    let listening = Listening {
        output: opens(&[silent.clone(), headphones.clone()]),
        ..Listening::default()
    };
    listen(&listening, &host, &book);
    wait("the first start", || !silent.queued().is_empty());
    listening
        .control_listening(&host, &ListenControl::Stop)
        .unwrap();
    listen(&listening, &host, &book);
    wait("the second start", || !headphones.queued().is_empty());
    assert!(silent.queued().is_empty());
}

#[test]
fn a_sample_ends_with_its_device_and_the_next_one_plays_on_the_new_device() {
    let host = TestHost::new();
    let speech = Speech::new(Arc::new(Silent));
    let [headset, speakers] = two_outputs();
    let listening = Listening {
        speech_output: opens(&[headset.clone(), speakers.clone()]),
        ..Listening::default()
    };
    let (ended_tx, ended) = mpsc::channel();
    let (first_ended, second_plays) = std::thread::scope(|scope| {
        let (host, speech, listening) = (&host, &speech, &listening);
        let samples = scope.spawn(move || {
            for _ in 0..2 {
                let turn = speech.begin(|| {});
                listening.play_sample(host, &turn, "natural-heart").unwrap();
                ended_tx.send(()).unwrap();
            }
        });
        let queued = |output: &Manual| {
            let start = Instant::now();
            while output.queued().is_empty() && start.elapsed() < LONG {
                std::thread::sleep(Duration::from_millis(10));
            }
            !output.queued().is_empty()
        };
        assert!(queued(&headset), "the first sample plays");
        headset.set_state(OutputState::Lost);
        let first_ended = ended.recv_timeout(LONG).is_ok();
        let second_plays = first_ended && queued(&speakers);
        while !samples.is_finished() {
            headset.clear();
            speakers.clear();
            std::thread::sleep(Duration::from_millis(10));
        }
        (first_ended, second_plays)
    });
    assert!(first_ended, "the sample ends with its device");
    assert!(second_plays, "the next sample plays on the new device");
}
