//! Speaks a looked-up term aloud: how it sounds.
//!
//! A [`Speaker`] is the speech of the system: it knows its voices, starts and stops a
//! text, and tells if it still speaks. [`Speech`] does the rest for every speaker: it
//! chooses the voice for the language of the book, falls back to the system default
//! voice, and waits until the speech ends or a stop comes. On the Mac, the speaker is the
//! macOS system speech ([`macos`]). On Linux, it is speech-dispatcher, the speech service
//! of the system ([`linux`]). On Windows, it is `Windows.Media.SpeechSynthesis`
//! ([`windows`]). All work with no network.
//!
//! The crate has no UI dependency.

#![cfg_attr(not(test), warn(clippy::unwrap_used))]

use std::sync::Arc;
use std::time::Duration;

use parking_lot::{Condvar, Mutex};

#[cfg(any(target_os = "linux", all(test, unix)))]
pub mod linux;
#[cfg(target_os = "macos")]
pub mod macos;
pub mod variety;
#[cfg(windows)]
pub mod windows;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Voice {
    /// The identifier that [`Speaker::start`] takes.
    pub id: String,
    /// The language of the voice as a BCP 47 tag, for example "fr-FR".
    pub language: String,
}

pub trait Speaker: Send + Sync {
    fn voices(&self) -> Vec<Voice>;

    /// The voice that the system chooses for `language`, a BCP 47 tag such as "fr" or
    /// "en-GB". `None` if the system has no voice for that language.
    fn voice_for(&self, language: &str) -> Option<Voice>;

    /// The language of the system default voice, as a BCP 47 tag.
    fn default_language(&self) -> Option<String>;

    /// Starts to speak `text` in voice `voice` (an identifier of [`Voice::id`]), or in
    /// the system default voice if `voice` is `None`. It stops the text that it speaks.
    fn start(&self, text: &str, voice: Option<&str>);

    /// Stops the speech now. Without speech, it does nothing.
    fn stop(&self);

    /// True from [`Speaker::start`] until the speech ends or stops.
    fn is_speaking(&self) -> bool;
}

/// A speaker without voices that says nothing, for a system without speech.
#[derive(Debug, Clone, Copy, Default)]
pub struct Silent;

impl Speaker for Silent {
    fn voices(&self) -> Vec<Voice> {
        Vec::new()
    }

    fn voice_for(&self, _language: &str) -> Option<Voice> {
        None
    }

    fn default_language(&self) -> Option<String> {
        None
    }

    fn start(&self, _text: &str, _voice: Option<&str>) {}

    fn stop(&self) {}

    fn is_speaking(&self) -> bool {
        false
    }
}

/// The speech of this computer: the macOS system speech, speech-dispatcher on Linux, the
/// speech of Windows, or [`Silent`] on other systems.
pub fn system() -> Arc<dyn Speaker> {
    #[cfg(target_os = "macos")]
    {
        Arc::new(macos::MacSpeaker::default())
    }
    #[cfg(target_os = "linux")]
    {
        Arc::new(linux::SpeechDispatcher::default())
    }
    #[cfg(windows)]
    {
        Arc::new(windows::WindowsSpeaker::default())
    }
    #[cfg(not(any(target_os = "macos", target_os = "linux", windows)))]
    {
        Arc::new(Silent)
    }
}

const POLL: Duration = Duration::from_millis(25);

/// A BCP 47 tag in its usual case, with a hyphen: "en_au" → "en-AU", "EN" → "en".
pub fn normalize_tag(tag: &str) -> String {
    let mut parts = tag.trim().split(['-', '_']);
    let primary = parts.next().unwrap_or_default().to_ascii_lowercase();
    match parts.next() {
        Some(region) if !region.is_empty() => format!("{primary}-{}", region.to_ascii_uppercase()),
        _ => primary,
    }
}

fn has_region(tag: &str) -> bool {
    normalize_tag(tag).contains('-')
}

/// True if two BCP 47 tags name the same language: "en", "en-GB", and "en_US" do.
pub fn same_language(a: &str, b: &str) -> bool {
    fn primary(tag: &str) -> String {
        tag.trim()
            .split(['-', '_'])
            .next()
            .unwrap_or_default()
            .to_ascii_lowercase()
    }
    let (a, b) = (primary(a), primary(b));
    !a.is_empty() && a == b
}

/// Speaks one text at a time with a [`Speaker`].
pub struct Speech {
    speaker: Arc<dyn Speaker>,
    /// The number of the current turn. A new speech or a stop starts a new turn, and the
    /// speech of an older turn returns.
    turn: Mutex<u64>,
    changed: Condvar,
}

impl Speech {
    pub fn new(speaker: Arc<dyn Speaker>) -> Speech {
        Speech {
            speaker,
            turn: Mutex::new(0),
            changed: Condvar::new(),
        }
    }

