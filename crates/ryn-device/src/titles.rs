use std::collections::{HashMap, HashSet};

use unicode_normalization::UnicodeNormalization;

/// A file name has `_` where the title has `:`.
pub fn title_key(title: &str) -> String {
    title
        .nfc()
        .flat_map(char::to_lowercase)
        .map(|c| if c.is_alphanumeric() { c } else { ' ' })
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

pub fn title_and_author(line: &str) -> (String, Option<String>) {
    let Some(inner) = line.strip_suffix(')') else {
        return (line.to_owned(), None);
    };
    let mut depth = 0usize;
    for (i, c) in inner.char_indices().rev() {
        match c {
            ')' => depth += 1,
            '(' if depth == 0 => {
                let title = inner[..i].trim();
                let author = inner[i + 1..].trim();
                if title.is_empty() || author.is_empty() {
                    break;
                }
                return (title.to_owned(), Some(author.to_owned()));
            }
            '(' => depth -= 1,
            _ => {}
        }
    }
    (line.to_owned(), None)
}

/// A device leaves out the author of a book without one, so [`title_and_author`] takes brackets at
/// the end of its title as the author. The names of the books tell the two apart.
pub fn join_titles_with_brackets<'a>(
    entries: impl Iterator<Item = (&'a mut String, &'a mut Option<String>)>,
    books: &[(String, Vec<String>)],
) {
    let mut whole: HashSet<String> = HashSet::new();
    for (_, names) in books {
        let keys: Vec<String> = names.iter().map(|n| title_key(n)).collect();
        for (name, key) in names.iter().zip(&keys) {
            let (title, brackets) = title_and_author(name.trim());
            if brackets.is_some() && !keys.contains(&title_key(&title)) {
                whole.insert(key.clone());
            }
        }
    }
    if whole.is_empty() {
        return;
    }
    for (title, author) in entries {
        let Some(brackets) = author else { continue };
        let line = format!("{title} ({brackets})");
        if whole.contains(&title_key(&line)) {
            *title = line;
            *author = None;
        }
    }
}

/// In bytes. From this length on, a name can be one that the device cut inside a word: the real
/// names of a Kindle were cut at about 100 to 160 characters.
const CUT_NAME: usize = 100;

/// In bytes. A Kindle names a file in at most 255 bytes. The bound keeps the look-ups of one title
/// few and short.
const MAX_NAME_KEY: usize = 512;

#[derive(Debug, Clone, PartialEq)]
pub struct ByTitle<'a, T> {
    pub found: HashMap<String, Vec<&'a T>>,
    /// The paths of the books that share the name that an entry names. `found` leaves out such
    /// entries, so a sync takes the highlights of these books as unread, never as deleted.
    pub shared: HashSet<String>,
}

pub fn by_title<'a, T>(
    entries: &'a [T],
    title: impl Fn(&T) -> &str,
    books: &[(String, Vec<String>)],
) -> ByTitle<'a, T> {
    let mut named: HashMap<String, Vec<&str>> = HashMap::new();
    for (path, names) in books {
        for name in names.iter().map(|n| title_key(n)) {
            if name.is_empty() || name.len() > MAX_NAME_KEY {
                continue;
            }
            let paths = named.entry(name).or_default();
            if !paths.contains(&path.as_str()) {
                paths.push(path);
            }
        }
    }
    let mut lengths = vec![false; MAX_NAME_KEY + 1];
    for key in named.keys() {
        if let Some(seen) = lengths.get_mut(key.len()) {
            *seen = true;
        }
    }
    let has_length = |len: usize| lengths.get(len).copied().unwrap_or(false);
    let long: Vec<usize> = (CUT_NAME..=MAX_NAME_KEY)
        .filter(|&l| has_length(l))
        .collect();
    let mut found: HashMap<String, Option<&str>> = HashMap::new();
    let mut shared: HashSet<&str> = HashSet::new();
    let mut out: HashMap<String, Vec<&T>> = HashMap::new();
    for entry in entries {
        let entry_title = title(entry);
        let book = found.entry(entry_title.to_owned()).or_insert_with(|| {
            let key = title_key(entry_title);
            let words = key
                .match_indices(' ')
                .map(|(at, _)| at)
                .take_while(|&at| at <= MAX_NAME_KEY);
            let cuts = long.iter().copied().filter(|&len| len < key.len());
            let best = words
                .chain(cuts)
                .chain([key.len()])
                .filter(|&len| has_length(len))
                .filter_map(|len| Some((len, named.get_key_value(key.get(..len)?)?)))
                .max_by_key(|&(len, _)| len)?;
            let (name, paths) = best.1;
            match paths.as_slice() {
                [only] => Some(*only),
                _ => {
                    shared.insert(name);
                    None
                }
            }
        });
        if let Some(path) = book {
            out.entry((*path).to_owned()).or_default().push(entry);
        }
    }
    let shared = shared
        .into_iter()
        .filter_map(|name| named.get(name))
        .flatten()
        .map(|path| (*path).to_owned())
        .collect();
    ByTitle { found: out, shared }
}

#[cfg(test)]
#[path = "titles_tests.rs"]
mod tests;
