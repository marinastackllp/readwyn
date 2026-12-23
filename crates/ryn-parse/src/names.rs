const NAME_SUFFIXES: [&str; 8] = ["jr", "sr", "ii", "iii", "iv", "esq", "phd", "md"];

/// These count only after a comma: "Co" at the end of a name without a comma can be its last name.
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

/// These can also be initials or a first name ("Salinger, J.D.", "Chen, Ma"), so they count only
/// after a first and a last name.
const DEGREES_LIKE_INITIALS: [&str; 5] = ["ba", "edd", "jd", "ma", "rn"];

const PARTICLES: [&str; 25] = [
    "al", "bin", "da", "das", "de", "del", "della", "den", "der", "di", "do", "dos", "du", "el",
    "ibn", "la", "le", "les", "lo", "ten", "ter", "van", "vom", "von", "zu",
];

/// The most words of a last name before the comma: "de la Mare".
const MAX_LAST_NAME_WORDS: usize = 3;

/// The most initials that a journal writes after a last name: "van Dijk JMB".
const MAX_INITIALS: usize = 3;

pub fn is_name_suffix(word: &str) -> bool {
    NAME_SUFFIXES.contains(&bare(word).as_str())
}

fn bare(word: &str) -> String {
    word.trim().replace('.', "").to_lowercase()
}

pub fn is_name_particle(word: &str) -> bool {
    PARTICLES.contains(&word.to_lowercase().as_str())
}

pub fn is_whole_name(before: &str, after: &str) -> bool {
    is_name_ending(before, after) || (!can_be_last_name(before) && !can_be_first_names(after))
}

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

pub fn can_be_last_name(text: &str) -> bool {
    let mut words = text.split_whitespace().filter(|word| !is_name_suffix(word));
    let first = words.next().unwrap_or_default();
    words.next().is_none()
        || is_name_particle(first)
        || first.trim_end_matches('.').eq_ignore_ascii_case("st")
}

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

pub fn ends_with_initials(name: &str) -> bool {
    let mut words = name.split_whitespace().filter(|word| !is_name_suffix(word));
    let last = words.next_back().unwrap_or_default();
    let mut letters = last.chars().filter(|c| c.is_alphabetic());
    words.next().is_some()
        && letters.clone().count() <= MAX_INITIALS
        && letters.all(char::is_uppercase)
}

fn can_be_first_names(text: &str) -> bool {
    let mut words = text.split_whitespace();
    let last = words.next_back().unwrap_or_default();
    words.next().is_none()
        || last.trim_end_matches('.').chars().count() < 2
        || (last.starts_with(char::is_lowercase) && is_name_particle(last))
}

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
