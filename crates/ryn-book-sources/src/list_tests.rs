use serde_json::{Value, json};

use super::*;
use crate::support::entry;

fn list_of(entries: Vec<Value>) -> Vec<u8> {
    json!({ "version": 1, "entries": entries })
        .to_string()
        .into_bytes()
}

fn value_of(n: u8) -> Value {
    serde_json::to_value(entry(n)).unwrap()
}

fn with(n: u8, field: &str, value: Value) -> Value {
    let mut entry = value_of(n);
    entry[field] = value;
    entry
}

fn fault_of(entry: Value) -> Option<EntryFault> {
    let read = read_list(&list_of(vec![entry])).unwrap();
    read.left_out.first().map(|left_out| left_out.fault)
}

#[test]
fn the_format_of_an_entry_stays_as_the_server_has_it() {
    let hash = |digit: &str| digit.repeat(64);
    let list = format!(
        r#"{{"version": 1, "entries": [{{
            "id": "sample-book", "title": "Sample Book", "subtitle": "A Test",
            "authors": ["Ada Sample"], "translators": ["Tom Sample"], "year": -40,
            "language": "en", "description": "One.\nTwo.", "genres": ["Adventure"],
            "words": 1200, "added": "2027-02-28",
            "epub": {{"sha256": "{}", "size": 5000}},
            "cover": {{"sha256": "{}", "size": 300}}
        }}]}}"#,
        hash("a"),
        hash("b"),
    );
    let read = read_list(list.as_bytes()).unwrap();
    assert_eq!(read.left_out, []);
    let entry = &read.entries[0];
    assert_eq!(entry.id, "sample-book");
    assert_eq!(entry.subtitle.as_deref(), Some("A Test"));
    assert_eq!(entry.translators, ["Tom Sample"]);
    assert_eq!(entry.year, Some(-40));
    assert_eq!(entry.description, "One.\nTwo.");
    assert_eq!(entry.epub.sha256.as_str(), hash("a"));
    assert_eq!(entry.cover.size, 300);
}

