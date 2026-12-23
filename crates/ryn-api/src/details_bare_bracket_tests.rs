//! A `<` that opens no tag is text, also in a description that has tags.

use super::{description_text, is_html};

#[test]
fn a_description_with_tags_keeps_the_words_after_a_bare_bracket() {
    assert_eq!(
        description_text("<p>For ages < 10 and their parents.</p><p>We <3 it.</p>"),
        "For ages < 10 and their parents.\nWe <3 it."
    );
    assert_eq!(
        description_text("<p>One</p> a<b holds"),
        "One\na<b holds",
        "no \">\" ends a tag"
    );
}

#[test]
fn a_text_whose_bracket_opens_no_tag_is_not_html() {
    assert!(!is_html("Better than X<Y in every way.\nRead it."));
    assert!(!is_html("The end </3 broke me, 5 > 4"));
    assert!(is_html("One<br/>two"));
    assert!(is_html("One<!-- two -->"));
}

#[test]
fn a_comment_and_an_instruction_of_a_word_processor_do_not_show() {
    assert_eq!(
        description_text("<?xml:namespace prefix = o /><!--StartFragment--><p>One</p>"),
        "One"
    );
}
