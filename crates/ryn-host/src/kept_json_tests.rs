use super::*;
use serde::Deserialize;
use serde_json::json;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct Entry {
    id: String,
    level: Level,
    #[serde(default)]
    seen: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
enum Level {
    High,
    #[serde(other)]
    Low,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
struct File {
    #[serde(default)]
    entries: Vec<Entry>,
    #[serde(default)]
    port: u16,
}

fn written(held: serde_json::Value, now: &File, ids: &[&str]) -> serde_json::Value {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("file.json");
    std::fs::write(&path, serde_json::to_vec(&held).unwrap()).unwrap();
    let bytes = bytes_over(&path, now, Lists { ids }, &[]).unwrap();
    serde_json::from_slice(&bytes).unwrap()
}

fn read(held: &serde_json::Value) -> File {
    serde_json::from_value(readable::<File>(held).unwrap()).unwrap()
}

#[test]
fn a_rewrite_keeps_the_keys_of_a_newer_version() {
    let held =
        json!({"port": 1, "theme": "new", "entries": [{"id": "a", "level": "high", "x": 1}]});
    let mut now = read(&held);
    now.port = 2;
    assert_eq!(
        written(held, &now, &[]),
        json!({"port": 2, "theme": "new", "entries": [{"id": "a", "level": "high", "x": 1}]})
    );
}

#[test]
fn an_unknown_value_stays_until_the_user_changes_it_here() {
    let held = json!({"entries": [{"id": "a", "level": "top"}, {"id": "b", "level": "top"}]});
    let mut now = read(&held);
    assert_eq!(now.entries[0].level, Level::Low);
    now.entries[1].level = Level::High;
    assert_eq!(
        written(held, &now, &["id"]),
        json!({"entries": [{"id": "a", "level": "top"}, {"id": "b", "level": "high", "seen": 0}], "port": 0})
    );
}

#[test]
fn a_changed_entry_keeps_its_unknown_values_only_through_its_ids() {
    let held = json!({"entries": [{"id": "a", "level": "top", "x": 1}]});
    let mut now = read(&held);
    now.entries[0].seen = 5;
    assert_eq!(
        written(held.clone(), &now, &["id"]),
        json!({"entries": [{"id": "a", "level": "top", "x": 1, "seen": 5}], "port": 0})
    );
    // Without ids, a changed entry is a new entry.
    assert_eq!(
        written(held, &now, &[]),
        json!({"entries": [{"id": "a", "level": "low", "seen": 5}], "port": 0})
    );
}

#[test]
fn a_new_entry_and_a_removed_entry_take_no_keys_of_another_entry() {
    let held = json!({"entries": [{"id": "a", "level": "top", "x": 1}]});
    let mut now = read(&held);
    now.entries = vec![Entry {
        id: "b".into(),
        level: Level::Low,
        seen: 0,
    }];
    assert_eq!(
        written(held, &now, &["id"]),
        json!({"entries": [{"id": "b", "level": "low", "seen": 0}], "port": 0})
    );
}

#[test]
fn a_file_that_is_not_json_or_not_there_gives_the_value_alone() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("file.json");
    let now = File::default();
    let alone = serde_json::to_vec_pretty(&now).unwrap();
    assert_eq!(
        bytes_over(&path, &now, Lists::default(), &[]).unwrap(),
        alone
    );
    std::fs::write(&path, b"{ not json").unwrap();
    assert_eq!(
        bytes_over(&path, &now, Lists::default(), &[]).unwrap(),
        alone
    );
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case", tag = "kind")]
enum Place {
    Here,
    There { address: String },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct Chosen {
    place: Place,
}

#[test]
fn another_variant_of_an_enum_takes_no_key_of_the_variant_of_the_file() {
    let held = json!({"place": {"kind": "there", "address": "a", "x": 1}});
    let read: Chosen = serde_json::from_value(held.clone()).unwrap();
    let now = Chosen { place: Place::Here };
    assert_eq!(
        kept::<Chosen>(
            &held,
            &serde_json::to_value(&read).unwrap(),
            &serde_json::to_value(&now).unwrap(),
            Lists::default(),
            &[]
        ),
        json!({"place": {"kind": "here"}})
    );
}

/// A value that the user set goes into the file, also when it is the value that this
/// version read in place of a value of a newer version. The other values stay.
#[test]
fn a_value_that_the_user_set_goes_into_the_file_also_as_the_value_that_was_read() {
    let held = json!({
        "entries": [{"id": "a", "level": "top", "x": 1}, {"id": "b", "level": "top"}],
        "port": 1,
        "future": 2,
    });
    let now = read(&held);
    assert_eq!(now.entries[0].level, Level::Low);
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("file.json");
    std::fs::write(&path, serde_json::to_vec(&held).unwrap()).unwrap();
    let set = ["/entries/0/level".to_owned()];
    let bytes = bytes_over(&path, &now, Lists { ids: &["id"] }, &set).unwrap();
    let out: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(
        out,
        json!({
            "entries": [{"id": "a", "level": "low", "seen": 0, "x": 1}, {"id": "b", "level": "top"}],
            "port": 1,
            "future": 2,
        })
    );
}
