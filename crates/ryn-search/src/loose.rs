//! Accents do not count here. Find in the book uses [`crate::fold`], which keeps them.

use unicode_normalization::UnicodeNormalization;

/// A Cyrillic letter stays whole: "й" and "ё" are letters of their own, not "и" and "е" with an
/// accent.
pub fn fold_char(c: char, out: &mut String) {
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
                match d {
                    '\u{0300}'..='\u{036f}' => {}
                    d => out.extend(d.to_lowercase()),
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
    for c in text.chars() {
        fold_char(c, &mut out);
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
