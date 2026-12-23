use ryn_parse::names::{can_be_last_name, is_name_ending, is_name_suffix};
use unicode_normalization::UnicodeNormalization;
use unicode_normalization::char::is_combining_mark;

fn is_apostrophe(c: char) -> bool {
    matches!(c, '\'' | '’' | 'ʼ' | '‘')
}

/// Many books print "ё" as "е", but "й" and "ѓ" are always letters of their own.
fn is_optional_mark(mark: char, base: char) -> bool {
    match mark {
        '\u{300}' | '\u{301}' => !matches!(base, 'г' | 'к'),
        '\u{308}' if base == 'е' => true,
        '\u{302}'..='\u{36F}' => base < '\u{400}',
        '\u{591}'..='\u{5C7}'
        | '\u{610}'..='\u{61A}'
        | '\u{64B}'..='\u{65F}'
        | '\u{670}'
        | '\u{6D6}'..='\u{6ED}'
        | '\u{8D3}'..='\u{8FF}'
        | '\u{FB1E}' => true,
        '\u{180B}'..='\u{180F}'
        | '\u{1AB0}'..='\u{1AFF}'
        | '\u{1DC0}'..='\u{1DFF}'
        | '\u{20D0}'..='\u{20FF}'
        | '\u{FE00}'..='\u{FE0F}'
        | '\u{FE20}'..='\u{FE2F}'
        | '\u{E0100}'..='\u{E01EF}' => true,
        _ => false,
    }
}

pub fn fold(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut space = true;
    if text.is_ascii() {
        for b in text.bytes() {
            if b == b'\'' {
                continue;
            }
            if b.is_ascii_alphanumeric() {
                out.push(b.to_ascii_lowercase() as char);
                space = false;
            } else if !space {
                out.push(' ');
                space = true;
            }
        }
        if out.ends_with(' ') {
            out.pop();
        }
        return out;
    }
    let mut chars = text.nfkd().peekable();
    while let Some(c) = chars.next() {
        if is_combining_mark(c) {
            let base = out.chars().next_back().filter(|_| !space);
            if base.is_some_and(|base| !is_optional_mark(c, base)) {
                out.push(c);
            }
            continue;
        }
        // Persian text often has a space in the place of U+200C, but a script with viramas has none.
        let beside_a_mark = out.ends_with(is_combining_mark)
            || chars.peek().is_some_and(|&next| is_combining_mark(next));
        if is_apostrophe(c) || c == '\u{200D}' || (c == '\u{200C}' && beside_a_mark) {
            continue;
        }
        if c.is_alphanumeric() {
            out.extend(c.to_lowercase());
            space = false;
        } else if !space {
            out.push(' ');
            space = true;
        }
    }
    if out.ends_with(' ') {
        out.pop();
    }
    out
}

fn articles(language: Option<&str>) -> &'static [&'static str] {
    match language {
        Some("fra" | "fre") => &["le", "la", "les", "l", "un", "une"],
        Some("deu" | "ger") => &["der", "die", "das", "ein", "eine"],
        Some("spa") => &["el", "la", "los", "las", "un", "una"],
        Some("ita") => &["il", "lo", "la", "i", "gli", "le", "l", "un", "una", "uno"],
        Some("por") => &["o", "a", "os", "as", "um", "uma"],
        Some("nld" | "dut") => &["de", "het", "een"],
        Some("swe") => &["en", "ett"],
        _ => &[],
    }
}

pub(crate) fn title_key(title: &str, language: Option<&str>) -> String {
    let main = title.split(':').next().unwrap_or(title);
    let folded = fold(main);
    let mut words: Vec<&str> = folded.split(' ').filter(|w| !w.is_empty()).collect();
    if words.len() > 1 {
        let first = words[0];
        if ["the", "a", "an"].contains(&first) || articles(language).contains(&first) {
            words.remove(0);
        }
    }
    // `fold` joins an elision: "L'Étranger" is "letranger" here.
    if let Some(first) = words.first_mut()
        && matches!(language, Some("fra" | "fre" | "ita"))
        && let Some(rest) = first.strip_prefix('l')
        && main.trim_start().chars().nth(1).is_some_and(is_apostrophe)
        && !rest.is_empty()
    {
        *first = rest;
    }
    words.join(" ")
}

