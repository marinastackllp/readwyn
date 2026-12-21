//! The voice of a book: the variety of its language that the speech of a looked-up term
//! uses, for example "en-AU" for an Australian novel.

use serde::{Deserialize, Serialize};

/// Where the automatic voice of a book comes from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum VoiceSource {
    /// Words of the setting in the text, for example "arvo" or "lakh".
    Setting,
    /// The spelling of the text, for example "colour" or "color".
    Spelling,
    Isbn,
    /// The publisher, or a "first published in" line of the book.
    Publisher,
    /// The language tag of the book file, for example `en-AU`.
    LanguageTag,
}

/// The voice of a book, as Edit details shows it.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct BookVoice {
    /// The automatic voice as a BCP 47 tag, for example "en-AU". `None` if nothing
    /// decided it: the system voice of the language speaks.
    pub automatic: Option<String>,
    pub source: Option<VoiceSource>,
    /// The voice that the user chose in Edit details, as a BCP 47 tag. A tag without a
    /// region ("en") is the system voice of the language. `None` means automatic.
    pub chosen: Option<String>,
}

impl BookVoice {
    /// The voice that speaks: the chosen one, else the automatic one.
    pub fn effective(&self) -> Option<&str> {
        self.chosen.as_deref().or(self.automatic.as_deref())
    }
}

/// True if `voice`, the identity of the voice that reads a book ("natural-emma"), is not the
/// voice that the user chose for the book (`book`): Automatic or the voice of the language
/// picked it, as Edit details says "Automatic". A chosen voice that is not ready does not
/// read, so the voice that reads in its place is automatic too.
pub fn picked_automatically(book: Option<&BookVoice>, voice: &str) -> bool {
    book.and_then(|b| b.chosen.as_deref()) != Some(voice)
}

/// The language of the voices of a book without a language, as ISO 639-2.
pub const DEFAULT_LANGUAGE: &str = "eng";

/// The language of a book without a language, as a BCP 47 tag.
pub const DEFAULT_LANGUAGE_TAG: &str = "en";

/// The BCP 47 tag of a language code of a book: "eng" gives "en". A code without a known
/// two-letter form stays ([`crate::language_code::two_letter`]).
pub fn language_tag(code: &str) -> String {
    crate::language_code::two_letter(code).map_or_else(|| code.to_owned(), str::to_owned)
}

#[cfg(test)]
#[path = "voice_tests.rs"]
mod tests;
