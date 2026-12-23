//! A `<` that opens no tag is text, also in a comment or a review of calibre that has tags.

use super::html_to_text;

#[test]
fn a_review_with_tags_keeps_the_words_after_a_bare_bracket() {
    assert_eq!(
        html_to_text("<p>I <3 this book so much. <i>Dune</i> is great.</p><p>5 < 6</p>"),
        "I <3 this book so much. Dune is great.\n5 < 6"
    );
    assert_eq!(
        html_to_text("Better than X<Y in every way. I read <i>Dune</i> twice."),
        "Better than X<Y in every way. I read Dune twice."
    );
}
