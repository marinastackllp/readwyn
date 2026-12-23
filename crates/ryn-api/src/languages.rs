use crate::DictionaryState;

pub use ryn_text::Script;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ScriptFontUse {
    #[default]
    Readwyn,
    System,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LanguageSetting {
    pub chosen: Option<String>,
    /// The first first, as the system gives them (`ta-IN`, `zh-Hant-TW`, `ta_IN.UTF-8`).
    pub system: Vec<String>,
    pub offers_closed: Vec<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ScriptFont {
    pub script: Script,
    pub size: u64,
    pub ready: bool,
    pub download: DictionaryState,
    pub used: Option<ScriptFontUse>,
    pub families: Vec<String>,
    pub serif_families: Vec<String>,
}
