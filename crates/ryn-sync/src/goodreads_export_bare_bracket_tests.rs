//! A review of the export can hold a `<` that opens no tag, because the export does not
//! escape it. The review keeps each of its words, also if it has tags too.

use super::review_text;

#[test]
fn a_review_with_tags_keeps_the_words_after_a_bare_bracket() {
    assert_eq!(
        review_text("I <3 Paul. The desert felt real.<br/><br/>I read <i>Dune</i> twice.")
            .as_deref(),
        Some("I <3 Paul. The desert felt real.\nI read Dune twice.")
    );
    assert_eq!(
        review_text("The end </3 broke me. <b>Read it.</b>").as_deref(),
        Some("The end </3 broke me. Read it.")
    );
}

#[test]
fn a_review_with_a_bracket_before_a_letter_keeps_its_end() {
    assert_eq!(
        review_text("Better than X<Y in every way. Read it.").as_deref(),
        Some("Better than X<Y in every way. Read it.")
    );
    assert_eq!(
        review_text("Better than X<Y in every way. I read <i>Dune</i> twice.").as_deref(),
        Some("Better than X<Y in every way. I read Dune twice.")
    );
}
