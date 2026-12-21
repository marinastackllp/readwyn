//! The languages of a bundle of macOS (`docs/build-and-test.md`, "The languages of the
//! bundle"): `CFBundleLocalizations` in `Info.plist`, and a folder `<language>.lproj` with
//! `InfoPlist.strings` for each language.
//!
//! The folder names are the names of macOS, for example `ta.lproj`, `zh-Hans.lproj`, and
//! `pt-BR.lproj`. A key that a language does not translate is not in its file: macOS then
//! takes the English of `Info.plist`, which the tool writes from `locales/en/`. The values in
//! `macos/Info.plist` are only placeholders of the same words. `LSHasLocalizedDisplayName` of `macos/Info.plist` tells the Finder to take
//! the name of the app from `InfoPlist.strings`. The Dock tile plug-in shows no text, and the
//! accent icon helpers are background programs without a name that the user sees: they
//! declare no language.

use std::path::Path;

use crate::Catalog;

/// The value of `$system` on macOS.
const SYSTEM: &str = "mac";

/// The keys of `Info.plist` of the app that each language translates, with their messages.
pub const APP_KEYS: [(&str, &str); 3] = [
    ("CFBundleDisplayName", "package-name"),
    ("CFBundleName", "package-name"),
    ("NSLocalNetworkUsageDescription", "package-local-network"),
];

/// The keys of `Info.plist` of the Quick Look extension that each language translates:
/// System Settings › Login Items & Extensions shows the name of the extension.
pub const PREVIEW_KEYS: [(&str, &str); 1] = [("CFBundleDisplayName", "package-name")];

/// A bundle with its languages.
#[derive(Debug)]
pub struct Bundle {
    /// `Info.plist` with `CFBundleLocalizations` and the English text of each key.
    pub info_plist: String,
    /// Each language with the text of its `InfoPlist.strings`, English first.
    pub strings: Vec<(String, String)>,
}

/// The bundle of `info_plist` (an XML property list) with the languages of `catalog`. Each
/// key of `keys` must be in the top dictionary of `info_plist`, with a string value.
pub fn declare(
    info_plist: &str,
    keys: &[(&str, &str)],
    catalog: &Catalog,
) -> Result<Bundle, String> {
    if info_plist.contains("<key>CFBundleLocalizations</key>") {
        return Err("Info.plist already has CFBundleLocalizations".to_owned());
    }
    let languages = catalog.languages();
    let mut plist = with_localizations(info_plist, &languages)?;
    let mut strings: Vec<(String, String)> = languages
        .iter()
        .map(|language| {
            let header = format!(
                "/* The texts of the bundle in {language}, from the messages of \
                 locales/{language}/ (tools/language-declarations). */\n"
            );
            ((*language).to_owned(), header)
        })
        .collect();
    for (key, id) in keys {
        let translations = catalog.translations(id, SYSTEM)?;
        // The first is English (`Catalog::translations`).
        if let Some((_, english)) = translations.first() {
            plist = with_string(&plist, key, english)?;
        }
        for (language, text) in &translations {
            if let Some((_, file)) = strings.iter_mut().find(|(l, _)| l == language) {
                file.push_str(&format!("\"{key}\" = \"{}\";\n", quoted(text)));
            }
        }
    }
    Ok(Bundle {
        info_plist: plist,
        strings,
    })
}

/// Declares the languages of `catalog` in the bundle whose `Contents` folder is
/// `contents`: it rewrites `Contents/Info.plist` and writes
/// `Contents/Resources/<language>.lproj/InfoPlist.strings`.
pub fn write(contents: &Path, keys: &[(&str, &str)], catalog: &Catalog) -> Result<(), String> {
    let path = contents.join("Info.plist");
    let plist = std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    let bundle = declare(&plist, keys, catalog).map_err(|e| format!("{}: {e}", path.display()))?;
    std::fs::write(&path, &bundle.info_plist).map_err(|e| format!("{}: {e}", path.display()))?;
    for (language, text) in &bundle.strings {
        let folder = contents.join("Resources").join(format!("{language}.lproj"));
        std::fs::create_dir_all(&folder).map_err(|e| format!("{}: {e}", folder.display()))?;
        let file = folder.join("InfoPlist.strings");
        std::fs::write(&file, text).map_err(|e| format!("{}: {e}", file.display()))?;
    }
    Ok(())
}

/// `plist` with `CFBundleLocalizations` first in its top dictionary.
fn with_localizations(plist: &str, languages: &[&str]) -> Result<String, String> {
    let start = plist
        .find("<plist")
        .and_then(|at| plist[at..].find("<dict>").map(|d| at + d + "<dict>".len()))
        .ok_or("Info.plist has no top dictionary")?;
    let mut list = String::from("\n\t<key>CFBundleLocalizations</key>\n\t<array>");
    for language in languages {
        list.push_str(&format!(
            "\n\t\t<string>{}</string>",
            ryn_parse::escape::xml(language)
        ));
    }
    list.push_str("\n\t</array>");
    Ok(format!("{}{list}{}", &plist[..start], &plist[start..]))
}

/// `plist` with `text` as the string value of `key`.
fn with_string(plist: &str, key: &str, text: &str) -> Result<String, String> {
    let marker = format!("<key>{key}</key>");
    let missing = || format!("Info.plist has no string value of {key}");
    let after_key = plist.find(&marker).ok_or_else(missing)? + marker.len();
    let rest = &plist[after_key..];
    let open = rest.find("<string>").ok_or_else(missing)?;
    if !rest[..open].trim().is_empty() {
        return Err(missing());
    }
    let value_start = after_key + open + "<string>".len();
    let value_end = value_start + plist[value_start..].find("</string>").ok_or_else(missing)?;
    Ok(format!(
        "{}{}{}",
        &plist[..value_start],
        ryn_parse::escape::xml(text),
        &plist[value_end..]
    ))
}

/// `text` inside the quotes of a `.strings` file.
fn quoted(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            c => out.push(c),
        }
    }
    out
}

#[cfg(test)]
#[path = "macos_tests.rs"]
mod tests;
