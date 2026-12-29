use super::*;
#[cfg(unix)]
use ryn_fixtures::books::BookSpec;
#[cfg(unix)]
use ryn_fixtures::kindle::{KindleBook, kindle_mbp, write_kindle};

#[cfg(unix)]
fn classic() -> (tempfile::TempDir, KindleDevice, String) {
    let root = tempfile::tempdir().unwrap();
    let mut book = KindleBook::new(
        "documents/Dune - Frank Herbert.mobi",
        BookSpec::new("Dune", "Frank Herbert"),
        0x0000_ABCD,
    );
    book.mbp = Some(kindle_mbp("Dune", book.uid, 10, 1_790_000_000, &[]));
    let mount = root.path().join("Kindle");
    write_kindle(&mount, std::slice::from_ref(&book));
    let device = KindleDevice::at(&mount).unwrap();
    assert_eq!(device.generation, Generation::Classic);
    (root, device, book.path)
}

#[test]
fn a_collection_of_another_form_is_fixed_and_the_others_are_not() {
    let json = br#"{"Strings@en-US":{"items":"*a","lastAccess":0},
        "Zoo Shelf@en-US":["*a"],
        "Mixed@en-US":{"items":[1,{"a":"b"},null,"*a"],"lastAccess":"never"},
        "Plain@en-US":{"items":[],"lastAccess":0},
        "No items@en-US":{"lastAccess":0}}"#;
    let mut found: Vec<String> = fixed(json).into_iter().collect();
    found.sort();
    assert_eq!(found, ["Strings", "Zoo Shelf"]);
    assert!(fixed(b"[1, 2]").is_empty());
    assert!(fixed(b"not json").is_empty());
}

#[test]
fn many_languages_and_collections_cost_a_map_not_a_walk_for_each() {
    const COUNT: usize = 10_000;
    let mut collections = Map::new();
    for i in 0..COUNT {
        collections.insert(format!("c{i}@l{i}"), serde_json::json!({"items": []}));
    }
    collections.insert("A@fr-FR".into(), serde_json::json!({"items": []}));
    collections.insert("B@fr-FR".into(), serde_json::json!({"items": []}));
    assert_eq!(language(&collections), "fr-FR");
    let old = serde_json::to_vec(&Value::Object(collections)).unwrap();
    let edits = CollectionEdits {
        adds: (0..COUNT)
            .map(|i| (format!("c{i}"), "*book".to_owned()))
            .collect(),
        removes: vec![("c5".into(), vec!["*gone".into()])],
    };
    let new = ryn_test_rules::cpu::within(
        std::time::Duration::from_secs(1),
        "an edit of 10,000 collections",
        move || edit(Some(&old), &edits, 1).unwrap(),
    );
    let value: Value = serde_json::from_slice(&new).unwrap();
    assert_eq!(value["c100@l100"]["items"], serde_json::json!(["*book"]));
}

#[cfg(unix)]
#[test]
fn a_link_at_the_temporary_name_does_not_lead_the_first_write_out() {
    let (root, device, book) = classic();
    let outside = root.path().join("outside-collections");
    let system = device.mount.join("system");
    std::os::unix::fs::symlink(&outside, system.join(".collections.json.partial")).unwrap();
    let member = ryn_device::Membership {
        collection: "Zoo Shelf".into(),
        content_id: book,
    };
    device
        .write_collections(
            &[member],
            &[],
            &root.path().join("backups"),
            Timestamp(1_795_000_000_000),
        )
        .unwrap();
    assert!(std::fs::symlink_metadata(&outside).is_err());
    let file = system.join("collections.json");
    assert!(std::fs::symlink_metadata(&file).unwrap().is_file());
    let json = std::fs::read_to_string(&file).unwrap();
    assert!(json.contains("Zoo Shelf"), "{json}");
}

#[cfg(unix)]
#[test]
fn a_system_folder_that_is_a_link_takes_no_collections() {
    let (root, device, book) = classic();
    let elsewhere = root.path().join("elsewhere");
    std::fs::create_dir_all(&elsewhere).unwrap();
    let system = device.mount.join("system");
    std::fs::rename(&system, root.path().join("system-real")).unwrap();
    std::os::unix::fs::symlink(&elsewhere, &system).unwrap();
    let member = ryn_device::Membership {
        collection: "Zoo Shelf".into(),
        content_id: book,
    };
    let result =
        device.write_collections(&[member], &[], &root.path().join("backups"), Timestamp(1));
    assert!(result.is_err());
    assert!(!elsewhere.join("collections.json").exists());
}
