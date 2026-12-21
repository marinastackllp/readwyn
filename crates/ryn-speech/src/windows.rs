//! The speech of Windows, through `Windows.Media.SpeechSynthesis` (the OneCore voices,
//! with BCP 47 tags). The voices are on the computer: speech needs no network.
//!
//! One thread owns the synthesizer and a `MediaPlayer` that plays what it makes.
//! [`WindowsSpeaker`] sends it each start and stop, and the thread keeps the speaking state
//! up to date while a text plays.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::time::{Duration, Instant};

use parking_lot::Mutex;
use windows::Media::Core::MediaSource;
use windows::Media::Playback::{MediaPlaybackState, MediaPlayer, MediaPlayerAudioCategory};
use windows::Media::SpeechSynthesis::{SpeechSynthesizer, VoiceInformation};
use windows::core::HSTRING;

use crate::{Speaker, Voice, normalize_tag, same_language};

const POLL: Duration = Duration::from_millis(20);
/// A text that has not started to play after this long counts as ended.
const START_LIMIT: Duration = Duration::from_secs(3);

enum Command {
    Start { text: String, voice: Option<String> },
    Stop,
}

#[derive(Default)]
pub struct WindowsSpeaker {
    /// The channel to the thread of the synthesizer, made on the first start.
    commands: Mutex<Option<Sender<Command>>>,
    state: Arc<State>,
    /// True for a speaker that plays at volume 0, for tests.
    muted: bool,
}

/// What the speaker and the thread of the synthesizer share.
#[derive(Default)]
struct State {
    speaking: AtomicBool,
    /// The commands that the thread has not received yet. While one waits, the end of an
    /// older text does not clear `speaking`.
    queued: AtomicUsize,
}

/// Keeps the multithreaded apartment of COM alive for the process, so that a thread that
/// did not join an apartment can call WinRT.
fn ensure_apartment() {
    static DONE: std::sync::OnceLock<()> = std::sync::OnceLock::new();
    DONE.get_or_init(|| {
        // SAFETY: no preconditions; the cookie is never released, so the apartment lives
        // as long as the process.
        let _ = unsafe { windows::Win32::System::Com::CoIncrementMTAUsage() };
    });
}

fn voice_of(info: &VoiceInformation) -> Option<Voice> {
    Some(Voice {
        id: info.Id().ok()?.to_string(),
        language: normalize_tag(&info.Language().ok()?.to_string()),
    })
}

fn all_voices() -> Vec<VoiceInformation> {
    ensure_apartment();
    SpeechSynthesizer::AllVoices()
        .map(|list| list.into_iter().collect())
        .unwrap_or_default()
}

impl WindowsSpeaker {
    /// A speaker that plays at volume 0: the speech starts, goes on, and ends as with
    /// sound. Tests use it so that they make no sound.
    pub fn muted() -> WindowsSpeaker {
        WindowsSpeaker {
            muted: true,
            ..WindowsSpeaker::default()
        }
    }

    fn send(&self, command: Command) {
        let mut commands = self.commands.lock();
        if commands.is_none() {
            let (tx, rx) = mpsc::channel();
            let state = self.state.clone();
            let muted = self.muted;
            let started = std::thread::Builder::new()
                .name("ryn-speech".into())
                .spawn(move || run(rx, state, muted));
            if started.is_err() {
                return;
            }
            *commands = Some(tx);
        }
        if let Some(tx) = commands.as_ref() {
            self.state.queued.fetch_add(1, Ordering::SeqCst);
            if tx.send(command).is_err() {
                self.state.queued.fetch_sub(1, Ordering::SeqCst);
            }
        }
    }
}

impl Speaker for WindowsSpeaker {
    fn voices(&self) -> Vec<Voice> {
        all_voices().iter().filter_map(voice_of).collect()
    }

