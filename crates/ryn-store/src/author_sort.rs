//! The sort key of an author: the last name first, without accents and case, so that
//! SQLite sorts the books by a plain text index (`docs/library/view.md`, "Sort by author").
//! [`author_sort_key`] gives the rules that find the last name.

use unicode_normalization::UnicodeNormalization;

/// Comes between the last name and the other names of a key. It sorts before every
/// letter and before a space, so "Le" comes before "Le Guin".
const SEPARATOR: char = '\u{1}';

/// A word before the last name that can belong to it. With a capital letter, it belongs
/// to the last name ("Ursula K. Le Guin"). In lower case it does not ("Honoré de Balzac").
const PARTICLES: [&str; 25] = [
    "al", "bin", "da", "das", "de", "del", "della", "den", "der", "di", "do", "dos", "du", "el",
    "ibn", "la", "le", "les", "lo", "ten", "ter", "van", "vom", "von", "zu",
];

/// A word that makes a name the name of an organization, in any position.
const ORGANIZATION_WORDS: [&str; 34] = [
    "academy",
    "association",
    "books",
    "co",
    "college",
    "committee",
    "company",
    "corp",
    "corporation",
    "council",
    "department",
    "editions",
    "editorial",
    "editors",
    "foundation",
    "gmbh",
    "group",
    "inc",
    "institute",
    "library",
    "llc",
    "llp",
    "ltd",
    "magazine",
    "ministry",
    "museum",
    "press",
    "publications",
    "publishers",
    "publishing",
    "society",
    "staff",
    "university",
    "verlag",
];

/// True if `name` is "Unknown", the stored name of a book without an author
/// (`ryn_api::BookEdit::authors`). It is no author: it has no sort key, and Stats does not
/// count it as an author.
pub fn is_unknown_author(name: &str) -> bool {
    name.trim().eq_ignore_ascii_case("unknown")
}

/// The sort key of `name`, the first author of a book: the last name, then the other
/// names, without accents, case, and punctuation. These rules find the last name:
///
/// - The last word is the last name: "Emily St. John Mandel" sorts under Mandel.
/// - A suffix does not count (`ryn_parse::names::is_name_suffix`: Jr, Sr, II, III, IV, Esq,
///   PhD, MD), with or without a comma and a full stop: "Henry Ford III" sorts under Ford.
/// - The part before the comma is the last name: "Austen, Jane" sorts under Austen.
/// - A name of one word sorts as it is: "Plato".
/// - A particle with a capital letter belongs to the last name ("Vincent Van Gogh" sorts
///   under Van Gogh). A particle in lower case does not ("Daphne du Maurier" sorts under
///   Maurier). The first word is never a particle: "Van Morrison" sorts under Morrison.
/// - An organization sorts by its whole name, without "The". A name is an organization if
///   it starts with "The", has "&", or has a word of `ORGANIZATION_WORDS`.
/// - An accent of a Latin or Greek letter does not count: "Charlotte Brontë" sorts under
///   Bronte. A name in another alphabet follows the same rules, and a Cyrillic й stays a
///   letter of its own.
/// - A name in Chinese, Japanese, or Korean has the family name first, so it sorts as it
///   is written.
///
/// The other names decide between two books of one last name, then the title. Keys sort by
/// the code points of their letters: Latin, then Greek, then Cyrillic, then the other
/// scripts. The tests of `author_sort_tests.rs` hold each rule.
///
/// `None` for "Unknown" and a name without any letter or digit: such a book sorts as a book
/// without an author, last in "A to Z" and in "Z to A", as a book without a value does in
/// the other sorts.
pub fn author_sort_key(name: &str) -> Option<String> {
    let name = name.split_whitespace().collect::<Vec<_>>().join(" ");
    if is_unknown_author(&name) {
        return None;
    }
    let key = if is_organization(&name) {
        // Not UI text: an English article of a name, data that the sort reads.
        fold(name.strip_prefix("The ").unwrap_or(&name))
    } else if name.chars().any(writes_family_name_first) {
        fold(&name)
    } else {
        let (last, others) = split_name(&name);
        let last = fold(&last);
        let others = fold(&others);
        if others.is_empty() {
            last
        } else {
            format!("{last}{SEPARATOR}{others}")
        }
    };
    (!key.is_empty()).then_some(key)
}

