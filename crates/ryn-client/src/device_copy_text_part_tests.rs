//! The copy of a Kindle book with highlights holds the parts of the book that its text
//! needs, not the whole file (`docs/security.md`, "A connected Kobo or Kindle"). A sparse
//! MOBI book of 1 GiB with a highlight took 1 GiB of memory and of disk in the copy for the
//! server of another Mac.

use super::*;

use ryn_fixtures::books::BookSpec;
use ryn_fixtures::kindle::kindle_mobi;

/// A Kindle copy with the mount and the copy folder under `base`.
fn kindle_copy(base: &Path) -> DeviceCopy {
    let mount = base.join("mount").join("Kindle");
    let root = base.join("copies").join("x").join("Kindle");
    fs::create_dir_all(mount.join("documents")).unwrap();
    fs::create_dir_all(&root).unwrap();
    DeviceCopy {
        mount,
        root,
        card: None,
        on_card: false,
        hashes: BTreeMap::new(),
        server: None,
        backups: base.join("backups"),
        backup: None,
        kindle: true,
        empty: Default::default(),
        name_limit: ryn_device::files::MAX_NAME_BYTES,
        left: LeftOut::default(),
        listing: false,
    }
}

fn spec() -> BookSpec {
    let mut spec = BookSpec::new("Hollow", "Zoo Author");
    spec.chapters = vec![vec!["The harbor lights came on one by one.".into()]];
    spec
}

#[test]
fn sec_the_copy_of_a_sparse_book_with_highlights_holds_only_its_text() {
    let base = tempfile::tempdir().unwrap();
    let mut copy = kindle_copy(base.path());
    let relative = "documents/Hollow.mobi";
    let path = copy.mount.join(relative);
    fs::write(&path, kindle_mobi(&spec(), 7)).unwrap();
    let whole = ryn_kindle::capture::KindleText::open(&path).unwrap();
    // The same book, with a hole of a gigabyte after its last record.
    let file = fs::OpenOptions::new().write(true).open(&path).unwrap();
    file.set_len(1 << 30).unwrap();
    drop(file);

    copy.copy_text(relative).unwrap();

    let copied = copy.root.join(relative);
    let length = fs::metadata(&copied).unwrap().len();
    assert!(length <= 2 << 20, "the copy holds {length} bytes");
    let text = ryn_kindle::capture::KindleText::open(&copied).unwrap();
    assert_eq!(text.length(), whole.length());
    let end = whole.length().saturating_sub(1);
    assert!(whole.text_at(0, Some(end)).is_some());
    assert_eq!(text.text_at(0, Some(end)), whole.text_at(0, Some(end)));
    assert!(copy.hashes.contains_key(relative));
}

#[test]
fn sec_a_book_without_a_text_part_is_an_empty_file_in_the_copy() {
    let base = tempfile::tempdir().unwrap();
    let mut copy = kindle_copy(base.path());
    let relative = "documents/Notes.pdf";
    fs::write(copy.mount.join(relative), b"%PDF-1.7 not a Palm database").unwrap();

    copy.copy_text(relative).unwrap();

    assert_eq!(fs::read(copy.root.join(relative)).unwrap(), b"");
}

/// The book of a format that is no Palm database has no file in the copy on this Mac: the
/// copy names it as an empty file of the upload. A Kindle of 100,000 text books made
/// 100,000 files on this Mac, and their inodes took hundreds of MiB of the memory of the
/// step.
#[test]
fn sec_a_book_that_is_no_palm_database_is_an_empty_file_of_the_upload_only() {
    let base = tempfile::tempdir().unwrap();
    let mut copy = kindle_copy(base.path());
    let relative = "documents/Books/Notes.txt";
    fs::create_dir_all(copy.mount.join("documents/Books")).unwrap();
    fs::write(copy.mount.join(relative), b"A short text book.\n").unwrap();

    copy.copy_head(relative).unwrap();

    assert!(!copy.root.join(relative).exists());
    assert_eq!(copy.empty_files(), [relative.to_owned()]);
    assert_eq!(copy.hashes.get(relative), Some(&sha256_hex(b"")));
    // A removal of the book is a removal of a file that the copy holds.
    assert!(copy.accepts(relative, false));
}

/// The copy holds the `.sdr` folder of each book of the device, and no `.sdr` folder of a
/// book that is not there: the sync reads a `.sdr` folder only through its book
/// (`ryn_kindle::krds::sdr_folder`). A Kindle of 199,990 empty `.sdr` folders took more
/// than 10 s to copy.
#[test]
fn sec_the_copy_holds_only_the_sdr_folders_of_the_books() {
    let base = tempfile::tempdir().unwrap();
    let mut copy = kindle_copy(base.path());
    let documents = copy.mount.join("documents");
    fs::write(documents.join("Hollow.mobi"), kindle_mobi(&spec(), 7)).unwrap();
    fs::create_dir_all(documents.join("Hollow.sdr")).unwrap();
    fs::write(documents.join("Hollow.sdr/Hollow.mbs"), b"state").unwrap();
    fs::create_dir_all(documents.join("Gone.sdr")).unwrap();
    fs::write(documents.join("Gone.sdr/Gone.mbs"), b"state").unwrap();

    copy.copy_kindle().unwrap();

    assert_eq!(
        fs::read(copy.root.join("documents/Hollow.sdr/Hollow.mbs")).unwrap(),
        b"state"
    );
    assert!(!copy.root.join("documents/Gone.sdr").exists());
}
