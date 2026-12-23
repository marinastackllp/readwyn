use super::*;

/// The device folder of the book and the backup root of a removal of `Book.mobi` that
/// stopped after the book file went: the `.mbp` file and the `.sdr` folder are there.
fn stopped_removal(root: &Path) -> (PathBuf, PathBuf) {
    let mount = root.join("Reader");
    let folder = mount.join("documents/Author");
    fs::create_dir_all(folder.join("Book.sdr")).unwrap();
    fs::write(folder.join("Book.mobi"), b"book").unwrap();
    fs::write(folder.join("Book.mbp"), b"state").unwrap();
    fs::write(folder.join("Book.sdr/old.mbs"), b"old page").unwrap();
    fs::write(folder.join("Book.sdr/shared.phl"), b"old marks").unwrap();
    fs::create_dir_all(root.join("app")).unwrap();
    let backups = root.join("app/backups");
    let removal = Removal {
        book: "documents/Author/Book.mobi".into(),
        beside: vec![
            "documents/Author/Book.mbp".into(),
            "documents/Author/Book.sdr".into(),
        ],
        folders: vec!["documents/Author".into()],
    };
    begin_removal(&mount, &backups, &removal).unwrap();
    fs::remove_file(folder.join("Book.mobi")).unwrap();
    (mount, backups)
}

fn has_a_journal(backups: &Path) -> bool {
    fs::read_dir(backups).is_ok_and(|entries| {
        entries
            .flatten()
            .any(|entry| entry.path().join(JOURNAL).is_file())
    })
}

/// After the stop, `Book.azw3` comes to the e-reader, and the e-reader keeps its highlights
/// in the same `Book.sdr`. The recovery removes the files of the removed book only.
#[test]
fn the_highlights_of_a_later_book_of_the_same_name_stay() {
    let root = tempfile::tempdir().unwrap();
    let (mount, backups) = stopped_removal(root.path());
    let folder = mount.join("documents/Author");
    fs::write(folder.join("Book.azw3"), b"later book").unwrap();
    fs::write(folder.join("Book.sdr/new.azw3r"), b"later highlights").unwrap();
    recover(&backups, &mount).unwrap();
    assert_eq!(
        fs::read(folder.join("Book.sdr/new.azw3r")).ok().as_deref(),
        Some(b"later highlights".as_slice()),
        "the highlights of the later book are gone"
    );
    assert_eq!(fs::read(folder.join("Book.azw3")).unwrap(), b"later book");
    assert!(!folder.join("Book.sdr/old.mbs").exists());
    assert!(!folder.join("Book.sdr/shared.phl").exists());
    assert!(!folder.join("Book.mbp").exists());
    assert!(!has_a_journal(&backups));
}

/// A file of the removed book that the e-reader wrote again after the stop holds the data
/// of a later book: it stays, beside the book and in its folder, also with the same length.
#[test]
fn a_file_that_changed_after_the_stop_stays() {
    let root = tempfile::tempdir().unwrap();
    let (mount, backups) = stopped_removal(root.path());
    let folder = mount.join("documents/Author");
    fs::write(folder.join("Book.prc"), b"later book").unwrap();
    fs::write(folder.join("Book.mbp"), b"STATE").unwrap();
    fs::write(folder.join("Book.sdr/shared.phl"), b"new marks").unwrap();
    recover(&backups, &mount).unwrap();
    assert_eq!(
        fs::read(folder.join("Book.mbp")).ok().as_deref(),
        Some(b"STATE".as_slice()),
        "the state of the later book is gone"
    );
    assert_eq!(
        fs::read(folder.join("Book.sdr/shared.phl")).ok().as_deref(),
        Some(b"new marks".as_slice()),
        "the marks of the later book are gone"
    );
    assert!(!folder.join("Book.sdr/old.mbs").exists());
    assert!(!has_a_journal(&backups));
}
