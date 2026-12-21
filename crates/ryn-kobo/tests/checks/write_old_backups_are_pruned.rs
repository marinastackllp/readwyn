use std::fs;
use std::path::PathBuf;

use ryn_api::Timestamp;
use ryn_fixtures::kobo::{KoboBook, KoboHighlight, write_device};
use ryn_kobo::detect;
use ryn_kobo::write::DeviceWrite;

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "ryn-kobo-hardening-{}-{}",
        std::process::id(),
        name
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn sec_old_device_backups_are_pruned() {
    let root = scratch("sec_old_device_backups_are_pruned");
    let mut book = KoboBook::new("Books/A - B.kepub.epub", "B", "A");
    book.chapters = vec![("OEBPS/ch1.xhtml".into(), Some("One".into()))];
    book.highlights = vec![KoboHighlight::new(
        "kobo-1",
        "OEBPS/ch1.xhtml",
        "Made on the Kobo.",
        None,
    )];
    write_device(&root.join("KOBOeReader"), &[book]);
    let device = detect(&root).remove(0);
    let backups = root.join("backups");

    const SYNCS: i64 = 40;
    const DAY_MS: i64 = 86_400_000;
    let mut last = None;
    for n in 0..SYNCS {
        // Each sync with a device change makes one write. The highlight to delete is not
        // on the device, so the write changes no row and always passes its checks.
        let write = DeviceWrite {
            deletes: vec![format!("not-on-the-device-{n}")],
            ..DeviceWrite::default()
        };
        let report = device
            .write_annotations(&write, &backups, Timestamp(1_790_000_000_000 + n * DAY_MS))
            .expect("the write succeeds");
        last = Some(report.backup);
    }

    let last = last.unwrap();
    assert!(
        last.is_file(),
        "the backup of the last write is kept: {last:?}"
    );
    let folders = fs::read_dir(&backups)
        .unwrap()
        .filter_map(Result::ok)
        .filter(|e| e.path().is_dir())
        .count();
    assert!(
        folders < SYNCS as usize,
        "{folders} backup folders after {SYNCS} writes: old backups of the device database \
         are never removed, so each sync takes the size of the database (and its WAL) on the \
         Mac for good"
    );
}
