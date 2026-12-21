//! Listening: books read aloud with voices that this computer downloads
//! (`docs/reading/listening.md`). The voices, the downloads, the Speak section of Settings, the
//! listening of the reader, and Create audiobook.

use serde::{Deserialize, Serialize};

use crate::{BookId, DictionaryState, FileId, LibraryId, ReadingPosition};

/// The one quality label of a voice.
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

/// One voice of the curated list.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct VoiceOption {
    /// The identity of the voice: `natural-heart`.
    pub id: String,
    /// "Heart".
    pub name: String,
    /// The language and the region: "en-US".
    pub tag: String,
    /// "American".
    pub accent: String,
    pub quality: VoiceQuality,
    /// The download that holds the voice.
    pub pack: String,
    /// True if the voice is on this computer.
    pub ready: bool,
    /// True for a Natural voice that this computer cannot run as fast as the listening:
    /// "Slower on this computer: can pause while it prepares".
    pub prepares_ahead: bool,
}

/// One download of voices.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct VoicePack {
    pub id: String,
    pub quality: VoiceQuality,
    /// The languages that the download adds, as BCP 47 primary tags ("en", "fr").
    pub languages: Vec<String>,
    /// The size of the download in bytes.
    pub size: u64,
    /// `Ready`, `NotDownloaded`, `Downloading`, `Finishing` (the check of the files), or
    /// `Failed`.
    pub state: DictionaryState,
    /// The bytes of an unfinished download that this computer keeps.
    pub kept: u64,
}

/// One language of Settings › Reading › Listen.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SpeakLanguage {
    /// The BCP 47 primary tag: "en".
    pub language: String,
    /// The voice that speaks the language: the one that the user chose, else the one
    /// that Automatic picks. `None` if no voice of the language is ready.
    pub voice: Option<VoiceOption>,
    /// True if the user chose the voice ("Change…").
    pub chosen: bool,
    /// Every voice of the language, Natural first.
    pub voices: Vec<VoiceOption>,
    /// The download that the row offers when no voice of the language is ready: the
    /// Natural one if the language has one. `None` for a language without voices.
    pub offer: Option<VoicePack>,
}

/// A credit that the licence of a ready voice asks for: "Cori and Alba: Hi-Fi TTS by
/// Cori Samuel and others, under CC BY 4.0."
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VoiceCredit {
    /// The names of the ready voices that the credit is for.
    pub voices: Vec<String>,
    pub source: String,
    pub licence: String,
    pub licence_url: String,
}

/// Settings › Reading › Listen.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct SpeakSettings {
    pub languages: Vec<SpeakLanguage>,
    pub packs: Vec<VoicePack>,
    pub credits: Vec<VoiceCredit>,
}

/// The book that listening reads.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ListenSource {
    Book {
        library: LibraryId,
        book: BookId,
    },
    /// A book file outside every library, open in the reader.
    File(FileId),
}

/// Where listening starts.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ListenRequest {
    pub source: ListenSource,
    /// The spine paths of the chapters, in order.
    pub chapters: Vec<String>,
    pub from: ReadingPosition,
    /// True: listening starts at the word of `from`, not at the start of its sentence
    /// (Listen from here, a change of voice).
    #[serde(default)]
    pub word: bool,
    /// The language of the book, as the book stores it ("eng", "en-GB").
    pub language: Option<String>,
}

/// The answer to a request to listen.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ListenStart {
    /// Listening started with this voice.
    Started(VoiceOption),
    /// The book's own narration plays (EPUB 3 media overlays): no voice reads
    /// (`docs/reading/listening.md`, "Listening in the reader").
    Narration,
    /// No voice of the book's language is ready. `offer` is the download that would
    /// read it ("Listen with a natural English voice? 95 MB"); `None` if the language has
    /// no voice ("No voices for Japanese yet.").
    NoVoice {
        language: String,
        offer: Option<VoicePack>,
    },
}

/// What listening does.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ListenStatus {
    /// No listening.
    Off,
    /// The sentence to play is not ready yet.
    Preparing,
    Playing,
    Paused,
    /// The book ended.
    Ended,
    Failed(String),
}

