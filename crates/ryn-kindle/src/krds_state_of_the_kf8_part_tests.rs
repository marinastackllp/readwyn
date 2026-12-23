use std::fs;

use ryn_fixtures::books::BookSpec;
use ryn_fixtures::kindle::{
    KindleBook, KrdsHighlight, kindle_combo, kindle_mobi, krds_annotations, krds_reading_state,
};

use crate::KindleDevice;

const QUOTE: &str = "Fear is the mind-killer.";
const PATH: &str = "documents/Dune.mobi";
const TIME: i64 = 1_791_201_600_000;

struct Dune {
    root: tempfile::TempDir,
    mobi6: KindleBook,
    kf8: KindleBook,
}

impl Dune {
    fn new() -> Dune {
        let book = |chapters| {
            let mut spec = BookSpec::new("Dune", "Frank Herbert");
            spec.chapters = chapters;
            KindleBook::new(PATH, spec, 0x0000_D00E)
        };
        let spice: Vec<String> = vec!["The spice must flow.".into(); 4];
        let root = tempfile::tempdir().unwrap();
        fs::create_dir_all(root.path().join("system")).unwrap();
        fs::write(root.path().join("system/version.txt"), b"Kindle 5.16.2").unwrap();
        fs::create_dir_all(root.path().join("documents/Dune.sdr")).unwrap();
        Dune {
            root,
            mobi6: book(vec![vec![QUOTE.into()], spice.clone()]),
            kf8: book(vec![spice, vec![QUOTE.into()]]),
        }
    }

    fn write(&self, path: &str, bytes: &[u8]) {
        fs::write(self.root.path().join(path), bytes).unwrap();
    }

    fn write_combo(&self) {
        let combo = kindle_combo(&self.mobi6.spec, &self.kf8.spec, self.mobi6.uid);
        self.write(PATH, &combo);
    }

    fn write_state(&self, part: &KindleBook, progress: &str, highlights: &str) {
        let start = part.position_of(QUOTE, 0);
        let highlight = KrdsHighlight {
            start,
            end: start + QUOTE.len() as u32,
            time: TIME,
            color: None,
        };
        let sdr = "documents/Dune.sdr/Dune";
        self.write(
            &format!("{sdr}.{progress}"),
            &krds_reading_state(start, TIME),
        );
        self.write(
            &format!("{sdr}.{highlights}"),
            &krds_annotations(&[highlight]),
        );
    }

    fn read(&self) -> (Vec<String>, bool, Option<u32>) {
        let kindle = KindleDevice::at(self.root.path()).expect("the folder is a Kindle");
        let read = kindle.read_annotations_checked().unwrap();
        let books = kindle.list_books_checked().unwrap();
        (
            read.found.into_iter().map(|a| a.text).collect(),
            read.unread.contains(PATH),
            books[0].percent_read.map(|percent| percent as u32),
        )
    }
}

fn percent(part: &KindleBook) -> Option<u32> {
    Some(part.position_of(QUOTE, 0) * 100 / part.html().len() as u32)
}

#[test]
fn the_state_of_the_kf8_part_of_a_combo_file_gives_no_words_and_no_progress_of_the_mobi6_part() {
    let dune = Dune::new();
    dune.write_combo();
    dune.write_state(&dune.kf8, "azw3f", "azw3r");
    assert_eq!(dune.read(), (vec![], true, None));
}

#[test]
fn a_combo_file_without_highlights_in_its_kf8_part_has_no_unread_highlights() {
    let dune = Dune::new();
    dune.write_combo();
    dune.write_state(&dune.kf8, "azw3f", "azw3r");
    dune.write("documents/Dune.sdr/Dune.azw3r", &krds_annotations(&[]));
    assert_eq!(dune.read(), (vec![], false, None));
}

#[test]
fn the_state_of_the_mobi6_part_of_a_combo_file_comes_in() {
    let dune = Dune::new();
    dune.write_combo();
    dune.write_state(&dune.mobi6, "mbs", "mbp1");
    assert_eq!(
        dune.read(),
        (vec![QUOTE.to_owned()], false, percent(&dune.mobi6))
    );
}

#[test]
fn a_mobi_file_with_one_book_reads_the_state_files_of_kf8() {
    let dune = Dune::new();
    dune.write(PATH, &kindle_mobi(&dune.kf8.spec, dune.kf8.uid));
    dune.write_state(&dune.kf8, "azw3f", "azw3r");
    assert_eq!(
        dune.read(),
        (vec![QUOTE.to_owned()], false, percent(&dune.kf8))
    );
}
