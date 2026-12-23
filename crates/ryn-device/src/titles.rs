use std::collections::{HashMap, HashSet};

use unicode_normalization::UnicodeNormalization;

use crate::calibre::AuthorText;

/// A file name has `_` where the title has `:`.
pub fn title_key(title: &str) -> String {
    key_and_ends(title).0
}

/// The key of a title, and each length at which a word of it ends, with true if a subtitle or
/// a series follows: after `dune` in `Dune: Deluxe Edition` and `Dune (Book 1)`, but not in
/// `Dune Messiah` and `Dune's Children`.
fn key_and_ends(title: &str) -> (String, Vec<(usize, bool)>) {
    let mut key = String::new();
    let mut ends = Vec::new();
    let mut gap = String::new();
    for c in title.nfc().flat_map(char::to_lowercase) {
        if !c.is_alphanumeric() {
            gap.push(c);
            continue;
        }
        if !gap.is_empty() && !key.is_empty() {
            ends.push((key.len(), starts_a_subtitle(&gap)));
            key.push(' ');
        }
        gap.clear();
        key.push(c);
    }
    (key, ends)
}

fn starts_a_subtitle(gap: &str) -> bool {
    gap.contains([
        ':', '：', '–', '—', '(', '[', '（', '［', '【', '〔', '〈', '《', '「', '『', '？', '！',
        '～', '｜',
    ]) || (gap.contains(char::is_whitespace)
        && gap.contains([',', '.', ';', '-', '_', '/', '?', '!', '|', '~', '…']))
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
    books: &[NamedBook],
) {
    let mut whole: HashSet<String> = HashSet::new();
    for NamedBook { names, .. } in books {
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

/// The most books of one name, and the most authors of one book, that the match compares with
/// the author of an entry: a crafted device can have thousands of each.
const MAX_COMPARED: usize = 8;

/// The most bytes of the author text of an entry that the match reads.
const MAX_AUTHOR_TEXT: usize = 512;

#[derive(Debug, Clone, PartialEq)]
pub struct NamedBook {
    pub path: String,
    /// The names that an entry can have for the book: its calibre title, its file name, the
    /// title of its package.
    pub names: Vec<String>,
    /// Empty if the device does not tell them: then each author agrees.
    pub authors: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TitleRule {
    Whole,
    /// The title is a name of the book, or goes on after it with a subtitle or a series, or
    /// goes on in any way after a name that the device cut short (`CUT_NAME`).
    Start,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ByTitle<'a, T> {
    pub found: HashMap<String, Vec<&'a T>>,
    /// The paths of the books that share the name that an entry names, and under
    /// [`TitleRule::Start`] the path of a book whose name starts the title of an entry that is
    /// not clearly of the book. The entry goes to none of them, so `found` can lack an entry of
    /// such a book: a sync never takes its highlights as deleted
    /// (`docs/information/storage.md`, "Never lose data of the user").
    pub shared: HashSet<String>,
    pub without_book: Vec<&'a T>,
}

#[derive(Clone, Copy)]
enum Goes<'a> {
    To(&'a str),
    Shared,
    Nowhere,
}

/// The entries of each book. `line` gives the title and the author of an entry. An entry
/// goes to the book with the longest name that its title names under `rule`; if two books
/// have that name, to none ([`ByTitle::shared`]). A book whose author disagrees with the
/// author of the entry is another book.
///
/// The names are keys of a map, and each title looks up only its starts, of the lengths that
/// a name has. A file of many titles and many books costs no comparison of each title with
/// each book.
pub fn by_title<'a, T>(
    entries: &'a [T],
    line: impl Fn(&T) -> (&str, Option<&str>),
    books: &[NamedBook],
    rule: TitleRule,
) -> ByTitle<'a, T> {
    let books: Vec<(&str, Vec<Author>, &[String])> = books
        .iter()
        .map(|book| {
            let authors = book.authors.iter().map(|a| Author::of(a));
            let known = authors.filter(|a| !a.text.is_empty()).take(MAX_COMPARED);
            (book.path.as_str(), known.collect(), book.names.as_slice())
        })
        .collect();
    let mut named: HashMap<String, Vec<usize>> = HashMap::new();
    for (at, (_, _, names)) in books.iter().enumerate() {
        for name in names.iter().map(|n| title_key(n)) {
            if name.is_empty() || name.len() > MAX_NAME_KEY {
                continue;
            }
            let same = named.entry(name).or_default();
            if same.last() != Some(&at) {
                same.push(at);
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
    // The author of the entries whose title is a name: the author of a book that has none.
    let mut heard: HashMap<String, Vec<Author>> = HashMap::new();
    if rule == TitleRule::Start {
        for entry in entries {
            if let (title, Some(author)) = line(entry)
                && let key = title_key(title)
                && named.contains_key(&key)
            {
                heard
                    .entry(key)
                    .or_insert_with(|| vec![Author::of(cut(author))]);
            }
        }
    }
    let mut goes: HashMap<(&str, Option<&str>), Goes> = HashMap::new();
    // The name keys of the books of `ByTitle::shared`, each once: many titles can name the
    // one name of many books.
    let mut shared: HashSet<&str> = HashSet::new();
    let mut found: HashMap<String, Vec<&T>> = HashMap::new();
    let mut without_book = Vec::new();
    for entry in entries {
        let (title, author) = line(entry);
        let to = *goes.entry((title, author)).or_insert_with(|| {
            let (key, ends) = key_and_ends(title);
            // The cuts come last: of two equal lengths, `max_by_key` takes the last one.
            let starts = ends
                .into_iter()
                .chain(
                    long.iter()
                        .filter(|&&len| len < key.len())
                        .map(|&len| (len, true)),
                )
                .filter(|_| rule == TitleRule::Start);
            let best = starts
                .chain([(key.len(), true)])
                .filter(|&(len, _)| has_length(len))
                .filter_map(|(len, clear)| Some((named.get_key_value(key.get(..len)?)?, clear)))
                .max_by_key(|((name, _), _)| name.len());
            let Some(((name, same), clear)) = best else {
                return Goes::Nowhere;
            };
            let whole = name.len() == key.len();
            let author = author.map(EntryAuthor::of);
            let is_of = |at: usize| {
                let known = match (&books[at].1, heard.get(name)) {
                    (known, Some(heard)) if known.is_empty() && !whole => heard,
                    (known, _) => known,
                };
                author.as_ref().is_none_or(|author| author.agrees(known))
            };
            let mut of_author = same
                .iter()
                .filter(|&&at| clear && (same.len() > MAX_COMPARED || is_of(at)));
            match (of_author.next(), of_author.next()) {
                (Some(&only), None) => Goes::To(books[only].0),
                (None, _) if rule == TitleRule::Whole => Goes::Nowhere,
                _ => {
                    shared.insert(name);
                    Goes::Shared
                }
            }
        });
        match to {
            Goes::To(path) => found.entry(path.to_owned()).or_default().push(entry),
            Goes::Shared => {}
            Goes::Nowhere => without_book.push(entry),
        }
    }
    let shared = shared
        .into_iter()
        .filter_map(|name| named.get(name))
        .flatten()
        .map(|&at| books[at].0.to_owned())
        .collect();
    ByTitle {
        found,
        shared,
        without_book,
    }
}

fn cut(author: &str) -> &str {
    &author[..author.floor_char_boundary(MAX_AUTHOR_TEXT)]
}

struct Author {
    text: AuthorText,
    /// If the name has Latin letters, and if it has Chinese characters.
    script: (bool, bool),
}

impl Author {
    fn of(name: &str) -> Author {
        // Without its dots, `J.R.R.` has the words of `J. R. R.`.
        let name = ryn_search::loose::fold(name).replace('.', " ");
        Author {
            script: (
                name.contains(|c: char| c.is_ascii_alphabetic()),
                name.contains(
                    |c: char| matches!(c, '\u{3400}'..='\u{4DBF}' | '\u{4E00}'..='\u{9FFF}'),
                ),
            ),
            text: AuthorText::of(&name),
        }
    }
}

/// The author text of an entry. A device writes the sort name of each author:
/// `Tolkien, J. R. R.; Lee, Alan`.
struct EntryAuthor {
    all: Author,
    each: Vec<Author>,
}

impl EntryAuthor {
    fn of(text: &str) -> EntryAuthor {
        let names: Vec<String> = cut(text)
            .split(';')
            .map(str::trim)
            .map(|name| ryn_parse::names::first_last(name).unwrap_or_else(|| name.to_owned()))
            .collect();
        EntryAuthor {
            all: Author::of(&names.join(", ")),
            each: names
                .iter()
                .take(MAX_COMPARED)
                .map(|name| Author::of(name))
                .collect(),
        }
    }

    /// True if no author is known, or if the text names one of `known`.
    fn agrees(&self, known: &[Author]) -> bool {
        known.is_empty()
            || self.all.text.is_empty()
            || known.iter().any(|author| {
                // A sort name can be in Latin letters, or in kana for a name in kanji.
                author.script != self.all.script
                    || self.all.text.names(&author.text)
                    || self.each.iter().any(|name| author.text.names(&name.text))
            })
    }
}

#[cfg(test)]
#[path = "titles_tests.rs"]
mod tests;
