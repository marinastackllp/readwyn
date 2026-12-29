use std::time::Duration;

use super::*;

#[test]
fn rules_nested_to_the_limit_stay_and_deeper_ones_go() {
    let levels = MAX_DEPTH - 1;
    let mut css = "a{".repeat(levels);
    css.push_str("p{c:d}");
    css.push_str(&"}".repeat(levels));
    let out = clean(&css);
    assert!(out.contains("p { c:d; }"), "{out}");
    assert_eq!(out.matches('{').count(), levels + 1);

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
    const LEVELS: usize = 10_000;
    let css = format!("{}{}q {{ a: b }}", "a{".repeat(LEVELS), "}".repeat(LEVELS));
    let out = ryn_test_rules::cpu::within_on_stack(
        512 * 1024,
        Duration::from_millis(500),
        "the cleaning of a sheet of 10,000 nested rules",
        move || clean(&css),
    );
    assert_eq!(out.matches('{').count(), MAX_DEPTH, "{out}");
    assert!(out.ends_with("q { a: b; }\n"), "{out}");
}
