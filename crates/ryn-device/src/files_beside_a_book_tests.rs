//! The owner of each file beside a book file (`docs/devices/kindle.md`, "The files beside a
//! book"), for every combination of a second book file of the folder: its name in the same
//! form, in another Unicode form, in another letter case, or both; its extension the same,
//! another, or the same in another letter case; and the `.sdr` folder of this book only, of
//! the other book only, or of both. A removal of the book deletes the files that the book
//! owns alone and keeps the others.

use std::fs;
use std::path::{Path, PathBuf};

use super::{FatFolders, Owner};

/// The book that a removal takes: its name in NFC.
const BOOK: &str = "Caf\u{e9}.mobi";

/// The base name of the other book file.
#[derive(Debug, Clone, Copy, PartialEq)]
enum OtherName {
    /// `Café` in NFC, as the book.
    SameForm,
    /// `Café` in NFD.
    OtherUnicodeForm,
    /// `CAFÉ` in NFC.
    OtherLetterCase,
    /// `CAFÉ` in NFD.
    Both,
}

impl OtherName {
    fn base(self) -> &'static str {
        match self {
            OtherName::SameForm => "Caf\u{e9}",
            OtherName::OtherUnicodeForm => "Cafe\u{301}",
            OtherName::OtherLetterCase => "CAF\u{c9}",
            OtherName::Both => "CAFE\u{301}",
        }
    }
}

/// Which `.sdr` folders are in the folder.
#[derive(Debug, Clone, Copy, PartialEq)]
enum SdrOf {
    ThisBook,
    OtherBook,
    BothBooks,
}

fn is_book(name: &str) -> bool {
    Path::new(name)
        .extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| ["mobi", "azw", "pdf"].contains(&e.to_ascii_lowercase().as_str()))
}

fn short_sdr(book: &Path) -> PathBuf {
    book.with_extension("sdr")
}

fn full_mbp(book: &Path) -> PathBuf {
    let mut full = book.as_os_str().to_owned();
    full.push(".mbp");
    PathBuf::from(full)
}

/// What a removal of `book` deletes: each entry of each form that the book owns alone.
fn removal(book: &Path) -> Vec<PathBuf> {
    let folders = FatFolders::default();
    let mut doomed = Vec::new();
    for name_of in [&short_sdr as &dyn Fn(&Path) -> PathBuf, &full_mbp] {
        for side in folders.all_beside(book, &is_book, name_of) {
            if side.owner == Owner::Book {
                doomed.push(side.path);
            }
        }
    }
    doomed
}

#[test]
fn a_removal_deletes_only_the_files_beside_the_book_that_it_owns_alone() {
    let mut checked = 0;
    for name in [
        OtherName::SameForm,
        OtherName::OtherUnicodeForm,
        OtherName::OtherLetterCase,
        OtherName::Both,
    ] {
        for extension in ["mobi", "azw", "MOBI"] {
            if name == OtherName::SameForm && extension == "mobi" {
                // The other book file would be the book itself.
                continue;
            }
            for sdr_of in [SdrOf::ThisBook, SdrOf::OtherBook, SdrOf::BothBooks] {
                let case = format!("{name:?}, .{extension}, {sdr_of:?}");
                let dir = tempfile::tempdir().unwrap();
                let book = dir.path().join(BOOK);
                let other = dir.path().join(format!("{}.{extension}", name.base()));
                fs::write(&book, b"the book").unwrap();
                fs::write(&other, b"the other book").unwrap();
                if fs::read_dir(dir.path()).unwrap().count() != 2 {
                    // APFS on a Mac finds a name in any Unicode form and letter case: the
                    // two names are one file there.
                    continue;
                }
                let own_sdr = short_sdr(&book);
                let other_sdr = short_sdr(&other);
                if sdr_of != SdrOf::OtherBook {
                    fs::create_dir_all(&own_sdr).unwrap();
                }
                if sdr_of != SdrOf::ThisBook {
                    fs::create_dir_all(&other_sdr).unwrap();
                }
                // The full form: a file of this book's full name only.
                let own_mbp = full_mbp(&book);
                fs::write(&own_mbp, b"the state of the book").unwrap();

                let doomed = removal(&book);

                // The `.sdr` folder in the name of this book: this book owns it alone
                // unless the other book gives the same name in the same Unicode form, in
                // any letter case (the Kindle keeps one folder for both). The extension
                // of the other book does not count: the folder has the base name.
                let shares_the_base_name =
                    matches!(name, OtherName::SameForm | OtherName::OtherLetterCase);
                // The folder of this book is there only if the case makes it. Not
                // `own_sdr.exists()`: APFS on a Mac finds the name of this book also at
                // the folder of the other book in another Unicode form, and that folder
                // belongs to the other book alone.
                let own_sdr_goes = sdr_of != SdrOf::OtherBook && !shares_the_base_name;
                assert_eq!(
                    doomed.contains(&own_sdr),
                    own_sdr_goes,
                    "{case}: the `.sdr` folder of the book"
                );
                // The `.sdr` folder in the name of the other book is never taken, unless
                // it is the same folder as the one of this book.
                if other_sdr != own_sdr {
                    assert!(
                        !doomed.contains(&other_sdr),
                        "{case}: the `.sdr` folder of the other book goes"
                    );
                }
                // The full form: the other book shares it only if its full name is the
                // name of the book in the same Unicode form, in any letter case.
                let shares_the_full_name =
                    shares_the_base_name && extension.eq_ignore_ascii_case("mobi");
                assert_eq!(
                    doomed.contains(&own_mbp),
                    !shares_the_full_name,
                    "{case}: the `.mbp` file of the full form of the book"
                );
                // Nothing else goes.
                assert!(
                    doomed
                        .iter()
                        .all(|path| *path == own_sdr || *path == own_mbp),
                    "{case}: {doomed:?}"
                );
                checked += 1;
            }
        }
    }
    eprintln!("{checked} combinations checked");
}

