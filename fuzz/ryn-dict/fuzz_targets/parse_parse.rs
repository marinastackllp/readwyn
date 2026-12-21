#![no_main]

use libfuzzer_sys::fuzz_target;
use ryn_dict::parse::parse;

// Input: the flat text of a dictionary entry, as `DCSCopyTextDefinition` gives it. The
// last byte also chooses how the stand-in dictionary answers the question "how long is
// the term at the start of this text": a term of some words, no term, or a length that
// need not fall on a character boundary or inside the text.

fn end_of_words(text: &str, words: usize) -> usize {
    text.match_indices(' ')
        .nth(words.saturating_sub(1))
        .map_or(text.len(), |(i, _)| i)
}

fn answer(mode: u8, question: &str) -> Option<usize> {
    let n = question.len();
    match mode % 5 {
        0 => Some(end_of_words(question, 2 + n % 3)),
        1 => None,
        2 => Some(end_of_words(question, 1)),
        3 => Some(n.wrapping_mul(usize::from(mode) + 1) % (n + 2)),
        _ => Some(usize::MAX - usize::from(mode)),
    }
}

fuzz_target!(|data: &[u8]| {
    let Some(&mode) = data.last() else { return };
    let text = String::from_utf8_lossy(data);
    let terms = |question: &str| answer(mode, question);
    let _ = parse(&text, "fuzz", &terms);
});
