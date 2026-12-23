//! A `<` that no name follows is text: the words after it stay.

use super::{next_tag, plain_formatting};

#[test]
fn a_heart_in_a_description_opens_no_tag() {
    assert_eq!(
        plain_formatting("<p>I <3 this book. <i>Dune</i> is great.</p>"),
        "<p>I &lt;3 this book. <i>Dune</i> is great.</p>"
    );
    assert_eq!(
        plain_formatting("The end </3 broke me. <b>Read it.</b>"),
        "The end &lt;/3 broke me. <b>Read it.</b>"
    );
}

#[test]
fn the_first_tag_is_the_first_bracket_with_a_name_and_an_end() {
    let tag = |text: &'static str| next_tag(text).map(|range| &text[range]);
    assert_eq!(tag("I <3 this. <i>Dune</i>"), Some("<i>"));
    assert_eq!(tag("a < b </3 X<Y, then</p >"), Some("</p >"));
    assert_eq!(tag("a<br/>b"), Some("<br/>"));
    assert_eq!(tag("a<!-- <3 -->b"), Some("<!-- <3 -->"));
    assert_eq!(
        tag("<?xml:namespace prefix = o />"),
        Some("<?xml:namespace prefix = o />")
    );
    for text in ["", "<", "X<Y", "a < b > c", "</3 >", "<!-- open", "<é>"] {
        assert_eq!(tag(text), None, "{text}");
    }
}
