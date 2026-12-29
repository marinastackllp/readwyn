use std::fs;
use std::path::{Path, PathBuf};

use super::{FatFolders, Owner};

const BOOK: &str = "Caf\u{e9}.mobi";

#[derive(Debug, Clone, Copy, PartialEq)]
enum OtherName {
    SameForm,
    OtherUnicodeForm,
    OtherLetterCase,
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
                let own_mbp = full_mbp(&book);
                fs::write(&own_mbp, b"the state of the book").unwrap();

                let doomed = removal(&book);

                let shares_the_base_name =
                    matches!(name, OtherName::SameForm | OtherName::OtherLetterCase);
                // Not `own_sdr.exists()`: APFS finds this name also at the folder of the other book
                // in another Unicode form.
                let own_sdr_goes = sdr_of != SdrOf::OtherBook && !shares_the_base_name;
                assert_eq!(
                    doomed.contains(&own_sdr),
                    own_sdr_goes,
                    "{case}: the `.sdr` folder of the book"
                );
                if other_sdr != own_sdr {
                    assert!(
                        !doomed.contains(&other_sdr),
                        "{case}: the `.sdr` folder of the other book goes"
                    );
                }
                let shares_the_full_name =
                    shares_the_base_name && extension.eq_ignore_ascii_case("mobi");
                assert_eq!(
                    doomed.contains(&own_mbp),
                    !shares_the_full_name,
                    "{case}: the `.mbp` file of the full form of the book"
                );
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
    if cfg!(target_os = "linux") {
        assert_eq!(checked, 33, "each combination");
    }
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
    let cases: [(&str, &[&str], &str, Option<Owner>); 9] = [
        ("Dune.mobi", &["Dune.pdf"], "Dune.mbp", Some(Owner::Book)),
        ("Dune.pdf", &["Dune.mobi"], "Dune.mbp", Some(Owner::Other)),
        ("Dune.pdf", &[], "Dune.mbp", Some(Owner::Other)),
        ("Dune.PDF", &[], "DUNE.MBP", Some(Owner::Other)),
        ("Dune.pdf", &["Dune.mobi"], "Dune.pdr", Some(Owner::Book)),
        ("Dune.mobi", &["Dune.pdf"], "Dune.pdr", Some(Owner::Other)),
        ("Dune.mobi", &["Dune.azw", "Dune.pdf"], "Dune.mbp", None),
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
        let read =
            FatFolders::default().beside(&book, &of_the_kind_of(extension), &|book: &Path| {
                book.with_extension(extension)
            });
        assert_eq!(read.is_some(), expected != Owner::Other, "{case}: the read");
    }
}
