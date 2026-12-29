use super::*;
use ryn_fixtures::kobo::{KoboBook, write_calibre_device_files, write_device};

const BOOK: &str = "Books/Emma.kepub.epub";

#[test]
fn the_card_goes_into_the_copy_if_the_volumes_have_no_name_or_the_same_name() {
    let base = tempfile::tempdir().unwrap();
    // As the root of a drive of Windows, a path that ends in `..` has no file name.
    let nameless = |name: &str| {
        let inner = base.path().join(name).join("inner");
        fs::create_dir_all(&inner).unwrap();
        inner.join("..")
    };
    let no_name = (nameless("e"), nameless("f"));
    assert_eq!((no_name.0.file_name(), no_name.1.file_name()), (None, None));
    let same_name = (
        base.path().join("media/KOBOCard"),
        base.path().join("run/media/KOBOCard"),
    );
    for (case, (mount, card)) in [("no name", no_name), ("the same name", same_name)] {
        let book = KoboBook::new("Books/Dune.kepub.epub", "Dune", "Frank Herbert");
        write_device(&mount, &[book]);
        write_calibre_device_files(&card, "A", &[]);
        fs::create_dir_all(card.join("Books")).unwrap();
        fs::write(card.join(BOOK), b"a book").unwrap();
        let folder = base.path().join("copies").join(case);
        let limit = ryn_device::files::MAX_NAME_BYTES;
        let backups = base.path().join("backups");
        let mut copy = DeviceCopy::empty(&mount, &folder, &backups, false, limit).unwrap();
        copy.copy_file(DATABASE).unwrap();
        copy.copy_card(&card, &[], &BookFiles::Placeholders)
            .unwrap();

        let found = ryn_kobo::detect(copy.folder());
        assert_eq!(found.len(), 1, "{case}: {found:?}");
        assert_eq!(found[0].mount, copy.root(), "{case}");
        let card = found[0].card.as_deref().expect(case);
        assert!(card.join(BOOK).is_file(), "{case}");
    }
}
