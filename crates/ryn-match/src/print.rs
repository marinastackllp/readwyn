use super::names::fold;

/// The version of the rules below. A text with an older fingerprint is read again.
pub const PRINT_RULES: u32 = 3;

const RUN: usize = 8;
/// A shorter text is a sample, a picture book, or a stub, and its runs match too easily.
const MIN_WORDS: usize = 1_000;
const SAMPLES: usize = 4;
const MATCH: usize = SAMPLES - 1;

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

/// The fingerprint is stored, so the hash must not change between versions of Rust.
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
