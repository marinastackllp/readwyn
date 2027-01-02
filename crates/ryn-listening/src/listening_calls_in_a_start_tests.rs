//! `Narrator::start` sets the pause of the output. There, the output of the tests makes a call of the
//! person: after the start read the speed, and before the voice is the active one.

use ryn_api::ReadingPosition;
use ryn_fixtures::narration::{self, Audio, Voice};
use ryn_host::TestHost;
use ryn_tts::output::{Manual, Playing};

use super::*;

type Call = Box<dyn FnOnce() + Send>;

const TEXT: &str =
    "The boat came in at noon today. Nobody was there to meet it. The crew went home.";

#[derive(Default)]
struct Hooked {
    sound: Manual,
    call: Mutex<Option<Call>>,
    pauses: Mutex<Vec<bool>>,
}

impl Output for Hooked {
    fn rate(&self) -> u32 {
        24_000
    }
    fn push(&self, id: u64, samples: Vec<f32>) {
        self.sound.push(id, samples);
    }
    fn clear(&self) {
        self.sound.clear();
    }
    fn set_paused(&self, paused: bool) {
        self.pauses.lock().push(paused);
        self.sound.set_paused(paused);
        let call = self.call.lock().take();
        if let Some(call) = call {
            call();
        }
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

struct Tone;

impl ryn_tts::engine::Synth for Tone {
    fn speak(&mut self, _: &str) -> Result<Vec<f32>, ryn_tts::TtsError> {
        Ok(vec![0.2; 480])
    }
}

struct Room {
    host: Arc<TestHost>,
    listening: Arc<Listening>,
    output: Arc<Hooked>,
    /// With a narration, else a voice reads.
    file: Option<PathBuf>,
}

fn rooms() -> [Room; 2] {
    [false, true].map(|narrated| {
        let host = Arc::new(TestHost::new());
        let folder = host.paths.voices_folder().join("natural");
        fs::create_dir_all(&folder).unwrap();
        let stamp = catalog::pack("natural").unwrap().stamp();
        fs::write(folder.join(READY), stamp).unwrap();
        let file = narrated.then(|| {
            let file = host.paths.app_support.join("night.epub");
            let book = narration::mixed_epub(&Voice::Tone, [Audio::Mp3, Audio::Mp3]);
            fs::write(&file, book.unwrap()).unwrap();
            file
        });
        let output = Arc::new(Hooked::default());
        let listening = Arc::new(Listening::default());
        listening.set_listening_parts(output.clone(), Arc::new(|_, _| Ok(Box::new(Tone))));
        Room {
            host,
            listening,
            output,
            file,
        }
    })
}

impl Room {
    fn listen(&self, turn: ListenTurn, paused: bool) -> ListenStart {
        self.listen_from(turn, paused, 0)
    }

    fn listen_from(&self, turn: ListenTurn, paused: bool, offset: u32) -> ListenStart {
        let request = ListenRequest {
            listening: turn.listening,
            source: ListenSource::Book {
                library: LibraryId("library".to_owned()),
                book: BookId(1),
            },
            from: ReadingPosition::new("chapter1.xhtml".to_owned(), offset),
            word: false,
            chapters: vec!["chapter1.xhtml".to_owned()],
            language: Some("en".to_owned()),
            voice: ListenVoice::OfBook,
            paused,
        };
        self.listening.begin_start(request.listening);
        let run = ryn_api::StyledRun {
            text: TEXT.to_owned(),
            ..Default::default()
        };
        let text = RenderChapter {
            blocks: vec![ryn_api::RenderBlock::Text(ryn_api::TextBlock {
                inlines: vec![ryn_api::Inline::Text(run)],
                ..Default::default()
            })],
            ..Default::default()
        };
        let fetch: Fetch = Arc::new(move |chapter| Ok((chapter == 0).then(|| text.clone())));
        let file = self.file.as_deref();
        self.listening
            .listen_with(&*self.host, &request, fetch, None, file)
            .unwrap()
    }

    fn in_the_start(&self, turn: ListenTurn, control: ListenControl) {
        let (host, listening) = (self.host.clone(), self.listening.clone());
        *self.output.call.lock() = Some(Box::new(move || {
            listening.control_listening(&*host, turn, &control).unwrap();
        }));
    }
}

#[test]
fn a_speed_that_comes_while_the_voice_starts_is_the_speed_of_the_voice() {
    for room in rooms() {
        let turn = ListenTurn::begin();
        room.in_the_start(turn.next(), ListenControl::Speed(2.0));
        room.listen(turn, false);
        let narrated = room.file.is_some();
        let state = room.listening.listen_state_now();
        assert_eq!(state.speed, 2.0, "narrated: {narrated}");
    }
}

#[test]
fn a_close_that_comes_while_the_voice_starts_leaves_no_voice() {
    for room in rooms() {
        let narrated = room.file.is_some();
        let turn = ListenTurn::begin();
        room.in_the_start(turn.next(), ListenControl::Stop);
        let start = room.listen(turn, false);
        assert_eq!(start, ListenStart::Stopped, "narrated: {narrated}");
        assert!(room.listening.now.lock().active.is_none());
    }
}

#[test]
fn a_start_that_carries_a_pause_never_lets_the_output_play() {
    for room in rooms() {
        room.listen(ListenTurn::begin(), true);
        let narrated = room.file.is_some();
        assert_eq!(*room.output.pauses.lock(), [true], "narrated: {narrated}");
    }
}

/// The stop of the old voice sets the pause of the output first, and the start of the new one after it.
#[test]
fn a_step_that_comes_while_another_voice_starts_moves_that_voice() {
    let sentence = |words: &str| TEXT.find(words).unwrap() as u32;
    let (first, second, third) = (0, sentence("Nobody"), sentence("The crew"));
    let seek = |offset| {
        let place = ReadingPosition::new("chapter1.xhtml".to_owned(), offset);
        ListenControl::Seek(place)
    };
    use ListenControl::{Back, Forward};
    for (from, controls, to) in [
        (first, vec![Forward], second),
        (third, vec![Back], second),
        (first, vec![Forward, Forward], third),
        (first, vec![seek(second), Forward], third),
        (first, vec![Forward, seek(second)], second),
    ] {
        let [room, _] = rooms();
        let turn = ListenTurn::begin();
        // Paused, so that only the controls move the voice.
        room.listen_from(turn, true, from);
        let choice = turn.next();
        let (host, listening) = (room.host.clone(), room.listening.clone());
        let (output, presses) = (room.output.clone(), controls.clone());
        *room.output.call.lock() = Some(Box::new(move || {
            *output.call.lock() = Some(Box::new(move || {
                assert!(listening.now.lock().active.is_none());
                for control in presses {
                    let turn = turn.next();
                    listening.control_listening(&*host, turn, &control).unwrap();
                }
            }));
        }));
        let voice = ListenControl::Voice("natural-michael".to_owned());
        let listening = &room.listening;
        listening
            .control_listening(&*room.host, choice, &voice)
            .unwrap();
        assert!(room.output.call.lock().is_none());
        let started = std::time::Instant::now();
        let mut state = listening.listen_state_now();
        while state.end == 0 && started.elapsed() < Duration::from_secs(10) {
            std::thread::sleep(Duration::from_millis(5));
            state = listening.listen_state_now();
        }
        assert_eq!(state.voice.unwrap().id, "natural-michael");
        assert_eq!(state.start, to, "{controls:?} from {from}");
    }
}