#[test]
fn a_list_without_an_entry_is_valid() {
    let read = read_list(br#"{"version":1,"entries":[]}"#).unwrap();
    assert_eq!((read.entries, read.left_out), (vec![], vec![]));
    assert_eq!(write_list(&[]).unwrap(), br#"{"version":1,"entries":[]}"#);
}

#[test]
fn the_written_list_gives_the_same_entries() {
    let entries = vec![entry(1), entry(2)];
    let read = read_list(&write_list(&entries).unwrap()).unwrap();
    assert_eq!((read.entries, read.left_out), (entries, vec![]));
}

#[test]
fn the_writer_refuses_each_entry_that_the_app_would_leave_out() {
    let mut no_genre = entry(2);
    no_genre.genres.clear();
    assert_eq!(
        write_list(&[entry(1), no_genre]),
        Err(WriteFault::Entry(LeftOut {
            place: 1,
            fault: EntryFault::Field("genres")
        }))
    );
    assert_eq!(
        write_list(&[entry(1), entry(1)]),
        Err(WriteFault::Entry(LeftOut {
            place: 1,
            fault: EntryFault::Duplicate("id")
        }))
    );
}

#[test]
fn unknown_fields_are_ignored() {
    let mut entry = with(1, "rating", json!({ "stars": [5, null] }));
    entry["epub"]["url"] = json!("https://evil.example/book.epub");
    let mut list: Value = serde_json::from_slice(&list_of(vec![entry])).unwrap();
    list["publisher"] = json!("Readwyn");
    let read = read_list(list.to_string().as_bytes()).unwrap();
    assert_eq!(read.entries, [crate::support::entry(1)]);
}

#[test]
fn a_bad_entry_is_left_out_and_the_others_stay() {
    let bad = with(2, "words", json!("many"));
    let read = read_list(&list_of(vec![value_of(1), bad, value_of(3)])).unwrap();
    assert_eq!(read.entries, [entry(1), entry(3)]);
    assert_eq!(
        read.left_out,
        [LeftOut {
            place: 1,
            fault: EntryFault::NotReadable
        }]
    );
}

#[test]
fn an_optional_field_can_be_absent() {
    let mut entry = value_of(1);
    for field in ["subtitle", "authors", "translators", "year"] {
        entry.as_object_mut().unwrap().remove(field);
    }
    let read = read_list(&list_of(vec![entry])).unwrap();
    assert_eq!(read.left_out, []);
    assert_eq!(read.entries[0].year, None);
    assert!(read.entries[0].authors.is_empty());
}

#[test]
fn each_other_field_is_needed() {
    for field in [
        "id",
        "title",
        "language",
        "description",
        "genres",
        "words",
        "added",
        "epub",
        "cover",
    ] {
        let mut entry = value_of(1);
        entry.as_object_mut().unwrap().remove(field);
        assert_eq!(fault_of(entry), Some(EntryFault::NotReadable), "{field}");
    }
}

#[test]
fn sec_a_value_out_of_its_limits_leaves_the_entry_out() {
    let long = |bytes: usize| json!("x".repeat(bytes));
    let file = |size: Value| json!({ "sha256": "a".repeat(64), "size": size });
    let cases: Vec<(&'static str, Value)> = vec![
        ("id", json!("")),
        ("id", json!("../sample")),
        ("id", json!("Sample")),
        ("id", long(129)),
        ("title", json!("")),
        ("title", json!(" \u{200b}\n")),
        ("title", long(2_001)),
        ("subtitle", long(2_001)),
        ("authors", json!([""])),
        ("authors", json!([long(501)])),
        ("authors", json!(vec!["A"; 51])),
        ("translators", json!(vec!["A"; 51])),
        ("year", json!(-5_001)),
        ("year", json!(10_000)),
        ("language", json!("")),
        ("language", json!("en\"><script>")),
        ("description", json!(" \n ")),
        ("description", long(20_001)),
        ("genres", json!([])),
        ("genres", json!(vec!["A"; 21])),
        ("words", json!(0)),
        ("words", json!(100_000_001)),
        ("added", json!("2027-02-29")),
        ("added", json!("2027-2-1")),
        ("added", json!("2027")),
        ("added", json!("1 May 2027")),
        ("epub", file(json!(0))),
        ("epub", file(json!(1024 * 1024 * 1024 + 1))),
        ("cover", file(json!(0))),
        ("cover", file(json!(MAX_COVER_BYTES + 1))),
    ];
    for (field, value) in cases {
        let shown = value.to_string().chars().take(40).collect::<String>();
        assert_eq!(
            fault_of(with(1, field, value)),
            Some(EntryFault::Field(field)),
            "{field}: {shown}"
        );
    }
}

#[test]
fn a_value_at_its_limit_is_valid() {
    let long = |bytes: usize| json!("x".repeat(bytes));
    let file = |size: u64| json!({ "sha256": "a".repeat(64), "size": size });
    let cases = vec![
        ("id", long(128)),
        ("title", long(2_000)),
        ("subtitle", long(2_000)),
        ("authors", json!(vec!["x".repeat(500); 50])),
        ("translators", json!(vec!["x".repeat(500); 50])),
        ("year", json!(-5_000)),
        ("year", json!(9_999)),
        ("description", long(20_000)),
        ("genres", json!(vec!["x".repeat(200); 20])),
        ("words", json!(100_000_000)),
        ("epub", file(1024 * 1024 * 1024)),
        ("cover", file(MAX_COVER_BYTES)),
    ];
    for (field, value) in cases {
        assert_eq!(fault_of(with(1, field, value)), None, "{field}");
    }
}

#[test]
fn sec_a_wrong_type_leaves_the_entry_out() {
    let hash = "a".repeat(64);
    let cases = vec![
        ("id", json!(7)),
        ("title", json!(["a"])),
        ("title", Value::Null),
        ("authors", json!("Ada Sample")),
        ("authors", json!([{ "name": "Ada" }])),
        ("year", json!("1880")),
        ("year", json!(1880.5)),
        ("year", json!(99_999_999_999_u64)),
        ("words", json!(-1)),
        ("words", json!(1e300)),
        ("epub", json!("https://evil.example/a.epub")),
        ("epub", json!({ "sha256": hash, "size": -1 })),
        (
            "epub",
            json!({ "sha256": "../../../etc/passwd", "size": 1 }),
        ),
        ("epub", json!({ "sha256": hash.to_uppercase(), "size": 1 })),
        ("cover", json!({ "sha256": "evil.example/a", "size": 1 })),
        ("cover", json!({ "size": 1 })),
    ];
    for (field, value) in cases {
        let entry = with(1, field, value.clone());
        assert_eq!(
            fault_of(entry),
            Some(EntryFault::NotReadable),
            "{field}: {value}"
        );
    }
    for entry in [json!(null), json!(1), json!([]), json!("x"), json!({})] {
        assert_eq!(fault_of(entry), Some(EntryFault::NotReadable));
    }
}

#[test]
fn sec_the_first_of_two_equal_entries_stays() {
    let mut same_file = value_of(3);
    same_file["epub"] = value_of(1)["epub"].clone();
    let read = read_list(&list_of(vec![
        value_of(1),
        with(1, "title", json!("Another")),
        same_file,
        value_of(2),
    ]))
    .unwrap();
    assert_eq!(read.entries, [entry(1), entry(2)]);
    let faults: Vec<EntryFault> = read.left_out.iter().map(|l| l.fault).collect();
    assert_eq!(
        faults,
        [EntryFault::Duplicate("id"), EntryFault::Duplicate("epub")]
    );
}

#[test]
fn two_entries_can_share_a_cover() {
    let shared = with(2, "cover", value_of(1)["cover"].clone());
    let read = read_list(&list_of(vec![value_of(1), shared])).unwrap();
    assert_eq!(read.entries.len(), 2);
}

#[test]
fn a_newer_format_has_its_own_fault() {
    for newer in [
        r#"{"version":2,"entries":[]}"#,
        r#"{"version":2,"entries":{"a":1}}"#,
        r#"{"version":18446744073709551615}"#,
    ] {
        assert_eq!(
            read_list(newer.as_bytes()),
            Err(BookListFault::NewerFormat),
            "{newer}"
        );
    }
}

#[test]
fn sec_other_data_is_no_book_list() {
    for bad in [
        &b""[..],
        b"null",
        b"[]",
        b"[1,[]]",
        b"{}",
        b"<!doctype html><html></html>",
        br#"{"version":1}"#,
        br#"{"version":1,"entries":null}"#,
        br#"{"version":1,"entries":{}}"#,
        br#"{"version":0,"entries":[]}"#,
        br#"{"version":"1","entries":[]}"#,
        br#"{"version":1e99,"entries":[]}"#,
        br#"{"version":1,"entries":[]"#,
        br#"{"version":1,"entries":[]} {}"#,
        b"{\"version\":1,\"entries\":[\"\xff\"]}",
    ] {
        assert_eq!(
            read_list(bad),
            Err(BookListFault::BadAnswer),
            "{}",
            String::from_utf8_lossy(bad)
        );
    }
}
