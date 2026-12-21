//! The base forms of a regular form of a word, by the rules of detachment of the WordNet
//! documentation `morphy(7WN)` (https://wordnet.princeton.edu/documentation/morphy7wn).
//! The rules come from that page only (`docs/clean-room/README.md`).
//!
//! - If a word ends with a suffix of the table of its class, the suffix goes and the
//!   ending of the table comes in its place. The result is a candidate of that class.
//! - A noun that ends with "ful" gets the rules on the part before "ful", and "ful" comes
//!   back after it ("boxesful" → "boxful").
//! - No rule applies to an adverb.
//!
//! A candidate counts only if the index has it in that class: the caller checks
//! ([`super::Index::has_in`]). The irregular forms come from the `Form` elements of the
//! file, not from these rules ([`super::Index::lemmas_of_form`]).

/// The rules of detachment of nouns: a suffix and the ending that takes its place.
const NOUN: &[(&str, &str)] = &[
    ("s", ""),
    ("ses", "s"),
    ("xes", "x"),
    ("zes", "z"),
    ("ches", "ch"),
    ("shes", "sh"),
    ("men", "man"),
    ("ies", "y"),
];

const VERB: &[(&str, &str)] = &[
    ("s", ""),
    ("ies", "y"),
    ("es", "e"),
    ("es", ""),
    ("ed", "e"),
    ("ed", ""),
    ("ing", "e"),
    ("ing", ""),
];

const ADJECTIVE: &[(&str, &str)] = &[("er", ""), ("est", ""), ("er", "e"), ("est", "e")];

// Not UI text: a suffix of English nouns, data of the rules.
const FUL: &str = "ful";

/// The candidates of `rules` for `word`: each word whose suffix the rules detach, with a
/// part before the suffix.
fn detach(word: &str, rules: &[(&str, &str)]) -> Vec<String> {
    rules
        .iter()
        .filter_map(|(suffix, ending)| {
            let stem = word.strip_suffix(suffix)?;
            (!stem.is_empty()).then(|| format!("{stem}{ending}"))
        })
        .collect()
}

/// The candidates of the base form of `word` (in lower case), with their classes (`n`,
/// `v`, `a`), in the order of the classes and of the rules. Without `word` itself, and
/// without a candidate twice in one class.
pub(crate) fn candidates(word: &str) -> Vec<(&'static str, String)> {
    let mut found: Vec<(&'static str, String)> = Vec::new();
    let mut push = |class: &'static str, candidate: String| {
        if candidate != word && !found.iter().any(|(c, w)| *c == class && *w == candidate) {
            found.push((class, candidate));
        }
    };
    match word.strip_suffix(FUL) {
        Some(before) if !before.is_empty() => {
            for candidate in detach(before, NOUN) {
                push("n", format!("{candidate}{FUL}"));
            }
        }
        _ => {
            for candidate in detach(word, NOUN) {
                push("n", candidate);
            }
        }
    }
    for candidate in detach(word, VERB) {
        push("v", candidate);
    }
    for candidate in detach(word, ADJECTIVE) {
        push("a", candidate);
    }
    found
}

#[cfg(test)]
#[path = "morphy_tests.rs"]
mod tests;
