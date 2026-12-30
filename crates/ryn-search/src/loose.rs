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
    // The composition of one character changes no fold.
    if letter.is_ascii() || letter.chars().nth(1).is_none() {
        letter.chars().for_each(|c| fold_char(c, out));
    } else {
        letter.nfc().for_each(|c| fold_char(c, out));
    }
}

/// A Cyrillic letter stays whole: "й" and "ё" are letters of their own, not "и" and "е" with an
/// accent.
fn fold_char(c: char, out: &mut String) {
    if c.is_ascii() {
        write_out(c.to_ascii_lowercase(), out);
    } else if is_cyrillic(c) {
        out.extend(c.to_lowercase());
    } else {
        std::iter::once(c)
            .nfkd()
            .filter(|c| !is_accent(*c))
            .flat_map(char::to_lowercase)
            .for_each(|c| write_out(c, out));
    }
}

fn write_out(lower: char, out: &mut String) {
    match lower {
        'ß' => out.push_str("ss"),
        'ς' => out.push('σ'),
        'æ' => out.push_str("ae"),
        'ø' => out.push('o'),
        'œ' => out.push_str("oe"),
        'ł' => out.push('l'),
        'đ' => out.push('d'),
        'þ' => out.push_str("th"),
        '’' | '‘' | 'ʼ' | '`' => out.push('\''),
        '\u{200C}' | '\u{200D}' => {}
        c => out.push(c),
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
    if text.is_ascii() {
        text.chars().for_each(|c| fold_char(c, &mut out));
        return out;
    }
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
