use super::tests::{annotation, cache, file, object};
use super::*;

use ryn_fixtures::books::BookSpec;
use ryn_fixtures::kindle::{KindleBook, kindle_mobi};

const PATH: &str = "documents/Dune.azw3";

fn dune() -> KindleBook {
    let mut spec = BookSpec::new("Dune", "Frank Herbert");
    spec.chapters = vec![vec!["Fear is the mind-killer.".into()]];
    KindleBook::new(PATH, spec, 0x0000_ABCD)
}

#[test]
fn a_file_of_more_values_than_the_limit_gives_nothing() {
    // One object of Bool values: two bytes each in the file, some 56 bytes in memory.
    let bools = vec![vec![0x00, 0x01]; MAX_VALUES];
    assert_eq!(parse(&file(&[object("lpr", &bools)])), None);
    let fewer = vec![vec![0x00, 0x01]; 1_000];
    assert!(parse(&file(&[object("lpr", &fewer)])).is_some());
}

#[test]
fn highlights_of_one_range_are_one_highlight() {
    let root = tempfile::tempdir().unwrap();
    let book = dune();
    let path = root.path().join("Dune.azw3");
    std::fs::write(&path, kindle_mobi(&book.spec, book.uid)).unwrap();
    let sdr = root.path().join("Dune.sdr");
    std::fs::create_dir_all(&sdr).unwrap();
    // A start and an end at the same place: the text runs to the next space.
    let at = book.position_of("mind", 0).to_string();
    let same = vec![annotation("highlight", &at, &at, 1, None); 1_000];
    std::fs::write(sdr.join("Dune.azw3r"), file(&[cache(&[(1, same)])])).unwrap();
    let state = book_state(&path, PATH).unwrap();
    assert_eq!(state.annotations.len(), 1);
    assert!(
        state.annotations[0].text.starts_with("mind"),
        "{:?}",
        state.annotations
    );
}

#[cfg(unix)]
#[test]
fn an_sdr_folder_that_is_a_link_gives_no_state() {
    let root = tempfile::tempdir().unwrap();
    let book = dune();
    let documents = root.path().join("documents");
    std::fs::create_dir_all(&documents).unwrap();
    let path = documents.join("Dune.azw3");
    std::fs::write(&path, kindle_mobi(&book.spec, book.uid)).unwrap();
    let outside = root.path().join(".outside");
    std::fs::create_dir_all(&outside).unwrap();
    let note = annotation("note", "0", "4", 1, Some("Escaped note"));
    std::fs::write(
        outside.join("Dune.azw3r"),
        file(&[cache(&[(2, vec![note])])]),
    )
    .unwrap();
    std::os::unix::fs::symlink(&outside, documents.join("Dune.sdr")).unwrap();
    assert_eq!(sdr_folder(&path), None);
    assert!(book_state(&path, PATH).is_none());
}
