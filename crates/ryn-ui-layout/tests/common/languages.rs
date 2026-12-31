use super::*;

pub fn script_fonts(ready: bool) -> Vec<ScriptFont> {
    Script::ALL
        .into_iter()
        .map(|script| ScriptFont {
            script,
            size: 800_000,
            ready,
            download: DictionaryState::NotDownloaded,
            used: None,
            families: vec![],
            serif_families: vec![],
        })
        .collect()
}
