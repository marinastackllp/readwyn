//! The labels of the table of contents of a book to split or merge get the clean text
//! rule of `ryn_parse::clean`.

use super::*;

#[test]
fn a_label_loses_its_hidden_characters() {
    assert_eq!(words("  \u{2067}Zoo\u{2069}\n Chapter "), "Zoo Chapter");
    assert_eq!(
        words("\u{61c}\u{200f}Chapter 3\u{2066}\u{202d}"),
        "Chapter 3"
    );
    assert_eq!(words("\u{e0043}\u{e0048}"), "");
}

#[test]
fn a_label_of_two_lines_keeps_its_words_apart() {
    let nav = "<nav epub:type=\"toc\"><ol><li><a href=\"ch1.xhtml\">CHAPTER I<br/>The Storm</a></li></ol></nav>";
    let toc = nav_toc(&crate::xml::parse(nav), "nav.xhtml");
    assert_eq!(toc[0].label, "CHAPTER I The Storm");
}
