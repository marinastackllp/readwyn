use std::sync::mpsc::Receiver;

use objc2::msg_send;
use objc2::rc::{Retained, autoreleasepool};
use objc2::runtime::{AnyClass, AnyObject};
use objc2_foundation::{NSArray, NSString};

use crate::thread::{Command, Sound, SpeechThread, State, serve};
use crate::{Speaker, Voice};

#[link(name = "AVFAudio", kind = "framework")]
unsafe extern "C" {
    static AVSpeechUtteranceDefaultSpeechRate: f32;
}

const IMMEDIATE: isize = 0;

#[derive(Default)]
pub struct MacSpeaker {
    thread: SpeechThread,
    muted: bool,
}

impl MacSpeaker {
    pub fn muted() -> MacSpeaker {
        MacSpeaker {
            muted: true,
            ..MacSpeaker::default()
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
        let muted = self.muted;
        self.thread.start(text, voice, move |commands, state| {
            run(&commands, state, muted);
        });
    }

    fn stop(&self) {
        self.thread.stop();
    }

    fn is_speaking(&self) -> bool {
        self.thread.is_speaking()
    }
}

struct Synthesizer {
    synthesizer: Retained<AnyObject>,
    utterances: &'static AnyClass,
    voices: &'static AnyClass,
    muted: bool,
}

fn run(commands: &Receiver<Command>, state: &State, muted: bool) {
    let (Some(synthesizers), Some(utterances), Some(voices)) = (
        class(c"AVSpeechSynthesizer"),
        class(c"AVSpeechUtterance"),
        class(c"AVSpeechSynthesisVoice"),
    ) else {
        return;
    };
    // SAFETY: `new` makes a synthesizer that this thread owns for its whole life.
    let synthesizer: Retained<AnyObject> = unsafe { msg_send![synthesizers, new] };
    let mut sound = Synthesizer {
        synthesizer,
        utterances,
        voices,
        muted,
    };
    serve(commands, state, &mut sound);
}

impl Sound for Synthesizer {
    fn start(&mut self, text: &str, voice: Option<&str>) {
        // SAFETY: the synthesizer, the utterance, and the voice are valid objects of
        // AVFAudio; a nil voice is the system default voice.
        autoreleasepool(|_| unsafe {
            let text = NSString::from_str(text);
            let utterance: Retained<AnyObject> =
                msg_send![self.utterances, speechUtteranceWithString: &*text];
            if let Some(id) = voice {
                let id = NSString::from_str(id);
                let voice: Option<Retained<AnyObject>> =
                    msg_send![self.voices, voiceWithIdentifier: &*id];
                if let Some(voice) = voice {
                    let _: () = msg_send![&*utterance, setVoice: &*voice];
                }
            }
            if self.muted {
                let _: () = msg_send![&*utterance, setVolume: 0.0f32];
            }
            let _: () = msg_send![&*self.synthesizer, speakUtterance: &*utterance];
        });
    }

    fn stop(&mut self) {
        // SAFETY: `synthesizer` is a valid AVSpeechSynthesizer.
        autoreleasepool(|_| unsafe {
            let _: bool = msg_send![&*self.synthesizer, stopSpeakingAtBoundary: IMMEDIATE];
        });
    }

    fn sounds(&mut self) -> bool {
        // SAFETY: as above.
        autoreleasepool(|_| unsafe { msg_send![&*self.synthesizer, isSpeaking] })
    }
}
