//! The rules of detachment of the WordNet documentation `morphy(7WN)`
//! (https://wordnet.princeton.edu/documentation/morphy7wn). They come from that page only
//! (`docs/clean-room/README.md`).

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

fn detach(word: &str, rules: &[(&str, &str)]) -> Vec<String> {
    rules
        .iter()
        .filter_map(|(suffix, ending)| {
            let stem = word.strip_suffix(suffix)?;
            (!stem.is_empty()).then(|| format!("{stem}{ending}"))
        })
        .collect()
}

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
