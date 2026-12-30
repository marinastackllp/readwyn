use serde::{Deserialize, Serialize};

use crate::{BookId, BookVoice, DictionaryState, FileId, LibraryId, ReadingPosition};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum VoiceQuality {
    Natural,
    Standard,
}

impl VoiceQuality {
    pub fn label(self) -> &'static str {
        match self {
            VoiceQuality::Natural => ryn_text::text!("settings-voice-natural"),
            VoiceQuality::Standard => ryn_text::text!("settings-voice-standard"),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct VoiceOption {
    pub id: String,
    pub name: String,
    pub tag: String,
    pub accent: String,
    pub quality: VoiceQuality,
    pub pack: String,
    pub ready: bool,
    pub prepares_ahead: bool,
    /// The voice says nothing or a wrong word for a text of fewer words.
    #[serde(default)]
    pub min_words: usize,
}

impl VoiceOption {
    pub fn can_say(&self, term: &str) -> bool {
        term.split_whitespace().count() >= self.min_words
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct VoicePack {
    pub id: String,
    pub quality: VoiceQuality,
    pub languages: Vec<String>,
    pub size: u64,
    pub state: DictionaryState,
    pub kept: u64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SpeakLanguage {
    pub language: String,
    pub voice: Option<VoiceOption>,
    pub chosen: bool,
    pub voices: Vec<VoiceOption>,
    pub offer: Option<VoicePack>,
}

impl SpeakLanguage {
    pub fn ready_voices(&self) -> Vec<VoiceOption> {
        self.voices.iter().filter(|v| v.ready).cloned().collect()
    }

    pub fn automatic_voice(&self, variety: Option<&str>) -> Option<VoiceOption> {
        if self.chosen {
            return self.voice.clone();
        }
        automatic_voice(&self.ready_voices(), variety).cloned()
    }

    pub fn voice_of_book(&self, book: &BookVoice) -> Option<VoiceOption> {
        self.voices
            .iter()
            .find(|v| v.ready && book.chosen.as_ref() == Some(&v.id))
            .cloned()
            .or_else(|| self.automatic_voice(book.automatic.as_deref()))
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VoiceCredit {
    pub voices: Vec<String>,
    pub source: String,
    pub licence: String,
    pub licence_url: String,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct SpeakSettings {
    pub languages: Vec<SpeakLanguage>,
    pub packs: Vec<VoicePack>,
    pub credits: Vec<VoiceCredit>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ListenSource {
    Book { library: LibraryId, book: BookId },
    File(FileId),
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ListenRequest {
    pub source: ListenSource,
    pub chapters: Vec<String>,
    pub from: ReadingPosition,
    /// True: start at the word of `from`, not at the start of its sentence.
    #[serde(default)]
    pub word: bool,
    /// As the book stores it: "eng" or "en-GB".
    pub language: Option<String>,
    /// The ID of a voice for this start only. `None`: the voice of the book, or its narration.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub voice: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ListenStart {
    Started(VoiceOption),
    Narration,
    NoVoice {
        language: String,
        offer: Option<VoicePack>,
    },
    Stopped,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ListenStatus {
    Off,
    Preparing,
    Playing,
    Paused,
    Ended,
    Failed(String),
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ListenState {
    pub status: ListenStatus,
    pub source: Option<ListenSource>,
    /// `chapter` is a spine index, `start..end` a canonical range in it.
    pub chapter: u32,
    pub start: u32,
    pub end: u32,
    #[serde(default)]
    pub word: Option<std::ops::Range<u32>>,
    /// `word` is a passage of a recording, with no word times. It is not `narration`: that one also
    /// changes as soon as the user chooses a voice.
    #[serde(default)]
    pub passage: bool,
    pub voice: Option<VoiceOption>,
    pub speed: f32,
    pub chapter_seconds_left: Option<u32>,
    #[serde(default)]
    pub narration: bool,
    #[serde(default)]
    pub narrated: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub automatic: bool,
}

impl Default for ListenState {
    fn default() -> Self {
        ListenState {
            status: ListenStatus::Off,
            source: None,
            chapter: 0,
            start: 0,
            end: 0,
            word: None,
            passage: false,
            voice: None,
            speed: 1.0,
            chapter_seconds_left: None,
            narration: false,
            narrated: false,
            automatic: false,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ListenControl {
    Pause,
    Resume,
    Forward,
    Back,
    Speed(f32),
    Seek(ReadingPosition),
    Voice(String),
    Narration,
    Stop,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum AudiobookState {
    None {
        voice: Option<VoiceOption>,
        #[serde(default)]
        voices: Vec<VoiceOption>,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        automatic: bool,
        #[serde(default)]
        kept: Option<u32>,
    },
    Creating {
        percent: u32,
        #[serde(default)]
        seconds_left: Option<u64>,
        /// The voice that the audiobook is made in. `voice` is the voice of the book.
        #[serde(default)]
        voice_id: String,
        #[serde(default)]
        voice: Option<VoiceOption>,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        automatic: bool,
    },
    Ready {
        bytes: u64,
        voice: String,
        #[serde(default)]
        voice_id: String,
        #[serde(default)]
        book_voice: Option<VoiceOption>,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        automatic: bool,
    },
    Failed {
        message: String,
        #[serde(default)]
        voice: Option<VoiceOption>,
        #[serde(default)]
        voices: Vec<VoiceOption>,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        automatic: bool,
        #[serde(default)]
        kept: Option<u32>,
    },
}

pub fn is_voice_id(tag: &str) -> bool {
    tag.starts_with("natural-") || tag.starts_with("standard-")
}

pub fn automatic_voice<'a>(
    ready: &'a [VoiceOption],
    variety: Option<&str>,
) -> Option<&'a VoiceOption> {
    let natural_slow = ready
        .iter()
        .any(|v| v.quality == VoiceQuality::Natural && v.prepares_ahead);
    let has_standard = ready.iter().any(|v| v.quality == VoiceQuality::Standard);
    let wanted = if natural_slow && has_standard {
        VoiceQuality::Standard
    } else {
        VoiceQuality::Natural
    };
    let mut group: Vec<&VoiceOption> = ready.iter().filter(|v| v.quality == wanted).collect();
    if group.is_empty() {
        group = ready.iter().collect();
    }
    let variety = variety.map(|tag| {
        let mut parts = tag.trim().split(['-', '_']);
        let primary = parts.next().unwrap_or_default().to_ascii_lowercase();
        match parts.next().filter(|r| !r.is_empty()) {
            Some(region) => format!("{primary}-{}", region.to_ascii_uppercase()),
            None => primary,
        }
    });
    let nearest = match variety.as_deref() {
        Some("en-US" | "en-CA") => Some("en-US"),
        Some(v) if v.starts_with("en-") => Some("en-GB"),
        other => other,
    };
    variety
        .as_deref()
        .and_then(|v| group.iter().find(|s| s.tag == v))
        .or_else(|| nearest.and_then(|n| group.iter().find(|s| s.tag == n)))
        .or_else(|| group.first())
        .copied()
}

#[cfg(test)]
#[path = "listen_tests.rs"]
mod tests;
