use std::fs;
use std::path::{Path, PathBuf};

use crate::{Entry, published, write_published};

/// A published file never changes: other data goes into a new folder.
pub const SITE_FOLDER: &str = "voices/pronunciation/1";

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
    out.push((
        "LICENSE-piper-plus-g2p".to_owned(),
        plus.join("THIRD_PARTY_LICENSES.md"),
    ));
    out
}

/// The notices are not in the table of [`catalog_source`]: a new file of a pack changes the stamp
/// of each pack, and each pack downloads again.
pub fn notices(misaki: &Path) -> Vec<(String, PathBuf)> {
    ["NOTICE.md", "LICENSE-misaki"]
        .iter()
        .map(|name| ((*name).to_owned(), misaki.join("data").join(name)))
        .collect()
}

fn read(from: &Path) -> Result<Vec<u8>, String> {
    fs::read(from).map_err(|e| format!("{}: {e}", from.display()))
}

pub fn publish(sources: &[(String, PathBuf)], site_static: &Path) -> Result<Vec<Entry>, String> {
    let dest = site_static.join(SITE_FOLDER);
    let mut entries = Vec::new();
    let mut missing = Vec::new();
    for (name, from) in sources {
        let bytes = read(from)?;
        entries.push(Entry::of(name, &bytes));
        let to = dest.join(name);
        match published(&to)? {
            None => missing.push((to, bytes)),
            Some(have) if have == bytes => {}
            Some(_) => {
                return Err(format!(
                    "{} is published with other bytes than {}: raise the number in SITE_FOLDER",
                    to.display(),
                    from.display()
                ));
            }
        }
    }
    for (to, bytes) in &missing {
        write_published(to, bytes)?;
    }
    Ok(entries)
}

pub fn publish_notices(notices: &[(String, PathBuf)], site_static: &Path) -> Result<(), String> {
    let dest = site_static.join(SITE_FOLDER);
    for (name, from) in notices {
        write_published(&dest.join(name), &read(from)?)?;
    }
    Ok(())
}

pub fn catalog_source(entries: &[Entry]) -> String {
    let base = format!("https://readwyn.com/{SITE_FOLDER}/");
    let mut s = format!(
        "//! `cargo run -p espeak-build -- site` writes this file: do not edit it.\n\n\
         use crate::catalog::PackFile;\n\n\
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