/// The state of listening, for the player bar and the highlight of the reader.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ListenState {
    pub status: ListenStatus,
    pub source: Option<ListenSource>,
    /// The sentence that plays: its chapter (spine index) and its canonical range.
    pub chapter: u32,
    pub start: u32,
    pub end: u32,
    /// The word that plays: its canonical range in the chapter of the sentence. An estimate
    /// from the part of the audio that played.
    #[serde(default)]
    pub word: Option<std::ops::Range<u32>>,
    pub voice: Option<VoiceOption>,
    /// The speed: 0.75 to 2.
    pub speed: f32,
    /// An estimate of the seconds left in the chapter.
    pub chapter_seconds_left: Option<u32>,
    /// True while the book's own narration plays, not a voice. The word that plays is
    /// then the text of the part of the narration that plays: the book gives no time for
    /// each word, so the mark does not move inside a part. The page turns when the part
    /// that plays starts on the next page.
    #[serde(default)]
    pub narration: bool,
    /// True if the book has a narration that plays on this computer: the menu of the
    /// voice chip offers it.
    #[serde(default)]
    pub narrated: bool,
    /// True if the voice that reads is not the voice that the user chose for the book in Edit
    /// details: Automatic or the voice of the language picked it. The voice chip says it to
    /// a screen reader ("Heart · Natural (Automatic)").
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
            voice: None,
            speed: 1.0,
            chapter_seconds_left: None,
            narration: false,
            narrated: false,
            automatic: false,
        }
    }
}

/// A button of the player bar.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ListenControl {
    Pause,
    Resume,
    /// The next sentence.
    Forward,
    /// The start of the sentence, or the sentence before it.
    Back,
    Speed(f32),
    /// Starts again at the word of a place: the reader moved, Listen from here.
    Seek(ReadingPosition),
    /// Goes on in another voice of the book's language: the voice chip.
    Voice(String),
    /// Goes on with the book's own narration: the voice chip.
    Narration,
    Stop,
}

/// The audiobook of a book on this computer.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum AudiobookState {
    /// No audiobook. `voice` is the voice that "Create audiobook" would use; `None` if no
    /// voice of the book's language is ready. `voices` are the ready voices of the
    /// book's language, Natural first: with more than one, "Create audiobook…" asks
    /// which voice reads (`BookAudiobookVoice.dc.html`).
    None {
        voice: Option<VoiceOption>,
        #[serde(default)]
        voices: Vec<VoiceOption>,
        /// True if `voice` is not the voice that the user chose for the book in Edit details:
        /// Automatic or the voice of the language picked it. The menu says it to a screen
        /// reader ("Read by Heart · Natural (Automatic)").
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        automatic: bool,
        /// The percent of the book that a stopped run left on this computer, in `voice`:
        /// "Audiobook stopped at 12%" with Continue (`BookAudiobookStopped.dc.html`).
        /// `None` if no run of that voice stopped.
        #[serde(default)]
        kept: Option<u32>,
    },
    /// "Creating audiobook · 34%", with "About 6 h left" under the bar.
    Creating {
        percent: u32,
        /// An estimate of the seconds left, at the speed of the voice on this computer.
        /// `None` before the voice spoke a sentence.
        #[serde(default)]
        seconds_left: Option<u64>,
    },
    /// "Audiobook ready · 290 MB".
    Ready {
        bytes: u64,
        voice: String,
    },
    Failed {
        message: String,
    },
}

/// True if `tag` names a voice of the curated list ("natural-heart") and not a system voice
/// ("en-GB"): each id of the list starts with its quality.
pub fn is_voice_id(tag: &str) -> bool {
    tag.starts_with("natural-") || tag.starts_with("standard-")
}

/// The voice that Automatic picks among `ready`, the ready voices of one language, for a
/// book of variety `variety` ("en-AU"). A Natural voice first, unless a Natural voice
/// prepares ahead on this computer and a Standard voice is ready. Of those, the voice of
/// the nearest accent: the variety itself, then US English for "en-US" and "en-CA", UK
/// English for the other English varieties, then the first voice.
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