    /// The voice for a text in `language`. `None` means the system default voice: for a
    /// text without a language, for a language or a region that the default voice speaks,
    /// and for a language or a region that the system has no voice for.
    ///
    /// A tag with a region ("en-AU") gets a voice of exactly that region, also if the
    /// default voice speaks another region of the language. A tag without a region ("en")
    /// gets the default voice if it speaks the language.
    pub fn voice_for(&self, language: Option<&str>) -> Option<Voice> {
        let language = language.map(str::trim).filter(|l| !l.is_empty())?;
        let default = self.speaker.default_language();
        if has_region(language) {
            let tag = normalize_tag(language);
            if default.is_some_and(|d| normalize_tag(&d) == tag) {
                return None;
            }
            // The system may answer with a voice of another region: that is no voice for
            // this region.
            return self
                .speaker
                .voice_for(&tag)
                .filter(|v| normalize_tag(&v.language) == tag);
        }
        if default.is_some_and(|d| same_language(&d, language)) {
            return None;
        }
        self.speaker.voice_for(language)
    }

    /// Speaks `text` in `language` (see [`Speech::voice_for`]). It returns when the
    /// speech ends, when [`Speech::stop`] stops it, or when a new speech starts. A new
    /// speech stops the one that goes on.
    pub fn speak(&self, text: &str, language: Option<&str>) {
        let voice = self.voice_for(language);
        let mut turn = self.turn.lock();
        *turn += 1;
        let mine = *turn;
        self.changed.notify_all();
        self.speaker
            .start(text, voice.as_ref().map(|v| v.id.as_str()));
        while *turn == mine && self.speaker.is_speaking() {
            self.changed.wait_for(&mut turn, POLL);
        }
    }

    /// True if this computer has a voice of exactly `tag` ("en-AU"): a voice of another
    /// region of the language does not count.
    pub fn has_voice(&self, tag: &str) -> bool {
        let tag = normalize_tag(tag);
        self.speaker
            .voices()
            .iter()
            .any(|v| normalize_tag(&v.language) == tag)
    }

    /// The regions of `language` ("en") that this computer has a voice for, as sorted
    /// BCP 47 tags: "en-AU", "en-GB", "en-US".
    pub fn varieties(&self, language: &str) -> Vec<String> {
        let mut tags: Vec<String> = self
            .speaker
            .voices()
            .iter()
            .map(|v| normalize_tag(&v.language))
            .filter(|t| has_region(t) && same_language(t, language))
            .collect();
        tags.sort();
        tags.dedup();
        tags
    }

    pub fn stop(&self) {
        let mut turn = self.turn.lock();
        *turn += 1;
        self.speaker.stop();
        self.changed.notify_all();
    }
}

/// A speaker for tests: it records what it starts and stops, and speaks until a test
/// ends the speech or [`Speaker::stop`] stops it.
#[derive(Debug, Default)]
pub struct FakeSpeaker {
    pub voices: Vec<Voice>,
    pub default_language: Option<String>,
    state: Mutex<FakeState>,
}

#[derive(Debug, Default)]
struct FakeState {
    started: Vec<(String, Option<String>)>,
    stops: usize,
    speaking: bool,
}

impl FakeSpeaker {
    /// A fake with one voice for each `(id, language)` and the default voice in
    /// `default_language`.
    pub fn new(voices: &[(&str, &str)], default_language: &str) -> FakeSpeaker {
        FakeSpeaker {
            voices: voices
                .iter()
                .map(|(id, language)| Voice {
                    id: (*id).to_owned(),
                    language: (*language).to_owned(),
                })
                .collect(),
            default_language: Some(default_language.to_owned()),
            state: Mutex::default(),
        }
    }

    /// Each text that the fake started, with its voice identifier.
    pub fn started(&self) -> Vec<(String, Option<String>)> {
        self.state.lock().started.clone()
    }

    pub fn stops(&self) -> usize {
        self.state.lock().stops
    }

    /// Ends the speech, as when the last word was said.
    pub fn finish(&self) {
        self.state.lock().speaking = false;
    }
}

impl Speaker for FakeSpeaker {
    fn voices(&self) -> Vec<Voice> {
        self.voices.clone()
    }

    fn voice_for(&self, language: &str) -> Option<Voice> {
        self.voices
            .iter()
            .find(|v| v.language.eq_ignore_ascii_case(language))
            .or_else(|| {
                self.voices
                    .iter()
                    .find(|v| same_language(&v.language, language))
            })
            .cloned()
    }

    fn default_language(&self) -> Option<String> {
        self.default_language.clone()
    }

    fn start(&self, text: &str, voice: Option<&str>) {
        let mut state = self.state.lock();
        state
            .started
            .push((text.to_owned(), voice.map(str::to_owned)));
        state.speaking = true;
    }

    fn stop(&self) {
        let mut state = self.state.lock();
        state.stops += 1;
        state.speaking = false;
    }

    fn is_speaking(&self) -> bool {
        self.state.lock().speaking
    }
}

#[cfg(test)]
#[path = "lib_tests.rs"]
mod tests;
