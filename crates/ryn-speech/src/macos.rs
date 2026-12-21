//! The macOS system speech, through AVSpeechSynthesizer (AVFAudio). The voices are on the
//! Mac: speech needs no network.
//!
//! One thread owns the synthesizer. [`MacSpeaker`] sends it each start and stop, and the
//! thread keeps the speaking state up to date while a text is spoken.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::time::{Duration, Instant};

use objc2::msg_send;
use objc2::rc::{Retained, autoreleasepool};
use objc2::runtime::{AnyClass, AnyObject};
use objc2_foundation::{NSArray, NSString};
use parking_lot::Mutex;

use crate::{Speaker, Voice};

#[link(name = "AVFAudio", kind = "framework")]
unsafe extern "C" {
    /// Referenced so that the linker keeps the framework that holds the classes.
    static AVSpeechUtteranceDefaultSpeechRate: f32;
}

/// `AVSpeechBoundaryImmediate`.
const IMMEDIATE: isize = 0;
const POLL: Duration = Duration::from_millis(20);
/// A text that has not started to sound after this long counts as ended.
const START_LIMIT: Duration = Duration::from_secs(3);

enum Command {
    Start { text: String, voice: Option<String> },
    Stop,
}

#[derive(Default)]
pub struct MacSpeaker {
    /// The channel to the thread of the synthesizer, made on the first start.
    commands: Mutex<Option<Sender<Command>>>,
    state: Arc<State>,
    /// True for a speaker that speaks at volume 0, for tests.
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

impl MacSpeaker {
    /// A speaker that speaks at volume 0: the speech starts, goes on, and ends as with
    /// sound. Tests use it so that they make no sound.
    pub fn muted() -> MacSpeaker {
        MacSpeaker {
            muted: true,
            ..MacSpeaker::default()
        }
    }

    fn send(&self, command: Command) {
        let mut commands = self.commands.lock();
        if commands.is_none() {
            let (sender, receiver) = mpsc::channel();
            let (state, muted) = (self.state.clone(), self.muted);
            let spawned = std::thread::Builder::new()
                .name("speech".into())
                .spawn(move || run(receiver, &state, muted));
            if spawned.is_err() {
                self.state.speaking.store(false, Ordering::SeqCst);
                return;
            }
            *commands = Some(sender);
        }
        self.state.queued.fetch_add(1, Ordering::SeqCst);
        if let Some(sender) = commands.as_ref()
            && sender.send(command).is_err()
        {
            *commands = None;
            self.state.queued.store(0, Ordering::SeqCst);
            self.state.speaking.store(false, Ordering::SeqCst);
        }
    }
}

fn class(name: &std::ffi::CStr) -> Option<&'static AnyClass> {
    // SAFETY: the static is a plain float of the framework; reading it only makes sure
    // that the framework is linked.
    let _ = unsafe { AVSpeechUtteranceDefaultSpeechRate };
    AnyClass::get(name)
}

fn voice(object: &AnyObject) -> Voice {
    // SAFETY: `object` is an AVSpeechSynthesisVoice; both properties are non-null
    // strings.
    let (id, language): (Retained<NSString>, Retained<NSString>) =
        unsafe { (msg_send![object, identifier], msg_send![object, language]) };
    Voice {
        id: id.to_string(),
        language: language.to_string(),
    }
}

impl Speaker for MacSpeaker {
    fn voices(&self) -> Vec<Voice> {
        let Some(voices) = class(c"AVSpeechSynthesisVoice") else {
            return Vec::new();
        };
        autoreleasepool(|_| {
            // SAFETY: the class method returns an array of voices.
            let all: Retained<NSArray<AnyObject>> = unsafe { msg_send![voices, speechVoices] };
            (0..all.count())
                .map(|i| voice(&all.objectAtIndex(i)))
                .collect()
        })
    }

    fn voice_for(&self, language: &str) -> Option<Voice> {
        let voices = class(c"AVSpeechSynthesisVoice")?;
        autoreleasepool(|_| {
            let language = NSString::from_str(language);
            // SAFETY: the class method takes a language string and returns a voice or
            // nil.
            let found: Option<Retained<AnyObject>> =
                unsafe { msg_send![voices, voiceWithLanguage: &*language] };
            found.map(|v| voice(&v))
        })
    }

