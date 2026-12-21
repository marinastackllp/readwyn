//! A value of a record nested deeper than [`MAX_EVENT_DEPTH`] reads as `null`, so the
//! record still reads and does not stop the library (`docs/security.md`, "Local
//! storage").

use super::*;

/// A smart shelf whose rule has a value of `depth` nested lists.
fn deep_shelf(depth: usize) -> String {
    format!(
        r#"{{"type":"smart_shelf_set","id":"zoo-deep","name":"Deep","rules":{{"matching":"all","rules":[{{"field":"tag","condition":"contains","value":{}{}}}]}}}}"#,
        "[".repeat(depth),
        "]".repeat(depth)
    )
}

#[test]
fn a_rule_value_of_a_hundred_thousand_nested_lists_reads_as_empty_text() {
    let event = decode(CURRENT_VERSION, &deep_shelf(100_000)).unwrap();
    let Event::SmartShelfSet { id, name, rules } = event else {
        panic!("not a smart shelf");
    };
    assert_eq!((id.as_str(), name.as_str()), ("zoo-deep", "Deep"));
    assert_eq!(rules.rules.len(), 1);
    assert_eq!(rules.rules[0].value, "");
}

#[test]
fn a_value_within_the_depth_is_read_unchanged() {
    let raw = deep_shelf(3);
    assert!(matches!(shallow(&raw, MAX_EVENT_DEPTH), Cow::Borrowed(_)));
    assert!(decode(CURRENT_VERSION, &raw).is_ok());
}

#[test]
fn shallow_replaces_only_the_values_past_the_depth() {
    assert_eq!(shallow(r#"{"a":[[1],[2]]}"#, 2), r#"{"a":[null,null]}"#);
    assert_eq!(shallow(r#"{"a":[1,2]}"#, 2), r#"{"a":[1,2]}"#);
    // A bracket inside a string is text, also after an escaped quote.
    let text = r#"{"a":"[[[\"]]]{","b":[{"c":1}]}"#;
    assert_eq!(shallow(text, 2), r#"{"a":"[[[\"]]]{","b":[null]}"#);
    // A value that never ends is cut at the end of the text.
    assert_eq!(shallow(r#"{"a":[[[["#, 2), r#"{"a":[null"#);
}
