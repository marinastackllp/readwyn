//! The card of a Kobo is a volume of its own in the copy, also if the two volumes have no
//! name (the drives `E:\` and `F:\` of Windows) or the same name.

use super::*;
use ryn_fixtures::kobo::{KoboBook, write_calibre_device_files, write_device};

const BOOK: &str = "Books/Emma.kepub.epub";

/// Copies the Kobo at `mount` with the card at `card`, and checks that the server finds the
/// Kobo with its card and the book of the card in the copy.
fn assert_the_copy_has_the_card(base: &Path, mount: &Path, card: &Path) {
    write_device(
        mount,
        &[KoboBook::new(
            "Books/Dune.kepub.epub",
            "Dune",
            "Frank Herbert",
        )],
    );
    write_calibre_device_files(card, "A", &[]);
    fs::create_dir_all(card.join("Books")).unwrap();
    fs::write(card.join(BOOK), b"a book").unwrap();
    let folder = base.join("copies").join("one");
    let limit = ryn_device::files::MAX_NAME_BYTES;
    let mut copy = DeviceCopy::empty(mount, &folder, &base.join("backups"), false, limit).unwrap();
    copy.copy_file(DATABASE).unwrap();
    copy.copy_card(card, &[], &BookFiles::Placeholders).unwrap();

    let found = ryn_kobo::detect(copy.folder());
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0].mount, copy.root());
    let card = found[0].card.as_deref().expect("the copy has the card");
    assert!(card.join(BOOK).is_file());
}

#[test]
fn the_card_goes_into_the_copy_if_the_volumes_have_no_name() {
    let base = tempfile::tempdir().unwrap();
    // As the root of a drive of Windows, a path that ends in `..` has no file name.
    let volume = |name: &str| {
        let inner = base.path().join(name).join("inner");
        fs::create_dir_all(&inner).unwrap();
        inner.join("..")
    };
    let (mount, card) = (volume("e"), volume("f"));
    assert_eq!((mount.file_name(), card.file_name()), (None, None));
    assert_the_copy_has_the_card(base.path(), &mount, &card);
}

#[test]
fn the_card_goes_into_the_copy_if_the_volumes_have_the_same_name() {
    let base = tempfile::tempdir().unwrap();
    let mount = base.path().join("media/KOBOCard");
    let card = base.path().join("run/media/KOBOCard");
    assert_the_copy_has_the_card(base.path(), &mount, &card);
}
