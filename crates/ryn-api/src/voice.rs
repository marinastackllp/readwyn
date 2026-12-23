use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum VoiceSource {
    Setting,
    Spelling,
    Isbn,
    Publisher,
    LanguageTag,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct BookVoice {
    pub automatic: Option<String>,
    pub source: Option<VoiceSource>,
    /// The ID of a downloaded voice ("natural-emma"), or a BCP 47 tag for the system voice ("en").
    /// `None` means automatic.
    pub chosen: Option<String>,
}

impl BookVoice {
    pub fn effective(&self) -> Option<&str> {
        self.chosen.as_deref().or(self.automatic.as_deref())
    }
}

pub fn picked_automatically(book: Option<&BookVoice>, voice: &str) -> bool {
    book.and_then(|b| b.chosen.as_deref()) != Some(voice)
}

pub const DEFAULT_LANGUAGE: &str = "eng";

pub const DEFAULT_LANGUAGE_TAG: &str = "en";

pub fn language_tag(code: &str) -> String {
    crate::language_code::two_letter(code).map_or_else(|| code.to_owned(), str::to_owned)
}

#[cfg(test)]
#[path = "voice_tests.rs"]
mod tests;
