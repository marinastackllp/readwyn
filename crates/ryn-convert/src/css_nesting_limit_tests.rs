use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use super::*;

#[test]
fn nesting_of_real_sheets_stays() {
    let css = "@media screen { @supports (display: grid) { p { color: red } } }\nq { a: b }";
    assert_eq!(
        clean(css),
        "@media screen {\n@supports (display: grid) {\np { color: red; }\n}\n}\nq { a: b; }\n"
    );
}

#[test]
fn rules_nested_to_the_limit_stay_and_deeper_ones_go() {
    // `MAX_DEPTH - 1` levels of `a{`, then a declaration block: the cleaner keeps all.
    let levels = MAX_DEPTH - 1;
    let mut css = "a{".repeat(levels);
    css.push_str("p{c:d}");
    css.push_str(&"}".repeat(levels));
    let out = clean(&css);
    assert!(out.contains("p { c:d; }"), "{out}");
    assert_eq!(out.matches('{').count(), levels + 1);

    // One level more: the innermost rule with nested blocks is dropped.
    let mut css = "a{".repeat(MAX_DEPTH);
    css.push_str("p{c:d}");
    css.push_str(&"}".repeat(MAX_DEPTH));
    let out = clean(&css);
    assert!(!out.contains("c:d"), "{out}");
    assert_eq!(out.matches('{').count(), MAX_DEPTH - 1);
    assert_eq!(out.matches('{').count(), out.matches('}').count());
}

#[test]
fn a_deeply_nested_sheet_ends_quickly_on_a_small_stack() {
    let mut css = "a{".repeat(200_000);
    css.push_str(&"}".repeat(200_000));
    let (done, finished) = mpsc::channel();
    thread::Builder::new()
        .stack_size(512 * 1024)
        .spawn(move || {
            let out = clean(&css);
            let _ = done.send(out);
        })
        .expect("a thread");
    let out = finished
        .recv_timeout(Duration::from_secs(20))
        .expect("the cleaner ends within 20 s");
    assert!(out.matches('{').count() < MAX_DEPTH, "{}", out.len());
}
