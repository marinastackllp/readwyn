use super::*;

#[test]
fn a_text_that_starts_with_an_html_element_is_html() {
    assert!(is_html("\r\n <HTML><HEAD>"));
    assert!(!is_html("IVANHOE <ae> text"));
    assert!(!is_html("<p>a paragraph only</p>"));
}

#[test]
fn paragraphs_follow_blank_lines_or_lines() {
    let text: Vec<char> = "One\nline.\n\nTwo\n\n\n  Three".chars().collect();
    assert_eq!(paragraph_starts(&text), vec![0, 11, 19]);
    let text: Vec<char> = "a\nb\nc".chars().collect();
    assert_eq!(paragraph_starts(&text), vec![0, 2, 4]);
}
