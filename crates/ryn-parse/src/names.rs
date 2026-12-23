//! The name of an author as the app shows and speaks it. A book file or an answer can give
//! an author only in the sort form, "Last, First" ("Twain, Mark"). The app shows and says
//! that name as "First Last" ("Mark Twain"). The sort by author still sorts by the last
//! name (`ryn_store::author_sort_key` gives one key to both forms). The owner decided this
//! on 2026-12-02.
//!
//! [`shown_authors`] turns such a name into "First Last" when the app reads the metadata
//! of a file or of an answer of a metadata source (`ryn_formats::EmbeddedMetadata::cleaned`).
//! So the library stores, shows, and says "Mark Twain" for an EPUB that gives "Twain,
//! Mark". `ryn_store::author_sort_key` and this module share the list of the suffixes
//! ([`is_name_suffix`]) and the test of the comma ([`is_whole_name`]).
//!
//! A name is in the sort form only if nothing else can explain its comma:
//!
//! - exactly one comma, with a part before it and a part after it;
//! - one to three words before the comma ("Twain", "Le Guin", "de la Mare");
//! - after the comma, no suffix of a name, company form, or degree ("Martin Luther King,
//!   Jr.", "Merriam-Webster, Inc.", and "Jane Doe, MBA" stay);
//! - not a full name on each side of the comma ("Terry Pratchett, Neil Gaiman" stays);
//! - no digit (the dates of a life), no bracket (a note), and no `&`, `;`, or word "and"
//!   (more than one author).

/// A word at the end of a name that is not a part of the first or the last name, without
/// its full stop and in lower case.
const NAME_SUFFIXES: [&str; 8] = ["jr", "sr", "ii", "iii", "iv", "esq", "phd", "md"];

/// The company forms and the degrees that are the end of a name only after a comma: "Co"
/// at the end of a name without a comma can be its last name.
const ENDINGS_AFTER_COMMA: [&str; 16] = [
    "bsc",
    "co",
    "corp",
    "cpa",
    "dds",
    "dphil",
    "gmbh",
    "inc",
    "incorporated",
    "limited",
    "llc",
    "llp",
    "ltd",
    "mba",
    "msc",
    "plc",
];

/// The degrees that can also be initials or a first name ("Salinger, J.D.", "Chen, Ma").
/// They count only after a first and a last name ("Jane Doe, J.D.").
const DEGREES_LIKE_INITIALS: [&str; 5] = ["ba", "edd", "jd", "ma", "rn"];

/// The words before a last name that can belong to it, in lower case.
const PARTICLES: [&str; 25] = [
    "al", "bin", "da", "das", "de", "del", "della", "den", "der", "di", "do", "dos", "du", "el",
    "ibn", "la", "le", "les", "lo", "ten", "ter", "van", "vom", "von", "zu",
];

/// The most words of a last name before the comma: "de la Mare".
const MAX_LAST_NAME_WORDS: usize = 3;

/// The most initials that a journal writes after a last name: "van Dijk JMB".
const MAX_INITIALS: usize = 3;

/// True if `word` is a suffix of a name ("Jr.", "III", "PhD"), with or without its full
/// stops, in any case.
pub fn is_name_suffix(word: &str) -> bool {
    NAME_SUFFIXES.contains(&bare(word).as_str())
}

fn bare(word: &str) -> String {
    word.trim().replace('.', "").to_lowercase()
}

/// True if `word` can belong to the last name after it ("de", "Van"), in any case.
pub fn is_name_particle(word: &str) -> bool {
    PARTICLES.contains(&word.to_lowercase().as_str())
}

/// True if `before`, the text before a comma, is the whole name of an author and not only
/// the last name: `after` is the end of the name ([`is_name_ending`]), or each of the two
/// is a full name ("Terry Pratchett, Neil Gaiman").
pub fn is_whole_name(before: &str, after: &str) -> bool {
    is_name_ending(before, after) || (!can_be_last_name(before) && !can_be_first_names(after))
}

