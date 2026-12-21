//! `docs/conversion/ebook.md` sections 3.1 and 4.1: the as-is files of the corpus.
//!
//! For each row, a test finds the stated number of books (for a best-effort row, the
//! number found, which `corpus/SEARCH.md` records) and checks every run: the canonical
//! text, the links, the table of contents, the images and fonts, the cover, the
//! metadata, `epubcheck`, the reader, and the KEPUB conversion.

mod support;

use ryn_convert::SourceKind;
use support::{Entry, assert_runs, check_run, parallel, row};

/// The books of each row: the target of `corpus/SEARCH.md`, "Counts", or for a
/// best-effort row the number found.
const COUNTS: [(u32, usize, &str); 14] = [
    (1, 10, "PalmDOC"),
    (2, 0, "MOBI 1, best effort: none found"),
    (3, 0, "MOBI 2, best effort: none found"),
    (4, 0, "MOBI 3, best effort: none found"),
    (5, 10, "MOBI 4, best effort"),
    (6, 10, "MOBI 5, best effort"),
    (7, 10, "MOBI 6"),
    (8, 10, "AZW3"),
    (9, 10, "combo file"),
    (10, 0, "OEB 1.0, best effort: none found"),
    (11, 1, "OEB 1.0.1, best effort: one found"),
    (12, 0, "OEB 1.2, best effort: none found"),
    (13, 5, "EPUB 2.0"),
    (14, 5, "EPUB 2.0.1"),
];

/// A book has at least 100 pages: the word count of `docs/features.md` row 6 gives at
/// least 25,000 words.
const MIN_WORDS: u64 = 25_000;

fn expected_kind(row: u32, kind: &SourceKind) -> bool {
    match row {
        1 => *kind == SourceKind::PalmDoc,
        2..=6 => *kind == SourceKind::Mobi(row - 1),
        7 => *kind == SourceKind::Mobi(6),
        8 => *kind == SourceKind::Azw3,
        9 => *kind == SourceKind::Combo,
        10 => *kind == SourceKind::Oeb("1.0".into()),
        11 => *kind == SourceKind::Oeb("1.0.1".into()),
        12 => *kind == SourceKind::Oeb("1.2".into()),
        13 | 14 => matches!(kind, SourceKind::Epub2(v) if v == "2.0" || v == "2.0.1"),
        _ => false,
    }
}

/// The corpus files of the row: the count, the class, the hash, the size of the book,
/// and no DRM. `None` after a skip (`support::row`).
fn find_row(number: u32) -> Option<Vec<Entry>> {
    let (_, count, what) = COUNTS.iter().find(|(r, _, _)| *r == number).unwrap();
    let entries = row(number)?;
    assert_eq!(entries.len(), *count, "row {number} ({what})");
    for entry in &entries {
        let bytes = entry.bytes();
        assert_eq!(
            support::sha256(&bytes),
            entry.sha256,
            "{}: the manifest hash",
            entry.file
        );
        let kind = ryn_convert::classify(&bytes).unwrap();
        assert!(
            expected_kind(number, &kind),
            "{}: {kind:?} is not row {number}",
            entry.file
        );
        assert!(
            !entry.evidence.is_empty(),
            "{}: the manifest records the evidence",
            entry.file
        );
    }
    Some(entries)
}

fn as_is_row(number: u32) {
    let Some(entries) = find_row(number) else {
        return;
    };
    let runs = parallel(&entries, |entry| {
        let mut run = check_run(&entry.file, &entry.path(), &entry.bytes());
        if let Some(epub) = &run.epub {
            let words = support::word_count(epub);
            if words < MIN_WORDS {
                run.failures
                    .push(format!("{words} words is less than {MIN_WORDS}"));
            }
        }
        run
    });
    assert_runs(&runs);
}

#[test]
fn row_01_palmdoc() {
    as_is_row(1);
}

#[test]
fn row_02_mobi1() {
    as_is_row(2);
}

#[test]
fn row_03_mobi2() {
    as_is_row(3);
}

#[test]
fn row_04_mobi3() {
    as_is_row(4);
}

#[test]
fn row_05_mobi4() {
    as_is_row(5);
}

#[test]
fn row_06_mobi5() {
    as_is_row(6);
}

#[test]
fn row_07_mobi6() {
    as_is_row(7);
}

#[test]
fn row_08_azw3() {
    as_is_row(8);
}

#[test]
fn row_09_combo() {
    as_is_row(9);
}

#[test]
fn row_10_oeb_1_0() {
    as_is_row(10);
}

#[test]
fn row_11_oeb_1_0_1() {
    as_is_row(11);
}

#[test]
fn row_12_oeb_1_2() {
    as_is_row(12);
}

#[test]
fn row_13_epub_2_0() {
    as_is_row(13);
}

#[test]
fn row_14_epub_2_0_1() {
    as_is_row(14);
}

/// Section 3.1: the EPUB 2.0 and 2.0.1 files of rows 13 and 14 both say `version="2.0"`,
/// so the manifest records the other evidence of each.
#[test]
fn epub_2_versions_record_their_evidence() {
    for (number, needle) in [(13, "2009"), (14, "Ebookmaker")] {
        let Some(entries) = row(number) else {
            return;
        };
        for entry in entries {
            assert!(
                entry.evidence.contains(needle) || entry.notes.contains(needle),
                "{}: the evidence names {needle}: {}",
                entry.file,
                entry.evidence
            );
        }
    }
}

/// Section 3.5: the corpus holds the 71 as-is files and the 10 source EPUBs, each of them
/// once.
#[test]
fn the_corpus_holds_each_file_once() {
    let (Some(manifest), Some(sources)) = (support::manifest(), support::source_epubs()) else {
        return;
    };
    let mut hashes: Vec<&str> = manifest.iter().map(|e| e.sha256.as_str()).collect();
    hashes.sort();
    hashes.dedup();
    assert_eq!(hashes.len(), manifest.len());
    let as_is: usize = COUNTS.iter().map(|(_, n, _)| n).sum();
    assert_eq!(as_is, 71);
    assert_eq!(sources.len(), 10);
    assert_eq!(manifest.len(), as_is + 10);
}
