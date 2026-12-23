//! The book of an entry of an export file that names its book by its title: a clipping of
//! `My Clippings.txt` of a Kindle (`docs/devices/kindle.md`, "Highlights from My
//! Clippings.txt"), or an entry of `notes.txt` of an Android Tolino (`docs/devices/kobo.md`,
//! "The Android Tolinos"). The entry goes to the book of the device whose name its title
//! names.

use std::collections::{HashMap, HashSet};

use unicode_normalization::UnicodeNormalization;

/// The key of a title for matching: its letters and digits in lower case, each run of
/// other characters as one space. A file name has `_` where the title has `:`.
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

/// The title and the author of a title line: `Title (Author)`. The author is the last
/// group in brackets; a title can have brackets of its own. A Kindle clipping and an entry
/// of `notes.txt` of an Android Tolino start with such a line.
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

/// The length of a title key from which a file name can be one that the device cut short,
/// in the middle of a word. The real names seen on a Kindle were cut at about 100 to 160
/// characters.
const CUT_NAME: usize = 100;

/// The longest key of a book name that an entry title can name, in bytes. A Kindle names a
/// file in at most 255 bytes, and cuts a long name at about 100 to 160 characters. A longer
/// name, from calibre's list, names no entry: the bound keeps the look-ups of one title few
/// and short (`docs/security.md`).
const MAX_NAME_KEY: usize = 512;

/// The entries of an export file and the books of the device ([`by_title`]).
#[derive(Debug, Clone, PartialEq)]
pub struct ByTitle<'a, T> {
    /// The entries of each book, by the path of the book.
    pub found: HashMap<String, Vec<&'a T>>,
    /// The paths of the books that share the name that an entry names. The entry goes to
    /// none of them, so `found` is not all that the file has of such a book: a sync takes
    /// its highlights as unread, never as deleted (`docs/process.md`, "The data of the
    /// user").
    pub shared: HashSet<String>,
}

/// The entries of each book: `books` gives each book's path and the names it can have (its
/// calibre title, its file name, the title of its package), and `title` gives the title of
/// an entry. An entry title goes to the book with the longest name that it names; if two
/// books have that name, to none ([`ByTitle::shared`]).
///
/// A title names a name that is the same key, or the start of the key before a space, or
/// any start of the key if the name is long (`CUT_NAME`). The names are keys of a map, and
/// each title looks up only these starts, of the lengths that a name has. A file of many
/// titles and many books costs no comparison of each title with each book
/// (`docs/security.md`).
pub fn by_title<'a, T>(
    entries: &'a [T],
    title: impl Fn(&T) -> &str,
    books: &[(String, Vec<String>)],
) -> ByTitle<'a, T> {
    // Each name key and the books that have it, each book once.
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
    // The lengths that a name key has, and the long ones among them.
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
    // The name keys of several books that an entry names, each once: many titles can name
    // the one name of many books.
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
