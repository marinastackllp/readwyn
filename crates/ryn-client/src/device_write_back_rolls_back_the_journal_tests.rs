use super::device_write_back_bounds_its_downloads_tests::{kobo_copy, wired_naming};
use super::*;
use ryn_fixtures::kobo::{KoboBook, KoboHighlight, write_device};

const JOURNAL: &str = ".kobo/KoboReader.sqlite-journal";

fn kobo_with_a_stopped_write(base: &Path) -> DeviceCopy {
    let mut copy = kobo_copy(base);
    let mut book = KoboBook::new("Books/A - B.kepub.epub", "B", "A");
    book.highlights = vec![KoboHighlight::new("kobo-1", "ch1.xhtml", "Text.", None)];
    write_device(&copy.mount, &[book]);
    let database = copy.mount.join(DATABASE);
    ryn_fixtures::sqlite::write_hot_journal(&database, "DELETE FROM Bookmark;");
    copy.hashes.insert(
        DATABASE.to_owned(),
        sha256_hex(&fs::read(&database).unwrap()),
    );
    copy
}

#[test]
fn no_old_journal_stays_beside_the_new_database() {
    let base = tempfile::tempdir().unwrap();
    let mut copy = kobo_with_a_stopped_write(base.path());
    let (wired, _asked) = wired_naming(vec![DATABASE.to_owned()]);
    copy.write_back(&wired).unwrap();
    assert_eq!(fs::read(copy.mount.join(DATABASE)).unwrap(), b"a book");
    assert!(!copy.mount.join(JOURNAL).exists());
}

#[test]
fn a_restore_of_the_backup_gives_the_committed_state() {
    let base = tempfile::tempdir().unwrap();
    let mut copy = kobo_with_a_stopped_write(base.path());
    let (wired, _asked) = wired_naming(vec![DATABASE.to_owned()]);
    copy.write_back(&wired).unwrap();
    let backup = copy.backup().unwrap();
    let device = ryn_kobo::KoboDevice {
        mount: copy.mount.clone(),
        name: String::new(),
        card: None,
    };
    device
        .restore_backup(
            backup.parent().unwrap(),
            &copy.backups,
            ryn_api::Timestamp::now(),
        )
        .unwrap();
    assert_eq!(device.read_annotations().unwrap().len(), 1);
}
