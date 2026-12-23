use super::*;

use std::sync::mpsc;
use std::thread;
use std::time::Duration;

#[test]
fn sec_description_cleaner_is_linear_on_many_open_brackets() {
    let n = 2_000_000;
    let mut text = String::with_capacity(n + 1);
    text.push('>');
    text.extend(std::iter::repeat_n('<', n));

    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        let html = description_html(&text);
        let _ = tx.send(html.len());
    });
    match rx.recv_timeout(Duration::from_secs(10)) {
        Ok(len) => {
            assert!(len > 0, "the description lost all its text");
        }
        Err(_) => panic!(
            "description_html did not finish in 10 s for a 2 MB description of '>' and \
             2,000,000 '<': the cleaner is quadratic"
        ),
    }
}

#[test]
fn sec_description_cleaner_is_linear_on_many_unclosed_tags() {
    let n = 1_000_000;
    let mut text = String::with_capacity(2 * n + 1);
    text.push('>');
    for _ in 0..n {
        text.push_str("<a");
    }

    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        let html = description_html(&text);
        let _ = tx.send(html);
    });
    match rx.recv_timeout(Duration::from_secs(10)) {
        Ok(html) => {
            assert!(html.starts_with(">&lt;a&lt;a"), "{}", &html[..20]);
            assert_eq!(html.len(), 1 + n * "&lt;a".len());
        }
        Err(_) => panic!(
            "description_html did not finish in 10 s for a description of '>' and \
             1,000,000 '<a': the cleaner is quadratic"
        ),
    }
}

#[test]
fn sec_description_cleaner_is_linear_on_many_unclosed_comments() {
    let n = 1_000_000;
    let text = format!(">{}", "<!--".repeat(n));

    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        let html = description_html(&text);
        let _ = tx.send(html);
    });
    match rx.recv_timeout(Duration::from_secs(10)) {
        Ok(html) => assert_eq!(html.len(), 1 + n * "&lt;!--".len()),
        Err(_) => panic!(
            "description_html did not finish in 10 s for a description of '>' and \
             1,000,000 '<!--': the cleaner is quadratic"
        ),
    }
}

#[test]
fn sec_description_without_tags_is_linear_on_many_ampersands() {
    let n = 2_000_000;
    let text = "&".repeat(n);

    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        let html = description_html(&text);
        let _ = tx.send(html.len());
    });
    match rx.recv_timeout(Duration::from_secs(10)) {
        Ok(len) => assert_eq!(len, "<p></p>".len() + n * "&amp;".len()),
        Err(_) => panic!(
            "description_html did not finish in 10 s for a description of 2,000,000 '&': \
             the decoder of the references is quadratic"
        ),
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
