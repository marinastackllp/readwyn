use std::fs;

use ryn_api::Timestamp;
use ryn_device::backups::KEEP_BACKUPS;
use ryn_fixtures::kobo::{KoboBook, write_device};
use ryn_kobo::detect;
use ryn_kobo::write::DeviceWrite;

#[test]
fn sec_old_device_backups_are_pruned() {
    let root = tempfile::tempdir().unwrap();
    write_device(
        &root.path().join("KOBOeReader"),
        &[KoboBook::new("Books/A - B.kepub.epub", "B", "A")],
    );
    let device = detect(root.path()).remove(0);
    let backups = root.path().join("backups");
    let old: Vec<String> = (1..=KEEP_BACKUPS + 3)
        .map(|day| format!("2026-08-{day:02}T00-00-00Z"))
        .collect();
    for name in &old {
        fs::create_dir_all(backups.join(name)).unwrap();
        fs::write(backups.join(name).join("KoboReader.sqlite"), b"db").unwrap();
    }

    let write = DeviceWrite {
        deletes: vec!["not-on-the-device".into()],
        ..DeviceWrite::default()
    };
    let september = Timestamp::parse_rfc3339("2026-09-21T10:00:00Z").unwrap();
    let report = device
        .write_annotations(&write, &backups, september)
        .unwrap();

    assert!(report.backup.is_file(), "{:?}", report.backup);
    let new = report.backup.parent().unwrap().file_name().unwrap();
    let mut names: Vec<String> = fs::read_dir(&backups)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .collect();
    names.sort();
    let mut expected = old[4..].to_vec();
    expected.push(new.to_str().unwrap().to_owned());
    assert_eq!(names, expected);
}
