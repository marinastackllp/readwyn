//! The pronunciation data of the voices on readwyn.com (`docs/reading/listening.md`, "Downloads"):
//! the lexicons and the tagger of misaki-rs (Kokoro English), and the English dictionary of
//! piper-plus-g2p. The app binary embeds none of them: a pack that phonemizes English
//! downloads them into its folder `pronunciation/`.

use std::fs;
use std::path::{Path, PathBuf};

use crate::Entry;

/// The folder on readwyn.com. A published file never changes: other data goes into a new
/// folder.
pub const SITE_FOLDER: &str = "voices/pronunciation/1";

/// Each file of the data, by its name on readwyn.com, and where it comes from: `misaki` is
/// `vendor/misaki-rs`, `plus` the source of piper-plus-g2p from the registry.
pub fn sources(misaki: &Path, plus: &Path) -> Vec<(String, PathBuf)> {
    let mut out: Vec<(String, PathBuf)> = [
        "us_gold.json",
        "us_silver.json",
        "gb_gold.json",
        "gb_silver.json",
        "tagger.bin",
    ]
    .iter()
    .map(|name| ((*name).to_owned(), misaki.join("data").join(name)))
    .collect();
    out.push(("LICENSE-misaki-rs".to_owned(), misaki.join("LICENSE")));
    out.push((
        "cmudict_data.json".to_owned(),
        plus.join("data").join("cmudict_data.json"),
    ));
    // The licences of the data of piper-plus-g2p, with the BSD licence of the CMU
    // Pronouncing Dictionary.
    out.push((
        "LICENSE-piper-plus-g2p".to_owned(),
        plus.join("THIRD_PARTY_LICENSES.md"),
    ));
    out
}

/// The notices of the data of misaki-rs, by their name on readwyn.com: the sources and the
/// licences of the lexicons and of the tagger (`vendor/misaki-rs/data/NOTICE.md`), and the
/// licence file of Misaki. They lie beside the data on readwyn.com. They are not files of a
/// pack, so they are not in the table of [`catalog_source`]: a new file of a pack changes
/// the stamp of each pack, and each pack downloads again.
pub fn notices(misaki: &Path) -> Vec<(String, PathBuf)> {
    ["NOTICE.md", "LICENSE-misaki"]
        .iter()
        .map(|name| ((*name).to_owned(), misaki.join("data").join(name)))
        .collect()
}

/// Copies each source into `static/<SITE_FOLDER>/<name>` and returns each file with its
/// size and hash.
pub fn publish(sources: &[(String, PathBuf)], site_static: &Path) -> Result<Vec<Entry>, String> {
    let dest = site_static.join(SITE_FOLDER);
    fs::create_dir_all(&dest).map_err(|e| format!("{}: {e}", dest.display()))?;
    let mut entries = Vec::new();
    for (name, from) in sources {
        let bytes = fs::read(from).map_err(|e| format!("{}: {e}", from.display()))?;
        let to = dest.join(name);
        fs::write(&to, &bytes).map_err(|e| format!("{}: {e}", to.display()))?;
        entries.push(Entry {
            path: name.clone(),
            size: bytes.len() as u64,
            sha256: ryn_hash::sha256_hex(&bytes),
        });
    }
    Ok(entries)
}

/// The Rust source of `crates/ryn-tts/src/pronunciation_data.rs`.
pub fn catalog_source(entries: &[Entry]) -> String {
    let base = format!("https://readwyn.com/{SITE_FOLDER}/");
    let mut s = format!(
        "//! The pronunciation data that a download of voices takes (`docs/reading/listening.md`, \
         \"Downloads\").\n\
         //! `cargo run -p espeak-build -- site` writes this file: do not edit it.\n\n\
         use crate::catalog::PackFile;\n\n\
         /// A file of the data: its name in the folder of a pack, and its address.\n\
         macro_rules! pronunciation_file {{\n    \
         ($path:literal, $size:literal, $sha:literal) => {{\n        \
         PackFile {{\n            \
         name: concat!(\"pronunciation/\", $path),\n            \
         url: concat!(\"{base}\", $path),\n            \
         size: $size,\n            \
         sha256: $sha,\n        \
         }}\n    \
         }};\n\
         }}\n\n\
         /// Every file of the data on readwyn.com.\n\
         pub(crate) const FILES: &[PackFile] = &[\n"
    );
    for e in entries {
        s.push_str(&format!(
            "    pronunciation_file!(\"{}\", {}, \"{}\"),\n",
            e.path, e.size, e.sha256
        ));
    }
    s.push_str("];\n");
    s
}

/// The folder of the source of `name` `version` in the registry of Cargo.
pub fn registry_crate(name: &str, version: &str) -> Result<PathBuf, String> {
    let home = std::env::var_os("CARGO_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".cargo")))
        .ok_or("no CARGO_HOME and no HOME")?;
    let src = home.join("registry").join("src");
    let wanted = format!("{name}-{version}");
    for index in fs::read_dir(&src).map_err(|e| format!("{}: {e}", src.display()))? {
        let candidate = index.map_err(|e| e.to_string())?.path().join(&wanted);
        if candidate.is_dir() {
            return Ok(candidate);
        }
    }
    Err(format!(
        "no {wanted} in {}: run a build of ryn-tts first",
        src.display()
    ))
}

#[cfg(test)]
#[path = "pronunciation_tests.rs"]
mod tests;