fn split_name(name: &str) -> (String, String) {
    let mut parts: Vec<&str> = name
        .split(',')
        .map(str::trim)
        .filter(|p| !p.is_empty())
        .collect();
    while parts.len() > 1
        && parts
            .last()
            .is_some_and(|p| ryn_parse::names::is_name_suffix(p))
    {
        parts.pop();
    }
    if parts.len() > 1 {
        // "Austen, Jane": the name says which part is the last name.
        let last = without_suffixes(parts[0]).join(" ");
        return (last, parts[1..].join(" "));
    }
    let words = without_suffixes(parts.first().copied().unwrap_or_default());
    let Some(end) = words.len().checked_sub(1) else {
        return (String::new(), String::new());
    };
    let mut start = end;
    // The first word is never a particle: "Van Morrison" sorts under Morrison.
    while start > 1 && is_capital_particle(words[start - 1]) {
        start -= 1;
    }
    (words[start..].join(" "), words[..start].join(" "))
}

/// The words of `name`, without the suffixes at its end. The first word always stays.
fn without_suffixes(name: &str) -> Vec<&str> {
    let mut words: Vec<&str> = name.split_whitespace().collect();
    while words.len() > 1
        && words
            .last()
            .is_some_and(|w| ryn_parse::names::is_name_suffix(w))
    {
        words.pop();
    }
    words
}

fn is_capital_particle(word: &str) -> bool {
    word.chars().next().is_some_and(char::is_uppercase)
        && PARTICLES.contains(&word.to_lowercase().as_str())
}

fn is_organization(name: &str) -> bool {
    // Not UI text: an English article of a name, data that the sort reads.
    name.starts_with("The ")
        || name.contains('&')
        || name
            .split(|c: char| !c.is_alphanumeric())
            .any(|word| ORGANIZATION_WORDS.contains(&word.to_lowercase().as_str()))
}

/// True for a letter of Chinese, Japanese, or Korean. A name in these scripts has the
/// family name first, so the name sorts as it is written.
fn writes_family_name_first(c: char) -> bool {
    matches!(c as u32,
        0x1100..=0x11FF        // Hangul Jamo
        | 0x3040..=0x30FF      // Hiragana and Katakana
        | 0x3400..=0x4DBF      // CJK Extension A
        | 0x4E00..=0x9FFF      // CJK Unified Ideographs
        | 0xAC00..=0xD7AF      // Hangul Syllables
        | 0xF900..=0xFAFF      // CJK Compatibility Ideographs
        | 0x20000..=0x3FFFF) // the ideographs of the higher planes
}

/// `text` without the accents of Latin and Greek letters, case, and punctuation. A mark of
/// another script stays: a Cyrillic й is its own letter, and a vowel sign of Tamil is
/// part of its letter.
fn fold(text: &str) -> String {
    let mut folded = String::with_capacity(text.len());
    let mut base = ' ';
    for c in text.nfkd() {
        if (0x300..=0x36F).contains(&(c as u32)) {
            if (base as u32) >= 0x400 {
                folded.push(c);
            }
        } else if c.is_whitespace() {
            if !folded.is_empty() && !folded.ends_with(' ') {
                folded.push(' ');
            }
        } else if !c.is_ascii_punctuation() && !matches!(c, '’' | '‘' | '‐' | '–' | '—') {
            base = c;
            folded.extend(c.to_lowercase());
        }
    }
    folded.trim_end().nfc().collect()
}

#[cfg(test)]
#[path = "author_sort_tests.rs"]
mod tests;
