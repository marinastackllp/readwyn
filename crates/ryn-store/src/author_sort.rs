use unicode_normalization::UnicodeNormalization;

/// Sorts before each letter and before a space, so "Le" comes before "Le Guin".
const SEPARATOR: char = '\u{1}';

const PARTICLES: [&str; 25] = [
    "al", "bin", "da", "das", "de", "del", "della", "den", "der", "di", "do", "dos", "du", "el",
    "ibn", "la", "le", "les", "lo", "ten", "ter", "van", "vom", "von", "zu",
];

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

pub fn is_unknown_author(name: &str) -> bool {
    name.trim().eq_ignore_ascii_case("unknown")
}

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
        let last = without_suffixes(parts[0]).join(" ");
        return (last, parts[1..].join(" "));
    }
    let words = without_suffixes(parts.first().copied().unwrap_or_default());
    let Some(end) = words.len().checked_sub(1) else {
        return (String::new(), String::new());
    };
    let mut start = end;
    while start > 1 && is_capital_particle(words[start - 1]) {
        start -= 1;
    }
    (words[start..].join(" "), words[..start].join(" "))
}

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

fn writes_family_name_first(c: char) -> bool {
    matches!(c as u32,
        0x1100..=0x11FF
        | 0x3040..=0x30FF
        | 0x3400..=0x4DBF
        | 0x4E00..=0x9FFF
        | 0xAC00..=0xD7AF
        | 0xF900..=0xFAFF
        | 0x20000..=0x3FFFF)
}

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
