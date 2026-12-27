use std::path::Path;

use ryn_parse::clean::{clean_text, clean_value};

/// A file name has at most 255 bytes on ext4 and APFS: the rest is for "…" and the words after the
/// title in each language.
const MAX_TITLE_BYTES: usize = 200;

pub fn of_title(title: &str, stand_in: char) -> String {
    let clean: String = title
        .chars()
        .map(|c| match c {
            '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|' => stand_in,
            c if c.is_control() => stand_in,
            c => c,
        })
        .collect();
    let clean = clean.split_whitespace().collect::<Vec<_>>().join(" ");
    ryn_parse::cut::cut_text(clean.trim_matches(['.', ' ']), MAX_TITLE_BYTES)
}

pub fn name_of(path: &Path) -> String {
    match path.file_name() {
        Some(name) => {
            let name = name.to_string_lossy();
            clean_value(&name)
                .filter(|clean| clean != "." && clean != "..")
                .unwrap_or_else(|| name.into_owned())
        }
        None => clean_text(&path.display().to_string()),
    }
}

#[cfg(test)]
#[path = "file_name_clean_text_tests.rs"]
mod clean_text_tests;
