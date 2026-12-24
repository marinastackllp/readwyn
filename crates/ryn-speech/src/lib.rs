//! Speaks a looked-up term aloud: how it sounds.

#![cfg_attr(not(test), warn(clippy::unwrap_used))]

use std::sync::Arc;
use std::time::Duration;

use parking_lot::{Condvar, Mutex};

#[cfg(any(target_os = "linux", all(test, unix)))]
pub mod linux;
#[cfg(target_os = "macos")]
pub mod macos;
#[cfg(any(windows, test))]
mod thread;
pub mod variety;
#[cfg(windows)]
pub mod windows;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Voice {
    pub id: String,
    pub language: String,
}

pub trait Speaker: Send + Sync {
    fn voices(&self) -> Vec<Voice>;

    fn voice_for(&self, language: &str) -> Option<Voice>;

    fn default_language(&self) -> Option<String>;

    fn start(&self, text: &str, voice: Option<&str>);

    fn stop(&self);

    fn is_speaking(&self) -> bool;
}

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

#[cfg(any(target_os = "linux", windows, test))]
fn voice_of_language(voices: &[Voice], language: &str) -> Option<Voice> {
    let tag = normalize_tag(language);
    let primary = tag.split('-').next().unwrap_or_default();
    let main = match primary {
        "en" => "en-US".to_owned(),
        _ => normalize_tag(&format!("{primary}-{primary}")),
    };
    let of_language = || voices.iter().filter(|v| same_language(&v.language, &tag));
    of_language()
        .find(|v| v.language == tag)
        .or_else(|| of_language().find(|v| !has_region(&v.language)))
        .or_else(|| of_language().find(|v| v.language == main))
        .or_else(|| of_language().next())
        .cloned()
}

pub struct Speech {
    speaker: Arc<dyn Speaker>,
    turn: Mutex<u64>,
    changed: Condvar,
}

pub struct Turn<'a> {
    speech: &'a Speech,
    number: u64,
}

impl Turn<'_> {
    pub fn number(&self) -> u64 {
        self.number
    }

    pub fn end_system_speech(&self) -> bool {
        let now = self.speech.turn.lock();
        let current = *now == self.number;
        if current {
            self.speech.speaker.stop();
        }
        current
    }

    pub fn play(&self, start: impl FnOnce(), sounds: impl Fn() -> bool) {
        // Hold the turn during the check and the start: a stop that comes after the check then
        // finds the sound.
        let mut now = self.speech.turn.lock();
        if *now != self.number {
            return;
        }
        start();
        while *now == self.number && sounds() {
            self.speech.changed.wait_for(&mut now, POLL);
        }
    }

    pub fn speak(&self, text: &str, language: Option<&str>) {
        let voice = self.speech.voice_for(language);
        let speaker = &self.speech.speaker;
        self.play(
            || speaker.start(text, voice.as_ref().map(|v| v.id.as_str())),
            || speaker.is_speaking(),
        );
    }
}

impl Speech {
    pub fn new(speaker: Arc<dyn Speaker>) -> Speech {
        Speech {
            speaker,
            turn: Mutex::new(0),
            changed: Condvar::new(),
        }
    }

    /// `None` means the system default voice.
    pub fn voice_for(&self, language: Option<&str>) -> Option<Voice> {
        let language = language.map(str::trim).filter(|l| !l.is_empty())?;
        let default = self.speaker.default_language();
        let default_speaks_it = default
            .as_deref()
            .is_some_and(|d| same_language(d, language));
        if has_region(language) {
            let tag = normalize_tag(language);
            if default.is_some_and(|d| normalize_tag(&d) == tag) {
                return None;
            }
            // The system can answer with a voice of another region.
            return self
                .speaker
                .voice_for(&tag)
                .filter(|v| !default_speaks_it || normalize_tag(&v.language) == tag);
        }
        if default_speaks_it {
            return None;
        }
        self.speaker.voice_for(language)
    }

    /// Begin before you look up a voice: a stop ends only a speech that began before it.
    ///
    /// A word of the system goes on until the new one starts: on macOS, a stop directly before a
    /// start can report the new word as ended.
    pub fn begin(&self, end_clip: impl FnOnce()) -> Turn<'_> {
        let mut turn = self.turn.lock();
        *turn += 1;
        end_clip();
        self.changed.notify_all();
        Turn {
            speech: self,
            number: *turn,
        }
    }

    pub fn has_voice(&self, tag: &str) -> bool {
        let tag = normalize_tag(tag);
        self.speaker
            .voices()
            .iter()
            .any(|v| normalize_tag(&v.language) == tag)
    }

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

    pub fn stop(&self, end_clip: impl FnOnce()) {
        self.begin(|| {
            end_clip();
            self.speaker.stop();
        });
    }
}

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

    pub fn started(&self) -> Vec<(String, Option<String>)> {
        self.state.lock().started.clone()
    }

    pub fn stops(&self) -> usize {
        self.state.lock().stops
    }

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
