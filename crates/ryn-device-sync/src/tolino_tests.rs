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

/// calibre can show a title of its own for a book, and the device shows the title of the
/// package.
#[test]
fn an_entry_names_the_title_of_the_package_of_a_book_that_calibre_renamed() {
    let path = "Books/Herbert/One.epub";
    let (root, tolino) = tolino(
        &[(path, "Dune", "Frank Herbert")],
        &[highlight(
            "Dune (Herbert, Frank)",
            "Fear is the mind-killer.",
        )],
    );
    ryn_fixtures::kobo::write_calibre_device_files(
        root.path(),
        "main",
        &[ryn_fixtures::kobo::CalibreDeviceEntry {
            lpath: path.into(),
            uuid: None,
            application_id: None,
            title: "The Desert Planet".into(),
            authors: vec!["F. Herbert".into()],
        }],
    );
    let state = read_state(&tolino).unwrap();
    assert_eq!(state.books[0].title, "The Desert Planet");
    assert_eq!(found(&state), [(path, "Fear is the mind-killer.")]);
}

/// The device writes the sort name of the author, which a publisher can write in another
/// form or in another script than the name.
#[test]
fn an_author_in_another_form_or_script_is_no_other_author() {
    let (_root, tolino) = tolino(
        &[
            ("Books/1.epub", "The Hobbit", "J.R.R. Tolkien"),
            ("Books/2.epub", "こころ", "夏目漱石"),
            ("Books/3.epub", "Идиот", "Фёдор Достоевский"),
            ("Books/4.epub", "Der Fuchs", "Jo Nesbø"),
        ],
        &[
            highlight("The Hobbit (Tolkien, J. R. R.; Lee, Alan)", "one"),
            highlight("こころ (ナツメ, ソウセキ)", "two"),
            highlight("Идиот (Dostoevskij, Fedor)", "three"),
            highlight("Идиот (Акунин, Борис)", "of another author"),
            highlight("Der Fuchs (Nesbo, Jo)", "four"),
        ],
    );
    let state = read_state(&tolino).unwrap();
    assert_eq!(
        found(&state),
        [
            ("Books/1.epub", "one"),
            ("Books/2.epub", "two"),
            ("Books/3.epub", "three"),
            ("Books/4.epub", "four"),
        ]
    );
}

#[test]
fn two_files_of_one_book_get_its_highlights_and_two_books_of_one_title_do_not() {
    let (root, tolino) = tolino(
        &[
            ("Books/1.epub", "Dune", "Frank Herbert"),
            ("Downloads/2.epub", "DUNE", "Herbert, Frank"),
            ("Downloads/5.epub", "Dune", ""),
            ("Books/3.epub", "Emma", "Jane Austen"),
            ("Downloads/4.epub", "Emma", "Alexander McCall Smith"),
        ],
        &[
            highlight("Dune (Herbert, Frank)", "one"),
            highlight("Emma (McCall Smith, Alexander)", "two"),
            highlight("Emma", "three"),
            highlight("Skript", "four"),
        ],
    );
    fs::write(root.path().join("Books/Skript.pdf"), b"%PDF-1.4").unwrap();
    fs::write(root.path().join("Downloads/Skript.pdf"), b"%PDF-1.4").unwrap();
    let state = read_state(&tolino).unwrap();
    assert_eq!(
        found(&state),
        [
            ("Books/1.epub", "one"),
            ("Downloads/2.epub", "one"),
            ("Downloads/4.epub", "two"),
            ("Downloads/5.epub", "one"),
        ]
    );
    let mut shared: Vec<&str> = state.shared.iter().map(String::as_str).collect();
    shared.sort_unstable();
    assert_eq!(
        shared,
        [
            "Books/3.epub",
            "Books/Skript.pdf",
            "Downloads/4.epub",
            "Downloads/Skript.pdf",
        ]
    );
}
