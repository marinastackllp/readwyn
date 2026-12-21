#![no_main]

use libfuzzer_sys::fuzz_target;
use ryn_dict::parse::{parse, phrase_entry};

// Input: the flat text of a dictionary entry, as `DCSCopyTextDefinition` gives it. The
// target parses it, as the lookup does, and asks for the entry of each phrase (in upper
// case, so that the comparison normalizes it), of the headword, and of the first line.
// The last byte chooses how the stand-in dictionary answers the term questions.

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
    let Some(entry) = parse(&text, "fuzz", &terms) else {
        return;
    };
    let mut wanted: Vec<String> = entry
        .phrases
        .iter()
        .map(|p| p.term.to_uppercase())
        .collect();
    wanted.push(entry.headword.clone());
    if let Some(line) = text.lines().next() {
        wanted.push(line.to_owned());
    }
    for term in &wanted {
        let _ = phrase_entry(&entry, term);
    }
});