#[test]
fn a_file_beside_a_book_in_a_form_of_no_book_file_is_shared_by_every_book_that_gives_it() {
    let dir = tempfile::tempdir().unwrap();
    let book = dir.path().join(BOOK);
    let other = dir.path().join("CAF\u{c9}.azw");
    fs::write(&book, b"the book").unwrap();
    fs::write(&other, b"the other book").unwrap();
    let sdr = dir.path().join("Cafe\u{301}.sdr");
    fs::create_dir(&sdr).unwrap();
    if fs::read_dir(dir.path()).unwrap().count() != 3 {
        ryn_test_rules::skip("the file system of the test does not keep the three names apart");
        return;
    }
    let found = FatFolders::default().all_beside(&book, &is_book, &short_sdr);
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].path, sdr);
    assert_eq!(found[0].owner, Owner::Shared(vec![other]));
}

/// The kinds of book of the tests below: the extensions of the book files that own a file
/// beside a book of each extension. `sdr` has no kind: every book file owns it.
fn of_the_kind_of(extension: &'static str) -> impl Fn(&str) -> bool {
    move |name: &str| {
        let kinds: &[&str] = match extension {
            "mbp" => &["mobi", "azw"],
            "pdr" => &["pdf"],
            _ => &["mobi", "azw", "pdf"],
        };
        Path::new(name)
            .extension()
            .and_then(|e| e.to_str())
            .is_some_and(|e| kinds.contains(&e.to_ascii_lowercase().as_str()))
    }
}

#[test]
fn a_book_file_of_another_kind_owns_no_file_beside_a_book_of_its_name() {
    // (the book, the other book files, the entry, the owner for the book). `None` for the
    // other book files: the shared entry names them all.
    let cases: [(&str, &[&str], &str, Option<Owner>); 9] = [
        // The `.mbp` file is of the MOBI book alone, also beside a PDF of its base name.
        ("Dune.mobi", &["Dune.pdf"], "Dune.mbp", Some(Owner::Book)),
        ("Dune.pdf", &["Dune.mobi"], "Dune.mbp", Some(Owner::Other)),
        // A lone book of another kind owns no `.mbp` file of its base name.
        ("Dune.pdf", &[], "Dune.mbp", Some(Owner::Other)),
        ("Dune.PDF", &[], "DUNE.MBP", Some(Owner::Other)),
        // The `.pdr` file is of the PDF alone.
        ("Dune.pdf", &["Dune.mobi"], "Dune.pdr", Some(Owner::Book)),
        ("Dune.mobi", &["Dune.pdf"], "Dune.pdr", Some(Owner::Other)),
        // Two books of the kind share the file; a book of another kind does not count.
        ("Dune.mobi", &["Dune.azw", "Dune.pdf"], "Dune.mbp", None),
        // A file of no kind of book is shared by every book file of its name.
        ("Dune.pdf", &["Dune.mobi"], "Dune.sdr", None),
        ("Dune.mobi", &["DUNE.pdf"], "Dune.sdr", None),
    ];
    for (book, others, entry, owner) in cases {
        let case = format!("{book} beside {others:?}: {entry}");
        let dir = tempfile::tempdir().unwrap();
        let book = dir.path().join(book);
        fs::write(&book, b"the book").unwrap();
        for other in others {
            fs::write(dir.path().join(other), b"another book").unwrap();
        }
        let entry_path = dir.path().join(entry);
        fs::write(&entry_path, b"the state").unwrap();
        if fs::read_dir(dir.path()).unwrap().count() != others.len() + 2 {
            continue;
        }
        let extension = Path::new(entry)
            .extension()
            .and_then(|e| e.to_str())
            .map(str::to_ascii_lowercase)
            .unwrap();
        let extension: &'static str = match extension.as_str() {
            "mbp" => "mbp",
            "pdr" => "pdr",
            _ => "sdr",
        };
        let found =
            FatFolders::default().all_beside(&book, &of_the_kind_of(extension), &|book: &Path| {
                book.with_extension(extension)
            });
        assert_eq!(found.len(), 1, "{case}: {found:?}");
        assert_eq!(found[0].path, entry_path, "{case}");
        let expected = owner.unwrap_or_else(|| {
            let mut shared: Vec<PathBuf> = others
                .iter()
                .map(|other| dir.path().join(other))
                .filter(|other| of_the_kind_of(extension)(&other.to_string_lossy()))
                .collect();
            shared.sort();
            Owner::Shared(shared)
        });
        assert_eq!(found[0].owner, expected, "{case}");
        // A read or a write of the book takes the entry only if the book owns it.
        let read =
            FatFolders::default().beside(&book, &of_the_kind_of(extension), &|book: &Path| {
                book.with_extension(extension)
            });
        assert_eq!(read.is_some(), expected != Owner::Other, "{case}: the read");
    }
}
