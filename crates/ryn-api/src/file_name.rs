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