/// calibre stores the comma of an author as "|": "Miller| Madeline".
fn in_reading_order(name: &str) -> String {
    let mut parts = name
        .split([',', '|'])
        .map(str::trim)
        .filter(|part| !part.is_empty());
    let last = parts.next().unwrap_or_default();
    let parts: Vec<&str> = parts.collect();
    let first_is_short_name = can_be_last_name(last)
        && parts.split_first().is_some_and(|(first, others)| {
            first.chars().filter(|c| c.is_alphabetic()).count() <= 2
                && others.iter().all(|part| is_name_ending(last, part))
        });
    let mut first_names: Vec<&str> = Vec::new();
    let mut endings: Vec<&str> = Vec::new();
    for (at, part) in parts.iter().enumerate() {
        let words: Vec<&str> = part.split_whitespace().collect();
        let names = if is_name_ending(last, part) && !(at == 0 && first_is_short_name) {
            0
        } else {
            words
                .iter()
                .rposition(|word| !is_name_suffix(word))
                .map_or(words.len(), |at| at + 1)
        };
        first_names.extend(&words[..names]);
        endings.extend(&words[names..]);
    }
    first_names.push(last);
    first_names.extend(endings);
    first_names.join(" ")
}

pub fn author_key(name: &str) -> String {
    let folded = fold(&in_reading_order(name));
    let mut out: Vec<String> = Vec::new();
    let mut initials = String::new();
    for word in folded.split(' ').filter(|w| !w.is_empty()) {
        if word.chars().filter(|c| !is_combining_mark(*c)).count() == 1 {
            initials.push_str(word);
        } else {
            if !initials.is_empty() {
                out.push(std::mem::take(&mut initials));
            }
            out.push(word.to_owned());
        }
    }
    if !initials.is_empty() {
        out.push(initials);
    }
    out.join(" ")
}

pub(crate) fn authors_key(authors: &[String]) -> Vec<String> {
    let mut keys: Vec<String> = authors
        .iter()
        .map(|a| author_key(a))
        .filter(|k| !k.is_empty() && k != "unknown")
        .collect();
    keys.sort();
    keys.dedup();
    keys
}

pub fn isbn13(value: &str) -> Option<String> {
    let digits: String = value
        .chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .map(|c| c.to_ascii_uppercase())
        .collect();
    match digits.len() {
        13 if digits.bytes().all(|b| b.is_ascii_digit()) && isbn13_valid(&digits) => Some(digits),
        10 if isbn10_valid(&digits) => {
            let body = format!("978{}", &digits[..9]);
            let check = isbn13_check(&body);
            Some(format!("{body}{check}"))
        }
        _ => None,
    }
}

fn isbn13_check(first12: &str) -> u32 {
    let sum: u32 = first12
        .bytes()
        .enumerate()
        .map(|(i, b)| u32::from(b - b'0') * if i % 2 == 0 { 1 } else { 3 })
        .sum();
    (10 - sum % 10) % 10
}

fn isbn13_valid(digits: &str) -> bool {
    isbn13_check(&digits[..12]) == u32::from(digits.as_bytes()[12] - b'0')
}

