//! macOS takes the English of `Info.plist` for a key that `InfoPlist.strings` does not have.
//! The tool replaces the values of the translated keys in `macos/Info.plist`: they are only
//! placeholders.

use std::path::Path;

use crate::Catalog;

const SYSTEM: &str = "mac";

pub const APP_KEYS: [(&str, &str); 3] = [
    ("CFBundleDisplayName", "package-name"),
    ("CFBundleName", "package-name"),
    ("NSLocalNetworkUsageDescription", "package-local-network"),
];

pub const PREVIEW_KEYS: [(&str, &str); 1] = [("CFBundleDisplayName", "package-name")];

#[derive(Debug)]
pub struct Bundle {
    pub info_plist: String,
    pub strings: Vec<(String, String)>,
}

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
