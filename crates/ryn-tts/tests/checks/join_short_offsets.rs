use ryn_tts::text::{Sentence, join_short, word_offset, word_start};

fn sentence(text: &str, start: u32) -> Sentence {
    Sentence {
        ends_paragraph: true,
        ..Sentence::from_text(0, start, text)
    }
}

fn char_index(text: &str, word: &str) -> usize {
    let byte = text.find(word).unwrap();
    text[..byte].chars().count()
}

#[test]
fn listen_from_a_word_after_joined_short_sentences_starts_at_that_word() {
    let canonical = "„Ja.“ „Komm schnell!“ Er lief zur Tür und öffnete sie.";
    let er_offset = char_index(canonical, "Er") as u32;
    assert_eq!(er_offset, 22);
    let sentences = vec![
        sentence("„Ja.“", 0),
        sentence("„Komm schnell!“", 6),
        sentence("Er lief zur Tür und öffnete sie.", er_offset),
    ];
    let joined = join_short(sentences, 5);
    assert_eq!(joined.len(), 1);
    let unit = &joined[0];
    assert_eq!(
        unit.text,
        "„Ja, „Komm schnell, Er lief zur Tür und öffnete sie."
    );
    let er_index = char_index(&unit.text, "Er");

    assert_eq!(
        word_start(unit, er_offset),
        er_index,
        "Listen from here on \"Er\" starts the voice at another word (it skips \"Er\")"
    );
    assert_eq!(
        word_offset(unit, er_index),
        er_offset,
        "the mark of the spoken word \"Er\" sits on other letters of the page"
    );
}
