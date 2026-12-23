const SUFFIXES: [&str; 9] = ["jr", "sr", "ii", "iii", "iv", "phd", "md", "obe", "esq"];

const PARTICLES: [&str; 22] = [
    "da", "de", "del", "della", "der", "di", "du", "la", "le", "van", "von", "den", "ten", "ter",
    "dos", "das", "do", "bin", "ibn", "al", "el", "st",
];

fn bare(word: &str) -> String {
    word.trim_matches(|c: char| c == '.' || c == ',')
        .to_lowercase()
}

pub fn surname(author: &str) -> String {
    let first = author
        .split(" & ")
        .next()
        .unwrap_or_default()
        .split(" and ")
        .next()
        .unwrap_or_default()
        .trim();
    let mut name = first;
    if let Some((before, after)) = first.split_once(',') {
        let after_words: Vec<String> = after.split_whitespace().map(bare).collect();
        let only_suffix =
            !after_words.is_empty() && after_words.iter().all(|w| SUFFIXES.contains(&w.as_str()));
        if only_suffix || ryn_api::author_name::is_whole_name(before, after) {
            name = before.trim();
        } else {
            return before.trim().to_owned();
        }
    }
    let mut words: Vec<&str> = name.split_whitespace().collect();
    while words.len() > 1 && SUFFIXES.contains(&bare(words[words.len() - 1]).as_str()) {
        words.pop();
    }
    let Some(last) = words.len().checked_sub(1) else {
        return String::new();
    };
    let mut start = last;
    while start > 1 && PARTICLES.contains(&bare(words[start - 1]).as_str()) {
        start -= 1;
    }
    words[start..].join(" ")
}

#[cfg(test)]
#[path = "names_tests.rs"]
mod tests;
