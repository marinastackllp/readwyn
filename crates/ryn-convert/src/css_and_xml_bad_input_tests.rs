// A stack overflow aborts the whole test process. The tests of deep nesting therefore
// run the deep call in a child process: the parent test starts this test binary again,
// with a filter that selects only the child test and with `CHILD_ENV` set. The child
// test does nothing without `CHILD_ENV`.

use std::process::Command;
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use super::*;

const CHILD_ENV: &str = "RYN_CSS_AND_XML_BAD_INPUT_CHILD";

/// The stack of the thread that makes the deep call in a child process. Each level of
/// nesting must not take stack, or the depth must have a limit: then any stack is enough.
const CHILD_STACK: usize = 512 * 1024;

/// Runs the test `name` of this binary in a child process and fails if the child does not
/// end with success (for example if it aborts on a stack overflow).
fn run_child(name: &str) {
    let exe = std::env::current_exe().expect("the path of the test binary");
    let output = Command::new(exe)
        .arg(name)
        .arg("--nocapture")
        .arg("--test-threads=1")
        .env(CHILD_ENV, "1")
        .output()
        .expect("the child test process starts");
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        output.status.success(),
        "the child test {name} failed ({:?}):\n{stdout}\n{stderr}",
        output.status
    );
    assert!(
        stdout.contains("1 passed"),
        "the filter {name} did not select exactly one test:\n{stdout}"
    );
}

fn in_child(work: impl FnOnce() + Send + 'static) {
    if std::env::var_os(CHILD_ENV).is_none() {
        return;
    }
    thread::Builder::new()
        .stack_size(CHILD_STACK)
        .spawn(work)
        .expect("a thread")
        .join()
        .expect("the deep call returns");
}

fn within_10_s(work: impl FnOnce() + Send + 'static) {
    let (done, finished) = mpsc::channel();
    thread::spawn(move || {
        work();
        let _ = done.send(());
    });
    assert!(
        finished.recv_timeout(Duration::from_secs(10)).is_ok(),
        "the call did not end within 10 s"
    );
}

/// `a{` nested `depth` times, then the closing braces. Each level is a rule with a
/// selector, so `clean_block` cleans its inner text again as a style sheet.
fn nested_rules(depth: usize) -> String {
    let mut css = "a{".repeat(depth);
    css.push_str(&"}".repeat(depth));
    css
}

#[test]
fn fuzz_css_clean_deep_nesting_child() {
    in_child(|| {
        let _ = clean(&nested_rules(20_000));
    });
}

#[test]
fn fuzz_css_clean_survives_deeply_nested_rules() {
    run_child("fuzz_css_clean_deep_nesting_child");
}

#[test]
fn fuzz_xml_parse_deep_nesting_child() {
    in_child(|| {
        let doc = crate::xml::parse(&"<a>".repeat(100_000));
        let _ = doc.find("rootfile");
        let _ = doc.descendants().len();
        let _ = doc.text();
        drop(doc);
    });
}

#[test]
fn fuzz_xml_parse_survives_deeply_nested_elements() {
    run_child("fuzz_xml_parse_deep_nesting_child");
}

/// The tree is not dropped, so that only the time is checked.
#[test]
fn fuzz_xml_parse_unmatched_end_tags_end_in_time() {
    let mut src = "<a>".repeat(30_000);
    src.push_str(&"</b>".repeat(30_000));
    within_10_s(move || {
        let doc = crate::xml::parse(&src);
        std::mem::forget(doc);
    });
}

#[test]
fn fuzz_css_clean_odd_input_does_not_panic() {
    let inputs = [
        "",
        "/",
        "/*",
        "a{/*",
        "a{\"\\",
        "a{'",
        "{",
        "}",
        "{}",
        "a{}}}",
        "@",
        "@;",
        "@charset \"x\";",
        "&lt;!--&gt;",
        "&amp;lt;p{x:y}",
        "é{ü:ß}",
        "a{b{c{",
        "a{ content: \"{\" }",
        "a{ b: url( }",
        "a{ b: URL(é) url(",
        "\u{1F600}{\u{1F600}:url(\u{1F600})}",
    ];
    for css in inputs {
        let _ = clean(css);
        let _ = clean_with(css, &|u| u.len() % 2 == 0);
        let _ = urls(css);
    }
}

/// `urls` searches a lowercase copy and slices the original. Characters whose lowercase
/// form has another length would break that; ASCII lowercase keeps every length.
#[test]
fn fuzz_css_urls_with_multibyte_text() {
    assert_eq!(urls("src: URL(é.ttf) url('İ.png')"), ["é.ttf", "İ.png"]);
    assert_eq!(urls("x: url("), Vec::<String>::new());
}

#[test]
fn fuzz_xml_parse_odd_input_does_not_panic() {
    let inputs = [
        "",
        "<",
        "</a>",
        "<a",
        "<a b>",
        "<a b=>",
        "<a b='",
        "<a/></a></a>",
        "text<a>more</A>end",
        "<x:a><y:A></b:a>",
        "<![CDATA[",
        "<!--",
        "<?xml",
        "<script>",
        "<style></style",
    ];
    for src in inputs {
        let doc = crate::xml::parse(src);
        let _ = doc.find("a");
        let _ = doc.text();
    }
}
