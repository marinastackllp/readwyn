//! The language of the app and the fonts of its scripts (`docs/ui/text.md`, "The language of
//! the app"; `docs/storage.md`, "Script fonts"). They belong to this computer: the calls
//! never go over the wire.

use crate::DictionaryState;

pub use ryn_text::Script;

/// The font that the app uses for a script when this computer has a font of the system
/// and the Readwyn font.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ScriptFontUse {
    #[default]
    Readwyn,
    System,
}

/// The choice of Settings › Language and the state of the offers of a language.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LanguageSetting {
    /// The language that the user chose: a folder of `locales/`. `None`: the same as the
    /// system.
    pub chosen: Option<String>,
    /// The preferred languages of the system, the first first, as the system gives them
    /// (`ta-IN`, `zh-Hant-TW`, `ta_IN.UTF-8`).
    pub system: Vec<String>,
    /// The languages whose offer at the top of the library the user closed ("Not now").
    pub offers_closed: Vec<String>,
}

/// The Readwyn font of one script on this computer.
#[derive(Clone, Debug, PartialEq)]
pub struct ScriptFont {
    pub script: Script,
    /// The bytes of the whole download.
    pub size: u64,
    /// True if each file of the font is on this computer with its pinned hash.
    pub ready: bool,
    /// The download that goes on, or that failed.
    pub download: DictionaryState,
    /// The font that the user chose for the script in Settings, if any.
    pub used: Option<ScriptFontUse>,
    /// The families of the faces of the UI of the Readwyn font.
    pub families: Vec<String>,
    /// The families of the faces of the serif text of the Readwyn font.
    pub serif_families: Vec<String>,
}