/// True if `after`, the text after a comma, holds only suffixes, company forms, and degrees
/// of the name `before`: "Jr.", "Inc.", "PhD MBA".
pub fn is_name_ending(before: &str, after: &str) -> bool {
    let full_name = !can_be_last_name(before);
    let mut words = after.split_whitespace().map(bare).peekable();
    words.peek().is_some()
        && words.all(|word| {
            let word = word.as_str();
            NAME_SUFFIXES.contains(&word)
                || ENDINGS_AFTER_COMMA.contains(&word)
                || (DEGREES_LIKE_INITIALS.contains(&word) && full_name)
        })
}

/// One word, or a particle first: "Austen", "Le Guin", "St. John".
fn can_be_last_name(text: &str) -> bool {
    let mut words = text.split_whitespace().filter(|word| !is_name_suffix(word));
    let first = words.next().unwrap_or_default();
    words.next().is_none()
        || is_name_particle(first)
        || first.trim_end_matches('.').eq_ignore_ascii_case("st")
}

/// True if `last` is a last name and `first` the first names of the same author, in a text
/// that can also hold two authors: `last` is one word, or two or three words that start with
/// a particle and cannot be a full name ("Le Guin, Ursula K."). "Stephen King, Peter
/// Straub" and "Van Morrison, Bob Dylan" are two authors.
pub fn is_last_name_of(last: &str, first: &str) -> bool {
    let words = last.split_whitespace().filter(|word| !is_name_suffix(word));
    let lower_case_particle =
        last.starts_with(char::is_lowercase) && !first.starts_with(char::is_lowercase);
    match words.take(MAX_LAST_NAME_WORDS + 1).count() {
        1 => true,
        2..=MAX_LAST_NAME_WORDS => {
            can_be_last_name(last) && (lower_case_particle || can_be_first_names(first))
        }
        _ => false,
    }
}

/// True if `name` has a last name and then initials, as in a list of a journal: "van Dijk J",
/// "de Souza A.B.".
pub fn ends_with_initials(name: &str) -> bool {
    let mut words = name.split_whitespace().filter(|word| !is_name_suffix(word));
    let last = words.next_back().unwrap_or_default();
    let mut letters = last.chars().filter(|c| c.is_alphabetic());
    words.next().is_some()
        && letters.clone().count() <= MAX_INITIALS
        && letters.all(char::is_uppercase)
}

/// One word, or an initial or a particle in lower case last: "Jane", "Arthur C.",
/// "Antoine de".
fn can_be_first_names(text: &str) -> bool {
    let mut words = text.split_whitespace();
    let last = words.next_back().unwrap_or_default();
    words.next().is_none()
        || last.trim_end_matches('.').chars().count() < 2
        || (last.starts_with(char::is_lowercase) && is_name_particle(last))
}

/// "First Last" of `name` if `name` is in the sort form "Last, First" (the rules of the
/// module). `None` if the name has another form: the app shows it as it is.
pub fn first_last(name: &str) -> Option<String> {
    let (last, first) = name.split_once(',')?;
    if is_whole_name(last, first) {
        return None;
    }
    let last: Vec<&str> = last.split_whitespace().collect();
    let first: Vec<&str> = first.split_whitespace().collect();
    if last.is_empty() || first.is_empty() || last.len() > MAX_LAST_NAME_WORDS {
        return None;
    }
    if name.matches(',').count() != 1 {
        return None;
    }
    if first.iter().any(|word| is_name_suffix(word)) {
        return None;
    }
    let another_form = name
        .chars()
        .any(|c| c.is_ascii_digit() || matches!(c, '&' | ';' | '(' | ')' | '[' | ']'))
        || first
            .iter()
            .chain(last.iter())
            .any(|word| word.eq_ignore_ascii_case("and"));
    if another_form {
        return None;
    }
    Some(format!("{} {}", first.join(" "), last.join(" ")))
}

/// The authors of a book as the app shows them: each name in the sort form as "First
/// Last" ([`first_last`]), and each author once. A book that gives an author in both forms
/// ("Twain, Mark" and "Mark Twain") has that author once, in the first place.
pub fn shown_authors(names: Vec<String>) -> Vec<String> {
    let mut shown: Vec<String> = Vec::with_capacity(names.len());
    let mut seen = std::collections::HashSet::new();
    for name in names {
        let name = first_last(&name).unwrap_or(name);
        if seen.insert(name.clone()) {
            shown.push(name);
        }
    }
    shown
}

#[cfg(test)]
#[path = "names_tests.rs"]
mod tests;
