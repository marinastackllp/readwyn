use std::sync::atomic::Ordering;
use std::sync::mpsc::{Receiver, RecvTimeoutError};
use std::time::{Duration, Instant};

use windows::Media::Core::MediaSource;
use windows::Media::Playback::{MediaPlaybackState, MediaPlayer, MediaPlayerAudioCategory};
use windows::Media::SpeechSynthesis::{SpeechSynthesizer, VoiceInformation};
use windows::core::HSTRING;

use crate::thread::{Command, SpeechThread, State};
use crate::{Speaker, Voice, normalize_tag, voice_of_language};

const POLL: Duration = Duration::from_millis(20);
const START_LIMIT: Duration = Duration::from_secs(3);

#[derive(Default)]
pub struct WindowsSpeaker {
    thread: SpeechThread,
    muted: bool,
}

/// Without it, a thread that did not join an apartment of COM cannot call WinRT.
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
    pub fn muted() -> WindowsSpeaker {
        WindowsSpeaker {
            muted: true,
            ..WindowsSpeaker::default()
        }
    }

    fn run(&self) -> impl FnOnce(Receiver<Command>, &State) + Send + 'static {
        let muted = self.muted;
        move |commands, state| run(commands, state, muted)
    }
}

impl Speaker for WindowsSpeaker {
    fn voices(&self) -> Vec<Voice> {
        all_voices().iter().filter_map(voice_of).collect()
    }

    fn voice_for(&self, language: &str) -> Option<Voice> {
        let default = SpeechSynthesizer::DefaultVoice()
            .ok()
            .as_ref()
            .and_then(voice_of);
        let voices: Vec<Voice> = default.into_iter().chain(self.voices()).collect();
        voice_of_language(&voices, language)
    }

    fn default_language(&self) -> Option<String> {
        ensure_apartment();
        let info = SpeechSynthesizer::DefaultVoice().ok()?;
        Some(normalize_tag(&info.Language().ok()?.to_string()))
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

fn run(commands: Receiver<Command>, state: &State, muted: bool) {
    ensure_apartment();
    let (Ok(synth), Ok(player)) = (SpeechSynthesizer::new(), MediaPlayer::new()) else {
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
