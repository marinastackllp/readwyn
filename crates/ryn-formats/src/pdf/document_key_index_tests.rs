//! `Document::entry` gives what `Dict::get` gives, also for a large dictionary that it
//! searches through an index of its keys.

use super::*;

/// Object 5 is a dictionary of `keys` keys `/K0` to `/K{keys - 1}`, each `1 0 R`, then
/// `/K5 2 0 R` again: the first entry of a key wins.
fn document_with_keys(keys: usize) -> Document {
    let mut source = String::from("%PDF-1.4\n5 0 obj <<");
    for k in 0..keys {
        source.push_str(&format!(" /K{k} 1 0 R"));
    }
    source.push_str(" /K5 2 0 R >> endobj\n");
    Document::load(source.as_bytes()).unwrap()
}

fn dict_of(doc: &Document) -> &Dict {
    match doc.objects.get(&5) {
        Some(Object::Dict(dict)) => dict,
        _ => panic!("object 5 is not a dictionary"),
    }
}

#[test]
fn entry_of_a_large_dictionary_is_the_first_entry_of_its_key() {
    let doc = document_with_keys(1_000);
    let dict = dict_of(&doc);
    assert!(dict.0.len() > MAX_SCANNED_KEYS);
    for _ in 0..2 {
        assert_eq!(doc.entry(dict, b"K999"), Some(&Object::Ref(1, 0)));
        assert_eq!(doc.entry(dict, b"K5"), Some(&Object::Ref(1, 0)));
        assert_eq!(doc.entry(dict, b"K1000"), None);
        assert_eq!(doc.entry(dict, b"K999"), dict.get(b"K999"));
    }
}

#[test]
fn entry_of_a_small_dictionary_is_the_first_entry_of_its_key() {
    let doc = document_with_keys(10);
    let dict = dict_of(&doc);
    assert_eq!(doc.entry(dict, b"K9"), Some(&Object::Ref(1, 0)));
    assert_eq!(doc.entry(dict, b"K5"), Some(&Object::Ref(1, 0)));
    assert_eq!(doc.entry(dict, b"K10"), None);
}
