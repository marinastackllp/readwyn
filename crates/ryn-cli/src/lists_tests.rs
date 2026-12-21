use serde_json::json;

use super::*;

#[test]
fn the_keys_of_fields_are_split_at_the_commas() {
    assert_eq!(
        keys("id, title,,status").unwrap(),
        ["id", "title", "status"]
    );
    assert_eq!(keys(" , ").unwrap_err().kind, "usage");
}

#[test]
fn fields_keep_only_the_named_keys_of_each_item() {
    let mut value = json!({
        "total": 2,
        "books": [{ "id": 1, "title": "A", "status": null }, { "id": 2, "title": "B" }],
    });
    narrow(&mut value, &["/books"], &["id".to_owned()]).unwrap();
    assert_eq!(
        value,
        json!({ "total": 2, "books": [{ "id": 1 }, { "id": 2 }] })
    );
}

#[test]
fn an_unknown_key_is_a_usage_error_that_names_the_keys() {
    let mut value = json!([{ "id": 1, "title": "A" }]);
    let error = narrow(&mut value, &[""], &["colour".to_owned()]).unwrap_err();
    assert_eq!(error.kind, "usage");
    assert!(error.message.contains("colour"), "{}", error.message);
    assert!(error.message.contains("id, title"), "{}", error.message);
    // An empty list takes any key.
    let mut empty = json!([]);
    narrow(&mut empty, &[""], &["colour".to_owned()]).unwrap();
}
