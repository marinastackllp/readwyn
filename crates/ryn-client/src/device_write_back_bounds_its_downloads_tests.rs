use super::fake::{kobo_copy, wired_naming};
use super::*;

#[test]
fn sec_the_write_back_downloads_each_named_path_once() {
    let base = tempfile::tempdir().unwrap();
    let mut copy = kobo_copy(base.path());
    let (wired, asked) = wired_naming(vec!["Books/New.epub".to_owned(); 50]);
    copy.write_back(&wired).unwrap();
    assert_eq!(asked.try_iter().count(), 1);
    assert_eq!(
        fs::read(copy.mount.join("Books/New.epub")).unwrap(),
        b"a book"
    );
}

#[test]
fn sec_the_downloads_of_a_write_back_stop_at_their_budget() {
    let base = tempfile::tempdir().unwrap();
    let staging = base.path().join("staging");
    let (wired, asked) = wired_naming(vec!["Books/A.epub".to_owned(), "Books/B.epub".to_owned()]);
    let server = PathBuf::from("/server/uploads/KOBOeReader");
    let result = wired.device_changes(&server, &staging, 8, |_| true);
    assert!(result.is_err(), "{result:?}");
    assert!(asked.try_iter().count() <= 2);
    let staging = base.path().join("staging-2");
    let changes = wired
        .device_changes(&server, &staging, 12, |_| true)
        .unwrap();
    assert_eq!(changes.len(), 2);
}

#[test]
fn the_write_back_leaves_no_downloaded_body_behind() {
    let base = tempfile::tempdir().unwrap();
    let mut copy = kobo_copy(base.path());
    let (wired, _asked) = wired_naming(vec!["Books/New.epub".to_owned()]);
    copy.write_back(&wired).unwrap();
    let staged = staging_root(&copy.backups);
    let left = fs::read_dir(&staged).map(|d| d.count()).unwrap_or(0);
    assert_eq!(left, 0, "{}", staged.display());
}
