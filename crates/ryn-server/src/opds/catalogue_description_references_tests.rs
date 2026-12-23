//! A description without tags can hold character references: a reader app shows the
//! characters, not the code.

use super::description_html;

#[test]
fn a_reference_of_a_description_without_tags_is_one_character_in_the_feed() {
    assert_eq!(
        description_html("Learn vector&lt;int&gt; &amp; more.\nBird&#8217;s eye."),
        "<p>Learn vector&lt;int&gt; &amp; more.</p><p>Bird\u{2019}s eye.</p>"
    );
}

#[test]
fn a_tag_in_references_stays_text_in_the_feed() {
    assert_eq!(
        description_html("The &lt;script&gt; element"),
        "<p>The &lt;script&gt; element</p>"
    );
}
