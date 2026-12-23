//! The part of a file name that a title gives, where the user can choose another name (a
//! save dialog).

/// `title` as the part of a file name on macOS, Linux, and Windows. The dots at the ends go,
/// so the name is no hidden file. The result can be empty.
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
    clean.trim_matches(['.', ' ']).to_owned()
}
