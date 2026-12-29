use super::*;

#[test]
fn calibre_dates_parse_and_year_101_is_unknown() {
    assert_eq!(
        parse_calibre_datetime("2024-05-01 12:34:56.123456+00:00"),
        Timestamp::parse_rfc3339("2024-05-01T12:34:56.123456Z")
    );
    assert_eq!(
        parse_calibre_datetime("2024-05-01"),
        Timestamp::parse_rfc3339("2024-05-01T00:00:00Z")
    );
    assert_eq!(parse_calibre_datetime("0101-01-01 00:00:00+00:00"), None);
    for text in ["", "x", "2024", "2024-05", "2024-05-01\u{e9}12:00:00+00:00"] {
        assert_eq!(parse_calibre_datetime(text), None, "{text:?}");
    }
}

#[test]
fn each_block_of_a_review_starts_on_a_new_line() {
    for (html, text) in [
        (
            "<p>One &amp; two</p><p>Three<br/>four</p>",
            "One & two\nThree\nfour",
        ),
        (
            "<blockquote>A quote.</blockquote>My words",
            "A quote.\nMy words",
        ),
        ("<h3>Verdict</h3>Read it.", "Verdict\nRead it."),
        (
            "Liked:<ul><li>The worms</li></ul>Read it.",
            "Liked:\nThe worms\nRead it.",
        ),
    ] {
        assert_eq!(html_to_text(html), text);
    }
}

#[test]
fn a_comment_decodes_the_references_of_a_description_and_each_only_once() {
    assert_eq!(
        html_to_text("a&nbsp;b &lt;c&gt; &quot;d&quot; &#39;e&#39;"),
        "a b <c> \"d\" 'e'"
    );
    assert_eq!(html_to_text("&amp;lt; &amp;amp;"), "&lt; &amp;");
    assert_eq!(
        html_to_text("&apos; &#039; &#x27; caf&eacute; don&rsquo;t"),
        "' ' ' café don’t"
    );
    assert_eq!(
        html_to_text("&bogus; &#xZZ; & &amp"),
        "&bogus; &#xZZ; & &amp"
    );
}

#[test]
fn a_bracket_that_starts_no_tag_stays_in_a_review() {
    for text in [
        "plain",
        "Plot <3, characters <3, pacing > everything else.",
        "a < b and c > d\nnext",
    ] {
        assert_eq!(html_to_text(text), text);
    }
    assert_eq!(
        html_to_text("<p>I <3 this book so much. <i>Dune</i> is great.</p><p>5 < 6</p>"),
        "I <3 this book so much. Dune is great.\n5 < 6"
    );
    assert_eq!(
        html_to_text("Better than X<Y in every way. I read <i>Dune</i> twice."),
        "Better than X<Y in every way. I read Dune twice."
    );
}
