//! The stored form of an author name at import: "Last, First" becomes "First Last"
//! (`docs/features.md`, rows 1 and 4). "Add books", a drop, and the calibre importer store
//! the name that this module gives. The sort key of an author reads both forms
//! (`ryn_store::author_sort`).

/// True if `word` is a suffix of a name ("Jr.", "III"), without regard to case and full
/// stops: "Martin Luther King, Jr.". The list is the one of the names of a book
/// ([`ryn_parse::names::is_name_suffix`]).
pub fn is_suffix(word: &str) -> bool {
    ryn_parse::names::is_name_suffix(word)
}

/// `name` with the given names first: "Thoreau, Henry David" gives "Henry David
/// Thoreau", and "Vonnegut, Kurt, Jr." gives "Kurt Vonnegut, Jr.". A name keeps its form
/// if it has no comma, if the part after its only comma is a suffix ("Martin Luther King,
/// Jr."), if a part is empty, or if it has more commas: "Grimm, Jacob, Grimm, Wilhelm"
/// can be two names in one.
pub fn first_name_first(name: &str) -> String {
    let parts: Vec<&str> = name.split(',').map(str::trim).collect();
    if parts.iter().any(|part| part.is_empty()) {
        return name.to_owned();
    }
    match parts.as_slice() {
        [last, first] if !is_suffix(first) => format!("{first} {last}"),
        [last, first, suffix] if !is_suffix(first) && is_suffix(suffix) => {
            format!("{first} {last}, {suffix}")
        }
        _ => name.to_owned(),
    }
}

#[cfg(test)]
#[path = "author_name_tests.rs"]
mod tests;