    fn default_language(&self) -> Option<String> {
        let voices = class(c"AVSpeechSynthesisVoice")?;
        autoreleasepool(|_| {
            // SAFETY: the class method returns the language code of the user's locale.
            let code: Option<Retained<NSString>> =
                unsafe { msg_send![voices, currentLanguageCode] };
            code.map(|c| c.to_string())
        })
    }

    fn start(&self, text: &str, voice: Option<&str>) {
        // Speaking from now on: the thread clears it when the speech ends.
        self.state.speaking.store(true, Ordering::SeqCst);
        self.send(Command::Start {
            text: text.to_owned(),
            voice: voice.map(str::to_owned),
        });
    }

    fn stop(&self) {
        self.state.speaking.store(false, Ordering::SeqCst);
        if self.commands.lock().is_some() {
            self.send(Command::Stop);
        }
    }

    fn is_speaking(&self) -> bool {
        self.state.speaking.load(Ordering::SeqCst)
    }
}

/// The thread of the synthesizer: it starts and stops texts, and clears `speaking` when
/// a text ends.
fn run(commands: Receiver<Command>, state: &State, muted: bool) {
    let speaking = &state.speaking;
    let (Some(synthesizers), Some(utterances), Some(voices)) = (
        class(c"AVSpeechSynthesizer"),
        class(c"AVSpeechUtterance"),
        class(c"AVSpeechSynthesisVoice"),
    ) else {
        speaking.store(false, Ordering::SeqCst);
        return;
    };
    // SAFETY: `new` makes a synthesizer that this thread owns for its whole life.
    let synthesizer: Retained<AnyObject> = unsafe { msg_send![synthesizers, new] };
    // The time of the last start, until the synthesizer says that it speaks.
    let mut starting: Option<Instant> = None;
    loop {
        let command = if speaking.load(Ordering::SeqCst) {
            match commands.recv_timeout(POLL) {
                Ok(command) => {
                    state.queued.fetch_sub(1, Ordering::SeqCst);
                    Some(command)
                }
                Err(RecvTimeoutError::Timeout) => None,
                Err(RecvTimeoutError::Disconnected) => break,
            }
        } else {
            match commands.recv() {
                Ok(command) => {
                    state.queued.fetch_sub(1, Ordering::SeqCst);
                    Some(command)
                }
                Err(_) => break,
            }
        };
        autoreleasepool(|_| match command {
            Some(Command::Start { text, voice }) => {
                // SAFETY: the synthesizer, the utterance, and the voice are valid
                // objects of AVFAudio; a nil voice is the system default voice.
                unsafe {
                    let _: bool = msg_send![&*synthesizer, stopSpeakingAtBoundary: IMMEDIATE];
                    let text = NSString::from_str(&text);
                    let utterance: Retained<AnyObject> =
                        msg_send![utterances, speechUtteranceWithString: &*text];
                    if let Some(id) = voice {
                        let id = NSString::from_str(&id);
                        let voice: Option<Retained<AnyObject>> =
                            msg_send![voices, voiceWithIdentifier: &*id];
                        if let Some(voice) = voice {
                            let _: () = msg_send![&*utterance, setVoice: &*voice];
                        }
                    }
                    if muted {
                        let _: () = msg_send![&*utterance, setVolume: 0.0f32];
                    }
                    let _: () = msg_send![&*synthesizer, speakUtterance: &*utterance];
                }
                starting = Some(Instant::now());
                speaking.store(true, Ordering::SeqCst);
            }
            Some(Command::Stop) => {
                // SAFETY: as above.
                let _: bool =
                    unsafe { msg_send![&*synthesizer, stopSpeakingAtBoundary: IMMEDIATE] };
                starting = None;
                speaking.store(false, Ordering::SeqCst);
            }
            None => {
                // SAFETY: as above.
                let now: bool = unsafe { msg_send![&*synthesizer, isSpeaking] };
                if now {
                    starting = None;
                } else if state.queued.load(Ordering::SeqCst) > 0 {
                    // A start or a stop waits: it sets the state.
                } else if starting.is_none_or(|at| at.elapsed() > START_LIMIT) {
                    starting = None;
                    speaking.store(false, Ordering::SeqCst);
                }
            }
        });
    }
}
