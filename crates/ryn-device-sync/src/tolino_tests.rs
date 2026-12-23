use std::fs;

use ryn_fixtures::books::{BookSpec, epub};

use super::*;

/// The entry of `notes.txt` for a highlight of `marked` in the book of `title_line`.
fn highlight(title_line: &str, marked: &str) -> String {
    format!(
        "{title_line}\nHighlight\u{a0}on page\u{a0}1: \n\"{marked}\"\nAdded on\u{a0}09/28/2026 | 13:01\n\n-----------------------------------\n\n"
    )
}

/// An Android Tolino with the EPUBs `books` (path, title, author) and the entries `notes`.
fn tolino(books: &[(&str, &str, &str)], notes: &[String]) -> (tempfile::TempDir, AndroidTolino) {
    let root = tempfile::tempdir().unwrap();
    fs::create_dir_all(root.path().join(".tolino")).unwrap();
    for (path, title, author) in books {
        let file = root.path().join(path);
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(file, epub(&BookSpec::new(title, author))).unwrap();
    }
    fs::write(root.path().join(notes::NOTES), notes.concat()).unwrap();
    let tolino = AndroidTolino::at(root.path()).unwrap();
    (root, tolino)
}

/// The path of the book and the marked text of each highlight.
fn found(state: &TolinoState) -> Vec<(&str, &str)> {
    state
        .annotations
        .iter()
        .map(|a| (a.book_path.as_str(), a.text.as_str()))
        .collect()
}

/// A Mac writes the name of the file to the FAT volume in NFD, and Linux and Windows find
/// it only under that name.
#[test]
fn a_book_whose_file_name_is_in_nfd_keeps_its_title_and_its_highlights() {
    let (_root, tolino) = tolino(
        &[(
            "Books/Jose\u{301} Saramago - Ensaio.epub",
            "Ensaio",
            "José Saramago",
        )],
        &[highlight(
            "Ensaio (Saramago, José)",
            "Uma manhã de cegueira.",
        )],
    );
    let state = read_state(&tolino).unwrap();
    assert_eq!(state.books.len(), 1);
    assert_eq!(state.books[0].title, "Ensaio");
    assert_eq!(state.books[0].attribution.as_deref(), Some("José Saramago"));
    assert_eq!(
        found(&state),
        [(
            "Books/José Saramago - Ensaio.epub",
            "Uma manhã de cegueira."
        )]
    );
}
