//! The cleaner reads CSS in the same tokens as a reading system, so no text of a book
//! hides a remote URL from it.

use super::*;

const REMOTE: &str = "q{background:url(http://zoo.invalid/x.png)}";

fn assert_no_remote_url(css: &str) {
    let out = clean_css(css, "OEBPS/styles/a.css");
    assert!(!out.contains("zoo.invalid"), "{css:?} gives {out:?}");
}

#[test]
fn a_string_ends_at_each_line_break_of_css() {
    for css in [
        format!("p{{content:\"x\r}}{REMOTE}"),
        format!("p{{content:\"x\u{C}}}{REMOTE}"),
        format!("p{{content:\"x\r\n}}{REMOTE}"),
        "q{background:\\75\r\nrl(http://zoo.invalid/x.png)}".to_owned(),
        // The white space after a hexadecimal escape and an escaped line break end no string.
        format!("p{{content:\"\\75\n\"}}{REMOTE}"),
        format!("p{{content:\"\\75\r\n\"}}{REMOTE}"),
        format!("p{{content:\"x\\\r\n\"}}{REMOTE}"),
    ] {
        assert_no_remote_url(&css);
    }
    let text = "p{content:\"x\\\r\nurl(http://zoo.invalid/x.png)\"}\r\n";
    assert_eq!(clean_css(text, "a.css"), text);
}
