//! The cleaner keeps the attributes that hide text: the converted EPUB 3 hides the text
//! that the original hides. The reader hides an element with the attribute `hidden`
//! (`ryn_formats::hidden_by_markup`).

use super::*;
use ryn_formats::ChapterText;

fn clean_html(html: &str) -> String {
    let (nodes, head) = take_head(parse(html));
    let cleaned = Cleaner::new().clean(nodes);
    let doc = Document {
        title: head.title.unwrap_or_default(),
        nodes: cleaned.nodes,
        body_attrs: head.body_attrs,
        ..Document::default()
    };
    doc.to_xhtml()
}

/// The words that the reader shows: the canonical text without the hidden text. The
/// gaps between the words do not count.
fn shown(html: &str) -> String {
    let text = ChapterText::parse(html);
    text.shown_slice(0..text.len())
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

fn canonical(html: &str) -> String {
    ChapterText::parse(html).text()
}

/// Each case hides the word "Secret" and shows the word "Shown".
const CASES: &[&str] = &[
    // As an EPUB 2 writes it (XHTML).
    "<p>Shown.</p><p hidden=\"hidden\">Secret.</p>",
    // Tag soup: the attribute without a value, and other values.
    "<p>Shown.</p><div hidden>Secret.</div>",
    "<p>Shown <span hidden=\"\">Secret</span> words.</p>",
    "<p>Shown <span HIDDEN=\"until-found\">Secret</span> words.</p>",
    // An old element that becomes another one.
    "<p>Shown.</p><center hidden=\"hidden\">Secret.</center><p>More.</p>",
    "<p>Shown <font hidden=\"hidden\" color=\"red\">Secret</font> words.</p>",
    "<p>Shown <big hidden=\"hidden\">Secret</big> words.</p>",
    // An unknown element that the cleaner unwraps.
    "<p>Shown <blink hidden=\"hidden\">Secret</blink> words.</p>",
    "<p>Shown <blink hidden=\"hidden\"><b>Secret</b> <img src=\"a.png\" alt=\"\"/></blink> words.</p>",
    // An inline element that holds a block: the cleaner splits it around the block.
    "<p>Shown.</p><span hidden=\"hidden\">Secret <p>Secret too.</p> Secret again</span>",
    "<p>Shown.</p><b hidden=\"hidden\">Secret <p>Secret too.</p></b>",
    "<p>Shown.</p><a hidden=\"hidden\" href=\"#x\"><div>Secret.</div></a>",
];

#[test]
fn the_converted_chapter_hides_the_text_that_the_original_hides() {
    for html in CASES {
        let before = shown(html);
        assert!(
            !before.contains("Secret") && before.contains("Shown"),
            "precondition: the reader hides the text of the original {html}: {before:?}"
        );
        let out = clean_html(html);
        assert_eq!(
            shown(&out),
            before,
            "the converted chapter shows text that the original hides:\n{html}\n=>\n{out}"
        );
        // The hidden text is still there: no character is lost.
        assert_eq!(canonical(&out), canonical(html), "\n{html}\n=>\n{out}");
    }
}

#[test]
fn the_hidden_attribute_is_written_as_xhtml_writes_it() {
    for html in [
        "<p hidden=\"hidden\">Secret.</p>",
        "<p hidden>Secret.</p>",
        "<p hidden=\"until-found\">Secret.</p>",
        "<p HIDDEN=\"\">Secret.</p>",
    ] {
        let out = clean_html(html);
        assert!(out.contains("<p hidden=\"hidden\">"), "\n{html}\n=>\n{out}");
    }
}

#[test]
fn aria_hidden_stays_with_a_valid_value() {
    let out = clean_html("<p>A <span aria-hidden=\"TRUE\">*</span> star.</p>");
    assert!(out.contains("<span aria-hidden=\"true\">*</span>"), "{out}");
    let out = clean_html("<p>A <span aria-hidden=\"false\">*</span> star.</p>");
    assert!(
        out.contains("<span aria-hidden=\"false\">*</span>"),
        "{out}"
    );
    let out = clean_html("<p>A <span aria-hidden=\"maybe\">*</span> star.</p>");
    assert!(!out.contains("aria-hidden"), "{out}");
}

#[test]
fn a_block_that_leaves_an_element_hidden_from_a_screen_reader_stays_hidden_from_it() {
    let out = clean_html("<p>Shown.</p><span aria-hidden=\"true\">Decor <p>More decor.</p></span>");
    // The paragraph itself is hidden. The split can also wrap its text in a copy of the
    // span (`push_inside`), so the test does not ask for the exact markup inside it.
    assert!(
        out.contains("<p aria-hidden=\"true\">"),
        "the paragraph that left the span is read again:\n{out}"
    );
    let text = out
        .find("More decor.")
        .expect("the text of the paragraph stays");
    let p = out[..text].rfind("<p").expect("the paragraph stays");
    assert!(
        out[p..text].starts_with("<p aria-hidden=\"true\">"),
        "the paragraph that left the span is read again:\n{out}"
    );
    // The text before the block stays hidden too.
    assert!(
        out.contains("<span aria-hidden=\"true\">Decor </span>"),
        "the text before the paragraph is read again:\n{out}"
    );
}

#[test]
fn an_open_details_stays_open_and_a_closed_one_stays_closed() {
    let html = "<details open=\"open\"><summary>Answer</summary><p>Forty-two.</p></details>";
    let out = clean_html(html);
    assert!(out.contains("<details open=\"open\">"), "{out}");
    let out = clean_html("<details open><summary>Answer</summary><p>Forty-two.</p></details>");
    assert!(out.contains("<details open=\"open\">"), "{out}");
    let out = clean_html("<details><summary>Answer</summary><p>Forty-two.</p></details>");
    assert!(!out.contains("open="), "{out}");
    // `open` belongs to `details` only.
    let out = clean_html("<p open=\"open\">Text.</p>");
    assert!(!out.contains("open="), "{out}");
}
