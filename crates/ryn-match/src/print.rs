//! The text fingerprint of a book.
//!
//! The fingerprint is the `SAMPLES` smallest 64-bit FNV-1a hashes of the runs of `RUN`
//! words of the folded text ([`fold`]), as 64 hex characters. Case, punctuation, and quotes
//! do not count: "Copyright © 2019. “Text”" folds like "copyright 2019 text". A run is
//! chosen by its content, not by its position. A new preface, a foreword,
//! other front matter, or new back matter adds a few runs; one of them is among the
//! smallest only rarely, and two texts are the same text if `MATCH` of their samples
//! are equal. So a fingerprint gives `SAMPLES` keys, each the samples without one.

use super::names::fold;

/// The version of the rules of the fingerprint. A text with an older fingerprint is read
/// again.
pub const PRINT_RULES: u32 = 1;

/// The number of words of one run.
const RUN: usize = 8;
/// The fewest words that a text needs for a fingerprint: a shorter text is a sample, a
/// picture book, or a stub, and its runs match too easily.
const MIN_WORDS: usize = 1_000;
/// The number of the smallest run hashes in the fingerprint.
const SAMPLES: usize = 4;
/// The samples that two texts share if they are the same text.
const MATCH: usize = SAMPLES - 1;

/// The fingerprint of a text, or `None` for a text of fewer than [`MIN_WORDS`] words.
pub fn fingerprint(text: &str) -> Option<String> {
    let folded = fold(text);
    let words: Vec<&str> = folded.split(' ').filter(|w| !w.is_empty()).collect();
    if words.len() < MIN_WORDS {
        return None;
    }
    let mut smallest: Vec<u64> = Vec::with_capacity(SAMPLES + 1);
    for run in words.windows(RUN) {
        let hash = run_hash(run);
        if smallest.contains(&hash) {
            continue;
        }
        if smallest.len() < SAMPLES || smallest.last().is_some_and(|last| hash < *last) {
            let at = smallest.partition_point(|h| *h < hash);
            smallest.insert(at, hash);
            smallest.truncate(SAMPLES);
        }
    }
    if smallest.len() < SAMPLES {
        return None;
    }
    Some(
        smallest
            .iter()
            .map(|h| format!("{h:016x}"))
            .collect::<Vec<_>>()
            .join(""),
    )
}

/// The keys of a fingerprint: its samples without one, each in the order of the
/// fingerprint. Two texts that share [`MATCH`] samples share a key.
///
/// A print of a damaged cache that is not cut into text of 16 bytes gives no key.
pub fn keys(print: &str) -> Vec<String> {
    let Ok(samples) = print
        .as_bytes()
        .as_chunks::<16>()
        .0
        .iter()
        .map(|sample| std::str::from_utf8(sample))
        .collect::<Result<Vec<&str>, _>>()
    else {
        return Vec::new();
    };
    if samples.len() != SAMPLES {
        return Vec::new();
    }
    (0..SAMPLES)
        .map(|skip| {
            samples
                .iter()
                .enumerate()
                .filter(|(i, _)| *i != skip)
                .take(MATCH)
                .map(|(_, s)| *s)
                .collect::<String>()
        })
        .collect()
}

/// The 64-bit FNV-1a hash of words joined by one space (`ryn_hash::Fnv1a64`). It never
/// changes between versions of Rust, so a stored fingerprint stays valid.
fn run_hash(words: &[&str]) -> u64 {
    let mut hash = ryn_hash::Fnv1a64::new();
    for (i, word) in words.iter().enumerate() {
        if i > 0 {
            hash.write(b" ");
        }
        hash.write(word.as_bytes());
    }
    hash.finish()
}

#[cfg(test)]
#[path = "print_tests.rs"]
pub(crate) mod tests;

#[cfg(test)]
#[path = "print_panic_tests.rs"]
mod panic_tests;
