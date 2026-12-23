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
    assert_eq!(parse_calibre_datetime(""), None);
}

#[test]
fn html_comments_become_text() {
    assert_eq!(
        html_to_text("<p>One &amp; two</p><p>Three<br/>four</p>"),
        "One & two\nThree\nfour"
    );
    assert_eq!(html_to_text("plain"), "plain");
}

#[test]
fn a_quote_a_heading_and_a_list_of_a_review_start_on_a_new_line() {
    assert_eq!(
        html_to_text("<blockquote>A quote.</blockquote>My words"),
        "A quote.\nMy words"
    );
    assert_eq!(
        html_to_text("<h3>Verdict</h3>Read it."),
        "Verdict\nRead it."
    );
    assert_eq!(
        html_to_text("Liked:<ul><li>The worms</li></ul>Read it."),
        "Liked:\nThe worms\nRead it."
    );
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
fn a_plain_text_comment_keeps_its_angle_brackets() {
    assert_eq!(
        html_to_text("Plot <3, characters <3, pacing > everything else."),
        "Plot <3, characters <3, pacing > everything else."
    );
    assert_eq!(
        html_to_text("a < b and c > d\nnext"),
        "a < b and c > d\nnext"
    );
}