fn isbn10_valid(digits: &str) -> bool {
    let bytes = digits.as_bytes();
    if !bytes[..9].iter().all(u8::is_ascii_digit) {
        return false;
    }
    let last = match bytes[9] {
        b'X' => 10,
        b if b.is_ascii_digit() => u32::from(b - b'0'),
        _ => return false,
    };
    let sum: u32 = bytes[..9]
        .iter()
        .enumerate()
        .map(|(i, b)| u32::from(b - b'0') * (10 - i as u32))
        .sum::<u32>()
        + last;
    sum.is_multiple_of(11)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OneCase {
    Upper,
    Lower,
}

pub fn one_case(text: &str) -> Option<OneCase> {
    let (mut upper, mut lower, mut words, mut in_word) = (0usize, 0usize, 0usize, false);
    for c in text.chars() {
        if c.is_uppercase() {
            upper += 1;
        } else if c.is_lowercase() {
            lower += 1;
        }
        if c.is_whitespace() {
            in_word = false;
        } else if (c.is_uppercase() || c.is_lowercase()) && !in_word {
            words += 1;
            in_word = true;
        }
    }
    let cased = upper + lower;
    if cased < 3 || (words == 1 && cased <= 3) {
        return None;
    }
    match (upper, lower) {
        (_, 0) => Some(OneCase::Upper),
        (0, _) => Some(OneCase::Lower),
        _ => None,
    }
}

pub fn file_name_like(title: &str) -> bool {
    let title = title.trim();
    if title.is_empty() || title.contains(char::is_whitespace) {
        return false;
    }
    let parts: Vec<&str> = title.split('-').filter(|p| !p.is_empty()).collect();
    let gutenberg = |part: &str| {
        part.len() > 2
            && part.get(..2).is_some_and(|p| p.eq_ignore_ascii_case("pg"))
            && part.bytes().skip(2).all(|b| b.is_ascii_digit())
    };
    title.contains('_')
        || parts.len() >= 3
        || (parts.len() > 1 && parts.last().is_some_and(|p| gutenberg(p)))
}

const SMALL: [&str; 17] = [
    "a", "an", "and", "as", "at", "but", "by", "for", "in", "nor", "of", "on", "or", "the", "to",
    "up", "via",
];

pub fn title_case(text: &str) -> String {
    let lower = text.to_lowercase();
    let words: Vec<&str> = lower.split(' ').collect();
    let last = words.len().saturating_sub(1);
    let mut out = Vec::with_capacity(words.len());
    let mut after_colon = true;
    for (i, word) in words.iter().enumerate() {
        let bare: String = word.chars().filter(|c| c.is_alphanumeric()).collect();
        let small = SMALL.contains(&bare.as_str());
        if small && i != 0 && i != last && !after_colon {
            out.push((*word).to_owned());
        } else {
            out.push(capitalize(word));
        }
        after_colon = word.ends_with(':');
    }
    out.join(" ")
}

pub fn name_case(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut start = true;
    for c in text.chars() {
        if start && c.is_alphabetic() {
            out.extend(c.to_uppercase());
            start = false;
        } else if c.is_alphabetic() {
            out.extend(c.to_lowercase());
        } else {
            out.push(c);
            start = matches!(c, ' ' | '-' | '\'' | '’' | '.');
        }
    }
    out
}

fn ends_a_number(before: &str, rest: &str) -> bool {
    let ending = rest
        .split(|c: char| !c.is_alphanumeric())
        .next()
        .unwrap_or_default();
    before
        .trim_end_matches(is_apostrophe)
        .ends_with(|c: char| c.is_ascii_digit())
        && matches!(ending, "st" | "nd" | "rd" | "th" | "s")
}

fn capitalize(word: &str) -> String {
    let mut out = String::with_capacity(word.len());
    let mut done = false;
    for (at, c) in word.char_indices() {
        if !done && c.is_alphabetic() {
            if ends_a_number(&word[..at], &word[at..]) {
                return word.to_owned();
            }
            out.extend(c.to_uppercase());
            done = true;
        } else {
            out.push(c);
        }
    }
    out
}

#[derive(Debug, Clone, PartialEq)]
pub struct TitleSeries {
    pub title: String,
    pub series: Option<String>,
    pub index: f64,
}

pub fn series_in_title(title: &str) -> Option<TitleSeries> {
    let trimmed = title.trim();
    if let Some(open) = trimmed.rfind(['(', '['])
        && trimmed.ends_with([')', ']'])
    {
        let inner = &trimmed[open + 1..trimmed.len() - 1];
        let before = trimmed[..open]
            .trim()
            .trim_end_matches([':', '-', '–', ','])
            .trim();
        if !before.is_empty()
            && let Some((series, index)) = series_part(inner)
        {
            return Some(TitleSeries {
                title: before.to_owned(),
                series,
                index,
            });
        }
    }
    // Not UI text: the words of a series in a title of a book, data that the check reads.
    for marker in [" #", ", Book ", ", book ", " - Book ", ": Book ", " Book "] {
        if let Some(at) = trimmed.rfind(marker) {
            let number = trimmed[at + marker.len()..].trim();
            if let Some(index) = number_of(number) {
                let before = trimmed[..at]
                    .trim()
                    .trim_end_matches([':', '-', '–', ','])
                    .trim();
                if !before.is_empty() {
                    return Some(TitleSeries {
                        title: before.to_owned(),
                        series: None,
                        index,
                    });
                }
            }
        }
    }
    None
}

fn series_part(inner: &str) -> Option<(Option<String>, f64)> {
    let inner = inner.trim();
    // Fold only ASCII: the byte offsets must stay those of `inner`.
    let lower = inner.to_ascii_lowercase();
    for marker in ["book ", "#", "vol. ", "vol ", "volume ", "part ", "no. "] {
        if let Some(at) = lower.rfind(marker)
            && (marker == "#" || !inner[..at].ends_with(char::is_alphanumeric))
        {
            let number = inner[at + marker.len()..].trim();
            let index = number_of(number)?;
            let name = inner[..at]
                .trim()
                .trim_end_matches([',', ':', '-', '–'])
                .trim();
            let series = (!name.is_empty()).then(|| name.to_owned());
            return Some((series, index));
        }
    }
    None
}

fn number_of(text: &str) -> Option<f64> {
    let text = text.trim();
    if text.is_empty() || text.len() > 6 {
        return None;
    }
    if text.bytes().all(|b| b.is_ascii_digit() || b == b'.') {
        return text.parse().ok();
    }
    let words = [
        "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten",
    ];
    words
        .iter()
        .position(|w| w.eq_ignore_ascii_case(text))
        .map(|i| (i + 1) as f64)
}

#[cfg(test)]
#[path = "names_tests.rs"]
mod tests;
