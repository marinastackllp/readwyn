use ryn_device::Membership;
use ryn_kindle::KindleDevice;
use ryn_kindle::collections::path_item;

/// A classic Kindle with two books that Readwyn cannot read (no MOBI header, so no
/// ASIN), and the collections file `json` if there is one.
fn kindle(json: Option<&str>) -> (tempfile::TempDir, KindleDevice) {
    let root = tempfile::tempdir().unwrap();
    let mount = root.path().join("Kindle");
    std::fs::create_dir_all(mount.join("documents")).unwrap();
    std::fs::create_dir_all(mount.join("system")).unwrap();
    std::fs::write(mount.join("documents/Dune.mobi"), b"not a mobi book").unwrap();
    std::fs::write(mount.join("documents/Emma.azw"), b"not a mobi book").unwrap();
    if let Some(json) = json {
        std::fs::write(mount.join("system/collections.json"), json).unwrap();
    }
    let device = KindleDevice::at(&mount).unwrap();
    (root, device)
}

#[test]
fn mut_the_device_gives_the_collections_of_its_books() {
    let json = format!(
        r#"{{"Science fiction@en-US":{{"items":["{}","*0000"],"lastAccess":1}},
            "Classics@en-US":{{"items":["{}"],"lastAccess":0}}}}"#,
        path_item("documents/Dune.mobi"),
        path_item("documents/Emma.azw"),
    );
    let (_root, device) = kindle(Some(&json));
    assert_eq!(
        device.read_collections(),
        Some(vec![
            Membership {
                collection: "Classics".into(),
                content_id: "documents/Emma.azw".into(),
            },
            Membership {
                collection: "Science fiction".into(),
                content_id: "documents/Dune.mobi".into(),
            },
        ])
    );
}

#[test]
fn mut_a_device_without_a_collections_file_gives_none() {
    let (_root, device) = kindle(None);
    assert_eq!(device.read_collections(), None);
}