    fn voice_for(&self, language: &str) -> Option<Voice> {
        // The default voice first, if it speaks the language; then the first voice of the
        // tag, then the first voice of the language.
        let wanted = normalize_tag(language);
        let default = SpeechSynthesizer::DefaultVoice()
            .ok()
            .as_ref()
            .and_then(voice_of);
        let voices = self.voices();
        let candidates = || default.iter().chain(voices.iter());
        candidates()
            .find(|v| v.language.eq_ignore_ascii_case(&wanted))
            .or_else(|| candidates().find(|v| same_language(&v.language, &wanted)))
            .cloned()
    }

    fn default_language(&self) -> Option<String> {
        ensure_apartment();
        let info = SpeechSynthesizer::DefaultVoice().ok()?;
        Some(normalize_tag(&info.Language().ok()?.to_string()))
    }

    fn start(&self, text: &str, voice: Option<&str>) {
        self.state.speaking.store(true, Ordering::SeqCst);
        self.send(Command::Start {
            text: text.to_owned(),
            voice: voice.map(str::to_owned),
        });
    }

    fn stop(&self) {
        self.send(Command::Stop);
    }

    fn is_speaking(&self) -> bool {
        self.state.speaking.load(Ordering::SeqCst)
    }
}

/// The thread of the synthesizer.
fn run(commands: Receiver<Command>, state: Arc<State>, muted: bool) {
    ensure_apartment();
    let (Ok(synth), Ok(player)) = (SpeechSynthesizer::new(), MediaPlayer::new()) else {
        state.speaking.store(false, Ordering::SeqCst);
        return;
    };
    let _ = player.SetAudioCategory(MediaPlayerAudioCategory::Speech);
    if muted {
        let _ = player.SetVolume(0.0);
    }
    let mut started: Option<Instant> = None;
    loop {
        match commands.recv_timeout(POLL) {
            Ok(command) => {
                state.queued.fetch_sub(1, Ordering::SeqCst);
                let _ = player.Pause();
                match command {
                    Command::Start { text, voice } => {
                        started =
                            speak(&synth, &player, &text, voice.as_deref()).then(Instant::now);
                        if started.is_none() {
                            state.speaking.store(false, Ordering::SeqCst);
                        }
                    }
                    Command::Stop => {
                        started = None;
                        if state.queued.load(Ordering::SeqCst) == 0 {
                            state.speaking.store(false, Ordering::SeqCst);
                        }
                    }
                }
            }
            Err(RecvTimeoutError::Timeout) => {
                let Some(at) = started else { continue };
                let playback = player
                    .PlaybackSession()
                    .and_then(|s| s.PlaybackState())
                    .unwrap_or(MediaPlaybackState::None);
                let busy = playback == MediaPlaybackState::Playing
                    || ((playback == MediaPlaybackState::Opening
                        || playback == MediaPlaybackState::Buffering)
                        && at.elapsed() < START_LIMIT)
                    || (playback == MediaPlaybackState::None && at.elapsed() < START_LIMIT);
                if !busy && state.queued.load(Ordering::SeqCst) == 0 {
                    started = None;
                    state.speaking.store(false, Ordering::SeqCst);
                }
            }
            Err(RecvTimeoutError::Disconnected) => return,
        }
    }
}

/// Synthesizes `text` in `voice` and starts to play it. False if it cannot.
fn speak(synth: &SpeechSynthesizer, player: &MediaPlayer, text: &str, voice: Option<&str>) -> bool {
    let chosen = voice
        .and_then(|id| {
            all_voices()
                .into_iter()
                .find(|v| v.Id().is_ok_and(|i| i == id))
        })
        .or_else(|| SpeechSynthesizer::DefaultVoice().ok());
    if let Some(info) = chosen {
        let _ = synth.SetVoice(&info);
    }
    let Ok(stream) = synth
        .SynthesizeTextToStreamAsync(&HSTRING::from(text))
        .and_then(|operation| operation.get())
    else {
        return false;
    };
    let Ok(kind) = stream.ContentType() else {
        return false;
    };
    let Ok(source) = MediaSource::CreateFromStream(&stream, &kind) else {
        return false;
    };
    player.SetSource(&source).is_ok() && player.Play().is_ok()
}
