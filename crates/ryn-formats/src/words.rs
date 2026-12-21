//! Word count and page estimate.

pub use ryn_api::reading_time::WORDS_PER_PAGE;

/// Counts the words in `text`.
///
/// Words are separated by Unicode whitespace. This works for scripts that separate
/// words with spaces, for example Latin and Tamil. Each CJK ideograph counts as one
/// word, because Chinese and Japanese do not separate words with spaces. Inside a token
/// that contains ideographs, each other run of characters counts as one word if it
/// contains a letter or a digit.
pub fn count_words(text: &str) -> u64 {
    text.split_whitespace().map(count_token).sum()
}

fn count_token(token: &str) -> u64 {
    if !token.chars().any(is_cjk_ideograph) {
        return 1;
    }
    let mut count = 0;
    let mut run_has_word_char = false;
    for c in token.chars() {
        if is_cjk_ideograph(c) {
            if run_has_word_char {
                count += 1;
            }
            run_has_word_char = false;
            count += 1;
        } else if c.is_alphanumeric() {
            run_has_word_char = true;
        }
    }
    if run_has_word_char {
        count += 1;
    }
    count
}

fn is_cjk_ideograph(c: char) -> bool {
    matches!(c as u32,
        0x3400..=0x4DBF // CJK Unified Ideographs Extension A
        | 0x4E00..=0x9FFF // CJK Unified Ideographs
        | 0xF900..=0xFAFF // CJK Compatibility Ideographs
        | 0x20000..=0x2FA1F // Extensions B to F and Compatibility Ideographs Supplement
        | 0x30000..=0x323AF // Extensions G and H
    )
}

/// Estimates the page count from a word count: `ceil(words / WORDS_PER_PAGE)`.
pub fn estimate_pages(words: u64) -> u32 {
    u32::try_from(words.div_ceil(WORDS_PER_PAGE)).unwrap_or(u32::MAX)
}

#[cfg(test)]
#[path = "words_tests.rs"]
mod tests;
