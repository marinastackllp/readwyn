//! The bounded read of a JSON answer (`docs/security.md`, "Outbound connections").

use super::*;

#[test]
fn a_byte_order_mark_before_the_answer_is_skipped() {
    let value = parse(b"\xEF\xBB\xBF{\"key\":\"/works/OL1W\"}").unwrap();
    assert_eq!(value["key"], "/works/OL1W");
}

#[test]
fn sec_a_field_that_no_source_reads_is_skipped_also_with_a_number_out_of_range() {
    let value = parse(
        br#"{"kind":"books#volumes","totalItems":1e400,"pad":[0,0,0],"items":[{"id":"zooVOL1"}]}"#,
    )
    .unwrap();
    assert_eq!(value["items"][0]["id"], "zooVOL1");
    assert!(value.get("totalItems").is_none());
    assert!(value.get("pad").is_none());
}

#[test]
fn sec_a_list_keeps_its_first_items_only() {
    let mut body = String::from("{\"docs\":[");
    for i in 0..MAX_JSON_ITEMS + 10 {
        body.push_str(&format!("{{\"title\":\"{i}\"}},"));
    }
    body.push_str("{\"title\":\"last\"}]}");
    let value = parse(body.as_bytes()).unwrap();
    let docs = value["docs"].as_array().unwrap();
    assert_eq!(docs.len(), MAX_JSON_ITEMS);
    assert_eq!(docs[0]["title"], "0");
}

#[test]
fn sec_a_nesting_of_a_million_levels_reads_without_a_recursion() {
    let depth = 1_000_000;
    let mut body = String::from("{\"key\":\"/works/OL1W\",\"description\":");
    body.push_str(&"[".repeat(depth));
    body.push_str("\"deep\"");
    body.push_str(&"]".repeat(depth));
    body.push('}');
    let value = parse(body.as_bytes()).unwrap();
    assert_eq!(value["key"], "/works/OL1W");
    let mut level = &value["description"];
    let mut levels = 0;
    while let Some(items) = level.as_array() {
        levels += 1;
        level = &items[0];
    }
    assert!(levels < MAX_JSON_DEPTH, "{levels}");
    assert!(level.is_null());
}

#[test]
fn a_broken_answer_is_a_parse_error() {
    assert!(matches!(parse(b"{\"key\":"), Err(MetadataError::Parse(_))));
    assert!(matches!(parse(b"{} {}"), Err(MetadataError::Parse(_))));
}

/// The kept values of `value`, itself included.
fn count(value: &Value) -> usize {
    1 + match value {
        Value::Array(items) => items.iter().map(count).sum(),
        Value::Object(fields) => fields.values().map(count).sum(),
        _ => 0,
    }
}

#[test]
fn sec_lists_of_lists_within_the_item_and_depth_bounds_keep_at_most_the_values_of_an_answer() {
    // 30 lists of 100 lists of 100 zeros: no list over `MAX_JSON_ITEMS`, four levels.
    let inner = format!("[{}0]", "0,".repeat(99));
    let middle = format!("[{}]", vec![inner.as_str(); 100].join(","));
    let outer = vec![middle.as_str(); 30].join(",");
    let body = format!(r#"{{"key":"/books/OL1M","title":"Zoo Book","covers":[{outer}]}}"#);
    let value = parse(body.as_bytes()).unwrap();
    assert!(count(&value) <= MAX_JSON_VALUES, "{}", count(&value));
    // The fields before the long list stay.
    assert_eq!(value["key"], "/books/OL1M");
    assert_eq!(value["title"], "Zoo Book");
}

#[test]
fn sec_the_values_after_the_bound_are_skipped_also_in_a_later_field() {
    let zeros = vec!["[0,0,0,0,0,0,0,0,0,0]"; MAX_JSON_ITEMS].join(",");
    let body = format!(
        r#"{{"covers":[{zeros}],"subjects":[{zeros}],"isbn_13":[{zeros}],"title":"Zoo Book"}}"#
    );
    let value = parse(body.as_bytes()).unwrap();
    assert!(count(&value) <= MAX_JSON_VALUES, "{}", count(&value));
}

#[test]
fn sec_a_long_string_keeps_only_its_head() {
    let line = "Line of a description that goes on.\\n\\n";
    let body = format!(
        r#"{{"key":"/works/OL1W","description":"{}"}}"#,
        line.repeat(60_000)
    );
    let value = parse(body.as_bytes()).unwrap();
    let description = value["description"].as_str().unwrap();
    assert!(
        description.len() <= MAX_JSON_STRING_BYTES + '…'.len_utf8(),
        "{}",
        description.len()
    );
    assert!(description.starts_with("Line of a description that goes on.\n\n"));
    assert!(description.ends_with('…'));
    assert_eq!(value["key"], "/works/OL1W");
}
