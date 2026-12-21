//! Plain text as the HTML of a description: no part of the text becomes markup.

use super::text_html;

#[test]
fn sec_markup_in_plain_text_stays_text() {
    let text = "A quiet book.</p><script>alert(1)</script>\n\n--><img src=x onerror=alert(2)>";
    let html = text_html(text).unwrap();
    assert!(!html.contains("<script"), "{html}");
    assert!(!html.contains("<img"), "{html}");
    assert_eq!(
        html,
        "<p>A quiet book.&lt;/p&gt;&lt;script&gt;alert(1)&lt;/script&gt;</p>\
         <p>--&gt;&lt;img src=x onerror=alert(2)&gt;</p>"
    );
}

#[test]
fn lines_and_paragraphs_stay() {
    assert_eq!(
        text_html("One\ntwo\n\n  \nThree").as_deref(),
        Some("<p>One<br />two</p><p>Three</p>")
    );
    assert_eq!(text_html(" \n "), None);
}

#[test]
fn sec_the_html_of_a_long_text_stays_within_the_bound_of_a_description() {
    use ryn_parse::markup::MAX_DESCRIPTION_BYTES;
    // 2.3 MB of short paragraphs: the HTML adds a "<p>" and a "</p>" to each.
    let text: String = (0..60_000)
        .map(|i| format!("Line {i} of a description that goes on.\n\n"))
        .collect();
    let html = text_html(&text).unwrap();
    assert!(html.len() <= MAX_DESCRIPTION_BYTES, "{}", html.len());
    assert!(html.starts_with("<p>Line 0 of a description"));
    assert!(html.ends_with('…'));
    assert!(!html.contains("Line 59999 "));
    // Each "<" of the text is escaped: the HTML of 1 MiB of "<" is still within the bound.
    let html = text_html(&"<".repeat(MAX_DESCRIPTION_BYTES)).unwrap();
    assert!(html.len() <= MAX_DESCRIPTION_BYTES, "{}", html.len());
    assert!(!html.contains("&lt…") && !html.trim_end_matches('…').ends_with('&'));
}
