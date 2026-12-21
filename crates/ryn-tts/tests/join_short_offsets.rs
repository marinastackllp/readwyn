//! In a unit that `join_short` made for a Pocket TTS voice, each character of the text
//! keeps its canonical offset: the text after a joined sentence that ended with a mark
//! and a closing quote ("„Ja.“") maps to its own offsets. "Listen from here" starts at
//! the chosen word, and the mark of the spoken word sits on its letters.

use ryn_tts::text::{Sentence, join_short, word_offset, word_start};

fn sentence(text: &str, start: u32) -> Sentence {
    Sentence {
        ends_paragraph: true,
        ..Sentence::from_text(0, start, text)
    }
}

/// The character index of `word` in `text`.
fn char_index(text: &str, word: &str) -> usize {
    let byte = text.find(word).unwrap();
    text[..byte].chars().count()
}

#[test]
fn listen_from_a_word_after_joined_short_sentences_starts_at_that_word() {
    // Three paragraphs of a German chapter, at their canonical offsets: each block
    // boundary is one space, so "„Ja.“" is 0..5, "„Komm schnell!“" is 6..21, and "Er" of
    // the third paragraph starts at 22.
    let canonical = "„Ja.“ „Komm schnell!“ Er lief zur Tür und öffnete sie.";
    let er_offset = char_index(canonical, "Er") as u32;
    assert_eq!(er_offset, 22);
    let sentences = vec![
        sentence("„Ja.“", 0),
        sentence("„Komm schnell!“", 6),
        sentence("Er lief zur Tür und öffnete sie.", er_offset),
    ];
    // Pocket TTS needs 5 words for each unit (`Engine::min_words`).
    let joined = join_short(sentences, 5);
    assert_eq!(joined.len(), 1);
    let unit = &joined[0];
    assert_eq!(
        unit.text,
        "„Ja, „Komm schnell, Er lief zur Tür und öffnete sie."
    );
    let er_index = char_index(&unit.text, "Er");

    // "Listen from here" on "Er": the voice speaks the unit from the word that holds the
    // canonical offset of "Er".
    assert_eq!(
        word_start(unit, er_offset),
        er_index,
        "Listen from here on \"Er\" starts the voice at another word (it skips \"Er\")"
    );
    // While the voice speaks "Er", the mark of the spoken word starts at the canonical
    // offset of the word.
    assert_eq!(
        word_offset(unit, er_index),
        er_offset,
        "the mark of the spoken word \"Er\" sits on other letters of the page"
    );
}
