const NAME_SUFFIXES: [&str; 8] = ["jr", "sr", "ii", "iii", "iv", "esq", "phd", "md"];

/// The most words of a last name before the comma: "de la Mare".
const MAX_LAST_NAME_WORDS: usize = 3;

pub fn is_name_suffix(word: &str) -> bool {
    let word = word.trim().replace('.', "").to_lowercase();
    NAME_SUFFIXES.contains(&word.as_str())
}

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
