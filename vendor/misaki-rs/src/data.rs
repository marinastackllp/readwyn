use crate::lexicon::PhonemeEntry;
use serde_json;
use std::collections::HashMap;
use std::path::Path;

/// Readwyn: the lexicons are files of a folder (`<name>.json`), not a part of the binary.
/// Readwyn downloads them with a pack of voices (vendor/misaki-rs/READWYN.md).
pub fn load_lexicon(folder: &Path, name: &str) -> Result<HashMap<String, PhonemeEntry>, String> {
    let path = folder.join(format!("{name}.json"));
    let text = std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    serde_json::from_str(&text).map_err(|e| format!("{}: {e}", path.display()))
}

/// The folder of the data of this crate, for its own tests.
#[cfg(test)]
pub fn crate_folder() -> &'static Path {
    Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/data"))
}
