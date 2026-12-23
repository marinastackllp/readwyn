//! The loose fold of the searches of the library: the library search, the offline search
//! of the last list of a library, the search of the 3D library, and the words of a rule of
//! a smart shelf (`ryn_store::cache::search_fold`, the SQL function `ryn_fold`). Case and
//! accents do not count: "Bronte" finds "Brontë", and "Brontë" finds "Bronte". Spaces and
//! the other punctuation count: "junichiro" does not find "Jun'ichirō". The search has no
//! typo tolerance.
//!
//! The library search, the offline search, and the search of the 3D library take each word
//! of a query on its own ([`words`], [`has_words`]). A book matches if each word is in its
//! title, one of its authors, or its series, in any order, also inside a word: "herbert
//! dune" finds "Dune" by Frank Herbert, and each word can match in another field. A rule of
//! a smart shelf does not split: "Author contains frank herbert" asks for the whole text.
//!
//! Find in the book does not use this fold: its fold ([`crate::fold`]) keeps the accents
//! (rule 3 of `crates/ryn-search/src/lib.rs`).

use unicode_normalization::UnicodeNormalization;

/// Pushes the folded form of one character to `out`: lower case, without accents, and
/// with the letters that have no decomposition written out ("ø" is "o", "ß" is "ss").
/// The compatibility decomposition also makes full-width letters plain. A typographic
/// apostrophe becomes "'". The final sigma "ς" is "σ", so "λογος" finds "ΛΟΓΟΣ". A
/// Cyrillic letter stays whole, in lower case: "й" and "ё" are letters of their own, not
/// "и" and "е" with an accent, so "воина" does not find "Война".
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
        c if c.is_ascii() => out.push(c.to_ascii_lowercase()),
        c if is_cyrillic(c) => out.extend(c.to_lowercase()),
        c => {
            for d in std::iter::once(c).nfkd() {
                match d {
                    // The combining accents of Latin and Greek letters.
                    '\u{0300}'..='\u{036f}' => {}
                    d => out.extend(d.to_lowercase()),
                }
            }
        }
    }
}

/// True for a letter of the Cyrillic blocks of Unicode.
fn is_cyrillic(c: char) -> bool {
    ('\u{0400}'..='\u{052f}').contains(&c)
        || ('\u{1c80}'..='\u{1c8f}').contains(&c)
        || ('\u{2de0}'..='\u{2dff}').contains(&c)
        || ('\u{a640}'..='\u{a69f}').contains(&c)
}

/// The text in lower case and without accents. Spaces and punctuation stay.
pub fn fold(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        fold_char(c, &mut out);
    }
    out
}

/// The words of a search query: the query folded by [`fold`], split at white space. A query
/// of only white space has no words.
pub fn words(query: &str) -> Vec<String> {
    fold(query).split_whitespace().map(str::to_owned).collect()
}

/// True if each of `words` ([`words`]) is in `folded`, a text folded by [`fold`]: in any
/// order, and also inside a word of the text. Without words, every text matches.
pub fn has_words(folded: &str, words: &[String]) -> bool {
    words.iter().all(|word| folded.contains(word.as_str()))
}

#[cfg(test)]
#[path = "loose_tests.rs"]
mod tests;
