//! The name of an author as the app shows and speaks it. A book file or an answer can give
//! an author only in the sort form, "Last, First" ("Twain, Mark"). The app shows and says
//! that name as "First Last" ("Mark Twain"). The sort by author still sorts by the last
//! name (`ryn_store::author_sort_key` gives one key to both forms). The owner decided this
//! on 2026-12-02 (`docs/library/view.md`, "The name of an author").
//!
//! [`shown_authors`] turns such a name into "First Last" when the app reads the metadata
//! of a file or of an answer of a metadata source (`ryn_formats::EmbeddedMetadata::cleaned`).
//! So the library stores, shows, and says "Mark Twain" for an EPUB that gives "Twain,
//! Mark". `ryn_store::author_sort_key` and this module share the list of the suffixes
//! ([`is_name_suffix`]).
//!
//! A name is in the sort form only if nothing else can explain its comma:
//!
//! - exactly one comma, with a part before it and a part after it;
//! - one to three words before the comma ("Twain", "Le Guin", "de la Mare");
//! - after the comma, no suffix of a name ("Martin Luther King, Jr." stays);
//! - no digit (the dates of a life), no bracket (a note), and no `&`, `;`, or word "and"
//!   (more than one author).

/// A word at the end of a name that is not a part of the first or the last name, without
/// its full stop and in lower case.
const NAME_SUFFIXES: [&str; 8] = ["jr", "sr", "ii", "iii", "iv", "esq", "phd", "md"];

/// The most words of a last name before the comma: "de la Mare".
const MAX_LAST_NAME_WORDS: usize = 3;

/// True if `word` is a suffix of a name ("Jr.", "III", "PhD"), with or without its full
/// stops, in any case.
pub fn is_name_suffix(word: &str) -> bool {
    let word = word.trim().replace('.', "").to_lowercase();
    NAME_SUFFIXES.contains(&word.as_str())
}

/// "First Last" of `name` if `name` is in the sort form "Last, First" (the rules of the
/// module). `None` if the name has another form: the app shows it as it is.
pub fn first_last(name: &str) -> Option<String> {
    let (last, first) = name.split_once(',')?;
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
