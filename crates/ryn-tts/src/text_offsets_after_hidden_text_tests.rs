use ryn_api::{
    BlockRole, Inline, LinkTarget, RenderBlock, RenderChapter, RunStyle, StyledRun, TextBlock,
};

use super::*;

fn run(text: &str, start: u32) -> Inline {
    Inline::Text(StyledRun {
        text: text.to_owned(),
        start,
        style: RunStyle::default(),
        link: None,
        ..Default::default()
    })
}

fn footnote_mark(text: &str, start: u32) -> Inline {
    Inline::Text(StyledRun {
        text: text.to_owned(),
        start,
        style: RunStyle {
            superscript: true,
            ..RunStyle::default()
        },
        link: Some(std::sync::Arc::new(LinkTarget {
            chapter: 4,
            offset: 0,
            footnote: Some("The armistice of 11 November.".to_owned()),
            web: None,
            ..LinkTarget::default()
        })),
        ..Default::default()
    })
}

fn chapter(inlines: Vec<Inline>) -> RenderChapter {
    RenderChapter {
        index: 1,
        path: "c1.xhtml".to_owned(),
        blocks: vec![RenderBlock::Text(TextBlock {
            role: BlockRole::Paragraph,
            inlines,
            ..TextBlock::default()
        })],
        highlights: Vec::new(),
        length: 1_000,
        ..Default::default()
    }
}

#[test]
fn listen_from_a_word_after_a_footnote_mark_starts_at_that_word() {
    let ch = chapter(vec![
        run("The war ended", 0),
        footnote_mark("12", 13),
        run(" and we all went home to our farms.", 15),
    ]);
    let sentences = chapter_sentences(&ch);
    let s = &sentences[0];
    assert_eq!(s.text, "The war ended and we all went home to our farms.");
    let we_offset = 20;
    let we_index = 18;
    assert_eq!(&s.text[we_index..we_index + 2], "we");
    assert_eq!(
        word_start(s, we_offset),
        we_index,
        "Listen from here on \"we\" after a footnote mark starts the voice at the word \
         {:?}: the voice skips \"we\"",
        s.text
            .chars()
            .skip(word_start(s, we_offset))
            .collect::<String>()
    );
    assert_eq!(
        word_offset(s, we_index),
        we_offset,
        "while the voice speaks \"we\", the mark of the spoken word is at offset {} \
         (\"d\" of \"and\"), not on \"we\"",
        word_offset(s, we_index)
    );
}

#[test]
fn listen_from_a_word_after_furigana_starts_at_that_word() {
    let ch = chapter(vec![
        run("漢", 0),
        run("字", 3),
        run("を読むのが好きです。", 5),
    ]);
    let sentences = chapter_sentences(&ch);
    let s = &sentences[0];
    assert_eq!(s.text, "漢字を読むのが好きです。");
    assert_eq!(
        word_start(s, 5),
        2,
        "Listen from here on \"を\" after two words with furigana starts the voice at \
         character {} of the sentence",
        word_start(s, 5)
    );
    assert_eq!(
        word_offset(s, 2),
        5,
        "while the voice speaks \"を\", the mark of the spoken word is at offset {} (inside \
         the hidden reading of 漢)",
        word_offset(s, 2)
    );
}
