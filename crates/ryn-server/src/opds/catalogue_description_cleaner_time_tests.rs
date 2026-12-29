use super::*;

use std::sync::mpsc;
use std::thread;
use std::time::Duration;

#[test]
fn sec_the_description_cleaner_is_linear_on_hostile_texts() {
    const TIMES: usize = 200_000;
    for (start, part, before, clean, after) in [
        (">", "<", ">", "&lt;", ""),
        (">", "<a", ">", "&lt;a", ""),
        (">", "<!--", ">", "&lt;!--", ""),
        ("", "&", "<p>", "&amp;", "</p>"),
    ] {
        let text = format!("{start}{}", part.repeat(TIMES));
        let (tx, rx) = mpsc::channel();
        thread::spawn(move || tx.send(description_html(&text)));
        let html = rx
            .recv_timeout(Duration::from_secs(5))
            .unwrap_or_else(|_| panic!("no result in 5 s for {TIMES} times {part:?}"));
        assert!(
            html == format!("{before}{}{after}", clean.repeat(TIMES)),
            "{part:?} gave {} bytes",
            html.len()
        );
    }
}

#[test]
fn sec_description_cleaner_keeps_its_output_for_stray_brackets() {
    assert_eq!(description_html("><<"), ">&lt;&lt;");
    assert_eq!(description_html("<b>x</b> <i y"), "<b>x</b> &lt;i y");
    assert_eq!(description_html("<b>x</b> <i <j"), "<b>x</b> &lt;i &lt;j");
    assert_eq!(description_html("<script>x <i"), "");
    assert_eq!(description_html("a <<b>c</b>"), "a &lt;<b>c</b>");
}
