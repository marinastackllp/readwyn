use std::fs;

use super::{KindleDevice, sidecar};

const BOOKS: [&str; 11] = [
    "mobi", "azw", "azw3", "kfx", "azw8", "yj", "prc", "azw1", "tpz", "pdf", "txt",
];

const OWNERS: [(&str, Option<&[&str]>); 10] = [
    ("mbp", Some(&["mobi", "azw", "prc", "txt"])),
    ("mbs", Some(&["mobi", "azw", "prc"])),
    ("mbp1", Some(&["mobi", "azw", "prc"])),
    ("han", Some(&["azw3", "mobi", "azw", "prc"])),
    ("pdr", Some(&["pdf"])),
    ("tan", Some(&["azw1", "tpz"])),
    ("sdr", None),
    ("ea", None),
    ("apnx", None),
    ("phl", None),
];

fn of_the_kind(book: &str, kinds: Option<&[&str]>) -> bool {
    kinds.is_none_or(|kinds| kinds.contains(&book))
}

struct Kindle {
    _root: tempfile::TempDir,
    device: KindleDevice,
}

impl Kindle {
    fn new() -> Kindle {
        let root = tempfile::tempdir().unwrap();
        fs::create_dir_all(root.path().join("documents")).unwrap();
        fs::create_dir_all(root.path().join("system")).unwrap();
        fs::write(root.path().join("system/version.txt"), b"Kindle 4.1.0\n").unwrap();
        let device = KindleDevice::at(root.path()).expect("a Kindle");
        Kindle {
            _root: root,
            device,
        }
    }

    fn check(&self, books: &[&str], extension: &str, name: &str, reads: bool, removes: bool) {
        let case = format!("the book Dune.{} of {books:?}, {name}", books[0]);
        let documents = self.device.mount.join("documents");
        for book in books {
            fs::write(documents.join(format!("Dune.{book}")), b"a book").unwrap();
        }
        let side = documents.join(name);
        if name.ends_with(".sdr") {
            fs::create_dir(&side).unwrap();
        } else {
            fs::write(&side, b"the reading state").unwrap();
        }
        let file = documents.join(format!("Dune.{}", books[0]));
        assert_eq!(
            sidecar(&file, extension),
            reads.then(|| side.clone()),
            "{case}: the read"
        );
        self.device
            .remove_book(&format!("documents/Dune.{}", books[0]))
            .unwrap();
        assert_eq!(!side.exists(), removes, "{case}: the removal");
        fs::remove_dir_all(&documents).unwrap();
        fs::create_dir(&documents).unwrap();
    }
}

#[test]
fn each_kind_of_book_reads_and_removes_only_the_files_beside_a_book_of_its_kind() {
    let kindle = Kindle::new();
    for (extension, kinds) in OWNERS {
        let name = format!("Dune.{extension}");
        for book in BOOKS {
            let owns = of_the_kind(book, kinds);
            let long = format!("Dune.{book}.{extension}");
            kindle.check(&[book], extension, &name, owns, owns);
            kindle.check(&[book], extension, &long, owns, owns);
        }
        for other in BOOKS {
            for owns in [true, false] {
                let mut books = BOOKS.into_iter().filter(|book| *book != other);
                let Some(book) = books.find(|book| of_the_kind(book, kinds) == owns) else {
                    continue;
                };
                let alone = owns && !of_the_kind(other, kinds);
                kindle.check(&[book, other], extension, &name, owns, alone);
            }
        }
    }
}
