//! The sources of the fonts: the variable Noto fonts of github.com/google/fonts at one
//! commit, each pinned by its SHA-256. All of them use the SIL Open Font License 1.1.

use std::path::Path;

use ryn_text::Script;

use crate::{Result, err};

/// The commit of github.com/google/fonts that the sources come from.
pub const GOOGLE_FONTS_COMMIT: &str = "06bfe0d62a98375cb09c942fa18e68bd32cff057";

/// One variable font of google/fonts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Source {
    pub script: Script,
    /// The family of the font, which the static faces keep.
    pub family: &'static str,
    /// True for the face of the serif text of the design, false for the face of the UI.
    pub serif: bool,
    /// The path of the font in google/fonts. SOURCE_DIR holds it under its file name.
    pub path: &'static str,
    pub sha256: &'static str,
}

impl Source {
    /// The name of the file in SOURCE_DIR: the last part of its path.
    pub fn file_name(&self) -> &'static str {
        self.path.rsplit('/').next().unwrap_or(self.path)
    }

    /// The folder of the font in google/fonts (`notosansjp`), which names its licence in
    /// SOURCE_DIR (`OFL-notosansjp.txt`).
    pub fn folder(&self) -> &'static str {
        self.path.split('/').nth(1).unwrap_or(self.path)
    }
}

const fn source(
    script: Script,
    family: &'static str,
    serif: bool,
    path: &'static str,
    sha256: &'static str,
) -> Source {
    Source {
        script,
        family,
        serif,
        path,
        sha256,
    }
}

pub const SOURCES: &[Source] = &[
    source(
        Script::Tamil,
        "Noto Sans Tamil",
        false,
        "ofl/notosanstamil/NotoSansTamil[wdth,wght].ttf",
        "aa3a9b321f4b0bb2c40203ffbde9af89713227866e0e13f76e5b9eeea727cf88",
    ),
    source(
        Script::Tamil,
        "Noto Serif Tamil",
        true,
        "ofl/notoseriftamil/NotoSerifTamil[wdth,wght].ttf",
        "4b10fe56ee22907a80136c16dbe386ee20f3bf116332b35128bb35eeb775d91e",
    ),
    source(
        Script::Japanese,
        "Noto Sans JP",
        false,
        "ofl/notosansjp/NotoSansJP[wght].ttf",
        "c2f3b4d463500a2ddcd3849cded1fceeb9fd6d1c32e6cbecd568453ba50fc68f",
    ),
    source(
        Script::Japanese,
        "Noto Serif JP",
        true,
        "ofl/notoserifjp/NotoSerifJP[wght].ttf",
        "2fd527ba12b6a44ec30d796d633360da0aeba6c5d4af1304ce12bb4dc15a7dfc",
    ),
    source(
        Script::SimplifiedChinese,
        "Noto Sans SC",
        false,
        "ofl/notosanssc/NotoSansSC[wght].ttf",
        "a3041811a78c361b1de50f953c805e0244951c21c5bd412f7232ef0d899af0da",
    ),
    source(
        Script::SimplifiedChinese,
        "Noto Serif SC",
        true,
        "ofl/notoserifsc/NotoSerifSC[wght].ttf",
        "050080d9255a86808f2945bffac582b31ef32bc36411ce29563b4961670c66f9",
    ),
    source(
        Script::TraditionalChinese,
        "Noto Sans TC",
        false,
        "ofl/notosanstc/NotoSansTC[wght].ttf",
        "864727d210d54f2537bbe23b3a839436c3992af72de9322af5270897246bd44f",
    ),
    source(
        Script::TraditionalChinese,
        "Noto Serif TC",
        true,
        "ofl/notoseriftc/NotoSerifTC[wght].ttf",
        "0077e18f57c6908f4a000969880940bdb0dad057c0e8d98b49dc364c3d1b09c6",
    ),
    source(
        Script::Korean,
        "Noto Sans KR",
        false,
        "ofl/notosanskr/NotoSansKR[wght].ttf",
        "194018e6b2b293a7964f037b25c0249ce1418bc9ab3c971060a03aa57861e252",
    ),
    source(
        Script::Korean,
        "Noto Serif KR",
        true,
        "ofl/notoserifkr/NotoSerifKR[wght].ttf",
        "11f8d5de6f1b79195efba3828aaa2ec95c1178f5ae976fb23c8d53250a9938f3",
    ),
];

/// The licence files of the app (`crates/ryn-ui/assets/fonts/`), each with the folders of
/// google/fonts whose `OFL.txt` it is. The `OFL.txt` of the folders of one file are the
/// same text: the Noto CJK sans fonts carry the licence of Adobe (with the Reserved Font
/// Name "Source"), the Noto CJK serif fonts the licence of Google, and both Tamil fonts the
/// licence of the Noto Project Authors.
pub const LICENCES: &[(&str, &[&str])] = &[
    ("OFL-noto-tamil.txt", &["notosanstamil", "notoseriftamil"]),
    (
        "OFL-noto-sans-cjk.txt",
        &["notosansjp", "notosanssc", "notosanstc", "notosanskr"],
    ),
    (
        "OFL-noto-serif-cjk.txt",
        &["notoserifjp", "notoserifsc", "notoseriftc", "notoserifkr"],
    ),
];

/// The UI face of `script` (Sans), and its serif face.
pub fn of(script: Script, serif: bool) -> Result<&'static Source> {
    SOURCES
        .iter()
        .find(|s| s.script == script && s.serif == serif)
        .ok_or_else(|| err(format!("no source for {script:?}")))
}

/// The bytes of `source` from `dir`, if they have its SHA-256.
pub fn read(dir: &Path, source: &Source) -> Result<Vec<u8>> {
    let path = dir.join(source.file_name());
    let bytes =
        std::fs::read(&path).map_err(|e| err(format!("cannot read {}: {e}", path.display())))?;
    let found = ryn_hash::sha256_hex(&bytes);
    if found != source.sha256 {
        return Err(err(format!(
            "{} has the SHA-256 {found}, not {} of google/fonts {GOOGLE_FONTS_COMMIT}",
            path.display(),
            source.sha256
        )));
    }
    Ok(bytes)
}

/// The text of each licence file of [`LICENCES`], from the `OFL-<folder>.txt` files of
/// `dir`. The files of one licence must be the same text.
pub fn licences(dir: &Path) -> Result<Vec<(&'static str, Vec<u8>)>> {
    let mut out = Vec::new();
    for (name, folders) in LICENCES {
        let mut text: Option<Vec<u8>> = None;
        for folder in *folders {
            let path = dir.join(format!("OFL-{folder}.txt"));
            let bytes = std::fs::read(&path)
                .map_err(|e| err(format!("cannot read {}: {e}", path.display())))?;
            match &text {
                Some(first) if *first != bytes => {
                    return Err(err(format!(
                        "{} differs from the other licences of {name}",
                        path.display()
                    )));
                }
                Some(_) => {}
                None => text = Some(bytes),
            }
        }
        out.push((*name, text.unwrap_or_default()));
    }
    Ok(out)
}

#[cfg(test)]
#[path = "sources_tests.rs"]
mod tests;
