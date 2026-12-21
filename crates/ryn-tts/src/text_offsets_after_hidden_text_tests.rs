//! "Listen from here" and the mark of the spoken word map a canonical offset to a
//! character of the text of a sentence through the offset of each character. The text
//! of a sentence leaves out a footnote mark and the hidden reading of ruby, so the
//! offsets of its characters have gaps there.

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

/// A footnote reference as the render tree gives it: a superscript run (`sup`) that links
/// to a footnote with text.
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
    // The canonical text of the paragraph (`<p>The war ended<sup><a epub:type="noteref"
    // href="notes.xhtml#n12">12</a></sup> and we all went home to our farms.</p>`):
    //   "The war ended12 and we all went home to our farms."
    // The mark "12" has the offsets 13 and 14; "we" starts at offset 20.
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
    // "Listen from here" on "we" (a seek to its offset) speaks the sentence from the word
    // that `word_start` gives.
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
    // While the voice speaks "we", the mark of the spoken word must be on "we".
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
    // `<p><ruby>漢<rt>かん</rt></ruby><ruby>字<rt>じ</rt></ruby>を読むのが好きです。</p>`
    // The canonical text holds the readings: "漢かん字じを読むのが好きです。". The page and
    // the voice do not: the runs of the render tree skip the offsets 1, 2, and 4.
    let ch = chapter(vec![
        run("漢", 0),
        run("字", 3),
        run("を読むのが好きです。", 5),
    ]);
    let sentences = chapter_sentences(&ch);
    let s = &sentences[0];
    assert_eq!(s.text, "漢字を読むのが好きです。");
    // "を" is at offset 5 of the chapter and at character 2 of the text.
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
