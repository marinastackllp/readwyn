//! The normalization of titles, authors, series, and ISBNs that the duplicates and the
//! checks compare.

use unicode_normalization::UnicodeNormalization;
use unicode_normalization::char::is_combining_mark;

/// Case folded, accents folded (Unicode NFKD without the combining marks), each run of
/// punctuation and space as one space. An apostrophe joins its word: "Don’t" gives "dont".
pub fn fold(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut space = true;
    // Most titles and names are ASCII: they need no decomposition.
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
    for c in text.nfkd() {
        if is_combining_mark(c) {
            continue;
        }
        // An apostrophe joins its word: "Don’t" folds to "dont".
        if matches!(c, '\'' | '’' | 'ʼ' | '‘') {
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

/// The leading articles of a language (ISO 639-2), in folded form. English always counts.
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

/// The normalized title: folded, without the subtitle after the first ":", and without a
/// leading "the", "a", or "an", or a leading article of the book's language (French,
/// German, Spanish, Italian, Portuguese, Dutch, Swedish). A title of one word keeps it. For
/// a French or Italian book, a leading "l'" goes too: "L'Étranger" gives "etranger".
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
    // A French elision: "L'Étranger" folds to "letranger".
    if let Some(first) = words.first_mut()
        && matches!(language, Some("fra" | "fre" | "ita"))
        && let Some(rest) = first.strip_prefix('l')
        && main
            .trim_start()
            .get(1..2)
            .is_some_and(|c| matches!(c, "'" | "’"))
        && !rest.is_empty()
    {
        *first = rest;
    }
    words.join(" ")
}

/// The normalized author: folded, "Last, First" as "First Last", and initials without dots
/// and spaces, so "J.R.R. Tolkien", "J. R. R. Tolkien", and "Tolkien, J. R. R." are one
/// name. A "|" counts as a comma: a calibre library keeps "Miller, Madeline" as
/// "Miller| Madeline", and an earlier import kept that spelling.
pub fn author_key(name: &str) -> String {
    let name = name.trim().replace('|', ",");
    let name = name.as_str();
    let ordered = match name.split_once(',') {
        Some((last, first)) if !first.trim().is_empty() && !last.trim().is_empty() => {
            format!("{} {}", first.trim(), last.trim())
        }
        _ => name.to_owned(),
    };
    let folded = fold(&ordered);
    let mut out: Vec<String> = Vec::new();
    let mut initials = String::new();
    for word in folded.split(' ').filter(|w| !w.is_empty()) {
        if word.chars().count() == 1 {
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

/// The sorted set of the normalized authors. Unknown authors count as none.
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

/// An ISBN as ISBN-13, if it has a valid length and check digit: 10 or 13 characters
/// without hyphens and spaces. A valid ISBN-10 becomes its ISBN-13. An invalid ISBN matches
/// nothing.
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

/// The case of a text whose cased letters are all upper case or all lower case. A text
/// with fewer than 3 cased letters, or with one cased word of 3 letters or fewer (an
/// acronym such as "BBC"), has none. So a script without case has none.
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
        } else if c.is_alphabetic() && !in_word {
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

/// True if a title looks like a file name: no space, and an underscore, three or more
/// parts between hyphens, or a last part "pg" and digits (the number of a Project
/// Gutenberg file). "the-first-six-books-of-euclid-pg21076" is one; "spider-man" is not.
/// Case does not count such a title: "Fix case" would keep the file name.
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

/// The small words that a title in title case keeps in lower case, except as its first
/// or last word.
const SMALL: [&str; 17] = [
    "a", "an", "and", "as", "at", "but", "by", "for", "in", "nor", "of", "on", "or", "the", "to",
    "up", "via",
];

/// A title in title case: each word with a capital first letter, the small words in
/// lower case except the first and the last word and a word after ":".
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

/// A name in title case: each part with a capital first letter, also after "-", "'",
/// and ".": "o'brien" gives "O'Brien", "j.r.r." gives "J.R.R.".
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

fn capitalize(word: &str) -> String {
    let mut out = String::with_capacity(word.len());
    let mut done = false;
    for c in word.chars() {
        if !done && c.is_alphabetic() {
            out.extend(c.to_uppercase());
            done = true;
        } else {
            out.push(c);
        }
    }
    out
}

/// The title, the series name, and the number of a series in a title ([`series_in_title`]).
#[derive(Debug, Clone, PartialEq)]
pub struct TitleSeries {
    pub title: String,
    pub series: Option<String>,
    pub index: f64,
}

/// Series information in a title: the title without it, and the series name and number
/// if the title names them. "Dune (Dune Chronicles, Book 1)" gives ("Dune",
/// Some("Dune Chronicles"), 1); "Leviathan Wakes #1" gives ("Leviathan Wakes", None, 1).
///
/// The information is at the end of the title: a part in round or square brackets with
/// "Book", "#", "Vol.", "Vol", "Volume", "Part", or "No." and a number, or ", Book 3",
/// " - Book 3", ": Book 3", " Book 3", or " #3". The number is in digits or a word up to
/// ten, and has at most 6 characters.
pub fn series_in_title(title: &str) -> Option<TitleSeries> {
    let trimmed = title.trim();
    // A bracketed part at the end: "(Book 2)", "[Expanse #3]", "(The Expanse, Book 1)".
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
    // "Title #3" or "Title, Book 3" at the end.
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

/// A bracketed series part: "Book 2", "#3", "Vol. 4", "The Expanse, Book 1", "Expanse #3".
fn series_part(inner: &str) -> Option<(Option<String>, f64)> {
    let inner = inner.trim();
    // Each marker is ASCII. A fold of only ASCII keeps the byte offsets of `inner`.
    let lower = inner.to_ascii_lowercase();
    for marker in ["book ", "#", "vol. ", "vol ", "volume ", "part ", "no. "] {
        if let Some(at) = lower.rfind(marker) {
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
