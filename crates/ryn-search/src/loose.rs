//! Accents do not count here. Find in the book uses [`crate::fold`], which keeps them.

use unicode_normalization::UnicodeNormalization;

pub(crate) fn is_accent(c: char) -> bool {
    matches!(c, '\u{0300}'..='\u{036f}')
}

/// [`fold`] folds each of these letters alone, so a place in the folded text has a letter here.
pub fn letters(text: &str) -> impl Iterator<Item = (usize, &str)> {
    let mut at = 0;
    std::iter::from_fn(move || {
        let rest = &text[at..];
        let first = rest.chars().next()?.len_utf8();
        let accents = rest[first..].find(|c| !is_accent(c));
        let start = at;
        at += accents.map_or(rest.len(), |len| first + len);
        Some((start, &text[start..at]))
    })
}

pub fn fold_letter(letter: &str, out: &mut String) {
    if letter.is_ascii() {
        letter.chars().for_each(|c| fold_char(c, out));
    } else {
        letter.nfc().for_each(|c| fold_char(c, out));
    }
}

/// A Cyrillic letter stays whole: "й" and "ё" are letters of their own, not "и" and "е" with an
/// accent.
fn fold_char(c: char, out: &mut String) {
    match c {
        'ß' => out.push_str("ss"),
        'ς' => out.push('σ'),
        'æ' | 'Æ' => out.push_str("ae"),
        'ø' | 'Ø' => out.push('o'),
        'œ' | 'Œ' => out.push_str("oe"),
        'ł' | 'Ł' => out.push('l'),
        'đ' | 'Đ' => out.push('d'),
        'þ' | 'Þ' => out.push_str("th"),
        '’' | '‘' | 'ʼ' | '`' => out.push('\''),
        '\u{200C}' | '\u{200D}' => {}
        c if c.is_ascii() => out.push(c.to_ascii_lowercase()),
        c if is_cyrillic(c) => out.extend(c.to_lowercase()),
        c => {
            for d in std::iter::once(c).nfkd() {
                if !is_accent(d) {
                    out.extend(d.to_lowercase());
                }
            }
        }
    }
}

fn is_cyrillic(c: char) -> bool {
    ('\u{0400}'..='\u{052f}').contains(&c)
        || ('\u{1c80}'..='\u{1c8f}').contains(&c)
        || ('\u{2de0}'..='\u{2dff}').contains(&c)
        || ('\u{a640}'..='\u{a69f}').contains(&c)
}

pub fn fold(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for (_, letter) in letters(text) {
        fold_letter(letter, &mut out);
    }
    out
}

pub fn words(query: &str) -> Vec<String> {
    fold(query).split_whitespace().map(str::to_owned).collect()
}

pub fn has_words(folded: &str, words: &[String]) -> bool {
    words.iter().all(|word| folded.contains(word.as_str()))
}

#[cfg(test)]
#[path = "loose_tests.rs"]
mod tests;
