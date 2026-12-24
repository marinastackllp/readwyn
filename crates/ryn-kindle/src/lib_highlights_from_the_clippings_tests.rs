use super::*;
use ryn_fixtures::books::BookSpec;
use ryn_fixtures::kindle::{
    KindleBook, KrdsHighlight, MbpEntry, kindle_mbp, krds_annotations, write_kindle,
};

const DUNE: &str = "documents/Dune.azw3";
const TEXT: &str = "Fear is the mind-killer.";

struct Files {
    protected: bool,
    clippings: bool,
}

fn kindle(book: &str, files: Files) -> (tempfile::TempDir, PathBuf) {
    let root = tempfile::tempdir().unwrap();
    let mount = root.path().join("Kindle");
    let mut spec = BookSpec::new("Dune", "Frank Herbert");
    spec.chapters = vec![vec![TEXT.into()]];
    write_kindle(&mount, &[KindleBook::new(book, spec, 0xABCD)]);
    if files.protected {
        let file = mount.join(book);
        let bytes = fs::read(&file).unwrap();
        fs::write(file, ryn_fixtures::protection::mobi(bytes)).unwrap();
    }
    if files.clippings {
        let clippings = format!(
            "\u{feff}Dune (Frank Herbert)\r\n- Your Highlight on Location 1-2 | Added on Monday, September 28, 2026 1:03:31 AM\r\n\r\n{TEXT}\r\n==========\r\n"
        );
        fs::write(mount.join(clippings::CLIPPINGS), clippings).unwrap();
    }
    (root, mount)
}

fn position() -> (u32, u32) {
    let mut spec = BookSpec::new("Dune", "Frank Herbert");
    spec.chapters = vec![vec![TEXT.into()]];
    let start = KindleBook::new(DUNE, spec, 0xABCD).position_of(TEXT, 0);
    (start, start + TEXT.len() as u32)
}

fn write_krds(mount: &Path, file: &str) {
    let (start, end) = position();
    let highlight = KrdsHighlight {
        start,
        end,
        time: 1_791_201_600_000,
        color: None,
    };
    let file = mount.join("documents/Dune.sdr").join(file);
    fs::create_dir_all(file.parent().unwrap()).unwrap();
    fs::write(file, krds_annotations(&[highlight])).unwrap();
}

fn read(mount: &Path) -> (Vec<(String, bool)>, bool) {
    let read = KindleDevice::at(mount)
        .unwrap()
        .read_annotations_checked()
        .unwrap();
    let found = read
        .found
        .into_iter()
        .map(|a| {
            let of_clippings = a.position.starts_with(clippings::LOCATION_PREFIX);
            (a.text, of_clippings)
        })
        .collect();
    (found, !read.unread.is_empty())
}

#[test]
fn the_highlights_of_a_protected_book_of_a_modern_kindle_come_from_my_clippings() {
    for (book, state) in [
        (DUNE, "Dune.azw3r"),
        ("documents/Dune.azw", "Dune.mbp1"),
        ("documents/Dune.mobi", "Dune.mbp1"),
    ] {
        for (protected, of_clippings) in [(true, true), (false, false)] {
            let files = Files {
                protected,
                clippings: true,
            };
            let (_root, mount) = kindle(book, files);
            write_krds(&mount, state);
            assert_eq!(
                read(&mount),
                (vec![(TEXT.to_owned(), of_clippings)], false),
                "{book}, protected: {protected}"
            );
        }
    }
}

#[test]
fn the_highlights_of_a_protected_book_without_clippings_are_unread() {
    let files = Files {
        protected: true,
        clippings: false,
    };
    let (_root, mount) = kindle(DUNE, files);
    fs::create_dir_all(mount.join("documents/Dune.sdr")).unwrap();
    assert_eq!(read(&mount), (vec![], false), "no highlight");
    write_krds(&mount, "Dune.azw3r");
    assert_eq!(read(&mount), (vec![], true));
    for (kind, text) in [
        ("Bookmark", ""),
        (
            "Highlight",
            "<You have reached the clipping limit for this item>",
        ),
    ] {
        let clipping = format!(
            "Dune (Frank Herbert)\r\n- Your {kind} on Location 1 | Added on Monday, September 28, 2026 1:03:31 AM\r\n\r\n{text}\r\n==========\r\n"
        );
        fs::write(mount.join(clippings::CLIPPINGS), clipping).unwrap();
        assert_eq!(read(&mount), (vec![], true), "{kind}");
    }
}

#[test]
fn the_highlights_of_a_protected_book_of_a_classic_kindle_come_once_from_its_mbp_file() {
    let files = Files {
        protected: true,
        clippings: true,
    };
    let (_root, mount) = kindle("documents/Dune.mobi", files);
    let (start, end) = position();
    let highlight = MbpEntry::Highlight {
        start,
        end,
        text: TEXT.to_owned(),
    };
    let mbp = |entries: &[MbpEntry]| kindle_mbp("Dune", 0xABCD, 0, 1_790_000_000, entries);
    fs::write(mount.join("documents/Dune.mbp"), mbp(&[highlight])).unwrap();
    assert_eq!(read(&mount), (vec![(TEXT.to_owned(), false)], false));
    fs::write(mount.join("documents/Dune.mbp"), mbp(&[])).unwrap();
    assert_eq!(read(&mount), (vec![], false), "removed on the Kindle");
}

#[test]
fn the_highlights_of_a_kf8_book_of_a_classic_kindle_come_from_my_clippings() {
    let files = Files {
        protected: false,
        clippings: true,
    };
    let (_root, mount) = kindle(DUNE, files);
    assert_eq!(read(&mount), (vec![], false), "not opened on this Kindle");
    fs::write(mount.join("documents/Dune.han"), b"state").unwrap();
    assert_eq!(
        KindleDevice::at(&mount).unwrap().generation,
        Generation::Classic
    );
    assert_eq!(read(&mount), (vec![(TEXT.to_owned(), true)], false));
}
